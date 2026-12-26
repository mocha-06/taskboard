use app::models::{Priority, Status, Tag, Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn tasks_can_be_managed_from_the_board(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let now: Timestamp = "2026-12-04T15:00:00Z".parse()?;
    app.travel_to(now);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has_count("tasks", 0)
        .equals("today", "2026-12-05");

    app.post("/tasks")
        .acting_as(&user)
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
        .acting_as(&user)
        .json(json!({ "status": "done" }))
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tasks", 1)
        .equals("tasks.0.title", "画面を確認する")
        .equals("tasks.0.status", "done")
        .equals("tasks.0.priority", "high")
        .equals("tasks.0.due_on", "2026-12-05");

    app.patch(&url)
        .acting_as(&user)
        .json(json!({ "title": "タイトルを変更", "description": null, "priority": "low", "due_on": null }))
        .await
        .assert_status(303);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tasks.0.title", "タイトルを変更")
        .equals("tasks.0.status", "done")
        .equals("tasks.0.priority", "low")
        .equals("tasks.0.description", json!(null))
        .equals("tasks.0.due_on", json!(null));

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.assert_database_count("tasks", 0).await;
    Ok(())
}

#[laravel::test]
async fn invalid_task_input_does_not_create_a_record(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/tasks")
        .acting_as(&user)
        .json(json!({ "title": " ", "status": "unknown", "priority": "high", "due_on": "2026-02-30" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "status", "due_on"]);

    app.assert_database_count("tasks", 0).await;
    Ok(())
}

#[laravel::test]
async fn task_tags_are_saved_replaced_and_removed_separately_from_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let implementation = create!(Tag {
        user_id: user.id,
        name: "実装"
    })
    .await?;
    let design = create!(Tag {
        user_id: user.id,
        name: "デザイン"
    })
    .await?;

    app.post("/tasks")
        .acting_as(&user)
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
        .acting_as(&user)
        .json(json!({ "status": "doing" }))
        .await
        .assert_status(303);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tags", 2)
        .has_count("tasks.0.tags", 2)
        .equals("tasks.0.status", "doing")
        .equals("tasks.0.tags.0.name", "デザイン");

    app.patch(&url)
        .acting_as(&user)
        .json(json!({ "tag_ids": [implementation.id] }))
        .await
        .assert_status(303);
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("tasks.0.tags", 1)
        .equals("tasks.0.tags.0.id", implementation.id);

    app.patch(&url)
        .acting_as(&user)
        .json(json!({ "tag_ids": [] }))
        .await
        .assert_status(303);
    app.assert_database_count("tag_task", 0).await;

    app.patch(&url)
        .acting_as(&user)
        .json(json!({ "tag_ids": [design.id] }))
        .await
        .assert_status(303);
    app.delete(&url).acting_as(&user).await.assert_status(303);
    app.assert_database_count("tag_task", 0).await;
    app.assert_database_count("tags", 2).await;
    Ok(())
}

#[laravel::test]
async fn unknown_tag_ids_do_not_save_the_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for tag_id in [42, u64::MAX] {
        app.post("/tasks")
            .acting_as(&user)
            .json(json!({
                "title": "存在しないタグ",
                "status": "todo",
                "priority": "medium",
                "tag_ids": [tag_id],
            }))
            .await
            .assert_status(422)
            .assert_invalid(&["tag_ids.0"]);
    }

    app.assert_database_count("tasks", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_board_only_reads_and_writes_its_own_records(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let visitor = User::factory().create().await?;
    let private_tag = create!(Tag {
        user_id: owner.id,
        name: "別のユーザーのタグ"
    })
    .await?;
    let own_tag = create!(Tag {
        user_id: visitor.id,
        name: "自分のタグ"
    })
    .await?;
    let legacy_tag = create!(Tag { name: "旧タグ" }).await?;
    let private_task = create!(Task {
        user_id: owner.id,
        title: "別のユーザーのタスク",
        status: Status::Todo,
        priority: Priority::Medium,
    })
    .await?;
    app.post("/tasks")
        .acting_as(&visitor)
        .json(json!({
            "title": "自分のタスク",
            "status": "todo",
            "priority": "medium",
            "tag_ids": [own_tag.id],
            "user_id": owner.id,
        }))
        .await
        .assert_status(303);
    let own_task = Task::query()
        .filter(Task::title.eq("自分のタスク"))
        .first_or_fail()
        .await?;
    assert_eq!(own_task.user_id, Some(visitor.id));
    let legacy_task = create!(Task {
        title: "旧タスク",
        status: Status::Todo,
        priority: Priority::Medium,
    })
    .await?;
    own_task.tags().attach(&[private_tag.id, legacy_tag.id]).await?;

    app.get("/")
        .acting_as(&visitor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tasks", 1)
        .equals("tasks.0.id", own_task.id)
        .has_count("tasks.0.tags", 1)
        .equals("tasks.0.tags.0.id", own_tag.id)
        .has_count("tags", 1)
        .equals("tags.0.id", own_tag.id);

    for task in [&private_task, &legacy_task] {
        let url = format!("/tasks/{}", task.id);
        app.patch(&url)
            .acting_as(&visitor)
            .json(json!({ "status": "done" }))
            .await
            .assert_status(404);
        app.delete(&url).acting_as(&visitor).await.assert_status(404);

        assert_eq!(Task::find_or_fail(task.id).await?.status, Status::Todo);
    }

    let own_url = format!("/tasks/{}", own_task.id);
    for inaccessible_tag in [&private_tag, &legacy_tag] {
        app.post("/tasks")
            .acting_as(&visitor)
            .json(json!({
                "title": "タグの所有者を確認する",
                "status": "todo",
                "priority": "medium",
                "tag_ids": [own_tag.id, inaccessible_tag.id],
            }))
            .await
            .assert_status(422)
            .assert_invalid(&["tag_ids.1"]);
        app.patch(&own_url)
            .acting_as(&visitor)
            .json(json!({
                "title": "保存されないタイトル",
                "status": "done",
                "tag_ids": [inaccessible_tag.id],
            }))
            .await
            .assert_status(422)
            .assert_invalid(&["tag_ids.0"]);
    }

    app.assert_database_count("tasks", 3).await;
    app.assert_database_count("tag_task", 3).await;
    let saved = Task::find_or_fail(own_task.id).await?;
    assert_eq!(saved.title, "自分のタスク");
    assert_eq!(saved.status, Status::Todo);
    app.assert_database_has("tag_task", json!({ "task_id": own_task.id, "tag_id": own_tag.id }))
        .await;

    Ok(())
}
