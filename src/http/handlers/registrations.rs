use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::tasks;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn store(auth: Auth<User>, inertia: Inertia, Valid(input): Valid<Registration>) -> laravel::Result<Redirect> {
    let name = input.email.split('@').next().unwrap_or(&input.email);
    let user = match create!(User {
        name,
        email: &input.email,
        password: &input.password,
    })
    .await
    {
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => "このメールアドレスは登録済みです。");
        }
        result => result?,
    };

    auth.login(&user).await?;
    inertia.clear_history();
    Ok(redirect!(tasks::index).status(303))
}
