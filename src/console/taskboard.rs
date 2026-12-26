use laravel::console::{Console, command};
use laravel::db::{self, col, values};

use crate::models::User;

pub async fn prune_guests() -> laravel::Result<()> {
    let now = laravel::now();

    db::transaction(async |_| {
        let expired = col("guest_expires_at").le(now.timestamp());
        db::table("sessions")
            .filter(col("user_id").is_in(db::table("users").select(["id"]).filter(expired.clone())))
            .delete()
            .await?;
        db::table("users").filter(expired).delete().await?;

        Ok(())
    })
    .await
}

/// Transfer all unclaimed tasks and tags to an existing registered account.
#[command("taskboard:claim")]
async fn claim(email: String, console: &mut Console) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let transfer = db::transaction_with_attempts(3, async |_| {
        let user = User::query()
            .filter(User::email.eq(&email) & User::guest_expires_at.is_null())
            .first()
            .await?;
        let Some(user) = user else { return Ok(None) };

        let tasks = db::table("tasks")
            .filter(col("user_id").is_null())
            .update(values! { user_id: user.id })
            .await?;
        let tags = db::table("tags")
            .filter(col("user_id").is_null())
            .update(values! { user_id: user.id })
            .await?;

        Ok(Some((tasks, tags)))
    })
    .await;

    match transfer {
        Ok(Some((tasks, tags))) => {
            console.line(format!("引き継ぎ完了：タスク {tasks} 件、タグ {tags} 件"));
            Ok(0)
        }
        Ok(None) => {
            console.error("指定したメールアドレスの登録アカウントが見つかりません。");
            Ok(1)
        }
        Err(error) if db::is_unique_violation(&error) => {
            console.error("同じ名前のタグがあるため、引き継ぎを中止しました。");
            Ok(1)
        }
        Err(error) => Err(error),
    }
}
