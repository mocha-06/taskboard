use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{guest_sessions, registrations, sessions, tags, tasks};
use crate::http::middleware::enforce_guest_expiry;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
        route
            .post("/guest", guest_sessions::store)
            .middleware(Throttle::per_minute(5).bucket("guest"));
    });

    route
        .middleware(Authenticate)
        .middleware(enforce_guest_expiry)
        .group(|route| {
            route.get("/", tasks::index);
            route.post("/tags", tags::store);
            route.post("/tasks", tasks::store);
            route.patch("/tasks/{task}", tasks::update);
            route.delete("/tasks/{task}", tasks::destroy);
            route.post("/logout", sessions::destroy);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
