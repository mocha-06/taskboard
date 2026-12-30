use app::models::{SocialAccount, User};
use laravel::auth::social::{self, Provider};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

fn configured() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-google"),
            ("GOOGLE_CLIENT_SECRET", "fake"),
            ("GITHUB_CLIENT_ID", "test-github"),
            ("GITHUB_CLIENT_SECRET", "fake"),
        ])
        .create()
}

async fn link(user: &User, provider: &str, external_id: &str) -> laravel::Result<()> {
    create!(SocialAccount {
        user_id: user.id,
        provider,
        external_id
    })
    .await?;
    Ok(())
}

#[laravel::test(app = configured)]
async fn unlink_keeps_one_provider_even_with_a_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    link(&user, "google", "1").await?;
    link(&other, "github", "2").await?;
    app.delete("/auth/github/link")
        .acting_as(&user)
        .await
        .assert_status(404);
    link(&user, "github", "3").await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("account.canUnlink", true);
    app.delete("/auth/github/link")
        .acting_as(&user)
        .await
        .assert_status(303);
    app.delete("/auth/google/link")
        .acting_as(&user)
        .await
        .assert_status(303);
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("account.canUnlink", false)
        .equals("account.linked", json!(["google"]));
    app.assert_database_has("social_accounts", json!({"user_id":other.id,"provider":"github"}))
        .await;
    let _fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("1").verified_email("other@example.com"),
    );
    let start = app.post("/auth/google/redirect").await;
    let login = app.get("/auth/google/callback").with_cookies_from(&start).await;
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("account.email", &user.email);
    Ok(())
}

#[laravel::test(app = configured)]
async fn guest_cannot_manage_an_account(app: Application) {
    let guest = app.post("/guest").await;
    app.delete("/auth/github/link")
        .with_cookies_from(&guest)
        .await
        .assert_status(403);
    app.post("/account/verify/github")
        .with_cookies_from(&guest)
        .await
        .assert_status(403);
    app.delete("/account")
        .with_cookies_from(&guest)
        .json(json!({"confirmation":"削除","password":"password"}))
        .await
        .assert_status(403);
    app.assert_database_count("users", 1).await;
}

#[laravel::test(app = configured)]
async fn password_deletion_erases_only_the_confirmed_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    link(&user, "google", "44").await?;
    for owner in [&user, &other] {
        app::seeders::seed_board(owner.id).await?;
        for i in 0..2 {
            db::table("sessions").insert(values!{id:format!("{}-{i}",owner.id),user_id:owner.id,payload:"",last_activity:laravel::now().timestamp()}).await?;
        }
    }
    for (word, password, field) in [("no", "password", "confirmation"), ("削除", "wrong", "password")] {
        app.delete("/account")
            .acting_as(&user)
            .json(json!({"confirmation":word,"password":password}))
            .await
            .assert_invalid(&[field]);
    }
    app.delete("/account")
        .acting_as(&user)
        .header("Sec-Fetch-Site", "cross-site")
        .json(json!({"confirmation":"削除","password":"password"}))
        .await
        .assert_status(419);
    app.assert_database_count("users", 2).await;
    app.delete("/account")
        .acting_as(&user)
        .json(json!({"confirmation":"削除","password":"password","user_id":other.id}))
        .await
        .assert_redirect_to("/login");
    app.assert_database_missing("users", json!({"id":user.id})).await;
    app.assert_database_has("users", json!({"id":other.id})).await;
    for table in ["sessions", "tasks", "tags", "social_accounts"] {
        app.assert_database_missing(table, json!({"user_id":user.id})).await;
    }
    app.assert_database_count("sessions", 2).await;
    app.assert_database_count("tag_task", 8).await;
    Ok(())
}

#[laravel::test(app = configured)]
async fn deletion_requires_same_link_and_fresh_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    link(&user, "google", "123").await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/");
    let fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("different").verified_email(&user.email),
    );
    app.post("/account/verify/github")
        .acting_as(&user)
        .await
        .assert_status(403);
    let start = app.post("/account/verify/google").with_cookies_from(&login).await;
    let wrong = app.get("/auth/google/callback").with_cookies_from(&start).await;
    app.get("/")
        .with_cookies_from(&wrong)
        .await
        .assert_inertia()
        .equals("account.deleteNonce", None::<String>);
    let _fake = fake.with(Provider::GOOGLE, social::User::fake("123").verified_email(&user.email));
    app.freeze_second();
    for expired in [true, false] {
        let start = app.post("/account/verify/google").with_cookies_from(&login).await;
        let done = app.get("/auth/google/callback").with_cookies_from(&start).await;
        done.assert_redirect_to("/");
        let board = app.get("/").with_cookies_from(&done).await;
        let mut nonce = String::new();
        board
            .assert_inertia()
            .satisfies("account.deleteNonce", |value: String| {
                nonce = value;
                !nonce.is_empty()
            });
        app.assert_database_count("users", 1).await;
        if expired {
            app.travel_to(laravel::now().plus(5.minutes()));
        }
        let result = app
            .delete("/account")
            .with_cookies_from(&board)
            .json(json!({"confirmation":"削除","nonce":nonce}))
            .await;
        if expired {
            result.assert_invalid(&["nonce"]);
        } else {
            result.assert_redirect_to("/login");
        }
    }
    app.assert_database_count("users", 0).await;
    Ok(())
}

#[laravel::test(app = configured)]
async fn removing_the_verified_link_invalidates_pending_deletion(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    link(&user, "google", "123").await?;
    link(&user, "github", "456").await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    let _fake = social::fake().with(Provider::GOOGLE, social::User::fake("123").verified_email(&user.email));
    let start = app.post("/account/verify/google").with_cookies_from(&login).await;
    let callback = app.get("/auth/google/callback").with_cookies_from(&start).await;
    let board = app.get("/").with_cookies_from(&callback).await;
    let mut nonce = String::new();
    board
        .assert_inertia()
        .satisfies("account.deleteNonce", |value: String| {
            nonce = value;
            !nonce.is_empty()
        });
    app.delete("/auth/google/link")
        .acting_as(&user)
        .await
        .assert_status(303);
    app.delete("/account")
        .with_cookies_from(&board)
        .json(json!({"confirmation":"削除","nonce":nonce}))
        .await
        .assert_status(403);
    app.assert_database_count("users", 1).await;
    app.assert_database_has("social_accounts", json!({"user_id":user.id,"provider":"github"}))
        .await;
    Ok(())
}
