use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Tag, User};

use super::tasks;

#[laravel::input(fills = Tag)]
#[validate(authenticated)]
pub struct StoreTag {
    #[validate(required, max_length(30))]
    pub name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTag>,
) -> laravel::Result<Redirect> {
    match create!(Tag {
        user_id: user.id,
        ..input
    })
    .await
    {
        Ok(_) => Ok(redirect!(tasks::index).status(303)),
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(name => "同じ名前のタグがあります。");
        }
        Err(error) => Err(error),
    }
}
