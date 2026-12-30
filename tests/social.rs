use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

fn configured() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "google-test-id"),
            ("GOOGLE_CLIENT_SECRET", "google-test-secret"),
            ("GITHUB_CLIENT_ID", "github-test-id"),
            ("GITHUB_CLIENT_SECRET", "github-test-secret"),
        ])
        .create()
}

fn disabled() -> Application {
    app::testing::configure()
        .with_envs([("GOOGLE_CLIENT_SECRET", ""), ("GITHUB_CLIENT_ID", "")])
        .create()
}

#[laravel::test(app = disabled)]
async fn disabled_providers_are_unavailable(app: Application) {
    app.get("/login").await.assert_inertia().equals("providers", json!([]));
    app.post("/auth/google/redirect").await.assert_status(404);
    app.get("/auth/github/callback").await.assert_status(404);
}

#[laravel::test(app = configured)]
async fn login_uses_provider_id_even_when_email_changes(app: Application) {
    let login = app.get("/login").await;
    login
        .assert_dont_see("google-test-secret")
        .assert_dont_see("github-test-secret");
    login.assert_inertia().equals("providers", json!(["google", "github"]));
    let fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("sub-1").verified_email("Owner@example.com"),
    );
    let start = app.post("/auth/google/redirect").await;
    fake.assert_redirected(Provider::GOOGLE);
    let done = app.get("/auth/google/callback").with_cookies_from(&start).await;
    done.assert_redirect_to("/")
        .assert_header("referrer-policy", "no-referrer");
    app.get("/")
        .with_cookies_from(&done)
        .await
        .assert_inertia()
        .equals("account.email", "owner@example.com")
        .equals("account.linked", json!(["google"]));
    let _fake = fake.with(
        Provider::GOOGLE,
        social::User::fake("sub-1").verified_email("new@example.com"),
    );
    let start = app.post("/auth/google/redirect").await;
    let done = app.get("/auth/google/callback").with_cookies_from(&start).await;
    app.get("/")
        .with_cookies_from(&done)
        .await
        .assert_inertia()
        .equals("account.email", "owner@example.com");
    app.assert_database_count("users", 1).await;
    app.assert_database_count("social_accounts", 1).await;
}

#[laravel::test(app = configured)]
async fn existing_email_requires_explicit_signed_in_link(app: Application) {
    let registration = app
        .post("/register")
        .form([
            ("email", "me@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "test-password"),
        ])
        .await;
    let _fake = social::fake().with(
        Provider::GITHUB,
        social::User::fake("42").verified_email("me@example.com"),
    );
    let start = app.post("/auth/github/redirect").await;
    let refused = app.get("/auth/github/callback").with_cookies_from(&start).await;
    refused.assert_redirect_to("/login");
    let login = app.get("/login").with_cookies_from(&refused).await;
    login
        .assert_inertia()
        .component("Auth/Login")
        .equals("linkProvider", "github");
    app.get("/login")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .equals("linkProvider", None::<String>);
    app.assert_database_count("social_accounts", 0).await;
    let link = app.post("/auth/github/link").with_cookies_from(&registration).await;
    let linked = app.get("/auth/github/callback").with_cookies_from(&link).await;
    linked.assert_redirect_to("/");
    app.assert_database_count("social_accounts", 1).await;
    let start = app.post("/auth/github/redirect").await;
    let done = app.get("/auth/github/callback").with_cookies_from(&start).await;
    app.get("/")
        .with_cookies_from(&done)
        .await
        .assert_inertia()
        .equals("account.email", "me@example.com");
    app.assert_database_count("users", 1).await;
}

#[laravel::test(app = configured)]
async fn rejects_unverified_cancelled_and_expired_flows(app: Application) {
    let fake = social::fake().denied(Provider::GITHUB).with(
        Provider::GOOGLE,
        social::User::fake("123").unverified_email("a@example.com"),
    );
    for provider in ["github", "google"] {
        let start = app.post(format!("/auth/{provider}/redirect")).await;
        let refused = app
            .get(format!("/auth/{provider}/callback"))
            .with_cookies_from(&start)
            .await;
        refused.assert_redirect_to("/login");
        app.get("/login")
            .with_cookies_from(&refused)
            .await
            .assert_inertia()
            .equals("linkProvider", None::<String>);
    }
    let _fake = fake.with(
        Provider::GOOGLE,
        social::User::fake("123").verified_email("a@example.com"),
    );
    app.get("/auth/google/callback").await.assert_redirect_to("/login");
    app.freeze_second();
    let start = app.post("/auth/google/redirect").await;
    app.travel_to(laravel::now().plus(10.minutes()));
    app.get("/auth/google/callback")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = configured)]
