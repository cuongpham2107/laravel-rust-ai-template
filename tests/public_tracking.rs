use std::sync::atomic::{AtomicU64, Ordering};

use app::models::{
    Area, CheckpointType, Customer, Driver, Location, Order, RouteStop, StopKind, Trip, TripCharge, TripCheckpoint,
    TripStatus, User, Vehicle, VehiclePosition,
};
use app::services::public_tracking::{
    DEFAULT_CENTER_HANOI, GPS_STALE_MINUTES, build_timeline, build_trip_map, lookup_vehicles,
};
use app::support::tracking_url::sign_tracking_url;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::Value;

static NEXT_PLATE: AtomicU64 = AtomicU64::new(1);

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

struct TrackingFixture {
    customer: Customer,
    order: Order,
    pickup: RouteStop,
    delivery: RouteStop,
    vehicle: Vehicle,
}

async fn tracking_fixture(planned_loading_at: Timestamp) -> laravel::Result<TrackingFixture> {
    let plate_number = format!("29C-{:05}", NEXT_PLATE.fetch_add(1, Ordering::Relaxed));
    let vehicle = create!(Vehicle::factory() { plate_number: plate_number }).await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup_location = create!(Location::factory() {
        name: "NCTS",
        address: "Nội Bài",
        lat: dec("21.2187000"),
        lng: dec("105.8042000"),
    })
    .await?;
    let delivery_location = create!(Location::factory() {
        name: "KCN Yên Bình",
        address: "Phổ Yên",
        lat: dec("21.4250000"),
        lng: dec("105.8850000"),
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        planned_loading_at: Some(planned_loading_at),
    })
    .await?;
    let pickup = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_location,
        address: None::<String>,
    })
    .await?;
    let delivery = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_location,
        address: None::<String>,
    })
    .await?;

    Ok(TrackingFixture {
        customer,
        order,
        pickup,
        delivery,
        vehicle,
    })
}

