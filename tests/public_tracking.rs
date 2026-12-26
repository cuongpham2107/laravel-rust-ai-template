use app::models::{
    Area, Customer, Driver, Location, Order, RouteStop, StopKind, Trip, TripStatus, User, Vehicle, VehiclePosition,
};
use app::services::public_tracking::{DEFAULT_CENTER_HANOI, GPS_STALE_MINUTES, build_trip_map, lookup_vehicles};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

#[laravel::test]
async fn lookup_vehicles_normalizes_plate_flags_stale_gps_and_hides_sensitive_fields(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    assert_eq!(GPS_STALE_MINUTES, 15);

    let vehicle = create!(Vehicle::factory() {
        plate_number: "29H-191.94",
    })
    .await?;
    let driver_user = create!(User::factory() {
        name: "Nguyễn Văn A",
        email: "driver.secret@example.com",
        phone: "0909123456",
        fcm_token: "secret-fcm-token",
        is_active: true,
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: laravel::now().minus(1.hours()),
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        lat: dec("21.0333333"),
        lng: dec("105.8499999"),
        recorded_at: laravel::now().minus(20.minutes()),
    })
    .await?;

    let cards = lookup_vehicles("29h19194", 10).await?;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].vehicle_id, vehicle.id);
    assert_eq!(cards[0].plate_number, "29H-191.94");
    assert_eq!(cards[0].driver_name.as_deref(), Some("Nguyễn Văn A"));
    assert_eq!(cards[0].current_trip_status, Some(TripStatus::Delivering));
    assert!(cards[0].is_stale);

    let position = cards[0].position.as_ref().expect("position must exist");
    assert!(position.is_stale);
    assert!((position.lat - 21.0333333).abs() < 1e-6);
    assert!((position.lng - 105.8499999).abs() < 1e-6);

    let serialized = serde_json::to_string(&cards)?;
    for forbidden in [
        "driver.secret@example.com",
        "0909123456",
        "secret-fcm-token",
        "password",
        "trip_charges",
        "base_price",
        "freight_rate",
    ] {
        assert!(
            !serialized.contains(forbidden),
            "leaked sensitive field/value: {forbidden}"
        );
    }

    let fresh_vehicle = create!(Vehicle::factory() {
        plate_number: "29H-222.33",
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &fresh_vehicle,
        lat: dec("21.1000000"),
        lng: dec("105.9000000"),
        recorded_at: laravel::now().minus(15.minutes()),
    })
    .await?;
    let fresh_cards = lookup_vehicles("29H-222.33", 10).await?;
    assert_eq!(fresh_cards.len(), 1);
    assert!(!fresh_cards[0].is_stale);

    Ok(())
}

#[laravel::test]
async fn lookup_vehicles_caps_results_at_ten_active_vehicles(_app: Application) -> laravel::Result<()> {
    for index in 1..=15 {
        create!(Vehicle::factory() {
            plate_number: format!("29C-{:05}", 10_000 + index),
            is_active: true,
        })
        .await?;
    }
    create!(Vehicle::factory() {
        plate_number: "29C-99998",
        is_active: false,
    })
    .await?;
    create!(Vehicle::factory() {
        plate_number: "29C-99999",
        deleted_at: laravel::now().timestamp(),
    })
    .await?;

    let cards = lookup_vehicles("29C", 50).await?;
    assert_eq!(cards.len(), 10);
    assert!(
        cards
            .iter()
            .all(|card| card.plate_number != "29C-99998" && card.plate_number != "29C-99999")
    );

    Ok(())
}

#[laravel::test]
async fn build_trip_map_hides_vehicle_position_when_trip_is_completed_or_cancelled(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    let vehicle = create!(Vehicle::factory() { plate_number: "29C-55555" }).await?;
    let area = Area::factory().create().await?;
    let customer_a = Customer::factory().create().await?;
    let customer_b = Customer::factory().create().await?;
    let pickup = create!(Location::factory() {
        name: "NCTS",
        address: "Nội Bài",
        lat: dec("21.2187000"),
        lng: dec("105.8042000"),
    })
    .await?;
    let delivery = create!(Location::factory() {
        name: "KCN Yên Bình",
        address: "Phổ Yên",
        lat: dec("21.4250000"),
        lng: dec("105.8850000"),
    })
    .await?;

    let old_order = create!(Order::factory() {
        area: &area,
        customer: &customer_a,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &old_order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &old_order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery,
    })
    .await?;
    let completed_trip = create!(Trip::factory() {
        order: &old_order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: laravel::now().minus(5.hours()),
        delivered_at: laravel::now().minus(3.hours()),
        completed_at: laravel::now().minus(2.hours()),
    })
    .await?;

    let other_order = create!(Order::factory() {
        area: &area,
        customer: &customer_b,
    })
    .await?;
    create!(Trip::factory() {
        order: &other_order,
        vehicle: &vehicle,
        status: TripStatus::Delivering,
        started_at: laravel::now().minus(30.minutes()),
    })
    .await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        lat: dec("20.9999999"),
        lng: dec("105.7777777"),
        recorded_at: laravel::now().minus(1.minutes()),
    })
    .await?;

    let completed_map = build_trip_map(completed_trip.id).await?;
    assert!(completed_map.is_finished);
    assert!(completed_map.current_position.is_none());
    assert_eq!(completed_map.stops.len(), 2);

    let cancelled_trip = create!(Trip::factory() {
        vehicle: &vehicle,
        status: TripStatus::Cancelled,
        cancelled_at: laravel::now().minus(1.hours()),
    })
    .await?;
    let cancelled_map = build_trip_map(cancelled_trip.id).await?;
    assert!(cancelled_map.is_finished);
    assert!(cancelled_map.current_position.is_none());

    Ok(())
}

#[laravel::test]
async fn build_trip_map_uses_hanoi_default_center_when_no_gps_exists(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    let vehicle = Vehicle::factory().create().await?;
    let trip = create!(Trip::factory() {
        vehicle: &vehicle,
        status: TripStatus::Delivering,
        started_at: laravel::now().minus(30.minutes()),
    })
    .await?;

    let map = build_trip_map(trip.id).await?;
    assert!(!map.is_finished);
    assert!(map.current_position.is_none());
    assert_eq!(map.center, DEFAULT_CENTER_HANOI);
    assert_eq!(map.center, (21.0285, 105.8542));

    Ok(())
}