async fn disallows_guest_linking_and_mismatched_emails(app: Application) {
    let guest = app.post("/guest").await;
    app.post("/auth/google/link")
        .with_cookies_from(&guest)
        .await
        .assert_status(403);
    let owner = app
        .post("/register")
        .form([
            ("email", "owner@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "test-password"),
        ])
        .await;
    let _fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("123").verified_email("other@example.com"),
    );
    let link = app.post("/auth/google/link").with_cookies_from(&owner).await;
    app.get("/auth/google/callback")
        .with_cookies_from(&link)
        .await
        .assert_redirect_to("/");
    app.assert_database_count("social_accounts", 0).await;
    app.assert_database_count("users", 2).await;
}

#[laravel::test(app = configured)]
async fn rejects_invalid_state_before_token_exchange(app: Application) {
    app.post("/auth/microsoft/redirect").await.assert_status(404);
    app.post("/auth/google/redirect")
        .header("Sec-Fetch-Site", "cross-site")
        .await
        .assert_status(419);
    let start = app.post("/auth/google/redirect").await;
    start
        .assert_header_contains("location", "code_challenge=")
        .assert_dont_see("google-test-secret");
    app.get("/auth/google/callback?state=invalid&code=unused")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/login");
    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = configured)]
async fn a_linked_identity_cannot_move_to_another_owner(app: Application) {
    let fake = social::fake().with(
        Provider::GITHUB,
        social::User::fake("42").verified_email("first@example.com"),
    );
    let start = app.post("/auth/github/redirect").await;
    app.get("/auth/github/callback")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/");
    let second = app
        .post("/register")
        .form([
            ("email", "second@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "test-password"),
        ])
        .await;
    let _fake = fake.with(
        Provider::GITHUB,
        social::User::fake("42").verified_email("second@example.com"),
    );
    let link = app.post("/auth/github/link").with_cookies_from(&second).await;
    let refused = app.get("/auth/github/callback").with_cookies_from(&link).await;
    app.get("/")
        .with_cookies_from(&refused)
        .await
        .assert_inertia()
        .equals("account.email", "second@example.com")
        .equals("account.linked", json!([]));
    let login = app.post("/auth/github/redirect").await;
    let done = app.get("/auth/github/callback").with_cookies_from(&login).await;
    app.get("/")
        .with_cookies_from(&done)
        .await
        .assert_inertia()
        .equals("account.email", "first@example.com");
    app.assert_database_count("social_accounts", 1).await;
}

#[laravel::test(app = configured)]
async fn inertia_leaves_for_the_provider_without_exposing_secrets(app: Application) {
    for (provider, host) in [
        ("google", "https://accounts.google.com/"),
        ("github", "https://github.com/"),
    ] {
        let start = app
            .post(format!("/auth/{provider}/redirect"))
            .header("X-Inertia", "true")
            .await;
        start.assert_status(409);
        let location = start.header("x-inertia-location").unwrap();
        assert!(location.starts_with(host));
        assert!(location.contains("state=") && location.contains("code_challenge="));
        assert!(!location.contains("secret"));
    }
}

#[laravel::test(app = configured)]
async fn login_attempt_cannot_become_a_link_after_registration(app: Application) {
    let _fake = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("123").verified_email("owner@example.com"),
    );
    let start = app.post("/auth/google/redirect").await;
    let signed_in = app
        .post("/register")
        .with_cookies_from(&start)
        .form([
            ("email", "owner@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "test-password"),
        ])
        .await;
    let callback = app.get("/auth/google/callback").with_cookies_from(&signed_in).await;
    callback.assert_redirect_to("/");
    app.assert_database_count("social_accounts", 0).await;
}