async fn record_checkpoint(
    trip: &Trip,
    stop: Option<&RouteStop>,
    checkpoint_type: CheckpointType,
    occurred_at: Timestamp,
    adjusted_at: Option<Timestamp>,
    km_reading: Option<Decimal>,
) -> laravel::Result<TripCheckpoint> {
    create!(TripCheckpoint::factory() {
        trip: trip,
        stop_id: stop.map(|stop| stop.id),
        checkpoint_type: checkpoint_type,
        occurred_at: occurred_at,
        adjusted_at: adjusted_at,
        km_reading: km_reading,
    })
    .await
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

#[laravel::test]
async fn trip_timeline_orders_single_stop_milestones_in_vietnam_time(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T06:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-26T06:45:00+07:00"),
        delivered_at: at("2026-12-26T09:55:00+07:00"),
        completed_at: at("2026-12-26T09:55:00+07:00"),
    })
    .await?;

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T07:00:00+07:00"),
        None,
        Some(dec("512100")),
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::LeftPickup,
        at("2026-12-26T07:35:00+07:00"),
        None,
        Some(dec("512105")),
    )
    .await?;
    record_checkpoint(
        &trip,
        None,
        CheckpointType::DriverSwap,
        at("2026-12-26T07:50:00+07:00"),
        None,
        Some(dec("512345")),
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T08:15:00+07:00"),
        Some(at("2026-12-26T08:20:00+07:00")),
        Some(dec("512380")),
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::Completed,
        at("2026-12-26T09:55:00+07:00"),
        None,
        Some(dec("512381")),
    )
    .await?;
    record_checkpoint(
        &trip,
        None,
        CheckpointType::End,
        at("2026-12-26T10:05:00+07:00"),
        None,
        Some(dec("512400")),
    )
    .await?;

    let timeline = build_timeline(trip.id).await?;
    assert_eq!(timeline.len(), 1);
    let order_timeline = &timeline[0];
    assert_eq!(order_timeline.order_id, fixture.order.id);
    assert_eq!(order_timeline.stage_label, "Hoàn thành");
    assert_eq!(order_timeline.stage_tone, "emerald");
    assert!(order_timeline.active_wait.is_none());
    assert_eq!(
        order_timeline.planned_loading_at.as_deref(),
        Some("2026-12-26T06:30:00+07:00")
    );
    assert_eq!(order_timeline.planned_loading_display.as_deref(), Some("06:30 26/12"));
    assert_eq!(order_timeline.steps.len(), 4);
    let keys: Vec<&str> = order_timeline.steps.iter().map(|step| step.key.as_str()).collect();
    assert_eq!(
        keys,
        vec!["arrived_pickup", "left_pickup", "arrived_delivery", "completed"]
    );
    assert_eq!(
        order_timeline.steps[0].occurred_at_display.as_deref(),
        Some("07:00 26/12/2026")
    );
    assert_eq!(
        order_timeline.steps[0].occurred_at.as_deref(),
        Some("2026-12-26T07:00:00+07:00")
    );
    assert_eq!(order_timeline.steps[0].location.as_deref(), Some("NCTS"));
    assert_eq!(order_timeline.steps[0].address.as_deref(), Some("Nội Bài"));
    assert_eq!(order_timeline.steps[1].label, "Đi giao hàng");
    assert_eq!(
        order_timeline.steps[1].detail.as_deref(),
        Some("Đã rời điểm lấy hàng, đang di chuyển đến điểm giao")
    );
    assert_eq!(order_timeline.steps[2].label, "Đến điểm giao hàng");
    assert_eq!(
        order_timeline.steps[2].occurred_at_display.as_deref(),
        Some("08:20 26/12/2026")
    );
    assert_eq!(order_timeline.steps[2].duration_minutes, Some(95));
    assert_eq!(order_timeline.steps[2].duration_text.as_deref(), Some("1 giờ 35 phút"));
    assert_eq!(
        order_timeline.steps[2].duration_label.as_deref(),
        Some("Thời gian tại điểm giao")
    );
    assert_eq!(order_timeline.steps[3].state, "done");
    assert_eq!(
        order_timeline.steps[3].detail.as_deref(),
        Some("Đã hoàn thành giao nhận tại điểm giao")
    );

    let map = build_trip_map(trip.id).await?;
    assert_eq!(map.timeline, timeline);

    let serialized = serde_json::to_string(&map)?;
    for forbidden in [
        "driver_swap",
        "km_reading",
        "512345",
        "512400",
        "\"end\"",
        "trip_charges",
        "base_price",
        "freight_rate",
    ] {
        assert!(
            !serialized.contains(forbidden),
            "leaked sensitive field/value: {forbidden}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn trip_timeline_tracks_pickup_wait_and_stage_transitions(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T06:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        status: TripStatus::Started,
        started_at: at("2026-12-26T09:45:00+07:00"),
    })
    .await?;

    let started_timeline = build_timeline(trip.id).await?;
    assert_eq!(started_timeline[0].stage_label, "Đang tới lấy hàng");
    assert_eq!(started_timeline[0].stage_tone, "blue");
    assert!(started_timeline[0].active_wait.is_none());

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T09:50:00+07:00"),
        None,
        Some(dec("300")),
    )
    .await?;

    let waiting_timeline = build_timeline(trip.id).await?;
    let waiting_order = &waiting_timeline[0];
    assert_eq!(waiting_order.stage_label, "Đang chờ đóng hàng");
    assert_eq!(waiting_order.stage_tone, "amber");
    assert_eq!(waiting_order.steps[0].state, "current");
    assert_eq!(
        waiting_order.steps[0].waiting_label.as_deref(),
        Some("Đang chờ đóng hàng")
    );
    assert_eq!(
        waiting_order.steps[0].waiting_started_at.as_deref(),
        Some("2026-12-26T09:50:00+07:00")
    );
    let wait = waiting_order.active_wait.as_ref().expect("pickup active wait");
    assert_eq!(wait.label, "Đang chờ đóng hàng");
    assert_eq!(wait.location, "NCTS");
    assert_eq!(wait.location_name, "NCTS");
    assert_eq!(wait.started_at, "2026-12-26T09:50:00+07:00");
    assert_eq!(wait.started_at_display, "09:50 26/12");
    assert_eq!(wait.elapsed_seconds, 600);
    assert_eq!(wait.minutes, 10);
    assert_eq!(wait.duration_text, "10 phút");

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::LeftPickup,
        at("2026-12-26T09:55:00+07:00"),
        None,
        Some(dec("305")),
    )
    .await?;
    let delivering_timeline = build_timeline(trip.id).await?;
    assert_eq!(delivering_timeline[0].stage_label, "Đang giao hàng");
    assert_eq!(delivering_timeline[0].stage_tone, "blue");
    assert!(delivering_timeline[0].active_wait.is_none());
    assert_eq!(delivering_timeline[0].steps[0].state, "done");
    assert_eq!(delivering_timeline[0].steps[1].state, "current");

    let pending_fixture = tracking_fixture(at("2026-12-26T11:00:00+07:00")).await?;
    let pending_trip = create!(Trip::factory() {
        order: &pending_fixture.order,
        vehicle: &pending_fixture.vehicle,
    })
    .await?;
    let pending_timeline = build_timeline(pending_trip.id).await?;
    assert_eq!(pending_timeline[0].stage_label, "Chờ bắt đầu");
    assert_eq!(pending_timeline[0].stage_tone, "slate");

    Ok(())
}

