use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokenGuard;
use crate::http::handlers::api_auth;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/auth")
        .middleware(Authenticate::via::<ApiTokenGuard>())
        .group(|route| {
            route.get("/me", api_auth::me);
            route.post("/logout", api_auth::logout);
        });
}
