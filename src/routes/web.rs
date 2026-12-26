use laravel::prelude::*;

use crate::http::handlers::{public_tracking, welcome};
use crate::http::middleware::validate_tracking_signature;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .get("/theo-doi/{trip}", public_tracking::show_trip)
        .middleware(validate_tracking_signature);
    route
        .get("/theo-doi/{trip}/vi-tri", public_tracking::trip_position)
        .middleware(validate_tracking_signature);
    route
        .get("/vi-tri-xe/{vehicle}", public_tracking::show_vehicle)
        .middleware(validate_tracking_signature);
    route
        .get("/vi-tri-xe/{vehicle}/vi-tri", public_tracking::vehicle_position)
        .middleware(validate_tracking_signature);

    route.fallback(async || laravel::abort(404));
}
