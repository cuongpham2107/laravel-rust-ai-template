use app::actions::checkpoints::{self, RecordCheckpoint};
use app::actions::handovers::{self, HandOver, HandoverError};
use app::actions::shifts::{self, OpenShift};
use app::models::{
    CheckpointType, Driver, HandoverReason, Order, RouteStop, ShiftType, ShiftVehicle, StopKind, Trip, TripCheckpoint,
    TripKind, TripLeg, TripStatus, User, Vehicle, VehicleOwnership,
};
use app::testing::{on_own_database, overlap};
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

fn assert_handover_error(error: &laravel::Error, expected: &HandoverError) {
    let actual = error
        .downcast_ref::<HandoverError>()
        .unwrap_or_else(|| panic!("expected HandoverError, got: {error:?}"));
    assert_eq!(actual, expected);
}

async fn active_driver(vehicle: Option<&Vehicle>) -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;
    match vehicle {
        Some(vehicle) => create!(Driver::factory() { user: &user, vehicle: vehicle }).await,
        None => create!(Driver::factory() { user: &user }).await,
    }
}

async fn open_shift(driver: &Driver, vehicle: Option<&Vehicle>) -> laravel::Result<app::models::DriverShift> {
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: vehicle.map(|item| item.id),
        lat: None,
        lng: None,
    })
    .await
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

struct RunningCargo {
    trip: Trip,
    vehicle: Vehicle,
    driver_a: Driver,
    shift_a: app::models::DriverShift,
    pickup: RouteStop,
    delivery: RouteStop,
}

async fn start_cargo_at_pickup(odometer: Decimal, arrived_pickup_km: Decimal) -> laravel::Result<RunningCargo> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: odometer.clone() }).await?;
    let driver_a = active_driver(Some(&vehicle)).await?;
    let shift_a = open_shift(&driver_a, Some(&vehicle)).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver_a }).await?;

    checkpoints::record(mark(
        trip.id,
        driver_a.id,
        CheckpointType::Started,
        None,
        Some(odometer),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver_a.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(arrived_pickup_km),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;

    Ok(RunningCargo {
        trip,
        vehicle,
        driver_a,
        shift_a,
        pickup,
        delivery,
    })
}

// ---- Một hàm bàn giao chuyến duy nhất ----

#[laravel::test]
async fn handing_over_without_a_receiver_closes_the_leg_and_keeps_the_givers_shift_open(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    let swap_at = at("2026-10-21T09:00:00+07:00");

    let handed = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: None,
        occurred_at: Some(swap_at),
        photo_paths: Vec::new(),
    })
    .await?;

    assert_eq!(handed.status, TripStatus::Handover);
    assert!(handed.driver_id.is_none());

    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(
        (leg.start_km, leg.end_km, leg.loaded_km, leg.total_km),
        (Some(km(1_000)), Some(km(1_040)), km(20), km(40))
    );

    let swap_cp = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(run.trip.id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::DriverSwap))
        .first_or_fail()
        .await?;
    assert_eq!(swap_cp.driver_id, Some(run.driver_a.id));
    assert_eq!(swap_cp.km_reading, Some(km(1_040)));

    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(run.shift_a.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(1_040)));

    let refreshed_shift_a = app::models::DriverShift::find_or_fail(run.shift_a.id).await?;
    assert!(refreshed_shift_a.ended_at.is_none());

    Ok(())
}

