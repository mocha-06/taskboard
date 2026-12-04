use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_can_be_managed_from_the_board(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has_count("tasks", 0);

    app.post("/tasks")
        .form([
            ("title", "画面を確認する"),
            ("description", "モバイルでも確認する"),
            ("status", "todo"),
            ("priority", "high"),
            ("due_on", "2026-12-05"),
        ])
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    let task = Task::query().first().await?.expect("task was created");
    let url = format!("/tasks/{}", task.id);

    app.patch(&url)
        .json(json!({ "status": "done" }))
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tasks", 1)
        .equals("tasks.0.title", "画面を確認する")
        .equals("tasks.0.status", "done")
        .equals("tasks.0.priority", "high")
        .equals("tasks.0.due_on", "2026-12-05");

    app.patch(&url)
        .json(json!({ "title": "タイトルを変更", "description": null, "priority": "low", "due_on": null }))
        .await
        .assert_status(303);

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tasks.0.title", "タイトルを変更")
        .equals("tasks.0.status", "done")
        .equals("tasks.0.priority", "low")
        .equals("tasks.0.description", json!(null))
        .equals("tasks.0.due_on", json!(null));

    app.delete(&url).await.assert_status(303).assert_redirect_to("/");

    app.assert_database_count("tasks", 0).await;
    Ok(())
}

#[laravel::test]
async fn invalid_task_input_does_not_create_a_record(app: Application) {
    app.post("/tasks")
        .json(json!({ "title": " ", "status": "unknown", "priority": "high", "due_on": "2026-02-30" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "status", "due_on"]);

    app.assert_database_count("tasks", 0).await;
}
