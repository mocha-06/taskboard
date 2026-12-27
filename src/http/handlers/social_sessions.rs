use laravel::auth::{
    Auth, Authenticated,
    social::{self, Provider},
};
use laravel::db;
use laravel::inertia::Inertia;
use laravel::model::create;
use laravel::prelude::*;

use super::{sessions, tasks};
use crate::models::{SocialAccount, User};

pub fn providers() -> Vec<&'static str> {
    ["google", "github"]
        .into_iter()
        .filter(|name| {
            laravel::config()
                .social
                .client(name)
                .is_some_and(|c| !c.client_id.trim().is_empty() && !c.client_secret.trim().is_empty())
        })
        .collect()
}

fn intent_key(provider: &Provider) -> laravel::Result<String> {
    if !providers().contains(&provider.as_str()) {
        return Err(laravel::abort(404));
    }
    Ok(format!("board_oauth.{provider}"))
}

fn start(provider: Provider, session: Session, owner: Option<u64>) -> laravel::Result<Redirect> {
    let key = intent_key(&provider)?;
    let response = social::redirect(provider)?;
    session.put(&key, (owner, laravel::now().timestamp().as_second()));
    Ok(response.with_header("cache-control", "no-store"))
}

pub async fn login(Params(provider): Params<Provider>, session: Session) -> laravel::Result<Redirect> {
    start(provider, session, None)
}

pub async fn link(
    Params(provider): Params<Provider>,
    session: Session,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    if user.guest_expires_at.is_some() {
        return Err(laravel::abort(403));
    }
    start(provider, session, Some(user.id))
}

pub async fn callback(
    Params(provider): Params<Provider>,
    session: Session,
    auth: Auth<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    let key = intent_key(&provider)?;
    let current = auth.user().await?;
    let back = if current.is_some() {
        redirect!(tasks::index)
    } else {
        redirect!(sessions::create)
    }
    .with_header("cache-control", "no-store")
    .with_header("referrer-policy", "no-referrer");
    let intent: Option<(Option<u64>, i64)> = session.pull(&key);
    if !intent.is_some_and(|(owner, started)| {
        owner == current.as_ref().map(|u| u.id)
            && (0..600).contains(&(laravel::now().timestamp().as_second() - started))
    }) || current.as_ref().is_some_and(|u| u.guest_expires_at.is_some())
    {
        return Ok(back.with("status", "認証の有効期限が切れました。もう一度お試しください。"));
    }
    let Ok(profile) = social::user(provider).await else {
        return Ok(back.with("status", "認証が完了しませんでした。もう一度お試しください。"));
    };
    let linking = current.is_some();
    let result = db::transaction(async |_| resolve(&profile, current).await).await;
    let user = match result {
        Err(error) if db::is_unique_violation(&error) => None,
        other => other?,
    };
    let Some(user) = user else {
        let message = if linking {
            "連携できませんでした。登録済みのメールと同じ確認済みアドレスをお使いください。"
        } else {
            "確認済みメールが必要です。登録済みの場合は従来の方法でログイン後に連携してください。"
        };
        return Ok(back.with("status", message));
    };
    if linking {
        return Ok(back.with("status", "アカウントを連携しました。"));
    }
    auth.login(&user).await?;
    inertia.clear_history();
    Ok(redirect!(tasks::index)
        .with_header("cache-control", "no-store")
        .with_header("referrer-policy", "no-referrer"))
}

async fn resolve(profile: &social::User, current: Option<User>) -> laravel::Result<Option<User>> {
    let provider = profile.provider.as_str();
    if let Some(link) = SocialAccount::query()
        .filter(SocialAccount::provider.eq(provider) & SocialAccount::external_id.eq(&profile.id))
        .first()
        .await?
    {
        if current.is_some() {
            return Ok(None);
        }
        return User::query()
            .filter(User::id.eq(link.user_id) & User::guest_expires_at.is_null())
            .first()
            .await;
    }
    let Some(email) = profile
        .verified_email()
        .map(|e| e.trim().to_lowercase())
        .filter(|e| e.len() <= 254 && e.contains('@'))
    else {
        return Ok(None);
    };
    let user = if let Some(user) = current {
        if user.email != email {
            return Ok(None);
        }
        user
    } else {
        if User::query().filter(User::email.eq(&email)).first().await?.is_some() {
            return Ok(None);
        }
        create!(User {
            name: email.split('@').next().unwrap_or(&email),
            email: &email,
            email_verified_at: laravel::now(),
            password: laravel::str::random(48),
        })
        .await?
    };
    create!(SocialAccount {
        user_id: user.id,
        provider,
        external_id: &profile.id
    })
    .await?;
    Ok(Some(user))
}
