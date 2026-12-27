use app::actions::roles;
use app::http::handlers::public_tracking;
use app::models::{
    Area, Customer, Driver, Location, Order, Role, RouteStop, StopKind, Trip, TripStatus, User, Vehicle,
    VehicleAvailability, VehicleOwnership, VehiclePosition,
};
use app::seeders;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

#[laravel::test]
async fn google_map_tracking_marks_stale_gps_and_forbids_without_permission(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatcher, "Nhân viên điều phối").await?;
    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;

    let online_vehicle = create!(Vehicle::factory() { plate_number: "29C-11111" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &online_vehicle,
        lat: Decimal::from(21),
        lng: Decimal::from(105),
        recorded_at: at("2026-12-26T09:58:00+07:00"),
    })
    .await?;
    let stale_vehicle = create!(Vehicle::factory() { plate_number: "29C-22222" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &stale_vehicle,
        lat: Decimal::from(20),
        lng: Decimal::from(106),
        recorded_at: at("2026-12-26T09:35:00+07:00"),
    })
    .await?;

    let response = app.get("/admin/google-map-tracking").acting_as(&dispatcher).await;
    let page = response.assert_ok().assert_inertia();
    page.component("Admin/GoogleMapTracking").has("vehicles");
    let vehicles = page.page().props["vehicles"]
        .as_array()
        .expect("vehicles array")
        .clone();
    let by_id = |id: u64| {
        vehicles
            .iter()
            .find(|card| card["vehicle_id"] == id)
            .unwrap_or_else(|| panic!("missing vehicle {id}"))
    };
    let online = by_id(online_vehicle.id);
    assert_eq!(online["is_stale"], false);
    assert_eq!(online["position"]["is_stale"], false);
    let stale = by_id(stale_vehicle.id);
    assert_eq!(stale["is_stale"], true);
    assert_eq!(stale["position"]["is_stale"], true);

    app.get("/admin/google-map-tracking")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();
    app.get("/admin/google-map-tracking/positions")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();
    app.get("/admin/google-map-tracking/positions")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_json_path("vehicles.0.vehicle_id", online_vehicle.id);

    Ok(())
}

#[laravel::test]
async fn google_map_tracking_defaults_to_company_fleet_with_details_and_csp(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatcher, "Nhân viên điều phối").await?;
    let driver_user = create!(User::factory() {
        name: "Nguyễn Văn Map",
        phone: Some("0987654321".to_owned()),
        is_active: true,
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;

    let running_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-44444",
        availability: VehicleAvailability::Available,
    })
    .await?;
    create!(Vehicle::factory() {
        plate_number: "29C-44445",
        availability: VehicleAvailability::Available,
    })
    .await?;
    create!(Vehicle::factory() {
        plate_number: "29C-44446",
        availability: VehicleAvailability::Maintenance,
    })
    .await?;
    create!(Vehicle::factory() {
        plate_number: "29C-44447",
        availability: VehicleAvailability::Off,
    })
    .await?;
    let rent_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-44448",
        ownership: VehicleOwnership::Rent,
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &running_vehicle,
        lat: Decimal::from(21),
        lng: Decimal::from(105),
        speed: Some(Decimal::from(43)),
        address: Some("Hà Nội".to_owned()),
        recorded_at: at("2026-12-26T09:58:00+07:00"),
    })
    .await?;

    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = create!(Location::factory() {
        code: "NCTS",
        name: "Kho NCTS Nội Bài",
        address: "Nội Bài",
        lat: Decimal::from(21),
        lng: Decimal::from(105),
    })
    .await?;
    let delivery = create!(Location::factory() {
        code: None::<String>,
        name: "KCN Yên Bình",
        address: "Phổ Yên",
        lat: Decimal::from(21),
        lng: Decimal::from(105),
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 2,
        location: &delivery,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &running_vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T09:30:00+07:00"),
    })
    .await?;

    let response = app.get("/admin/google-map-tracking").acting_as(&dispatcher).await;
    let csp = response
        .header("content-security-policy")
        .unwrap_or_default()
        .to_owned();
    assert!(csp.contains("https://mt1.google.com"), "csp missing google tile: {csp}");
    assert!(
        csp.contains("https://*.tile.openstreetmap.org"),
        "csp missing osm tile: {csp}"
    );
    let page = response.assert_ok().assert_inertia();
    page.component("Admin/GoogleMapTracking")
        .equals("fleet_scope", "company")
        .equals("stats.total_vehicles", 4)
        .equals("stats.running_count", 1)
        .equals("stats.available_count", 1)
        .equals("stats.maintenance_count", 1)
        .equals("stats.off_count", 1);
    let vehicles = page.page().props["vehicles"]
        .as_array()
        .expect("vehicles array")
        .clone();
    assert_eq!(vehicles.len(), 4);
    assert!(vehicles.iter().all(|vehicle| vehicle["plate_number"] != "29C-44448"));
    let running = vehicles
        .iter()
        .find(|vehicle| vehicle["vehicle_id"] == running_vehicle.id)
        .expect("running vehicle");
    assert_eq!(running["driver_name"], "Nguyễn Văn Map");
    assert_eq!(running["driver_phone"], "0987654321");
    assert_eq!(running["vehicle_type"], "Xe thường");
    assert_eq!(running["trip_code"], trip.trip_code);
    assert_eq!(running["route_summary"], "NCTS → KCN Yên Bình");
    assert_eq!(running["speed"].as_f64(), Some(43.0));
    assert_eq!(running["address"], "Hà Nội");
    assert!(running["last_gps_update"].is_string());
    assert_eq!(running["position"]["is_stale"], false);

    app.get("/admin/google-map-tracking?ownership=all")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/GoogleMapTracking")
        .equals("fleet_scope", "all")
        .equals("stats.total_vehicles", 5);
    app.get("/admin/google-map-tracking?ownership=rent")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/GoogleMapTracking")
        .equals("fleet_scope", "rent")
        .equals("stats.total_vehicles", 1)
        .satisfies("vehicles", move |vehicles: Vec<Value>| {
            vehicles.len() == 1 && vehicles[0]["vehicle_id"] == rent_vehicle.id
        });

    Ok(())
}

