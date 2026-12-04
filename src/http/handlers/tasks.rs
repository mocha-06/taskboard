use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::models::{Priority, Status, Task};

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
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = Task::query().order_by(Task::id.desc()).get().await?;
    let today = laravel::now().in_tz("Asia/Tokyo")?.date();

    Ok(inertia::render("Tasks/Index", props! { tasks, today }))
}

pub async fn store(Valid(input): Valid<StoreTask>) -> laravel::Result<Redirect> {
    create!(Task { ..input }).await?;

    Ok(Redirect::to("/").status(303))
}

pub async fn update(mut task: Task, Valid(input): Valid<UpdateTask>) -> laravel::Result<Redirect> {
    update!(task { ..input }).await?;

    Ok(Redirect::to("/").status(303))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    Ok(Redirect::to("/").status(303))
}
