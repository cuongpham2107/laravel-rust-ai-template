use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokenGuard;
use crate::http::handlers::api;
use crate::http::handlers::api_auth;
use crate::http::middleware::{authenticate_api_token, ensure_driver_role, validate_public_api_key};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/driver/version", api::auth::version);
    route
        .post("/driver/login", api::auth::login)
        .middleware(Throttle::per_minute(5).bucket("driver-login"));
    route.post("/route", api::osrm::route);
    route
        .get("/public/vehicles/search", api::public_vehicles::search)
        .middleware((
            validate_public_api_key,
            Throttle::per_minute(60).bucket("public-vehicle-search"),
        ));

    route
        .prefix("/driver")
        .middleware((authenticate_api_token, ensure_driver_role))
        .group(|route| {
            route.post("/logout", api::auth::logout);
            route.post("/change-password", api::auth::change_password);
            route.post("/account/delete-request", api::auth::request_delete_account);
            route.post("/fcm-token", api::auth::fcm_token);

            route.get("/shifts/active", api::shifts::active);
            route.get("/shifts/current", api::shifts::current);
            route.post("/shifts/start", api::shifts::start);
            route.post("/shifts/end", api::shifts::end);
            route.post("/shifts/switch-vehicle", api::shifts::switch_vehicle);
            route.post("/shifts/switch_vehicle", api::shifts::switch_vehicle);
            route.post("/shifts/end-vehicle", api::shifts::end_vehicle);
            route.post("/shifts/end_vehicle", api::shifts::end_vehicle);
            route.post("/shifts/{shift}/end-vehicle", api::shifts::end_vehicle_for_shift);
            route.post("/shifts/{shift}/end_vehicle", api::shifts::end_vehicle_for_shift);

            route.get("/vehicles/search", api::vehicles::search);
            route.get("/vehicles/available", api::vehicles::available);
            route.get("/vehicles/shift-options", api::vehicles::shift_options);
            route.get("/vehicles/shift_options", api::vehicles::shift_options);
            route.get("/vehicles/{vehicle}", api::vehicles::show);

            route.get("/orders/stats", api::orders::stats);
            route.get("/orders/history", api::orders::history);
            route.get("/orders", api::orders::index);
            route.get("/orders/{order}/delivery-points", api::orders::delivery_points);
            route.get("/orders/{order}", api::orders::show);

            route.get("/trips/current", api::trips::current);
            route.get("/trips/active", api::trips::active);
            route.get("/trips/history", api::trips::history);
            route.get("/trips/stats", api::trips::stats);
            route.get("/trips/{trip}", api::trips::show);
            route.post("/trips/{trip}/checkpoints", api::checkpoints::store);
            route.post("/trips/{trip}/complete", api::trips::complete);
            route.post("/trips/{trip}/swap", api::trips::swap);
            route.post("/trips/{trip}/km-reports", api::km_reports::store_for_trip);
            route.post("/trips/{trip}/report-km-issue", api::km_reports::store_for_trip);
            route.post("/km-reports", api::km_reports::store);

            route.get("/locations", api::locations::index);

            route.get("/overtime-registrations", api::overtime::index);
            route.post("/overtime-registrations", api::overtime::store);
            route.delete(
                "/overtime-registrations/{overtime_registration}",
                api::overtime::destroy,
            );

            route.post("/route", api::osrm::route);
        });

    route
        .prefix("/auth")
        .middleware(Authenticate::via::<ApiTokenGuard>())
        .group(|route| {
            route.get("/me", api_auth::me);
            route.post("/logout", api_auth::logout);
        });
}