#[laravel::test]
async fn public_trip_tracking_accepts_zarsrc_hides_finished_position_and_rejects_expired_signature(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    let vehicle = create!(Vehicle::factory() { plate_number: "29C-55555" }).await?;
    let area = Area::factory().create().await?;
    let customer_a = Customer::factory().create().await?;
    let customer_b = Customer::factory().create().await?;
    let pickup = create!(Location::factory() {
        code: "NCTS",
        name: "Kho NCTS Nội Bài",
        address: "Nội Bài",
        lat: Decimal::from(21),
        lng: Decimal::from(105),
    })
    .await?;
    let delivery = create!(Location::factory() {
        code: None::<String>,
        name: "KCN Yên Bình",
        address: "Phổ Yên",
        lat: Decimal::from(21),
        lng: Decimal::from(105),
    })
    .await?;
    let order_a = create!(Order::factory() {
        area: &area,
        customer: &customer_a,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order_a,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order_a,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery,
    })
    .await?;
    let completed_trip = create!(Trip::factory() {
        order: &order_a,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-26T07:00:00+07:00"),
        delivered_at: at("2026-12-26T08:30:00+07:00"),
        completed_at: at("2026-12-26T09:00:00+07:00"),
    })
    .await?;

    let order_b = create!(Order::factory() {
        area: &area,
        customer: &customer_b,
    })
    .await?;
    create!(Trip::factory() {
        order: &order_b,
        vehicle: &vehicle,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T09:30:00+07:00"),
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        lat: Decimal::from(20),
        lng: Decimal::from(106),
        recorded_at: at("2026-12-26T09:59:00+07:00"),
    })
    .await?;

    let signed = app
        .scope(async || laravel::url::temporary_signed_route(public_tracking::show_trip, 1.hours(), completed_trip.id))
        .await?;
    app.get(format!("{signed}&zarsrc=30&utm_source=zalo"))
        .await
        .assert_forbidden();
    let zalo_response = app.get(format!("{signed}&zarsrc=30")).await;
    let page = zalo_response.assert_ok().assert_inertia();
    page.component("Public/TripTracking")
        .equals("map.is_finished", true)
        .equals("map.current_position", Value::Null)
        .satisfies("map.stops", |stops: Vec<Value>| stops.len() == 2);

    let tampered = format!("{signed}&zarsrc=30").replace(
        &format!("/theo-doi/{}", completed_trip.id),
        &format!("/theo-doi/{}", completed_trip.id + 1),
    );
    app.get(tampered).await.assert_forbidden();

    app.travel(2.hours());
    app.get(format!("{signed}&zarsrc=30")).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn public_vehicle_tracking_renders_inertia_map_for_valid_signature(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let user = create!(User::factory() { name: "Lái xe công khai" }).await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-88888" }).await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T09:30:00+07:00"),
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        lat: dec("21.1"),
        lng: dec("105.9"),
        recorded_at: at("2026-12-26T09:58:00+07:00"),
    })
    .await?;

    let signed = app
        .scope(async || laravel::url::signed_route(public_tracking::show_vehicle, vehicle.id))
        .await?;
    let response = app.get(format!("{signed}&zarsrc=1")).await;
    response
        .assert_ok()
        .assert_inertia()
        .component("Public/VehicleTracking")
        .equals("map.trip_id", trip.id)
        .equals("map.is_finished", false)
        .equals("plateNumber", "29C-88888");

    app.get(format!("/vi-tri-xe/{}", vehicle.id)).await.assert_forbidden();

    Ok(())
}
