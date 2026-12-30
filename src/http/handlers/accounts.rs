use laravel::auth::{Auth, Authenticated, social};
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use super::sessions;
use crate::models::{SocialAccount, User};

const PROOF: &str = "account_deletion_proof";

#[derive(Serialize, Deserialize)]
struct Proof {
    user_id: u64,
    link_id: u64,
    issued: i64,
    nonce: String,
}

pub(super) async fn lock_user(id: u64) -> laravel::Result<()> {
    let _: u64 = db::table("users")
        .filter(col("id").eq(id))
        .lock_for_update()
        .value("id")
        .await?
        .or_abort(404)?;
    Ok(())
}

pub(super) async fn verify_link(
    user_id: u64,
    profile: &social::User,
    session: Session,
    back: Redirect,
) -> laravel::Result<Redirect> {
    session.forget(PROOF);
    let link = SocialAccount::query()
        .filter(
            SocialAccount::user_id.eq(user_id)
                & SocialAccount::provider.eq(profile.provider.as_str())
                & SocialAccount::external_id.eq(&profile.id),
        )
        .first()
        .await?;
    let Some(link) = link else {
        return Ok(back.with(
            "status",
            "本人確認ができませんでした。連携済みのアカウントを選んでください。",
        ));
    };
    let nonce = laravel::str::random(48);
    session.put(
        PROOF,
        Proof {
            user_id,
            link_id: link.id,
            issued: laravel::now().timestamp().as_second(),
            nonce: nonce.clone(),
        },
    );
    Ok(back.with("delete_nonce", nonce))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required)]
    confirmation: String,
    password: Option<Password>,
    nonce: Option<String>,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    session: Session,
    inertia: Inertia,
    Valid(input): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    if user.guest_expires_at.is_some() {
        return Err(laravel::abort(403));
    }
    if input.confirmation != "削除" {
        invalid!(confirmation => "「削除」と入力してください。");
    }
    let link_id = if let Some(nonce) = input.nonce {
        let proof = session.pull::<Proof>(PROOF).filter(|proof| {
            proof.user_id == user.id
                && proof.nonce == nonce
                && (0..300).contains(&(laravel::now().timestamp().as_second() - proof.issued))
        });
        let Some(proof) = proof else {
            invalid!(nonce => "本人確認が無効です。もう一度本人確認をしてください。");
        };
        Some(proof.link_id)
    } else {
        let Some(password) = input.password else {
            invalid!(password => "パスワードを入力してください。");
        };
        if !auth
            .validate(&user.email, &password)
            .await?
            .is_some_and(|owner| owner.id == user.id)
        {
            invalid!(password => "パスワードが違います。");
        }
        None
    };
    db::transaction(async |_| {
        lock_user(user.id).await?;
        if let Some(id) = link_id
            && SocialAccount::query()
                .filter(SocialAccount::user_id.eq(user.id) & SocialAccount::id.eq(id))
                .first()
                .await?
                .is_none()
        {
            return Err(laravel::abort(403));
        }
        auth.logout().await?;
        db::table("sessions")
            .filter(col("user_id").eq(user.id))
            .delete()
            .await?;
        db::table("users").filter(col("id").eq(user.id)).delete().await?;
        Ok(())
    })
    .await?;
    inertia.clear_history();
    Ok(redirect!(sessions::create)
        .status(303)
        .with("status", "アカウントを削除しました。"))
}
