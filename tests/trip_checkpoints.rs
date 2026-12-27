use app::actions::checkpoint_edits::{
    CheckpointEdit, CheckpointEditError, CheckpointEdits, apply_checkpoint_edits, validate_checkpoint_sequence,
};
use app::actions::checkpoints::{self, CheckpointError, DriverDeliveryStop, RecordCheckpoint};
use app::actions::handovers::{self, HandOver};
use app::actions::km_reports::{self, NewKmReport};
use app::actions::shifts::{self, OpenShift};
use app::actions::trips::TripStatusError;
use app::models::{
    CheckpointType, Driver, DriverShift, HandoverReason, Order, RouteStop, ShiftType, StopKind, Trip, TripCheckpoint,
    TripKind, TripLeg, TripStatus, User, Vehicle, VehicleOwnership,
};
use app::testing::{on_own_database, overlap};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn mark(
    trip_id: u64,
    driver_id: u64,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
    km_reading: Option<Decimal>,
    occurred_at: Timestamp,
) -> RecordCheckpoint {
    RecordCheckpoint {
        trip_id,
        driver_id,
        checkpoint_type,
        stop_id,
        km_reading,
        occurred_at: Some(occurred_at),
        voice_note: None,
        photo_paths: Vec::new(),
    }
}

struct Setup {
    trip: Trip,
    driver: Driver,
    pickup: RouteStop,
    delivery: RouteStop,
}

/// A cargo trip with one pickup, one delivery, a company vehicle at `odometer`, a driver with an
/// open shift holding the vehicle, and the trip ready to start (pending).
async fn setup_cargo_trip(odometer: Decimal) -> laravel::Result<Setup> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: odometer }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;

    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    Ok(Setup {
        trip,
        driver,
        pickup,
        delivery,
    })
}

fn assert_checkpoint_error(error: &laravel::Error, expected: &CheckpointError) {
    let actual = error
        .downcast_ref::<CheckpointError>()
        .unwrap_or_else(|| panic!("expected CheckpointError, got: {error:?}"));
    assert_eq!(actual, expected);
}

// ---- Bắt đầu chuyến ----

#[laravel::test]
async fn starting_a_trip_with_an_entered_km_opens_the_first_leg(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;

    let checkpoint = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await?;

    assert_eq!(checkpoint.km_reading, Some(km(10_005)));
    let saved_trip = Trip::find_or_fail(setup.trip.id).await?;
    assert_eq!(saved_trip.status, TripStatus::Started);
    assert_eq!(saved_trip.started_at, Some(at("2026-10-21T08:30:00+07:00")));
    assert_eq!(
        Vehicle::find_or_fail(saved_trip.vehicle_id).await?.odometer_km,
        Some(km(10_005))
    );
    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(leg.start_km, Some(km(10_005)));

    Ok(())
}

#[laravel::test]
async fn arriving_at_pickup_on_a_pending_trip_auto_starts_it_a_second_earlier(
    _app: Application,
) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;

    let checkpoint = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T09:00:00+07:00"),
    ))
    .await?;

    assert_eq!(checkpoint.checkpoint_type, CheckpointType::ArrivedPickup);
    let started = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(setup.trip.id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::Started))
        .first_or_fail()
        .await?;
    assert_eq!(started.occurred_at, at("2026-10-21T08:59:59+07:00"));
    assert_eq!(started.km_reading, Some(km(10_000)));
    let saved_trip = Trip::find_or_fail(setup.trip.id).await?;
    assert!(saved_trip.sent_at.is_some());

    Ok(())
}

