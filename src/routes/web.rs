use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::api;
use crate::http::handlers::{tracking, welcome};
use crate::http::middleware::validate_tracking_signature;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/privacy-policy", api::downloads::privacy_policy);
    route.get("/trips/{trip}/photos/download", api::downloads::trip_photos_zip);
    route
        .get("/trips/{trip}/tracking", tracking::show)
        .middleware(ValidateSignature);
    route
        .get("/exports/trip-excel/{export_id}", api::downloads::trip_excel_export)
        .middleware(validate_tracking_signature);

    route
        .middleware((
            validate_tracking_signature,
            Throttle::per_minute(120).bucket("signed-tracking"),
        ))
        .group(|route| {
            route.get("/theo-doi/{trip}", api::public_tracking::show_trip);
            route.get("/theo-doi/{trip}/vi-tri", api::public_tracking::trip_position);
            route.get("/vi-tri-xe/{vehicle}", api::public_tracking::show_vehicle);
            route.get("/vi-tri-xe/{vehicle}/vi-tri", api::public_tracking::vehicle_position);
        });

    route.fallback(async || laravel::abort(404));
}
