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

#[derive(serde::Serialize, serde::Deserialize)]
enum Intent {
    Login,
    Link(u64),
    VerifyDeletion(u64),
}

fn start(provider: Provider, session: Session, intent: Intent) -> laravel::Result<Redirect> {
    let key = intent_key(&provider)?;
    let response = social::redirect(provider)?;
    session.put(&key, (intent, laravel::now().timestamp().as_second()));
    Ok(response.with_header("cache-control", "no-store"))
}

pub async fn login(Params(provider): Params<Provider>, session: Session) -> laravel::Result<Redirect> {
    start(provider, session, Intent::Login)
}

pub async fn link(
    Params(provider): Params<Provider>,
    session: Session,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    if user.guest_expires_at.is_some() {
        return Err(laravel::abort(403));
    }
    start(provider, session, Intent::Link(user.id))
}

pub async fn verify(
    Params(provider): Params<Provider>,
    session: Session,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Redirect> {
    if user.guest_expires_at.is_some()
        || SocialAccount::query()
            .filter(SocialAccount::user_id.eq(user.id) & SocialAccount::provider.eq(provider.as_str()))
            .first()
            .await?
            .is_none()
    {
        return Err(laravel::abort(403));
    }
    start(provider, session, Intent::VerifyDeletion(user.id))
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
    let intent = session.pull::<(Intent, i64)>(&key).filter(|(intent, started)| {
        let owner = match intent {
            Intent::Login => None,
            Intent::Link(id) | Intent::VerifyDeletion(id) => Some(*id),
        };
        owner == current.as_ref().map(|u| u.id)
            && !current.as_ref().is_some_and(|u| u.guest_expires_at.is_some())
            && (0..600).contains(&(laravel::now().timestamp().as_second() - started))
    });
    let Some((intent, _)) = intent else {
        return Ok(back.with("status", "認証の有効期限が切れました。もう一度お試しください。"));
    };
    let Ok(profile) = social::user(provider).await else {
        return Ok(back.with("status", "認証が完了しませんでした。もう一度お試しください。"));
    };
    if let Intent::VerifyDeletion(id) = intent {
        return super::accounts::verify_link(id, &profile, session, back).await;
    }
    let linking = current.is_some();
    let result = db::transaction(async |_| resolve(&profile, current).await).await;
    let user = match result {
        Err(error) if db::is_unique_violation(&error) => None,
        other => other?,
    };
    let Some(user) = user else {
        if !linking && profile.verified_email().is_some() {
            return Ok(back.with("link_provider", profile.provider.as_str().to_owned()));
        }
        let message = if linking {
            "連携できませんでした。登録済みのメールと同じ確認済みアドレスをお使いください。"
        } else {
            "メールアドレスを確認できませんでした。認証先でメールアドレスの確認を済ませてから、もう一度お試しください。"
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
