use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::models::{Priority, Status, Tag, Task};

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct StoreTask {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(max_length(1200))]
    pub description: Option<String>,
    pub status: Status,
    pub priority: Priority,
    pub due_on: Option<Date>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(distinct, each(exists(Tag::id)))]
    pub tag_ids: Vec<u64>,
}

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct UpdateTask {
    #[validate(required, max_length(120))]
    pub title: Sometimes<String>,
    #[validate(max_length(1200))]
    pub description: Sometimes<Option<String>>,
    pub status: Sometimes<Status>,
    pub priority: Sometimes<Priority>,
    pub due_on: Sometimes<Option<Date>>,
    #[fill(skip)]
    #[validate(distinct, each(exists(Tag::id)))]
    pub tag_ids: Sometimes<Vec<u64>>,
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = Task::query()
        .with(Task::tags.query(|tags| tags.order_by(Tag::name.asc())))
        .order_by(Task::id.desc())
        .get()
        .await?;
    let tags = Tag::query().order_by(Tag::name.asc()).get().await?;
    let today = laravel::now().in_tz("Asia/Tokyo")?.date();

    Ok(inertia::render("Tasks/Index", props! { tasks, tags, today }))
}

pub async fn store(Valid(input): Valid<StoreTask>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let task = create!(Task { ..&input }).await?;
        task.tags().attach(&input.tag_ids).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/").status(303))
}

pub async fn update(mut task: Task, Valid(input): Valid<UpdateTask>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        update!(task { ..&input }).await?;
        if let Sometimes::Present(tag_ids) = &input.tag_ids {
            task.tags().sync(tag_ids).await?;
        }
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/").status(303))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    Ok(Redirect::to("/").status(303))
}
