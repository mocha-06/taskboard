use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::Inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Dates;

use crate::http::handlers::tasks;
use crate::models::User;
use crate::seeders::seed_board;

pub async fn store(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let user = create!(User {
            name: "ゲスト",
            email: format!("guest-{}@taskboard.invalid", laravel::str::random(40)),
            password: laravel::str::random(48),
            guest_expires_at: Some(laravel::now().plus(24.hours()).timestamp()),
        })
        .await?;
        seed_board(user.id).await?;
        Ok(user)
    })
    .await?;

    auth.login(&user).await?;
    inertia.clear_history();
    Ok(redirect!(tasks::index).status(303))
}
