use app::actions::{auth, roles};
use app::models::{
    CheckpointType, Driver, DriverShift as ShiftModel, GeofenceType, Location, OvertimeRegistration, Role, RouteStop,
    StopKind, Trip, TripCheckpoint, TripPhoto, User, Vehicle, VehiclePosition,
};
use app::seeders;
use app::support::pricing::vietnam_date;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn at(value: &str) -> Timestamp {
    value.parse().expect("valid timestamp")
}

async fn assign_role(app: &Application, user: &User, role_name: &str) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await
}

async fn driver_with_token(app: &Application) -> laravel::Result<(User, Driver, String)> {
    let user = create!(User::factory() { is_active: true }).await?;
    assign_role(app, &user, "driver").await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    let token = auth::issue_api_token(&user, "driver-app").await?;
    Ok((user, driver, token))
}

#[laravel::test]
async fn driver_can_manage_shift_vehicles_and_locations(app: Application) -> laravel::Result<()> {
    let (_, _, token) = driver_with_token(&app).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-123.45",
        odometer_km: dec("10000"),
        is_active: true,
    })
    .await?;
    let replacement = create!(Vehicle::factory() {
        plate_number: "29C-555.55",
        odometer_km: dec("20000"),
        is_active: true,
    })
    .await?;
    let location = create!(Location::factory() {
        code: Some("KHOA".to_owned()),
        name: "Kho A".to_owned(),
        address: Some("Đường A".to_owned()),
        is_active: true,
    })
    .await?;
    create!(Location::factory() {
        code: Some("KHOB".to_owned()),
        name: "Kho B".to_owned(),
        is_active: true,
    })
    .await?;

    let started = app
        .post("/api/driver/shifts/start")
        .token(&token)
        .json(serde_json::json!({
            "shift_type": "full",
            "vehicle_id": vehicle.id,
            "start_gps_lat": "21.000000",
            "start_gps_lng": "105.000000",
        }))
        .await;
    started.assert_ok().assert_json_structure(serde_json::json!({
        "shift": ["id", "shift_type", "vehicle_id", "started_at"],
    }));
    let shift_id = started.json()["shift"]["id"].as_u64().expect("shift id");

    app.get("/api/driver/shifts/active")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("active_shift.id", shift_id)
        .assert_json_structure(serde_json::json!({
            "app_version": ["latest_version", "min_version", "store_urls"],
        }));
    app.get("/api/driver/shifts/current")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("shift.id", shift_id);

    app.get("/api/driver/vehicles/search?q=2345")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", vehicle.id);
    app.get("/api/driver/vehicles/shift-options?q=55555")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", replacement.id)
        .assert_json_path("suggested_vehicle_id", serde_json::Value::Null);
    app.get("/api/driver/vehicles/available")
        .token(&token)
        .await
        .assert_ok();
    app.get(format!("/api/driver/vehicles/{}", vehicle.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.id", vehicle.id);

    app.get("/api/driver/locations?search=Kho%20A")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", location.id)
        .assert_json_path("total", 1);
    app.get("/api/driver/locations?limit=1")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("per_page", 1)
        .assert_json_path("total", 2);

    app.post("/api/driver/shifts/switch-vehicle")
        .token(&token)
        .json(serde_json::json!({
            "new_vehicle_id": replacement.id,
            "handover_km": "10050",
        }))
        .await
        .assert_ok()
        .assert_json_path("shift.vehicle_id", replacement.id);

    app.post(format!("/api/driver/shifts/{shift_id}/end-vehicle"))
        .token(&token)
        .json(serde_json::json!({ "km_reading": "20050" }))
        .await
        .assert_ok()
        .assert_json_path("shift_vehicle.vehicle_id", replacement.id);

    app.post("/api/driver/shifts/end")
        .token(&token)
        .json(serde_json::json!({}))
        .await
        .assert_ok();
    assert!(ShiftModel::find_or_fail(shift_id).await?.ended_at.is_some());

    Ok(())
}

#[laravel::test]
async fn trip_statuses_keep_legacy_names(app: Application) -> laravel::Result<()> {
    let (_, handover_driver, handover_token) = driver_with_token(&app).await?;
    let (_, pickup_driver, pickup_token) = driver_with_token(&app).await?;
    let (_, delivery_driver, delivery_token) = driver_with_token(&app).await?;
    let (_, empty_driver, empty_token) = driver_with_token(&app).await?;
    let handover_vehicle = Vehicle::factory().create().await?;

    let handover = create!(Trip::factory() {
        vehicle: &handover_vehicle,
        driver: &handover_driver,
        status: app::models::TripStatus::Handover,
    })
    .await?;

    let pickup_order = app::models::Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() {
        order: &pickup_order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let pickup_vehicle = Vehicle::factory().create().await?;
    let at_pickup = create!(Trip::factory() {
        order: &pickup_order,
        vehicle: &pickup_vehicle,
        driver: &pickup_driver,
        status: app::models::TripStatus::Started,
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &at_pickup,
        stop: &pickup,
        checkpoint_type: CheckpointType::ArrivedPickup,
    })
    .await?;

    let delivery_order = app::models::Order::factory().create().await?;
    let delivery = create!(RouteStop::factory() {
        order: &delivery_order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
    })
    .await?;
    let delivery_vehicle = Vehicle::factory().create().await?;
    let at_delivery = create!(Trip::factory() {
        order: &delivery_order,
        vehicle: &delivery_vehicle,
        driver: &delivery_driver,
        status: app::models::TripStatus::Delivering,
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &at_delivery,
        stop: &delivery,
        checkpoint_type: CheckpointType::ArrivedDelivery,
    })
    .await?;
    let empty_vehicle = Vehicle::factory().create().await?;
    let empty_run = create!(Trip::factory().empty_run().started() {
        vehicle: &empty_vehicle,
        driver: &empty_driver,
    })
    .await?;

    app.get(format!("/api/driver/trips/{}", handover.id))
        .token(&handover_token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "driver_swap");
    app.get(format!("/api/driver/trips/{}", at_pickup.id))
        .token(&pickup_token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "arrived_pickup");
    app.get(format!("/api/driver/trips/{}", at_delivery.id))
        .token(&delivery_token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "arrived_delivery");
    app.get(format!("/api/driver/trips/{}", empty_run.id))
        .token(&empty_token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "return_trip");

    Ok(())
}

#[laravel::test]
async fn orders_and_trips_are_isolated_between_drivers(app: Application) -> laravel::Result<()> {
    let (_, driver_a, token_a) = driver_with_token(&app).await?;
    let (_, _, token_b) = driver_with_token(&app).await?;
    let vehicle = Vehicle::factory().create().await?;
    let order = app::models::Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver_a,
        sent_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let later_order = app::models::Order::factory().create().await?;
    create!(RouteStop::factory() {
        order: &later_order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    create!(Trip::factory() {
        order: &later_order,
        vehicle: &vehicle,
        driver: &driver_a,
        sent_at: at("2026-10-21T10:00:00+07:00"),
    })
    .await?;

    app.get("/api/driver/orders")
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", order.id)
        .assert_json_path("data.0.status", "sent")
        .assert_json_path("data.1.id", later_order.id);

    app.get(format!("/api/driver/orders/{}", order.id))
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_path("data.id", order.id)
        .assert_json_path("data.delivery_points.0.sequence", 1);
    app.get(format!("/api/driver/orders/{}/delivery-points", order.id))
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_path("data.0.status", "pending");
    app.get("/api/driver/orders/stats")
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_path("data.in_progress", 2);
    app.get("/api/driver/orders/history")
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_structure(serde_json::json!({ "data": [], "meta": ["total"] }));

    app.get(format!("/api/driver/orders/{}", order.id))
        .token(&token_b)
        .await
        .assert_forbidden();
    app.get(format!("/api/driver/orders/{}/delivery-points", order.id))
        .token(&token_b)
        .await
        .assert_forbidden();
    app.post(format!("/api/driver/trips/{}/checkpoints", trip.id))
        .token(&token_b)
        .json(serde_json::json!({
            "checkpoint_type": "started",
            "km_reading": "10001",
            "stop_id": pickup.id,
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn checkpoint_upload_geofence_and_trip_completion(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (_, driver, token) = driver_with_token(&app).await?;
    let pickup = create!(Location::factory() {
        lat: Some(dec("21.000000")),
        lng: Some(dec("105.000000")),
        geofence_type: GeofenceType::Circle,
        geofence_radius_m: Some(300_i32),
        is_active: true,
    })
    .await?;
    let delivery = Location::factory().create().await?;
    let order = app::models::Order::factory().create().await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        location: &pickup,
        sequence: 1_i16,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        location: &delivery,
        sequence: 1_i16,
    })
    .await?;
    let vehicle = create!(Vehicle::factory() {
        odometer_km: dec("10000"),
        is_active: true,
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        lat: dec("21.000763"),
        lng: dec("105.000000"),
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
    })
    .await?;
    app.post("/api/driver/shifts/start")
        .token(&token)
        .json(serde_json::json!({ "shift_type": "full", "vehicle_id": vehicle.id }))
        .await
        .assert_ok();

    let stop_id = pickup_stop.id.to_string();
    let arrived_pickup = app
        .post(format!("/api/driver/trips/{}/checkpoints", trip.id))
        .token(&token)
        .attach(
            "photos[]",
            laravel::http::client::Attachment::from_data(b"jpeg bytes".to_vec(), "pickup.jpg"),
        )
        .form([
            ("checkpoint_type", "arrived_pickup"),
            ("stop_id", stop_id.as_str()),
            ("km_reading", "10020"),
            ("gps_lat", "21.000763"),
            ("gps_lng", "105.000000"),
        ])
        .await;
    arrived_pickup
        .assert_ok()
        .assert_json_structure(serde_json::json!({ "checkpoints": null }));
    let saved = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::ArrivedPickup))
        .first_or_fail()
        .await?;
    assert_eq!(saved.gps_lat, Some(dec("21.000763")));
    assert_eq!(saved.location_geo_status, Some(app::models::GeoCheckStatus::Valid));
    assert_eq!(saved.vehicle_geo_status, Some(app::models::GeoCheckStatus::Valid));
    assert!(saved.location_distance_m.is_some());
    let photos = TripPhoto::query()
        .filter(TripPhoto::trip_checkpoint_id.eq(saved.id))
        .get()
        .await?;
    assert_eq!(photos.len(), 1);
    disk.assert_exists(&photos[0].photo_path).await;

    app.post(format!("/api/driver/trips/{}/checkpoints", trip.id))
        .token(&token)
        .json(serde_json::json!({
            "checkpoint_type": "left_pickup",
            "stop_id": pickup_stop.id,
            "km_reading": "10030",
        }))
        .await
        .assert_ok();
    app.get(format!("/api/driver/trips/{}", trip.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "delivering");
    app.post(format!("/api/driver/trips/{}/checkpoints", trip.id))
        .token(&token)
        .json(serde_json::json!({
            "checkpoint_type": "arrived_delivery",
            "stop_id": delivery_stop.id,
            "km_reading": "10060",
        }))
        .await
        .assert_ok();
    app.get(format!("/api/driver/trips/{}", trip.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "arrived_delivery");
    app.post(format!("/api/driver/trips/{}/checkpoints", trip.id))
        .token(&token)
        .json(serde_json::json!({
            "checkpoint_type": "completed",
            "stop_id": delivery_stop.id,
            "km_reading": "10070",
        }))
        .await
        .assert_ok();
    app.get(format!("/api/driver/trips/{}", trip.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.status", "delivered");
    app.post(format!("/api/driver/trips/{}/complete", trip.id))
        .token(&token)
        .json(serde_json::json!({ "end_km": "10080" }))
        .await
        .assert_ok()
        .assert_json_path("data.status", "completed");
    app.get("/api/driver/trips/history?status=completed")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", trip.id);

    Ok(())
}

#[laravel::test]
async fn km_report_overtime_and_route_endpoints(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (user_a, driver_a, token_a) = driver_with_token(&app).await?;
    let (_, driver_b, token_b) = driver_with_token(&app).await?;
    let vehicle = Vehicle::factory().create().await?;
    let trip = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver_a,
        status: app::models::TripStatus::Started,
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        km_reading: dec("10000"),
        checkpoint_type: CheckpointType::Started,
    })
    .await?;

    let report = app
        .post(format!("/api/driver/trips/{}/report-km-issue", trip.id))
        .token(&token_a)
        .attach(
            "photo",
            laravel::http::client::Attachment::from_data(b"jpeg bytes".to_vec(), "taplo.jpg"),
        )
        .form([("reported_km", "10050"), ("note", "Đồng hồ lệch")])
        .await;
    report
        .assert_status(201)
        .assert_json_path("data.status", "pending")
        .assert_json_path("data.driver_id", user_a.id);
    assert!(report.json()["data"]["photo_path"].as_str().is_some());
    app.post(format!("/api/driver/trips/{}/report-km-issue", trip.id))
        .token(&token_b)
        .json(serde_json::json!({ "reported_km": "10060" }))
        .await
        .assert_forbidden();

    let mut overtime_date = vietnam_date(laravel::now().timestamp());
    for _ in 0..3 {
        overtime_date = overtime_date.tomorrow().expect("next date");
    }
    let created = app
        .post("/api/driver/overtime-registrations")
        .token(&token_a)
        .json(serde_json::json!({
            "shift_type": "full",
            "overtime_date": overtime_date.to_string(),
            "notes": "Tăng ca",
        }))
        .await;
    created.assert_status(201).assert_json_path("data.status", "pending");
    let registration_id = created.json()["data"]["id"].as_u64().expect("overtime id");

    app.get("/api/driver/overtime-registrations")
        .token(&token_a)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", registration_id);
    let other = create!(OvertimeRegistration::factory() {
        driver: &driver_b,
        overtime_date: overtime_date,
    })
    .await?;
    app.delete(format!("/api/driver/overtime-registrations/{}", other.id))
        .token(&token_a)
        .await
        .assert_forbidden();
    app.delete(format!("/api/driver/overtime-registrations/{}", registration_id))
        .token(&token_a)
        .await
        .assert_ok();
    assert!(OvertimeRegistration::find(registration_id).await?.is_none());

    let _http = laravel::http::client::fake().with(
        "router.project-osrm.org/*",
        serde_json::json!({
            "code": "Ok",
            "routes": [{
                "distance": 15000.0,
                "duration": 900.0,
                "geometry": { "type": "LineString", "coordinates": [] },
                "legs": [],
            }],
        }),
    );
    app.post("/api/driver/route")
        .token(&token_a)
        .json(serde_json::json!({
            "origin_lat": 21.0,
            "origin_lng": 105.0,
            "destination_lat": 21.1,
            "destination_lng": 105.1,
            "waypoints": [{ "lat": 21.05, "lng": 105.05 }],
        }))
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("data.distance", 15000.0);

    Ok(())
}

#[laravel::test]
async fn trip_stats_use_vietnam_month_boundary(app: Application) -> laravel::Result<()> {
    let (_, driver, token) = driver_with_token(&app).await?;
    let vehicle = Vehicle::factory().create().await?;
    let november = at("2026-11-30T23:30:00+07:00");
    let december = at("2026-12-01T00:30:00+07:00");
    create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: app::models::TripStatus::Completed,
        delivered_at: november,
        completed_at: november,
    })
    .await?;
    create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: app::models::TripStatus::Completed,
        delivered_at: december,
        completed_at: december,
    })
    .await?;
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    app.get("/api/driver/trips/stats")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.today.trips", 1)
        .assert_json_path("data.month.trips", 1)
        .assert_json_path("data.today_completed", 1)
        .assert_json_path("data.month_completed", 1)
        .assert_json_path("data.completed", 2);

    Ok(())
}

#[laravel::test]
async fn driver_trips_active_lists_running_before_pending_fifo(app: Application) -> laravel::Result<()> {
    let (_, driver, token) = driver_with_token(&app).await?;
    let vehicle = Vehicle::factory().create().await?;
    let earlier = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        sent_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let later = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        sent_at: at("2026-10-21T10:00:00+07:00"),
    })
    .await?;
    let running = create!(Trip::factory().started() {
        vehicle: &vehicle,
        driver: &driver,
        sent_at: at("2026-10-21T09:30:00+07:00"),
    })
    .await?;

    app.get("/api/driver/trips/active")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", running.id)
        .assert_json_path("data.1.id", earlier.id)
        .assert_json_path("data.2.id", later.id);

    Ok(())
}
