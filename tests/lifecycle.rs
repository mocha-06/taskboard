use app::models::{Priority, Status, Tag, Task, User};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn cleanup_removes_guest_data_at_expiry(app: Application) -> laravel::Result<()> {
    let start = "2026-12-27T13:37:00Z".parse::<laravel::time::Timestamp>()?;
    app.travel_to(start);

    app.post("/guest").await.assert_redirect_to("/");
    let guest = User::query().first_or_fail().await?;
    db::table("sessions")
        .insert(values! {
            id: "guest-session",
            user_id: guest.id,
            payload: "",
            last_activity: start,
        })
        .await?;

    app.travel_to(start.plus(1.hour()));
    app.post("/guest").await.assert_redirect_to("/");
    let next_guest = User::query().filter(User::id.ne(guest.id)).first_or_fail().await?;
    let member = User::factory().create().await?;

    app.travel_to(start.plus(24.hours()).minus(1.second()));
    app.command("schedule:run").await.assert_successful();
    app.assert_database_has("users", json!({ "id": guest.id })).await;
    app.assert_database_count("tasks", 16).await;

    app.travel_to(start.plus(24.hours()));
    app.command("schedule:run").await.assert_successful();
    app.assert_database_missing("users", json!({ "id": guest.id })).await;
    app.assert_database_missing("sessions", json!({ "id": "guest-session" }))
        .await;
    app.assert_database_missing("tasks", json!({ "user_id": guest.id }))
        .await;
    app.assert_database_missing("tags", json!({ "user_id": guest.id }))
        .await;
    app.assert_database_has("users", json!({ "id": next_guest.id })).await;
    app.assert_database_has("users", json!({ "id": member.id })).await;
    app.assert_database_count("tasks", 8).await;
    app.assert_database_count("tags", 3).await;
    app.assert_database_count("tag_task", 8).await;

    Ok(())
}

#[laravel::test]
async fn claim_preserves_relationships_and_can_be_repeated(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let (task, tag) = legacy_board().await?;
    let command = format!("taskboard:claim {}", member.email);

    app.command(&command)
        .await
        .assert_successful()
        .assert_output_contains("タスク 1 件、タグ 1 件");
    app.assert_database_has("tasks", json!({ "id": task.id, "user_id": member.id }))
        .await;
    app.assert_database_has("tags", json!({ "id": tag.id, "user_id": member.id }))
        .await;
    app.assert_database_has("tag_task", json!({ "task_id": task.id, "tag_id": tag.id }))
        .await;
    app.command(&command)
        .await
        .assert_successful()
        .assert_output_contains("タスク 0 件、タグ 0 件");

    Ok(())
}

#[laravel::test]
async fn claim_rejects_unknown_or_guest_accounts_and_rolls_back_on_collision(app: Application) -> laravel::Result<()> {
    let (task, tag) = legacy_board().await?;
    let member = User::factory().create().await?;
    create!(Tag {
        user_id: Some(member.id),
        name: &tag.name
    })
    .await?;
    let guest = create!(User {
        name: "ゲスト",
        email: "guest@taskboard.invalid",
        password: "test-password",
        guest_expires_at: Some(laravel::now().plus(24.hours()).timestamp()),
    })
    .await?;

    for email in ["unknown@example.com", &guest.email] {
        app.command_args(["taskboard:claim", email])
            .await
            .assert_failed()
            .assert_error_output_contains("登録アカウントが見つかりません");
    }

    app.command_args(["taskboard:claim", &member.email])
        .await
        .assert_failed()
        .assert_error_output_contains("同じ名前のタグ");
    app.assert_database_has("tasks", json!({ "id": task.id, "user_id": null }))
        .await;
    app.assert_database_has("tags", json!({ "id": tag.id, "user_id": null }))
        .await;
    app.assert_database_has("tag_task", json!({ "task_id": task.id, "tag_id": tag.id }))
        .await;

    Ok(())
}

async fn legacy_board() -> laravel::Result<(Task, Tag)> {
    let task = create!(Task {
        title: "旧タスク",
        status: Status::Todo,
        priority: Priority::Medium,
    })
    .await?;
    let tag = create!(Tag { name: "旧タグ" }).await?;
    task.tags().attach(&tag).await?;
    Ok((task, tag))
}