#[laravel::test]
async fn handing_over_to_a_receiver_with_an_open_shift_opens_the_second_leg_immediately(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(10_000), km(10_010)).await?;
    checkpoints::record(mark(
        run.trip.id,
        run.driver_a.id,
        CheckpointType::LeftPickup,
        Some(run.pickup.id),
        Some(km(10_015)),
        at("2026-10-21T08:15:00+07:00"),
    ))
    .await?;

    let driver_b = active_driver(None).await?;
    let shift_b = open_shift(&driver_b, None).await?;

    let handed = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(10_060),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    assert_eq!(handed.status, TripStatus::Delivering);
    assert_eq!(handed.driver_id, Some(driver_b.id));

    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .order_by(TripLeg::sequence.asc())
        .get()
        .await?;
    assert_eq!(legs.len(), 2);
    assert_eq!(
        (
            legs[0].start_km.clone(),
            legs[0].end_km.clone(),
            legs[0].loaded_km.clone(),
            legs[0].total_km.clone()
        ),
        (Some(km(10_000)), Some(km(10_060)), km(50), km(60))
    );
    assert_eq!(
        (
            legs[1].driver_id,
            legs[1].shift_id,
            legs[1].start_km.clone(),
            legs[1].ended_at
        ),
        (Some(driver_b.id), Some(shift_b.id), Some(km(10_060)), None)
    );

    let b_vehicle = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift_b.id))
        .filter(ShiftVehicle::ended_at.is_null())
        .first_or_fail()
        .await?;
    assert_eq!(
        (b_vehicle.vehicle_id, b_vehicle.start_km),
        (run.vehicle.id, Some(km(10_060)))
    );

    assert!(
        app::models::DriverShift::find_or_fail(run.shift_a.id)
            .await?
            .ended_at
            .is_none()
    );

    checkpoints::record(mark(
        run.trip.id,
        driver_b.id,
        CheckpointType::Completed,
        Some(run.delivery.id),
        Some(km(10_090)),
        at("2026-10-21T09:45:00+07:00"),
    ))
    .await?;
    checkpoints::complete(
        run.trip.id,
        driver_b.id,
        km(10_100),
        Some(at("2026-10-21T10:00:00+07:00")),
        Vec::new(),
    )
    .await?;

    let final_legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .order_by(TripLeg::sequence.asc())
        .get()
        .await?;
    assert_eq!(
        (
            final_legs[0].total_km.clone(),
            final_legs[0].loaded_km.clone(),
            final_legs[0].empty_km.clone()
        ),
        (km(60), km(50), km(10))
    );
    assert_eq!(
        (
            final_legs[1].total_km.clone(),
            final_legs[1].loaded_km.clone(),
            final_legs[1].empty_km.clone()
        ),
        (km(40), km(30), km(10))
    );

    Ok(())
}

