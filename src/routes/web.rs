use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{tags, tasks};

pub fn routes(route: &mut Router) {
    route.get("/", tasks::index);
    route.post("/tags", tags::store);
    route.post("/tasks", tasks::store);
    route.patch("/tasks/{task}", tasks::update);
    route.delete("/tasks/{task}", tasks::destroy);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
