use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::Tag;

use super::tasks;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
pub struct StoreTag {
    #[validate(required, max_length(30), unique(Tag::name).message("同じ名前のタグがあります。"))]
    pub name: String,
}

pub async fn store(Valid(input): Valid<StoreTag>) -> laravel::Result<Redirect> {
    match create!(Tag { ..input }).await {
        Ok(_) => Ok(redirect!(tasks::index).status(303)),
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(name => "同じ名前のタグがあります。");
        }
        Err(error) => Err(error),
    }
}