#[laravel::test]
async fn trip_timeline_orders_multi_stop_deliveries_and_tracks_delivery_wait(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T16:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T08:00:00+07:00")).await?;
    let second_delivery_location = create!(Location::factory() {
        name: "Kho Bắc Ninh Chặng 2",
        address: "KCN Yên Phong",
        lat: dec("21.1800000"),
        lng: dec("106.0000000"),
    })
    .await?;
    let second_delivery = create!(RouteStop::factory() {
        order: &fixture.order,
        kind: StopKind::Delivery,
        sequence: 2,
        location: &second_delivery_location,
        address: None::<String>,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T12:20:00+07:00"),
    })
    .await?;

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T12:30:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::LeftPickup,
        at("2026-12-26T13:00:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T13:40:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::Completed,
        at("2026-12-26T14:10:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&second_delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T15:15:00+07:00"),
        None,
        None,
    )
    .await?;

    let timeline = build_timeline(trip.id).await?;
    let order_timeline = &timeline[0];
    assert_eq!(order_timeline.stage_label, "Đang chờ hạ hàng");
    assert_eq!(order_timeline.stage_tone, "amber");
    assert_eq!(order_timeline.steps.len(), 6);
    let keys: Vec<&str> = order_timeline.steps.iter().map(|step| step.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "arrived_pickup",
            "left_pickup",
            format!("arrived_delivery_{}", fixture.delivery.id).as_str(),
            format!("completed_{}", fixture.delivery.id).as_str(),
            format!("arrived_delivery_{}", second_delivery.id).as_str(),
            format!("completed_{}", second_delivery.id).as_str(),
        ]
    );
    assert_eq!(order_timeline.steps[2].label, "Đến điểm giao hàng (Chặng 1)");
    assert_eq!(order_timeline.steps[2].state, "done");
    assert_eq!(order_timeline.steps[3].label, "Giao hàng xong (Chặng 1)");
    assert_eq!(order_timeline.steps[3].state, "done");
    assert_eq!(order_timeline.steps[4].label, "Đến điểm giao hàng (Chặng 2)");
    assert_eq!(order_timeline.steps[4].state, "current");
    assert_eq!(order_timeline.steps[5].label, "Giao hàng xong (Chặng 2)");
    assert_eq!(order_timeline.steps[5].state, "pending");
    assert_eq!(
        order_timeline.steps[4].waiting_label.as_deref(),
        Some("Đang chờ hạ hàng")
    );
    let wait = order_timeline.active_wait.as_ref().expect("delivery active wait");
    assert_eq!(wait.label, "Đang chờ hạ hàng");
    assert_eq!(wait.location, "Kho Bắc Ninh Chặng 2");
    assert_eq!(wait.location_name, "Kho Bắc Ninh Chặng 2");
    assert_eq!(wait.started_at, "2026-12-26T15:15:00+07:00");
    assert_eq!(wait.elapsed_seconds, 2700);
    assert_eq!(wait.minutes, 45);
    assert_eq!(wait.duration_text, "45 phút");

    Ok(())
}

