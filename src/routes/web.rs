use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    accounts, guest_sessions, registrations, sessions, social_links, social_sessions, tags, tasks,
};
use crate::http::middleware::enforce_guest_expiry;

pub fn routes(route: &mut Router) {
    route
        .get("/auth/{provider}/callback", social_sessions::callback)
        .middleware(Throttle::per_minute(30).bucket("oauth-callback"));
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .post("/auth/{provider}/redirect", social_sessions::login)
            .middleware(Throttle::per_minute(10).bucket("oauth-start"));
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
            route
                .post("/auth/{provider}/link", social_sessions::link)
                .middleware(Throttle::per_minute(10).bucket("oauth-link"));
            route.delete("/auth/{provider}/link", social_links::destroy);
            route
                .post("/account/verify/{provider}", social_sessions::verify)
                .middleware(Throttle::per_minute(5).bucket("delete-verify"));
            route
                .delete("/account", accounts::destroy)
                .middleware(Throttle::per_minute(5).bucket("delete-account"));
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