#[laravel::test]
async fn handing_over_to_a_receiver_without_an_open_shift_keeps_the_trip_in_handover(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    checkpoints::record(mark(
        run.trip.id,
        run.driver_a.id,
        CheckpointType::LeftPickup,
        Some(run.pickup.id),
        Some(km(1_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    let driver_b = active_driver(None).await?;

    let handed = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    assert_eq!(handed.status, TripStatus::Handover);
    assert_eq!(handed.driver_id, Some(driver_b.id));
    assert_eq!(
        TripLeg::query()
            .filter(TripLeg::trip_id.eq(run.trip.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn handing_over_past_the_100km_cap_is_rejected_but_the_cap_itself_is_accepted(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;

    let error = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_121),
        reason: HandoverReason::Other,
        note: None,
        receiver_id: None,
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await
    .expect_err("handover exceeding 100 km cap must fail");

    assert_handover_error(
        &error,
        &HandoverError::KmExceedsLimit {
            entered: km(1_121),
            max_allowed: km(1_120),
        },
    );
    assert!(
        TripLeg::query()
            .filter(TripLeg::trip_id.eq(run.trip.id))
            .filter(TripLeg::ended_at.is_null())
            .exists()
            .await?
    );

    let accepted = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_120),
        reason: HandoverReason::Other,
        note: None,
        receiver_id: None,
        occurred_at: Some(at("2026-10-21T09:05:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;
    assert_eq!(accepted.status, TripStatus::Handover);

    Ok(())
}

#[laravel::test]
async fn handing_over_a_pending_or_delivered_trip_is_rejected(_app: Application) -> laravel::Result<()> {
    let pending = Trip::factory().create().await?;
    let delivered = Trip::factory().delivered().create().await?;

    let pending_error = handovers::hand_over(HandOver {
        trip_id: pending.id,
        km: km(1_000),
        reason: HandoverReason::Other,
        note: None,
        receiver_id: None,
        occurred_at: None,
        photo_paths: Vec::new(),
    })
    .await
    .expect_err("handing over a pending trip must fail");
    assert_handover_error(
        &pending_error,
        &HandoverError::InvalidTripStatus {
            status: TripStatus::Pending,
        },
    );

    let delivered_error = handovers::hand_over(HandOver {
        trip_id: delivered.id,
        km: km(1_000),
        reason: HandoverReason::Other,
        note: None,
        receiver_id: None,
        occurred_at: None,
        photo_paths: Vec::new(),
    })
    .await
    .expect_err("handing over a delivered trip must fail");
    assert_handover_error(
        &delivered_error,
        &HandoverError::InvalidTripStatus {
            status: TripStatus::Delivered,
        },
    );

    Ok(())
}

#[laravel::test]
async fn handing_over_to_oneself_in_the_same_shift_is_rejected(_app: Application) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;

    let error = handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(run.driver_a.id),
        occurred_at: None,
        photo_paths: Vec::new(),
    })
    .await
    .expect_err("handing over to oneself in the same shift must fail");

    assert_handover_error(&error, &HandoverError::SameDriverInSameShift);

    Ok(())
}

#[laravel::test]
async fn handing_over_a_maintenance_trip_splits_empty_km_between_both_drivers(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(10_000) }).await?;
    let driver_a = active_driver(Some(&vehicle)).await?;
    let driver_b = active_driver(None).await?;
    let _shift_a = open_shift(&driver_a, Some(&vehicle)).await?;
    let _shift_b = open_shift(&driver_b, None).await?;

    let trip = create!(Trip::factory() {
        kind: TripKind::Maintenance,
        status: TripStatus::Pending,
        order_id: None::<u64>,
        vehicle: &vehicle,
        driver: &driver_a,
    })
    .await?;

    checkpoints::record(mark(
        trip.id,
        driver_a.id,
        CheckpointType::Started,
        None,
        Some(km(10_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let after_swap = handovers::hand_over(HandOver {
        trip_id: trip.id,
        km: km(10_020),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;
    assert_eq!(after_swap.status, TripStatus::Started);

    checkpoints::complete(
        trip.id,
        driver_b.id,
        km(10_045),
        Some(at("2026-10-21T10:00:00+07:00")),
        Vec::new(),
    )
    .await?;

    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .order_by(TripLeg::sequence.asc())
        .get()
        .await?;
    assert_eq!(legs.len(), 2);
    assert_eq!((legs[0].empty_km.clone(), legs[0].loaded_km.clone()), (km(20), km(0)));
    assert_eq!((legs[1].empty_km.clone(), legs[1].loaded_km.clone()), (km(25), km(0)));

    Ok(())
}

// ---- Chọn hoặc đổi người nhận ----

#[laravel::test]
async fn assigning_a_receiver_opens_leg_two_if_eligible_or_waits_for_their_shift(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    checkpoints::record(mark(
        run.trip.id,
        run.driver_a.id,
        CheckpointType::LeftPickup,
        Some(run.pickup.id),
        Some(km(1_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: None,
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let driver_c = active_driver(None).await?;
    let waiting = handovers::assign_receiver(run.trip.id, driver_c.id).await?;
    assert_eq!(
        (waiting.status, waiting.driver_id),
        (TripStatus::Handover, Some(driver_c.id))
    );

    let driver_b = active_driver(None).await?;
    let _shift_b = open_shift(&driver_b, None).await?;
    let started = handovers::assign_receiver(run.trip.id, driver_b.id).await?;
    assert_eq!(
        (started.status, started.driver_id),
        (TripStatus::Delivering, Some(driver_b.id))
    );

    let leg_two = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .filter(TripLeg::sequence.eq(2_i16))
        .first_or_fail()
        .await?;
    assert_eq!(leg_two.start_km, Some(km(1_040)));

    Ok(())
}

#[laravel::test]
async fn reassigning_the_receiver_before_they_receive_updates_the_driver(_app: Application) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    let driver_b = active_driver(None).await?;
    let driver_c = active_driver(None).await?;

    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let reassigned = handovers::assign_receiver(run.trip.id, driver_c.id).await?;
    assert_eq!(
        (reassigned.status, reassigned.driver_id),
        (TripStatus::Handover, Some(driver_c.id))
    );
    let leg_one = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(leg_one.end_km, Some(km(1_040)));

    Ok(())
}

#[laravel::test]
async fn reassigning_the_receiver_after_leg_two_opened_is_rejected(_app: Application) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    let driver_b = active_driver(None).await?;
    let driver_c = active_driver(None).await?;
    let _shift_b = open_shift(&driver_b, None).await?;

    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let error = handovers::assign_receiver(run.trip.id, driver_c.id)
        .await
        .expect_err("reassigning after receiver opened leg 2 must fail");

    assert_handover_error(
        &error,
        &HandoverError::InvalidTripStatus {
            status: TripStatus::Started,
        },
    );

    Ok(())
}

// ---- Nhận chuyến đã bàn giao ----

#[laravel::test]
async fn receiving_a_handed_over_trip_after_opening_a_shift_restores_its_previous_status(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    checkpoints::record(mark(
        run.trip.id,
        run.driver_a.id,
        CheckpointType::LeftPickup,
        Some(run.pickup.id),
        Some(km(1_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    let driver_b = active_driver(None).await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let shift_b = open_shift(&driver_b, None).await?;
    let leg_two = handovers::receive(run.trip.id, driver_b.id).await?;

    assert_eq!(
        (leg_two.driver_id, leg_two.shift_id, leg_two.start_km),
        (Some(driver_b.id), Some(shift_b.id), Some(km(1_040)))
    );
    assert_eq!(Trip::find_or_fail(run.trip.id).await?.status, TripStatus::Delivering);
    let b_vehicle = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift_b.id))
        .filter(ShiftVehicle::ended_at.is_null())
        .first_or_fail()
        .await?;
    assert_eq!(
        (b_vehicle.vehicle_id, b_vehicle.start_km),
        (run.vehicle.id, Some(km(1_040)))
    );

    Ok(())
}

#[laravel::test]
async fn receiving_ones_own_handed_over_trip_in_a_later_shift_uses_the_new_shift(
    _app: Application,
) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: None,
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;
    shifts::end(run.driver_a.id, None, None, None).await?;

    let shift_2 = open_shift(&run.driver_a, Some(&run.vehicle)).await?;
    let leg_two = handovers::receive(run.trip.id, run.driver_a.id).await?;

    assert_eq!(
        (leg_two.sequence, leg_two.shift_id, leg_two.start_km),
        (2_i16, Some(shift_2.id), Some(km(1_040)))
    );
    assert_ne!(leg_two.shift_id, Some(run.shift_a.id));

    Ok(())
}

#[laravel::test]
async fn receiving_a_trip_without_an_open_shift_is_rejected(_app: Application) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    let driver_b = active_driver(None).await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let error = handovers::receive(run.trip.id, driver_b.id)
        .await
        .expect_err("receiving without an open shift must fail");

    assert_handover_error(&error, &HandoverError::ShiftRequired);
    assert_eq!(Trip::find_or_fail(run.trip.id).await?.status, TripStatus::Handover);

    Ok(())
}

#[laravel::test]
async fn another_driver_cannot_receive_a_trip_assigned_to_someone_else(_app: Application) -> laravel::Result<()> {
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    let driver_b = active_driver(None).await?;
    let driver_c = active_driver(None).await?;
    let _shift_c = open_shift(&driver_c, None).await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let error = handovers::receive(run.trip.id, driver_c.id)
        .await
        .expect_err("an unassigned driver must not receive a targeted handover");

    assert_handover_error(&error, &HandoverError::NotAssignedReceiver);
    let saved = Trip::find_or_fail(run.trip.id).await?;
    assert_eq!(
        (saved.status, saved.driver_id),
        (TripStatus::Handover, Some(driver_b.id))
    );

    Ok(())
}

#[laravel::test]
async fn recording_the_next_checkpoint_as_the_assigned_receiver_auto_receives_the_trip(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-10-21T10:00:00+07:00"));
    let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
    checkpoints::record(mark(
        run.trip.id,
        run.driver_a.id,
        CheckpointType::LeftPickup,
        Some(run.pickup.id),
        Some(km(1_020)),
        at("2026-10-21T08:20:00+07:00"),
    ))
    .await?;
    let driver_b = active_driver(None).await?;
    handovers::hand_over(HandOver {
        trip_id: run.trip.id,
        km: km(1_040),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let _shift_b = open_shift(&driver_b, None).await?;
    checkpoints::record(mark(
        run.trip.id,
        driver_b.id,
        CheckpointType::ArrivedDelivery,
        Some(run.delivery.id),
        Some(km(1_060)),
        at("2026-10-21T09:30:00+07:00"),
    ))
    .await?;

    assert_eq!(Trip::find_or_fail(run.trip.id).await?.status, TripStatus::Delivering);
    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(run.trip.id))
        .order_by(TripLeg::sequence.asc())
        .get()
        .await?;
    assert_eq!(legs.len(), 2);
    assert_eq!(
        (legs[1].driver_id, legs[1].start_km.clone()),
        (Some(driver_b.id), Some(km(1_040)))
    );

    Ok(())
}

// ---- Cùng lúc ----

#[laravel::test]
async fn two_dispatchers_handing_over_the_same_trip_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
        checkpoints::record(mark(
            run.trip.id,
            run.driver_a.id,
            CheckpointType::LeftPickup,
            Some(run.pickup.id),
            Some(km(1_020)),
            at("2026-10-21T08:20:00+07:00"),
        ))
        .await?;

        let outcome = overlap(
            async || {
                handovers::hand_over(HandOver {
                    trip_id: run.trip.id,
                    km: km(1_040),
                    reason: HandoverReason::ShiftHandover,
                    note: None,
                    receiver_id: None,
                    occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
                    photo_paths: Vec::new(),
                })
                .await
            },
            async || {
                handovers::hand_over(HandOver {
                    trip_id: run.trip.id,
                    km: km(1_045),
                    reason: HandoverReason::ShiftHandover,
                    note: None,
                    receiver_id: None,
                    occurred_at: Some(at("2026-10-21T09:01:00+07:00")),
                    photo_paths: Vec::new(),
                })
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("the second concurrent handover must fail");
        assert!(matches!(
            error.downcast_ref::<HandoverError>(),
            Some(HandoverError::InvalidTripStatus { .. })
        ));
        assert_eq!(
            TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.eq(run.trip.id))
                .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::DriverSwap))
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_drivers_receiving_an_unassigned_handover_at_once_allows_only_one(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
        handovers::hand_over(HandOver {
            trip_id: run.trip.id,
            km: km(1_040),
            reason: HandoverReason::ShiftHandover,
            note: None,
            receiver_id: None,
            occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
            photo_paths: Vec::new(),
        })
        .await?;

        let driver_b = active_driver(None).await?;
        let driver_c = active_driver(None).await?;
        let _shift_b = open_shift(&driver_b, None).await?;
        let _shift_c = open_shift(&driver_c, None).await?;

        let outcome = overlap(
            async || handovers::receive(run.trip.id, driver_b.id).await,
            async || handovers::receive(run.trip.id, driver_c.id).await,
        )
        .await?;

        let error = outcome.expect_err("the second concurrent receive must fail");
        assert!(matches!(
            error.downcast_ref::<HandoverError>(),
            Some(HandoverError::InvalidTripStatus { .. })
        ));
        assert_eq!(
            TripLeg::query()
                .filter(TripLeg::trip_id.eq(run.trip.id))
                .filter(TripLeg::ended_at.is_null())
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn receiving_and_reassigning_the_receiver_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let run = start_cargo_at_pickup(km(1_000), km(1_020)).await?;
        let driver_b = active_driver(None).await?;
        let driver_c = active_driver(None).await?;
        handovers::hand_over(HandOver {
            trip_id: run.trip.id,
            km: km(1_040),
            reason: HandoverReason::ShiftHandover,
            note: None,
            receiver_id: Some(driver_b.id),
            occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
            photo_paths: Vec::new(),
        })
        .await?;
        let _shift_b = open_shift(&driver_b, None).await?;

        let outcome = overlap(
            async || handovers::receive(run.trip.id, driver_b.id).await,
            async || handovers::assign_receiver(run.trip.id, driver_c.id).await,
        )
        .await?;

        let error = outcome.expect_err("reassigning after receive must fail");
        assert!(matches!(
            error.downcast_ref::<HandoverError>(),
            Some(HandoverError::InvalidTripStatus { .. })
        ));
        assert_eq!(Trip::find_or_fail(run.trip.id).await?.driver_id, Some(driver_b.id));

        Ok(())
    })
    .await
}