#[laravel::test]
async fn trip_timeline_marks_cancelled_order_and_clears_active_wait(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T06:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        status: TripStatus::Cancelled,
        started_at: at("2026-12-26T06:45:00+07:00"),
        cancelled_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T07:00:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T07:40:00+07:00"),
        None,
        None,
    )
    .await?;

    let timeline = build_timeline(trip.id).await?;
    let order_timeline = &timeline[0];
    assert_eq!(order_timeline.stage_label, "Đã hủy");
    assert_eq!(order_timeline.stage_tone, "rose");
    assert!(order_timeline.active_wait.is_none());
    let cancelled_step = order_timeline.steps.last().expect("cancelled step");
    assert_eq!(cancelled_step.key, "cancelled");
    assert_eq!(cancelled_step.state, "cancelled");
    assert_eq!(cancelled_step.label, "Đơn hàng đã huỷ");
    assert_eq!(cancelled_step.occurred_at_display.as_deref(), Some("08:00 26/12/2026"));

    Ok(())
}

#[laravel::test]
async fn public_tracking_page_and_poll_return_updated_timeline_and_active_wait(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T06:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        status: TripStatus::Started,
        started_at: at("2026-12-26T09:45:00+07:00"),
    })
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T09:50:00+07:00"),
        None,
        None,
    )
    .await?;

    let expires_at = laravel::now().plus(1.hours()).timestamp();
    let page_url = sign_tracking_url(&format!("/theo-doi/{}", trip.id), expires_at);
    let poll_url = sign_tracking_url(&format!("/theo-doi/{}/vi-tri", trip.id), expires_at);

    let page = app.get(&page_url).await;
    page.assert_ok()
        .assert_inertia()
        .component("Public/TripTracking")
        .satisfies("map.timeline", |timeline: Vec<Value>| {
            timeline.len() == 1
                && timeline[0]["active_wait"]["label"].as_str() == Some("Đang chờ đóng hàng")
                && timeline[0]["steps"][0]["state"].as_str() == Some("current")
        })
        .satisfies("timeline", |timeline: Vec<Value>| {
            timeline.len() == 1
                && timeline[0]["stage_label"].as_str() == Some("Đang chờ đóng hàng")
                && timeline[0]["active_wait"]["elapsed_seconds"].as_i64() == Some(600)
        });

    let poll = app.get(&poll_url).await;
    poll.assert_ok()
        .assert_json_path("timeline.0.stage_label", "Đang chờ đóng hàng")
        .assert_json_path("timeline.0.active_wait.label", "Đang chờ đóng hàng")
        .assert_json_path("timeline.0.active_wait.location", "NCTS")
        .assert_json_path("timeline.0.active_wait.elapsed_seconds", 600)
        .assert_json_path("timeline.0.steps.0.state", "current");

    app.travel(20.minutes());
    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::LeftPickup,
        at("2026-12-26T10:05:00+07:00"),
        None,
        None,
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T10:10:00+07:00"),
        None,
        None,
    )
    .await?;

    let updated_poll = app.get(&poll_url).await;
    updated_poll
        .assert_ok()
        .assert_json_path("timeline.0.stage_label", "Đang chờ hạ hàng")
        .assert_json_path("timeline.0.stage_tone", "amber")
        .assert_json_path("timeline.0.active_wait.label", "Đang chờ hạ hàng")
        .assert_json_path("timeline.0.active_wait.location", "KCN Yên Bình")
        .assert_json_path("timeline.0.active_wait.elapsed_seconds", 600)
        .assert_json_path("timeline.0.steps.1.state", "done")
        .assert_json_path("timeline.0.steps.2.state", "current")
        .assert_json_path("timeline.0.steps.3.state", "pending");

    Ok(())
}

