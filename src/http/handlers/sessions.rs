use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::tasks;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create(session: Session) -> Page {
    inertia::render(
        "Auth/Login",
        props! {
            providers => super::social_sessions::providers(),
            linkProvider => session.get::<String>("link_provider"),
        },
    )
    .clear_history()
}

pub async fn store(auth: Auth<User>, inertia: Inertia, Valid(input): Valid<Credentials>) -> laravel::Result<Redirect> {
    let user = auth.validate(&input.email, &input.password).await?;
    let Some(user) = user.filter(|user| user.guest_expires_at.is_none()) else {
        invalid!(email => "メールアドレスまたはパスワードが違います。");
    };

    auth.login(&user).await?;
    inertia.clear_history();
    Ok(redirect!(tasks::index).status(303))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(redirect!(create).status(303))
}
