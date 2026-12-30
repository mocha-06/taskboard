use laravel::auth::{Authenticated, social::Provider};
use laravel::db;
use laravel::prelude::*;

use super::{social_sessions, tasks};
use crate::models::{SocialAccount, User};

pub(super) async fn active(user_id: u64, providers: &[&str]) -> laravel::Result<Vec<String>> {
    if providers.is_empty() {
        return Ok(vec![]);
    }
    Ok(SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|link| link.provider)
        .filter(|name| providers.contains(&name.as_str()))
        .collect())
}

pub(super) fn can_unlink(linked: &[String]) -> bool {
    linked.len() > 1
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(provider): Params<Provider>,
) -> laravel::Result<Redirect> {
    if user.guest_expires_at.is_some() {
        return Err(laravel::abort(403));
    }
    let providers = social_sessions::providers();
    let name = provider.as_str();
    let message = db::transaction(async |_| {
        // Serialize removals before counting the remaining login methods.
        super::accounts::lock_user(user.id).await?;
        let linked = active(user.id, &providers).await?;
        if !linked.iter().any(|p| p == name) {
            return Err(laravel::abort(404));
        }
        if !can_unlink(&linked) {
            return Ok("最後の連携は解除できません。先に別のサービスと連携してください。");
        }
        SocialAccount::query()
            .filter(SocialAccount::user_id.eq(user.id) & SocialAccount::provider.eq(name))
            .delete()
            .await?;
        Ok("連携を解除しました。")
    })
    .await?;
    Ok(redirect!(tasks::index).status(303).with("status", message))
}