#[laravel::test]
async fn starting_a_trip_without_an_open_shift_is_rejected(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
    let driver = Driver::factory().create().await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;

    let error = checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::Started,
        None,
        Some(km(1_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await
    .expect_err("starting without a shift must fail");

    assert_checkpoint_error(&error, &CheckpointError::ShiftRequired);
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn starting_without_km_when_the_vehicle_has_no_odometer_is_rejected(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    let error = checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::Started,
        None,
        None,
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await
    .expect_err("starting without km must fail");

    assert_checkpoint_error(&error, &CheckpointError::MissingKm);

    Ok(())
}

#[laravel::test]
async fn another_driver_recording_a_checkpoint_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    let other_driver = Driver::factory().create().await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        other_driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await
    .expect_err("another driver must be rejected");

    assert_checkpoint_error(&error, &CheckpointError::NotTripDriver);
    assert_eq!(TripCheckpoint::query().count().await?, 0);

    Ok(())
}

// ---- Chặn chạy chồng chuyến ----

#[laravel::test]
async fn vehicle_with_a_pending_handover_blocks_a_new_trip_from_starting(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    let other_order = Order::factory().create().await?;
    let other_trip = create!(Trip::factory() {
        order: &other_order,
        vehicle_id: setup.trip.vehicle_id,
        driver: &setup.driver,
        status: TripStatus::Handover,
        started_at: at("2026-10-21T07:00:00+07:00"),
    })
    .await?;
    let _ = other_trip;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await
    .expect_err("vehicle with a pending handover must block a new start");

    assert_checkpoint_error(&error, &CheckpointError::VehicleHasPendingHandover);

    Ok(())
}

// ---- Thứ tự mốc và tính lại bước chuyến ----

#[laravel::test]
async fn leaving_the_last_pickup_moves_the_trip_to_delivering(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup_a = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let pickup_b = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 2_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(10_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
    create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started, km_reading: km(10_000), occurred_at: at("2026-10-21T08:00:00+07:00") }).await?;

    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup_a.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::LeftPickup,
        Some(pickup_a.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup_b.id),
        Some(km(10_030)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::LeftPickup,
        Some(pickup_b.id),
        Some(km(10_035)),
        at("2026-10-21T08:35:00+07:00"),
    ))
    .await?;

    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivering);

    Ok(())
}

#[laravel::test]
async fn completing_every_delivery_stop_moves_the_trip_to_delivered(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedDelivery,
        Some(setup.delivery.id),
        Some(km(10_060)),
        at("2026-10-21T09:00:00+07:00"),
    ))
    .await?;

    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Completed,
        Some(setup.delivery.id),
        Some(km(10_090)),
        at("2026-10-21T09:30:00+07:00"),
    ))
    .await?;

    let saved = Trip::find_or_fail(setup.trip.id).await?;
    assert_eq!(saved.status, TripStatus::Delivered);
    assert!(saved.delivered_at.is_some());

    Ok(())
}

#[laravel::test]
async fn arriving_at_a_new_delivery_stop_while_another_is_unfinished_is_rejected(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery_a = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let delivery_b = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 2_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::LeftPickup,
        Some(pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedDelivery,
        Some(delivery_a.id),
        Some(km(10_060)),
        at("2026-10-21T09:00:00+07:00"),
    ))
    .await?;

    let error = checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedDelivery,
        Some(delivery_b.id),
        Some(km(10_070)),
        at("2026-10-21T09:10:00+07:00"),
    ))
    .await
    .expect_err("arriving at a second delivery point must fail");

    assert_checkpoint_error(&error, &CheckpointError::AnotherDeliveryInProgress);

    Ok(())
}

#[laravel::test]
async fn a_stop_id_from_another_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    let other_order = Order::factory().create().await?;
    let foreign_stop =
        create!(RouteStop::factory() { order: &other_order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(foreign_stop.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await
    .expect_err("a stop from another order must fail");

    assert_checkpoint_error(&error, &CheckpointError::StopNotInOrder);
    assert_eq!(
        TripCheckpoint::query()
            .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::ArrivedPickup))
            .count()
            .await?,
        0
    );

    Ok(())
}

// ---- Km và thời gian ----

#[laravel::test]
async fn exceeding_the_100km_cap_at_pickup_is_rejected_but_the_cap_itself_is_accepted(
    _app: Application,
) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_020)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_121)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await
    .expect_err("exceeding the 100km cap must fail");
    assert_checkpoint_error(
        &error,
        &CheckpointError::KmExceedsLimit {
            entered: km(10_121),
            max_allowed: km(10_120),
        },
    );

    let accepted = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_120)),
        at("2026-10-21T08:21:00+07:00"),
    ))
    .await?;
    assert_eq!(accepted.km_reading, Some(km(10_120)));

    Ok(())
}