#[laravel::test]
async fn public_tracking_hides_internal_milestones_km_phone_and_charges(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let fixture = tracking_fixture(at("2026-12-26T06:30:00+07:00")).await?;
    let driver_user = create!(User::factory() {
        name: "Lái xe bí mật",
        email: "driver.secret@example.test",
        phone: "0909123456",
        is_active: true,
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let trip = create!(Trip::factory() {
        order: &fixture.order,
        vehicle: &fixture.vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T09:00:00+07:00"),
    })
    .await?;

    record_checkpoint(
        &trip,
        Some(&fixture.pickup),
        CheckpointType::ArrivedPickup,
        at("2026-12-26T09:10:00+07:00"),
        None,
        Some(dec("777777.7")),
    )
    .await?;
    record_checkpoint(
        &trip,
        None,
        CheckpointType::DriverSwap,
        at("2026-12-26T09:20:00+07:00"),
        None,
        Some(dec("777888.8")),
    )
    .await?;
    record_checkpoint(
        &trip,
        Some(&fixture.delivery),
        CheckpointType::ArrivedDelivery,
        at("2026-12-26T09:30:00+07:00"),
        None,
        Some(dec("888888.8")),
    )
    .await?;
    record_checkpoint(
        &trip,
        None,
        CheckpointType::End,
        at("2026-12-26T09:50:00+07:00"),
        None,
        Some(dec("999999.9")),
    )
    .await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer: &fixture.customer,
        base_price: dec("1234567"),
        adjusted_price: dec("7654321"),
        subtotal: dec("7654321"),
        total: dec("7654321"),
    })
    .await?;

    let expires_at = laravel::now().plus(1.hours()).timestamp();
    let page_url = sign_tracking_url(&format!("/theo-doi/{}", trip.id), expires_at);
    let poll_url = sign_tracking_url(&format!("/theo-doi/{}/vi-tri", trip.id), expires_at);

    let page = app.get(&page_url).await;
    page.assert_ok()
        .assert_inertia()
        .component("Public/TripTracking")
        .satisfies("timeline", |timeline: Vec<Value>| {
            timeline.len() == 1 && timeline[0]["steps"].as_array().is_some_and(|steps| steps.len() == 4)
        })
        .satisfies("map.timeline", |timeline: Vec<Value>| timeline.len() == 1);
    let html = page.text();
    for forbidden in [
        "driver_swap",
        "km_reading",
        "777777",
        "777888",
        "888888",
        "999999",
        "0909123456",
        "driver.secret@example.test",
        "trip_charges",
        "base_price",
        "adjusted_price",
        "1234567",
        "7654321",
        "9876543",
    ] {
        assert!(!html.contains(forbidden), "leaked sensitive value in page: {forbidden}");
    }

    let poll = app.get(&poll_url).await;
    poll.assert_ok()
        .assert_json_count_at("timeline.0.steps", 4)
        .assert_json_path("timeline.0.steps.0.key", "arrived_pickup")
        .assert_json_path("timeline.0.steps.2.key", "arrived_delivery")
        .assert_json_path("timeline.0.active_wait.label", "Đang chờ hạ hàng")
        .assert_json_path("timeline.0.active_wait.location", "KCN Yên Bình");
    let json = poll.text();
    for forbidden in [
        "driver_swap",
        "km_reading",
        "777777",
        "777888",
        "888888",
        "999999",
        "0909123456",
        "driver.secret@example.test",
        "trip_charges",
        "base_price",
        "adjusted_price",
        "1234567",
        "7654321",
        "9876543",
    ] {
        assert!(
            !json.contains(forbidden),
            "leaked sensitive value in poll JSON: {forbidden}"
        );
    }

    Ok(())
}
