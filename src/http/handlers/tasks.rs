use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Sometimes, invalid};
use serde_json::json;
use std::collections::HashSet;

use crate::models::{Priority, Status, Tag, Task, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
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
    #[validate(distinct)]
    pub tag_ids: Vec<u64>,
}

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct UpdateTask {
    #[validate(required, max_length(120))]
    pub title: Sometimes<String>,
    #[validate(max_length(1200))]
    pub description: Sometimes<Option<String>>,
    pub status: Sometimes<Status>,
    pub priority: Sometimes<Priority>,
    pub due_on: Sometimes<Option<Date>>,
    #[fill(skip)]
    #[validate(distinct)]
    pub tag_ids: Sometimes<Vec<u64>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .with(Task::tags.query(|tags| tags.filter(Tag::user_id.eq(user.id)).order_by(Tag::name.asc())))
        .order_by(Task::id.desc())
        .get()
        .await?;
    let tags = Tag::query()
        .filter(Tag::user_id.eq(user.id))
        .order_by(Tag::name.asc())
        .get()
        .await?;
    let today = Task::board_date()?;
    let guest = user.guest_expires_at.is_some();
    let providers = if guest {
        vec![]
    } else {
        super::social_sessions::providers()
    };
    let mut linked = Vec::new();
    if !providers.is_empty() {
        use crate::models::SocialAccount;
        linked = SocialAccount::query()
            .filter(SocialAccount::user_id.eq(user.id))
            .get()
            .await?
            .into_iter()
            .map(|link| link.provider)
            .collect::<Vec<_>>();
    }
    let account =
        json!({ "email": (!guest).then_some(&user.email), "guest": guest, "providers": providers, "linked": linked });

    Ok(inertia::render("Tasks/Index", props! { tasks, tags, today, account }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTask>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        validate_tag_ownership(user.id, &input.tag_ids).await?;
        let task = create!(Task {
            user_id: user.id,
            ..&input
        })
        .await?;
        task.tags().attach(&input.tag_ids).await?;
        Ok(())
    })
    .await?;

    Ok(redirect!(index).status(303))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(task_id): Params<u64>,
    Valid(input): Valid<UpdateTask>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut task = owned_task(user.id, task_id).await?;
        if let Sometimes::Present(tag_ids) = &input.tag_ids {
            validate_tag_ownership(user.id, tag_ids).await?;
            task.tags().sync(tag_ids).await?;
        }
        update!(task { ..&input }).await?;
        Ok(())
    })
    .await?;

    Ok(redirect!(index).status(303))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(task_id): Params<u64>,
) -> laravel::Result<Redirect> {
    owned_task(user.id, task_id).await?.delete().await?;

    Ok(redirect!(index).status(303))
}

async fn owned_task(user_id: u64, task_id: u64) -> laravel::Result<Task> {
    if i64::try_from(task_id).is_err() {
        return Err(laravel::abort(404));
    }
    Task::query()
        .filter(Task::user_id.eq(user_id) & Task::id.eq(task_id))
        .first_or_fail()
        .await
}

async fn validate_tag_ownership(user_id: u64, tag_ids: &[u64]) -> laravel::Result<()> {
    if tag_ids.is_empty() {
        return Ok(());
    }

    if let Some(index) = tag_ids.iter().position(|&id| i64::try_from(id).is_err()) {
        invalid!(format!("tag_ids.{index}") => "選択したタグは無効です。");
    }

    let owned_ids: HashSet<u64> = Tag::query()
        .filter(Tag::user_id.eq(user_id) & Tag::id.is_in(tag_ids))
        .pluck(Tag::id)
        .await?
        .into_iter()
        .collect();

    if let Some(index) = tag_ids.iter().position(|id| !owned_ids.contains(id)) {
        invalid!(format!("tag_ids.{index}") => "選択したタグは無効です。");
    }

    Ok(())
}