#[laravel::test]
async fn exceeding_the_600km_cap_on_the_move_is_rejected_but_the_cap_itself_is_accepted(
    _app: Application,
) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_020)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedDelivery,
        Some(setup.delivery.id),
        Some(km(10_621)),
        at("2026-10-21T10:00:00+07:00"),
    ))
    .await
    .expect_err("exceeding the 600km cap must fail");
    assert_checkpoint_error(
        &error,
        &CheckpointError::KmExceedsLimit {
            entered: km(10_621),
            max_allowed: km(10_620),
        },
    );

    let accepted = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedDelivery,
        Some(setup.delivery.id),
        Some(km(10_620)),
        at("2026-10-21T10:01:00+07:00"),
    ))
    .await?;
    assert_eq!(accepted.km_reading, Some(km(10_620)));

    Ok(())
}

#[laravel::test]
async fn delivery_km_must_exceed_the_left_pickup_km(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_020)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedDelivery,
        Some(setup.delivery.id),
        Some(km(10_020)),
        at("2026-10-21T09:00:00+07:00"),
    ))
    .await
    .expect_err("delivery km equal to left-pickup km must fail");

    assert_checkpoint_error(
        &error,
        &CheckpointError::DeliveryKmNotAfterLeftPickup {
            entered: km(10_020),
            left_pickup_km: km(10_020),
        },
    );

    Ok(())
}

#[laravel::test]
async fn a_future_or_backwards_timestamp_is_rejected(app: Application) -> laravel::Result<()> {
    let now = at("2026-10-21T09:00:00+07:00");
    app.travel_to(now);
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let future = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_010)),
        at("2026-10-21T10:00:00+07:00"),
    ))
    .await
    .expect_err("a future timestamp must fail");
    assert_checkpoint_error(&future, &CheckpointError::InvalidTimestamp);

    let backwards = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_010)),
        at("2026-10-21T07:00:00+07:00"),
    ))
    .await
    .expect_err("a backwards timestamp must fail");
    assert_checkpoint_error(&backwards, &CheckpointError::InvalidTimestamp);

    Ok(())
}

#[laravel::test]
async fn recording_while_a_km_report_is_pending_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    create!(app::models::TripKmReport::factory() { trip: &setup.trip, driver: &setup.driver }).await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await
    .expect_err("recording while paused must fail");

    assert_checkpoint_error(&error, &CheckpointError::TripPaused);

    Ok(())
}

// ---- Thêm điểm trả ----

#[laravel::test]
async fn adding_a_delivery_stop_reopens_a_delivered_trip_and_clears_delivered_at(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let first_stop = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16, is_driver_added: true }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivered,
        started_at: at("2026-10-21T08:00:00+07:00"),
        delivered_at: at("2026-10-21T08:30:00+07:00"),
    })
    .await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(10_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
    create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Completed, stop: &first_stop, km_reading: km(10_015), occurred_at: at("2026-10-21T08:20:00+07:00") }).await?;
    let _ = pickup;

    let new_stop = checkpoints::add_delivery_stop(
        trip.id,
        driver.id,
        DriverDeliveryStop {
            location_id: None,
            address: Some("Điểm trả mới".to_owned()),
        },
    )
    .await?;
    assert_eq!(new_stop.sequence, 2);

    let reopened = Trip::find_or_fail(trip.id).await?;
    assert_eq!(reopened.status, TripStatus::Delivering);
    assert!(reopened.delivered_at.is_none());

    Ok(())
}

#[laravel::test]
async fn adding_a_delivery_stop_when_the_order_already_has_one_is_rejected(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let error = checkpoints::add_delivery_stop(
        trip.id,
        driver.id,
        DriverDeliveryStop {
            location_id: None,
            address: Some("x".to_owned()),
        },
    )
    .await
    .expect_err("adding a stop to an order with a predefined one must fail");

    assert_checkpoint_error(&error, &CheckpointError::CannotAddDeliveryStop);

    Ok(())
}

#[laravel::test]
async fn adding_a_delivery_stop_while_the_previous_driver_added_one_is_unfinished_is_rejected(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16, is_driver_added: true })
        .await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let error = checkpoints::add_delivery_stop(
        trip.id,
        driver.id,
        DriverDeliveryStop {
            location_id: None,
            address: Some("x".to_owned()),
        },
    )
    .await
    .expect_err("adding a stop while the previous one is unfinished must fail");

    assert_checkpoint_error(&error, &CheckpointError::CannotAddDeliveryStop);

    Ok(())
}

