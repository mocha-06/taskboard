use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[middleware]
pub async fn enforce_guest_expiry(
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user
            .guest_expires_at
            .is_some_and(|expires| expires <= laravel::now().timestamp())
    {
        auth.logout().await?;
        inertia.clear_history();
        return Ok(redirect!(sessions::create).status(303).into_response());
    }

    Ok(next.run(request).await)
}
