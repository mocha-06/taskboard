use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn registers_logs_out_and_logs_back_in(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    let login = app.get("/login").await;
    login.assert_inertia().component("Auth/Login");

    let registration = app
        .post("/register")
        .with_cookies_from(&login)
        .form([
            ("email", "Board.Owner@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "test-password"),
        ])
        .await;
    registration.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    app.get("/")
        .with_cookies_from(&registration)
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("account.email", "board.owner@example.com")
        .equals("account.guest", false)
        .equals("tasks", json!([]))
        .equals("tags", json!([]));

    let logout = app.post("/logout").with_cookies_from(&registration).await;
    logout.assert_redirect_to("/login");
    for response in [&registration, &logout] {
        app.get("/")
            .with_cookies_from(response)
            .await
            .assert_redirect_to("/login");
    }

    app.post("/login")
        .with_cookies_from(&logout)
        .form([("email", "board.OWNER@example.com"), ("password", "test-password")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("account.email", "board.owner@example.com");
}

#[laravel::test]
async fn registration_rejects_unconfirmed_passwords(app: Application) {
    app.post("/register")
        .form([
            ("email", "owner@example.com"),
            ("password", "test-password"),
            ("password_confirmation", "another-password"),
        ])
        .await
        .assert_invalid(&["password"]);
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn guest_session_expires_at_twenty_four_hours(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let now = laravel::now();
    let response = app.post("/guest").await;
    response.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("account.email", serde_json::Value::Null)
        .equals("account.guest", true)
        .has("tasks.0")
        .has("tags.0");

    let user = User::query().first_or_fail().await?;
    let expires = now.plus(24.hours());
    assert_eq!(user.guest_expires_at, Some(expires.timestamp()));
    app.travel_to(expires.minus(1.second()));
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Tasks/Index");

    app.travel_to(expires);
    app.get("/").acting_as(&user).await.assert_redirect_to("/login");
    app.post("/tasks").acting_as(&user).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guest_accounts_cannot_use_password_login(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Guest",
        email: "guest@taskboard.invalid",
        password: "test-password",
        guest_expires_at: Some(laravel::now().plus(24.hours()).timestamp()),
    })
    .await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "test-password")])
        .await;
    response.assert_invalid(&["email"]);
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn repeated_login_attempts_are_rate_limited(app: Application) {
    app.freeze_second();
    for _ in 0..10 {
        app.post("/login")
            .form([("email", "owner@example.com"), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }
    app.post("/login")
        .form([("email", "owner@example.com"), ("password", "wrong-password")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn new_guests_receive_separate_sample_boards(app: Application) {
    let first_guest = app.post("/guest").await;
    let second_guest = app.post("/guest").await;
    let first_board = app.get("/").with_cookies_from(&first_guest).await;
    let second_board = app.get("/").with_cookies_from(&second_guest).await;

    let first_board = first_board.assert_inertia();
    let second_board = second_board.assert_inertia();
    assert!(first_board.page().clear_history);
    assert!(second_board.page().clear_history);
    let first_tasks = &first_board.page().props;
    let second_tasks = &second_board.page().props;
    let first_entry = first_tasks["tasks"][0]["id"].as_u64().unwrap();
    let second_entry = second_tasks["tasks"][0]["id"].as_u64().unwrap();
    assert_ne!(first_entry, second_entry);

    app.delete(format!("/tasks/{first_entry}"))
        .with_cookies_from(&second_guest)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn auth_forms_reject_cross_origin_posts_without_a_token(app: Application) {
    for path in ["/login", "/register", "/guest", "/logout"] {
        app.post(path)
            .header("Sec-Fetch-Site", "cross-site")
            .await
            .assert_status(419);
    }
    app.assert_database_count("users", 0).await;
}