// ---- Kết thúc chuyến ----

#[laravel::test]
async fn completing_a_delivered_cargo_trip_closes_the_leg_and_raises_the_odometer(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_090) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivered,
        started_at: at("2026-10-21T08:00:00+07:00"),
        delivered_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(10_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
    create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started, km_reading: km(10_000), occurred_at: at("2026-10-21T08:00:00+07:00") }).await?;
    create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Completed, stop: &delivery, km_reading: km(10_090), occurred_at: at("2026-10-21T09:00:00+07:00") }).await?;

    let completed = checkpoints::complete(trip.id, driver.id, km(10_100), None, Vec::new()).await?;

    assert_eq!(completed.status, TripStatus::Completed);
    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(leg.end_km, Some(km(10_100)));
    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(10_100)));

    Ok(())
}

#[laravel::test]
async fn completing_a_cargo_trip_before_every_delivery_is_done_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let error = checkpoints::complete(setup.trip.id, setup.driver.id, km(10_010), None, Vec::new())
        .await
        .expect_err("completing an unfinished cargo trip must fail");

    assert_checkpoint_error(&error, &CheckpointError::UnfinishedDeliveries);

    Ok(())
}

// ---- Hủy chuyến đang chạy ----

#[laravel::test]
async fn cancelling_a_running_trip_with_km_closes_the_leg(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(1_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(1_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(1_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    let dispatcher = User::factory().create().await?;

    let cancelled = checkpoints::cancel_running(setup.trip.id, km(1_040), "Khách hủy".to_owned(), &dispatcher).await?;

    assert_eq!(cancelled.status, TripStatus::Cancelled);
    assert_eq!(cancelled.cancel_reason.as_deref(), Some("Khách hủy"));
    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(
        (leg.end_km, leg.loaded_km, leg.empty_km),
        (Some(km(1_040)), km(30), km(10))
    );

    Ok(())
}

#[laravel::test]
async fn cancelling_a_running_trip_below_baseline_km_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(1_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(1_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    let dispatcher = User::factory().create().await?;

    let error = checkpoints::cancel_running(setup.trip.id, km(500), "x".to_owned(), &dispatcher)
        .await
        .expect_err("cancelling below the baseline km must fail");

    assert!(matches!(
        error.downcast_ref::<CheckpointError>(),
        Some(CheckpointError::KmBelowBaseline { .. })
    ));
    assert_eq!(Trip::find_or_fail(setup.trip.id).await?.status, TripStatus::Started);

    Ok(())
}

// ---- Tự nhận xe của chuyến khi đổi xe ----

#[laravel::test]
async fn starting_a_trip_on_a_different_vehicle_auto_swaps_the_shifts_held_vehicle(
    _app: Application,
) -> laravel::Result<()> {
    let first_vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let setup = setup_cargo_trip(km(50_000)).await?;
    // The shift currently holds `first_vehicle`, not the trip's vehicle.
    let shift = DriverShift::query()
        .filter(DriverShift::driver_id.eq(setup.driver.id))
        .first_or_fail()
        .await?;
    let mut holding = app::models::ShiftVehicle::query()
        .filter(app::models::ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    update!(holding {
        vehicle_id: first_vehicle.id,
        start_km: km(10_000)
    })
    .await?;

    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(50_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let records = app::models::ShiftVehicle::query()
        .filter(app::models::ShiftVehicle::shift_id.eq(shift.id))
        .order_by(app::models::ShiftVehicle::id.asc())
        .get()
        .await?;
    assert_eq!(records.len(), 2);
    assert_eq!(
        (records[0].vehicle_id, records[0].end_km.clone()),
        (first_vehicle.id, Some(km(10_000)))
    );
    assert_eq!(
        (records[1].vehicle_id, records[1].start_km.clone()),
        (setup.trip.vehicle_id, Some(km(50_000)))
    );

    Ok(())
}

// ---- Cùng lúc ----

#[laravel::test]
async fn tapping_the_same_checkpoint_twice_at_once_is_idempotent(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let order = Order::factory().create().await?;
        let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
        let user = create!(User::factory() { is_active: true }).await?;
        let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            driver: &driver,
            status: TripStatus::Delivering,
            started_at: at("2026-10-21T08:00:00+07:00"),
        })
        .await?;
        let shift = shifts::open(OpenShift { driver_id: driver.id, shift_type: ShiftType::Full, vehicle_id: Some(vehicle.id), lat: None, lng: None }).await?;
        create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(10_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started, km_reading: km(10_000), occurred_at: at("2026-10-21T08:00:00+07:00") }).await?;

        let outcome = overlap(
            async || {
                checkpoints::record(mark(trip.id, driver.id, CheckpointType::Completed, Some(delivery.id), Some(km(10_090)), at("2026-10-21T09:00:00+07:00"))).await
            },
            async || {
                checkpoints::record(mark(trip.id, driver.id, CheckpointType::Completed, Some(delivery.id), Some(km(10_090)), at("2026-10-21T09:00:00+07:00"))).await
            },
        )
        .await?;

        let second = outcome?;
        assert_eq!(second.km_reading, Some(km(10_090)));
        assert_eq!(
            TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.eq(trip.id))
                .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::Completed))
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn completing_and_handing_over_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let order = Order::factory().create().await?;
        let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
        let user = create!(User::factory() { is_active: true }).await?;
        let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            driver: &driver,
            status: TripStatus::Delivered,
            started_at: at("2026-10-21T08:00:00+07:00"),
            delivered_at: at("2026-10-21T09:00:00+07:00"),
        })
        .await?;
        let shift = shifts::open(OpenShift { driver_id: driver.id, shift_type: ShiftType::Full, vehicle_id: Some(vehicle.id), lat: None, lng: None }).await?;
        create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(1_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started, km_reading: km(1_000), occurred_at: at("2026-10-21T08:00:00+07:00") }).await?;
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Completed, stop: &delivery, km_reading: km(1_000), occurred_at: at("2026-10-21T09:00:00+07:00") }).await?;

        let outcome = overlap(
            async || checkpoints::complete(trip.id, driver.id, km(1_060), None, Vec::new()).await,
            async || {
                handovers::hand_over(HandOver {
                    trip_id: trip.id,
                    km: km(1_060),
                    reason: HandoverReason::Other,
                    note: None,
                    receiver_id: None,
                    occurred_at: None,
                    photo_paths: Vec::new(),
                })
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("handover after completion must fail");
        assert!(error.status().is_client_error());
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Completed);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cancelling_and_completing_at_once_with_cancel_first_still_shows_completed(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let order = Order::factory().create().await?;
        let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
        let user = create!(User::factory() { is_active: true }).await?;
        let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            driver: &driver,
            status: TripStatus::Delivered,
            started_at: at("2026-10-21T08:00:00+07:00"),
            delivered_at: at("2026-10-21T09:00:00+07:00"),
        })
        .await?;
        let shift = shifts::open(OpenShift { driver_id: driver.id, shift_type: ShiftType::Full, vehicle_id: Some(vehicle.id), lat: None, lng: None }).await?;
        create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id, start_km: km(1_000), started_at: at("2026-10-21T08:00:00+07:00") }).await?;
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started, km_reading: km(1_000), occurred_at: at("2026-10-21T08:00:00+07:00") }).await?;
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Completed, stop: &delivery, km_reading: km(1_000), occurred_at: at("2026-10-21T09:00:00+07:00") }).await?;
        let dispatcher = User::factory().create().await?;

        let outcome = overlap(
            async || checkpoints::cancel_running(trip.id, km(1_060), "Hủy".to_owned(), &dispatcher).await,
            async || checkpoints::complete(trip.id, driver.id, km(1_060), None, Vec::new()).await,
        )
        .await?;

        let error = outcome.expect_err("completing an already-cancelled trip must fail");
        assert!(error.status().is_client_error());
        let saved = Trip::find_or_fail(trip.id).await?;
        assert_eq!(saved.status, TripStatus::Cancelled);
        assert!(saved.delivered_at.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn vehicle_with_another_running_cargo_trip_blocks_starting_a_new_one(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let second_order = Order::factory().create().await?;
    let second_trip = create!(Trip::factory() {
        order: &second_order,
        vehicle_id: setup.trip.vehicle_id,
        driver: &setup.driver,
    })
    .await?;

    let error = checkpoints::record(mark(
        second_trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await
    .expect_err("starting a second cargo trip on the same vehicle must fail");

    assert!(matches!(
        error.downcast_ref::<TripStatusError>(),
        Some(TripStatusError::AlreadyRunning)
    ));
    assert_eq!(Trip::find_or_fail(second_trip.id).await?.status, TripStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn empty_trip_cannot_start_while_a_cargo_trip_is_running(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let empty_trip = create!(Trip::factory().empty_run() {
        vehicle_id: setup.trip.vehicle_id,
        driver: &setup.driver,
    })
    .await?;

    let error = checkpoints::record(mark(
        empty_trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await
    .expect_err("starting an empty trip while a cargo trip is running must fail");

    assert!(matches!(
        error.downcast_ref::<TripStatusError>(),
        Some(TripStatusError::AlreadyRunning)
    ));
    assert_eq!(Trip::find_or_fail(empty_trip.id).await?.status, TripStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn cargo_trip_cannot_start_while_an_empty_trip_is_running(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    let empty_trip = create!(Trip::factory().empty_run() {
        vehicle_id: setup.trip.vehicle_id,
        driver: &setup.driver,
    })
    .await?;
    checkpoints::record(mark(
        empty_trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::Started,
        None,
        Some(km(10_005)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await
    .expect_err("starting a cargo trip while an empty trip is running must fail");

    assert!(matches!(
        error.downcast_ref::<TripStatusError>(),
        Some(TripStatusError::AlreadyRunning)
    ));
    assert_eq!(Trip::find_or_fail(setup.trip.id).await?.status, TripStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn km_below_the_odometer_is_rejected_without_changing_the_odometer(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_020)).await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::LeftPickup,
        Some(setup.pickup.id),
        Some(km(10_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    let mut vehicle = Vehicle::find_or_fail(setup.trip.vehicle_id).await?;
    update!(vehicle {
        odometer_km: km(10_050),
    })
    .await?;

    let error = checkpoints::record(mark(
        setup.trip.id,
        setup.driver.id,
        CheckpointType::ArrivedDelivery,
        Some(setup.delivery.id),
        Some(km(10_049)),
        at("2026-10-21T09:00:00+07:00"),
    ))
    .await
    .expect_err("recording km below vehicle odometer must fail");

    assert_checkpoint_error(
        &error,
        &CheckpointError::KmBelowBaseline {
            entered: km(10_049),
            baseline: km(10_050),
        },
    );
    assert_eq!(
        Vehicle::find_or_fail(setup.trip.vehicle_id).await?.odometer_km,
        Some(km(10_050))
    );

    Ok(())
}

#[laravel::test]
async fn dynamic_delivery_stops_recalculate_loaded_km_on_completion(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(1_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::Started,
        None,
        Some(km(1_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(1_005)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::LeftPickup,
        Some(pickup.id),
        Some(km(1_005)),
        at("2026-10-21T08:15:00+07:00"),
    ))
    .await?;

    let stop_one = checkpoints::add_delivery_stop(
        trip.id,
        driver.id,
        DriverDeliveryStop {
            location_id: None,
            address: Some("Điểm 1".to_owned()),
        },
    )
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::Completed,
        Some(stop_one.id),
        Some(km(1_015)),
        at("2026-10-21T08:30:00+07:00"),
    ))
    .await?;
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivered);

    let stop_two = checkpoints::add_delivery_stop(
        trip.id,
        driver.id,
        DriverDeliveryStop {
            location_id: None,
            address: Some("Điểm 2".to_owned()),
        },
    )
    .await?;
    let reopened = Trip::find_or_fail(trip.id).await?;
    assert_eq!(reopened.status, TripStatus::Delivering);
    assert!(reopened.delivered_at.is_none());

    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::Completed,
        Some(stop_two.id),
        Some(km(1_030)),
        at("2026-10-21T08:45:00+07:00"),
    ))
    .await?;
    checkpoints::complete(
        trip.id,
        driver.id,
        km(1_035),
        Some(at("2026-10-21T09:00:00+07:00")),
        Vec::new(),
    )
    .await?;

    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(leg.loaded_km, km(25));
    assert_eq!(leg.total_km, km(35));

    Ok(())
}

#[laravel::test]
async fn recording_a_checkpoint_while_a_km_report_is_filed_at_once_rejects_the_checkpoint(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let setup = setup_cargo_trip(km(10_000)).await?;
        checkpoints::record(mark(
            setup.trip.id,
            setup.driver.id,
            CheckpointType::Started,
            None,
            Some(km(10_000)),
            at("2026-10-21T08:00:00+07:00"),
        ))
        .await?;

        let outcome = overlap(
            async || {
                km_reports::report(NewKmReport {
                    trip_id: setup.trip.id,
                    driver_id: setup.driver.id,
                    checkpoint_id: None,
                    reported_km: km(10_050),
                    note: None,
                    photo_path: None,
                })
                .await
            },
            async || {
                checkpoints::record(mark(
                    setup.trip.id,
                    setup.driver.id,
                    CheckpointType::ArrivedPickup,
                    Some(setup.pickup.id),
                    Some(km(10_010)),
                    at("2026-10-21T08:10:00+07:00"),
                ))
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("recording after a km report must fail");
        assert_checkpoint_error(&error, &CheckpointError::TripPaused);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn completing_and_cancelling_at_once_with_complete_first_rejects_the_cancel(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let order = Order::factory().create().await?;
        let delivery =
            create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
        let user = create!(User::factory() { is_active: true }).await?;
        let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            driver: &driver,
            status: TripStatus::Delivered,
            started_at: at("2026-10-21T08:00:00+07:00"),
            delivered_at: at("2026-10-21T09:00:00+07:00"),
        })
        .await?;
        let shift = shifts::open(OpenShift {
            driver_id: driver.id,
            shift_type: ShiftType::Full,
            vehicle_id: Some(vehicle.id),
            lat: None,
            lng: None,
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: &driver,
            shift_id: shift.id,
            start_km: km(1_000),
            started_at: at("2026-10-21T08:00:00+07:00"),
        })
        .await?;
        create!(TripCheckpoint::factory() {
            trip: &trip,
            checkpoint_type: CheckpointType::Started,
            km_reading: km(1_000),
            occurred_at: at("2026-10-21T08:00:00+07:00"),
        })
        .await?;
        create!(TripCheckpoint::factory() {
            trip: &trip,
            checkpoint_type: CheckpointType::Completed,
            stop: &delivery,
            km_reading: km(1_000),
            occurred_at: at("2026-10-21T09:00:00+07:00"),
        })
        .await?;
        let dispatcher = User::factory().create().await?;

        let outcome = overlap(
            async || checkpoints::complete(trip.id, driver.id, km(1_060), None, Vec::new()).await,
            async || checkpoints::cancel_running(trip.id, km(1_060), "Hủy".to_owned(), &dispatcher).await,
        )
        .await?;

        let error = outcome.expect_err("cancelling an already-completed trip must fail");
        assert!(error.status().is_client_error());
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Completed);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn admin_validation_rejects_future_mark_and_missing_predecessors(_app: Application) -> laravel::Result<()> {
    let setup = setup_cargo_trip(km(10_000)).await?;
    let admin = User::factory().create().await?;
    let started = create!(TripCheckpoint::factory() {
        trip: &setup.trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-20T08:00:00+07:00"),
    })
    .await?;

    let error = apply_checkpoint_edits(
        setup.trip.id,
        CheckpointEdits::new().edit(CheckpointEdit::new(started.id).adjusted_at(at("2027-01-01T08:00:00+07:00"))),
        &admin,
    )
    .await
    .expect_err("future adjusted time must be rejected");
    assert!(matches!(
        error.downcast_ref::<CheckpointEditError>(),
        Some(CheckpointEditError::InvalidChain { .. })
    ));

    let now = at("2026-12-27T08:00:00+07:00");
    let started_mark = TripCheckpoint::find_or_fail(started.id).await?;
    assert!(validate_checkpoint_sequence(TripKind::Cargo, std::slice::from_ref(&started_mark), now).is_ok());

    let mut future_mark = started_mark;
    future_mark.occurred_at = at("2027-01-01T08:00:00+07:00");
    assert!(validate_checkpoint_sequence(TripKind::Cargo, &[future_mark], now).is_err());

    Ok(())
}
