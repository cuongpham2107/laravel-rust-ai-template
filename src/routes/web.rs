use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{tracking, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route
        .get("/trips/{trip}/tracking", tracking::show)
        .middleware(ValidateSignature);

    route.fallback(async || laravel::abort(404));
}
