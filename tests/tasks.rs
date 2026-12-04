use app::models::{Tag, Task};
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

#[laravel::test]
async fn task_tags_are_saved_replaced_and_removed_separately_from_status(app: Application) -> laravel::Result<()> {
    app.post("/tags")
        .json(json!({ "name": "実装" }))
        .await
        .assert_status(303);
    app.post("/tags")
        .json(json!({ "name": "デザイン" }))
        .await
        .assert_status(303);
    app.post("/tags")
        .json(json!({ "name": " デザイン " }))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);

    let implementation = Tag::query()
        .filter(Tag::name.eq("実装"))
        .first()
        .await?
        .expect("implementation tag was created");
    let design = Tag::query()
        .filter(Tag::name.eq("デザイン"))
        .first()
        .await?
        .expect("design tag was created");

    app.post("/tasks")
        .json(json!({
            "title": "タグを確認する",
            "status": "todo",
            "priority": "medium",
            "tag_ids": [implementation.id, design.id],
        }))
        .await
        .assert_status(303);

    let task = Task::query().first().await?.expect("task was created");
    let url = format!("/tasks/{}", task.id);
    app.patch(&url)
        .json(json!({ "status": "doing" }))
        .await
        .assert_status(303);

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tags", 2)
        .has_count("tasks.0.tags", 2)
        .equals("tasks.0.status", "doing")
        .equals("tasks.0.tags.0.name", "デザイン");

    app.patch(&url)
        .json(json!({ "tag_ids": [implementation.id] }))
        .await
        .assert_status(303);
    app.get("/")
        .await
        .assert_inertia()
        .has_count("tasks.0.tags", 1)
        .equals("tasks.0.tags.0.id", implementation.id);

    app.patch(&url).json(json!({ "tag_ids": [] })).await.assert_status(303);
    app.assert_database_count("tag_task", 0).await;

    app.patch(&url)
        .json(json!({ "tag_ids": [design.id] }))
        .await
        .assert_status(303);
    app.delete(&url).await.assert_status(303);
    app.assert_database_count("tag_task", 0).await;
    app.assert_database_count("tags", 2).await;
    Ok(())
}

#[laravel::test]
async fn unknown_tag_ids_do_not_save_the_task(app: Application) {
    app.post("/tasks")
        .json(json!({
            "title": "存在しないタグ",
            "status": "todo",
            "priority": "medium",
            "tag_ids": [42],
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["tag_ids.0"]);

    app.assert_database_count("tasks", 0).await;
}
