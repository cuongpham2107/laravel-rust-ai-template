use app::actions::trips::{derive_status, sync_legs};
use app::models::{
    CheckpointType, DriverShift, HandoverReason, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripLeg,
    TripStatus, Vehicle, VehicleOwnership,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

async fn mark(
    trip: &Trip,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
    km_reading: Option<Decimal>,
    occurred_at: Timestamp,
) -> laravel::Result<TripCheckpoint> {
    create!(TripCheckpoint::factory() {
        trip: trip,
        checkpoint_type: checkpoint_type,
        stop_id: stop_id,
        km_reading: km_reading,
        occurred_at: occurred_at,
    })
    .await
}

#[laravel::test]
async fn leaving_every_pickup_moves_a_cargo_trip_to_delivering(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup_a = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let pickup_b = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 2_i16 }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;

    let marks = vec![
        mark(
            &trip,
            CheckpointType::Started,
            None,
            Some(km(10_000)),
            at("2026-10-21T08:00:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::ArrivedPickup,
            Some(pickup_a.id),
            Some(km(10_010)),
            at("2026-10-21T08:10:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::LeftPickup,
            Some(pickup_a.id),
            Some(km(10_015)),
            at("2026-10-21T08:15:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::ArrivedPickup,
            Some(pickup_b.id),
            Some(km(10_020)),
            at("2026-10-21T08:20:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::LeftPickup,
            Some(pickup_b.id),
            Some(km(10_025)),
            at("2026-10-21T08:25:00+07:00"),
        )
        .await?,
    ];

    assert_eq!(derive_status(TripKind::Cargo, 2, 1, &marks), TripStatus::Delivering);

    Ok(())
}

#[laravel::test]
async fn completing_every_delivery_stop_moves_a_cargo_trip_to_delivered(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery_a = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let delivery_b = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 2_i16 }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;

    let marks = vec![
        mark(
            &trip,
            CheckpointType::Started,
            None,
            Some(km(10_000)),
            at("2026-10-21T08:00:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::LeftPickup,
            Some(pickup.id),
            Some(km(10_015)),
            at("2026-10-21T08:15:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::Completed,
            Some(delivery_a.id),
            Some(km(10_060)),
            at("2026-10-21T09:00:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::Completed,
            Some(delivery_b.id),
            Some(km(10_090)),
            at("2026-10-21T10:00:00+07:00"),
        )
        .await?,
    ];

    assert_eq!(derive_status(TripKind::Cargo, 1, 2, &marks), TripStatus::Delivered);

    Ok(())
}

#[laravel::test]
async fn adding_a_delivery_stop_after_delivered_falls_back_to_delivering(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery_a = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;

    let marks = vec![
        mark(
            &trip,
            CheckpointType::Started,
            None,
            Some(km(10_000)),
            at("2026-10-21T08:00:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::LeftPickup,
            Some(pickup.id),
            Some(km(10_015)),
            at("2026-10-21T08:15:00+07:00"),
        )
        .await?,
        mark(
            &trip,
            CheckpointType::Completed,
            Some(delivery_a.id),
            Some(km(10_030)),
            at("2026-10-21T08:30:00+07:00"),
        )
        .await?,
    ];

    // A second delivery stop was just added, so only 1 of the (now) 2 delivery stops is completed.
    assert_eq!(derive_status(TripKind::Cargo, 1, 2, &marks), TripStatus::Delivering);

    Ok(())
}

#[laravel::test]
async fn empty_and_maintenance_trips_stay_started_regardless_of_marks(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().empty_run().create().await?;
    let marks = vec![
        mark(
            &trip,
            CheckpointType::Started,
            None,
            Some(km(1_000)),
            at("2026-10-21T08:00:00+07:00"),
        )
        .await?,
    ];

    assert_eq!(derive_status(TripKind::Empty, 0, 0, &marks), TripStatus::Started);
    assert_eq!(derive_status(TripKind::Maintenance, 0, 0, &marks), TripStatus::Started);

    Ok(())
}

#[laravel::test]
async fn syncing_legs_fills_in_start_end_and_loaded_km_from_recorded_marks(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Started,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let shift = DriverShift::factory().create().await?;
    create!(TripLeg::factory() {
        trip: &trip,
        sequence: 1_i16,
        driver_id: shift.driver_id,
        shift: &shift,
        start_km: km(10_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    mark(
        &trip,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    )
    .await?;
    mark(
        &trip,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    )
    .await?;
    mark(
        &trip,
        CheckpointType::LeftPickup,
        Some(pickup.id),
        Some(km(10_015)),
        at("2026-10-21T08:15:00+07:00"),
    )
    .await?;
    mark(
        &trip,
        CheckpointType::Completed,
        Some(delivery.id),
        Some(km(10_060)),
        at("2026-10-21T09:00:00+07:00"),
    )
    .await?;

    let legs = sync_legs(trip.id).await?;

    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0].start_km, Some(km(10_000)));
    assert_eq!(legs[0].end_km, Some(km(10_060)));
    assert_eq!(legs[0].loaded_km, km(50));

    let saved = TripLeg::find_or_fail(legs[0].id).await?;
    assert_eq!(saved.end_km, Some(km(10_060)));
    assert_eq!(saved.loaded_km, km(50));

    Ok(())
}

#[laravel::test]
async fn syncing_legs_after_a_handover_splits_km_between_both_drivers(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivering,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let shift_a = DriverShift::factory().create().await?;
    let shift_b = DriverShift::factory().create().await?;
    let mut leg_a = create!(TripLeg::factory() {
        trip: &trip,
        sequence: 1_i16,
        driver_id: shift_a.driver_id,
        shift: &shift_a,
        start_km: km(10_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    mark(
        &trip,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    )
    .await?;
    mark(
        &trip,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(10_010)),
        at("2026-10-21T08:10:00+07:00"),
    )
    .await?;
    mark(
        &trip,
        CheckpointType::LeftPickup,
        Some(pickup.id),
        Some(km(10_015)),
        at("2026-10-21T08:15:00+07:00"),
    )
    .await?;
    let swap_at = at("2026-10-21T09:00:00+07:00");
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::DriverSwap,
        km_reading: km(10_060),
        occurred_at: swap_at,
        driver_id: shift_a.driver_id,
        shift: &shift_a,
    })
    .await?;
    laravel::model::update!(leg_a {
        end_km: km(10_060),
        ended_at: swap_at,
        handover_reason: HandoverReason::ShiftHandover,
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        sequence: 2_i16,
        driver_id: shift_b.driver_id,
        shift: &shift_b,
        start_km: km(10_060),
        started_at: swap_at,
    })
    .await?;
    mark(
        &trip,
        CheckpointType::Completed,
        Some(delivery.id),
        Some(km(10_090)),
        at("2026-10-21T10:00:00+07:00"),
    )
    .await?;

    let legs = sync_legs(trip.id).await?;

    assert_eq!(legs.len(), 2);
    assert_eq!(
        (legs[0].start_km.clone(), legs[0].end_km.clone()),
        (Some(km(10_000)), Some(km(10_060)))
    );
    assert_eq!(legs[0].loaded_km, km(50));
    assert_eq!(
        (legs[1].start_km.clone(), legs[1].end_km.clone()),
        (Some(km(10_060)), Some(km(10_090)))
    );
    assert_eq!(legs[1].loaded_km, km(30));

    Ok(())
}
