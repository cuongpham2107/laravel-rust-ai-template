use app::models::{
    CheckpointType, GeoCheckStatus, GeofenceType, Location, Order, RouteStop, StopKind, Trip, TripCheckpoint, Vehicle,
    VehiclePosition,
};
use app::services::gps::{self, GeofenceError};
use app::services::osrm::{self, OsmSegmentStatus};
use app::support::geo;
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn geofence_enforced() -> Application {
    app::testing::configure()
        .with_env("TMS_ENFORCE_GEOFENCE", "true")
        .create()
}

#[laravel::test]
async fn a_vehicle_that_moved_120_meters_gets_a_new_gps_log(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "eup.example.com/*",
        json!([{
            "plate_number": "29C-12345",
            "lat": "21.001078",
            "lng": "105.000000",
            "recorded_at": "2026-12-25T08:00:00Z",
        }]),
    );
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    create!(VehiclePosition::factory() { vehicle: &vehicle, lat: dec("21.000000"), lng: dec("105.000000") }).await?;
    let updated_before = Vehicle::find_or_fail(vehicle.id).await?.updated_at;

    let summary = gps::sync_eup_positions().await?;

    assert_eq!(summary.vehicles_updated, 1);
    assert_eq!(summary.logs_inserted, 1);
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .first_or_fail()
        .await?;
    assert_eq!(position.lat, dec("21.001078"));
    app.assert_database_count("vehicle_gps_logs", 1).await;
    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.updated_at, updated_before);

    Ok(())
}

#[laravel::test]
async fn a_vehicle_that_stood_within_30_meters_gets_no_new_gps_log(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "eup.example.com/*",
        json!([{
            "plate_number": "29C-12346",
            "lat": "21.000108",
            "lng": "105.000000",
            "recorded_at": "2026-12-25T08:00:00Z",
        }]),
    );
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12346" }).await?;
    create!(VehiclePosition::factory() { vehicle: &vehicle, lat: dec("21.000000"), lng: dec("105.000000") }).await?;

    let summary = gps::sync_eup_positions().await?;

    assert_eq!(summary.vehicles_updated, 1);
    assert_eq!(summary.logs_inserted, 0);
    app.assert_database_count("vehicle_gps_logs", 0).await;
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .first_or_fail()
        .await?;
    assert_eq!(position.lat, dec("21.000108"));

    Ok(())
}

#[laravel::test]
async fn a_503_from_eup_keeps_the_old_position_and_fails_safely(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("eup.example.com/*", 503);
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-99999" }).await?;
    create!(VehiclePosition::factory() { vehicle: &vehicle, lat: dec("21.000000"), lng: dec("105.000000") }).await?;

    let result = gps::sync_eup_positions().await;

    assert!(result.is_err());
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .first_or_fail()
        .await?;
    assert_eq!(position.lat, dec("21.000000"));

    Ok(())
}

async fn pickup_trip_near_a_300m_warehouse() -> laravel::Result<(Trip, RouteStop, Vehicle)> {
    let location = create!(Location::factory() {
        geofence_type: GeofenceType::Circle,
        geofence_radius_m: 300_i32,
        lat: dec("21.000000"),
        lng: dec("105.000000"),
    })
    .await?;
    let order = Order::factory().create().await?;
    let stop = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, location: &location }).await?;
    let vehicle = Vehicle::factory().create().await?;
    create!(VehiclePosition::factory() { vehicle: &vehicle, lat: dec("21.000898"), lng: dec("105.000000") }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle }).await?;

    Ok((trip, stop, vehicle))
}

#[laravel::test]
async fn a_phone_inside_the_warehouse_radius_is_valid(_app: Application) -> laravel::Result<()> {
    let (trip, stop, _vehicle) = pickup_trip_near_a_300m_warehouse().await?;

    let outcome = gps::check_geofence(
        trip.id,
        CheckpointType::ArrivedPickup,
        Some(stop.id),
        Some(dec("21.000763")),
        Some(dec("105.000000")),
    )
    .await?;

    assert_eq!(outcome.location_status, GeoCheckStatus::Valid);
    assert_eq!(outcome.vehicle_status, GeoCheckStatus::Valid);

    Ok(())
}

#[laravel::test(app = geofence_enforced)]
async fn a_phone_outside_the_radius_is_refused_when_enforcement_is_on(_app: Application) -> laravel::Result<()> {
    let (trip, stop, _vehicle) = pickup_trip_near_a_300m_warehouse().await?;

    let error = gps::check_geofence(
        trip.id,
        CheckpointType::ArrivedPickup,
        Some(stop.id),
        Some(dec("21.008535")),
        Some(dec("105.000000")),
    )
    .await
    .expect_err("out of range must be refused when enforcement is on");

    assert_eq!(error.downcast_ref::<GeofenceError>(), Some(&GeofenceError::OutOfRange));

    Ok(())
}

#[laravel::test]
async fn checking_geofence_for_a_driver_swap_is_always_skipped(_app: Application) -> laravel::Result<()> {
    let outcome = gps::check_geofence(999_999, CheckpointType::DriverSwap, None, None, None).await?;

    assert_eq!(outcome.vehicle_status, GeoCheckStatus::Skipped);
    assert_eq!(outcome.location_status, GeoCheckStatus::Skipped);

    Ok(())
}

#[laravel::test]
async fn osrm_caches_the_route_for_thirty_minutes(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "router.project-osrm.org/*",
        json!({ "routes": [{ "distance": 25_000.0 }] }),
    );
    let trip = Trip::factory().create().await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: dec("1000"),
        gps_lat: dec("21.000000"),
        gps_lng: dec("105.000000"),
        occurred_at: at("2026-12-25T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::End,
        km_reading: dec("1026"),
        gps_lat: dec("21.200000"),
        gps_lng: dec("105.000000"),
        occurred_at: at("2026-12-25T10:00:00+07:00"),
    })
    .await?;

    let first = osrm::validate_trip_segments(trip.id).await?;
    assert_eq!(first, vec![OsmSegmentStatus::Valid]);

    let second = osrm::validate_trip_segments(trip.id).await?;
    assert_eq!(second, vec![OsmSegmentStatus::Valid]);

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn osrm_falls_back_to_haversine_when_it_errors(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("router.project-osrm.org/*", 500);
    let from = (21.000000, 105.000000);
    let to = (21.200000, 105.000000);

    let km = osrm::road_distance_km(from, to).await;

    assert!((km - geo::haversine_km(from, to)).abs() < 0.001);

    Ok(())
}
