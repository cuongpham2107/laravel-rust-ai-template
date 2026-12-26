use app::actions::checkpoints::{self, RecordCheckpoint};
use app::actions::handovers::{self, HandoverError};
use app::actions::shifts::{self, OpenShift, ShiftError};
use app::models::{
    CheckpointType, Driver, DriverShift, Order, RouteStop, ShiftType, ShiftVehicle, StopKind, Trip, TripCheckpoint,
    TripLeg, TripStatus, User, Vehicle, VehicleOwnership,
};
use app::testing::{on_own_database, overlap};
use laravel::db::{self, AssertSqlSafe};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn assert_shift_error(error: &laravel::Error, expected: &ShiftError) {
    let actual = error
        .downcast_ref::<ShiftError>()
        .unwrap_or_else(|| panic!("expected ShiftError, got: {error:?}"));
    assert_eq!(actual, expected);
}

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(app::models::User::factory() { is_active: true }).await?;
    create!(Driver::factory() { user: &user }).await
}

// ---- Mở ca ----

#[laravel::test]
async fn opening_the_first_shift_records_the_start_time(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let started_at = at("2026-10-21T08:15:00+07:00");
    app.travel_to(started_at);

    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    assert_eq!(shift.started_at, started_at);

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_at_half_past_one_in_the_morning_keeps_the_previous_work_date(
    app: Application,
) -> laravel::Result<()> {
    let driver = active_driver().await?;
    app.travel_to(at("2026-10-22T01:30:00+07:00"));

    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::NightHalf,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    assert_eq!(shift.work_date, laravel::time::civil::date(2026, 10, 21));

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_while_one_is_already_open_is_rejected(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let started_at = at("2026-10-21T08:15:00+07:00");
    app.travel_to(started_at);
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    app.travel_to(at("2026-10-21T09:00:00+07:00"));
    let error = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::MorningHalf,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await
    .expect_err("opening a second shift must fail");

    assert_shift_error(&error, &ShiftError::AlreadyOpen { started_at });

    Ok(())
}

// ---- Nhận xe khi mở ca ----

#[laravel::test]
async fn opening_a_shift_without_choosing_a_vehicle_takes_the_assigned_one(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "51C-888.88", odometer_km: km(10_000) }).await?;
    let user = create!(app::models::User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;

    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    let holding = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!((holding.vehicle_id, holding.start_km), (vehicle.id, Some(km(10_000))));

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_can_choose_a_different_vehicle(_app: Application) -> laravel::Result<()> {
    let assigned = create!(Vehicle::factory() { plate_number: "51C-888.88" }).await?;
    let other = create!(Vehicle::factory() { plate_number: "51C-777.77", odometer_km: km(5_000) }).await?;
    let user = create!(app::models::User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &assigned }).await?;

    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(other.id),
        lat: None,
        lng: None,
    })
    .await?;

    let holding = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!((holding.vehicle_id, holding.start_km), (other.id, Some(km(5_000))));

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_without_any_vehicle_still_opens(_app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;

    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    assert_eq!(
        ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

// ---- Trả xe và nhận xe khác giữa ca ----

async fn open_shift_with_vehicle(vehicle: &Vehicle) -> laravel::Result<(Driver, DriverShift)> {
    let driver = active_driver().await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    Ok((driver, shift))
}

#[laravel::test]
async fn swapping_vehicles_mid_shift_keeps_both_vehicle_records(_app: Application) -> laravel::Result<()> {
    let first_vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&first_vehicle).await?;
    // The last km this shift logged for the first vehicle, from a now-finished trip.
    let mut first_vehicle_row = Vehicle::find_or_fail(first_vehicle.id).await?;
    update!(first_vehicle_row {
        odometer_km: km(10_050)
    })
    .await?;
    let second_vehicle = create!(Vehicle::factory() { odometer_km: km(50_000) }).await?;

    shifts::leave_vehicle(shift.id, driver.id, km(10_070)).await?;
    let second = shifts::take_vehicle(shift.id, driver.id, second_vehicle.id).await?;

    let records = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .order_by(ShiftVehicle::id.asc())
        .get()
        .await?;
    assert_eq!(records.len(), 2);
    assert_eq!(
        (records[0].start_km.clone(), records[0].end_km.clone()),
        (Some(km(10_000)), Some(km(10_070)))
    );
    assert_eq!(second.start_km, Some(km(50_000)));

    Ok(())
}

#[laravel::test]
async fn returning_a_vehicle_past_the_last_trip_still_keeps_trip_km_unchanged(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
    let (_driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let mut vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    update!(vehicle_row { start_km: km(10_000) }).await?;

    let driver = DriverShift::find_or_fail(shift.id).await?.driver_id;
    let returned = shifts::leave_vehicle(shift.id, driver, km(10_080)).await?;

    assert_eq!(returned.end_km, Some(km(10_080)));

    Ok(())
}

#[laravel::test]
async fn returning_a_vehicle_below_the_odometer_is_rejected(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;

    let error = shifts::leave_vehicle(shift.id, driver.id, km(10_049))
        .await
        .expect_err("returning below the odometer must fail");

    assert_shift_error(
        &error,
        &ShiftError::KmBelowOdometer {
            entered: km(10_049),
            odometer: km(10_050),
        },
    );
    assert!(
        ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .filter(ShiftVehicle::ended_at.is_null())
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn returning_a_vehicle_past_the_limit_is_rejected_but_the_limit_itself_is_accepted(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;

    let error = shifts::leave_vehicle(shift.id, driver.id, km(10_651))
        .await
        .expect_err("returning past the limit must fail");
    assert_shift_error(
        &error,
        &ShiftError::KmExceedsLimit {
            entered: km(10_651),
            max_allowed: km(10_650),
        },
    );

    let returned = shifts::leave_vehicle(shift.id, driver.id, km(10_650)).await?;
    assert_eq!(returned.end_km, Some(km(10_650)));

    Ok(())
}

#[laravel::test]
async fn returning_a_vehicle_with_an_unfinished_trip_is_rejected(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345", odometer_km: km(1_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: laravel::now(),
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await?;

    let error = shifts::leave_vehicle(shift.id, driver.id, km(1_050))
        .await
        .expect_err("returning a vehicle mid-trip must fail");

    assert!(matches!(
        error.downcast_ref::<ShiftError>(),
        Some(ShiftError::HasUnfinishedTrip { .. })
    ));
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Started);
    assert!(
        ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .filter(ShiftVehicle::ended_at.is_null())
            .exists()
            .await?
    );

    Ok(())
}

// ---- Kết thúc ca ----

#[laravel::test]
async fn ending_a_shift_normally_returns_the_vehicle_at_the_given_km(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(20_090) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let mut vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    update!(vehicle_row { start_km: km(20_000) }).await?;
    create!(TripLeg::factory() {
        trip: Trip::factory().delivered(),
        driver: &driver,
        shift_id: shift.id,
        start_km: km(20_000),
        end_km: km(20_090),
        ended_at: laravel::now(),
    })
    .await?;

    let ended = shifts::end(driver.id, Some(km(20_090)), None, None).await?;

    assert!(ended.ended_at.is_some());
    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(20_090)));

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_with_a_running_trip_is_rejected_and_names_the_trip(_app: Application) -> laravel::Result<()> {
    let user = create!(app::models::User::factory() { name: "Anh A", is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: laravel::now(),
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await?;

    let error = shifts::end(driver.id, Some(km(10)), None, None)
        .await
        .expect_err("ending with a running trip must fail");

    assert_shift_error(
        &error,
        &ShiftError::HasUnfinishedTrip {
            vehicle_plate: "29C-12345".to_owned(),
            order_code: "ASG-100".to_owned(),
            driver_name: "Anh A".to_owned(),
        },
    );
    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_with_a_delivered_but_uncompleted_trip_is_rejected(_app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = Vehicle::factory().create().await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    let trip = create!(Trip::factory().delivered() { vehicle: &vehicle, driver: &driver }).await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await?;

    let error = shifts::end(driver.id, Some(km(10)), None, None)
        .await
        .expect_err("ending while a trip is only delivered must fail");

    assert!(matches!(
        error.downcast_ref::<ShiftError>(),
        Some(ShiftError::HasUnfinishedTrip { .. })
    ));

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_without_the_final_km_is_rejected(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(20_090) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    create!(TripLeg::factory() {
        trip: Trip::factory().delivered(),
        driver: &driver,
        shift_id: shift.id,
        end_km: km(20_090),
        ended_at: laravel::now(),
    })
    .await?;

    let error = shifts::end(driver.id, None, None, None)
        .await
        .expect_err("ending without a final km must fail");

    assert_shift_error(&error, &ShiftError::MissingEndKm);
    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_that_only_has_a_pending_trip_needs_no_km(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    create!(Trip::factory() { vehicle: &vehicle, driver: &driver }).await?;

    let ended = shifts::end(driver.id, None, None, None).await?;

    assert!(ended.ended_at.is_some());
    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(1_000)));

    Ok(())
}

#[laravel::test]
async fn ending_an_already_ended_shift_is_idempotent(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-10-21T08:15:00+07:00"));
    let driver = active_driver().await?;
    shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;
    let first_end = at("2026-10-21T17:00:00+07:00");
    let ended = {
        let mut shift = DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver.id))
            .first_or_fail()
            .await?;
        update!(shift { ended_at: first_end }).await?;
        shift
    };

    let result = shifts::end(driver.id, None, None, None).await?;

    assert_eq!(result.id, ended.id);
    assert_eq!(result.ended_at, Some(first_end));

    Ok(())
}

#[laravel::test]
async fn a_driver_with_no_shift_at_all_cannot_end_one(_app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;

    let error = shifts::end(driver.id, None, None, None)
        .await
        .expect_err("ending a never-opened shift must fail");

    assert_shift_error(&error, &ShiftError::NoShiftFound);

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_only_ever_touches_its_own_driver(_app: Application) -> laravel::Result<()> {
    let driver_a = active_driver().await?;
    let driver_b = active_driver().await?;
    let shift_a = shifts::open(OpenShift {
        driver_id: driver_a.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;

    let error = shifts::end(driver_b.id, None, None, None)
        .await
        .expect_err("a driver with no shift of their own cannot end one");

    assert_shift_error(&error, &ShiftError::NoShiftFound);
    assert!(DriverShift::find_or_fail(shift_a.id).await?.ended_at.is_none());

    Ok(())
}

// ---- Hạn tự kết thúc ca ----

#[laravel::test]
fn half_shift_deadline_is_8pm_the_same_work_day() {
    let deadline = shifts::deadline_for(ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00"));
    assert_eq!(deadline, at("2026-10-21T20:00:00+07:00"));
}

#[laravel::test]
fn full_shift_deadline_is_8am_the_next_work_day() {
    let deadline = shifts::deadline_for(ShiftType::Full, at("2026-10-21T08:15:00+07:00"));
    assert_eq!(deadline, at("2026-10-22T08:00:00+07:00"));
}

#[laravel::test]
fn night_half_shift_starting_in_the_evening_deadline_is_8am_the_next_day() {
    let deadline = shifts::deadline_for(ShiftType::NightHalf, at("2026-10-21T20:30:00+07:00"));
    assert_eq!(deadline, at("2026-10-22T08:00:00+07:00"));
}

#[laravel::test]
fn night_half_shift_starting_after_midnight_deadline_is_8am_the_same_calendar_day() {
    let deadline = shifts::deadline_for(ShiftType::NightHalf, at("2026-10-22T01:30:00+07:00"));
    assert_eq!(deadline, at("2026-10-22T08:00:00+07:00"));
}

#[laravel::test]
fn clocking_in_within_two_hours_early_still_uses_the_same_work_date() {
    let full_deadline = shifts::deadline_for(ShiftType::Full, at("2026-10-27T07:30:00+07:00"));
    let half_deadline = shifts::deadline_for(ShiftType::MorningHalf, at("2026-10-27T07:40:00+07:00"));

    assert_eq!(full_deadline, at("2026-10-28T08:00:00+07:00"));
    assert_eq!(half_deadline, at("2026-10-27T20:00:00+07:00"));
}

#[laravel::test]
fn night_half_shift_too_close_to_its_deadline_pushes_back_a_full_day() {
    let deadline = shifts::deadline_for(ShiftType::NightHalf, at("2026-10-22T05:00:00+07:00"));
    assert_eq!(deadline, at("2026-10-23T08:00:00+07:00"));
}

#[laravel::test]
fn morning_half_shift_starting_after_its_own_deadline_pushes_back_twelve_hours() {
    let deadline = shifts::deadline_for(ShiftType::MorningHalf, at("2026-10-21T20:30:00+07:00"));
    assert_eq!(deadline, at("2026-10-22T08:00:00+07:00"));
}

// ---- Tự kết thúc ca đến hạn ----

async fn open_shift_at(driver_id: u64, shift_type: ShiftType, started_at: Timestamp) -> laravel::Result<DriverShift> {
    create!(DriverShift {
        driver_id: driver_id,
        shift_type: shift_type,
        started_at: started_at
    })
    .await
}

#[laravel::test]
async fn auto_ending_right_at_the_deadline_uses_the_deadline_time(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    app.travel_to(at("2026-10-21T20:00:00+07:00"));

    let summary = shifts::auto_end_due().await?;

    assert_eq!(summary.ended, 1);
    assert_eq!(
        DriverShift::find_or_fail(shift.id).await?.ended_at,
        Some(at("2026-10-21T20:00:00+07:00"))
    );

    Ok(())
}

#[laravel::test]
async fn a_late_run_after_midnight_still_ends_the_shift_at_its_deadline(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    app.travel_to(at("2026-10-22T01:30:00+07:00"));

    shifts::auto_end_due().await?;

    assert_eq!(
        DriverShift::find_or_fail(shift.id).await?.ended_at,
        Some(at("2026-10-21T20:00:00+07:00"))
    );

    Ok(())
}

#[laravel::test]
async fn a_full_shift_not_yet_due_at_half_past_midnight_stays_open(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let shift = open_shift_at(driver.id, ShiftType::Full, at("2026-10-21T08:15:00+07:00")).await?;
    app.travel_to(at("2026-10-22T00:30:00+07:00"));

    let summary = shifts::auto_end_due().await?;

    assert_eq!(summary.ended, 0);
    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_last_activity_after_the_deadline_sets_the_end_time(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    create!(ShiftVehicle::factory() {
        shift_id: shift.id,
        vehicle: &vehicle,
        start_km: km(1_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: Trip::factory().delivered(),
        driver: &driver,
        shift_id: shift.id,
        start_km: km(1_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
        end_km: km(1_010),
        ended_at: at("2026-10-21T20:12:00+07:00"),
    })
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    shifts::auto_end_due().await?;

    assert_eq!(
        DriverShift::find_or_fail(shift.id).await?.ended_at,
        Some(at("2026-10-21T20:12:00+07:00"))
    );

    Ok(())
}

#[laravel::test]
async fn a_shift_with_an_unfinished_trip_past_its_deadline_stays_open(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = Vehicle::factory().create().await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    let summary = shifts::auto_end_due().await?;

    assert_eq!(summary.skipped_unfinished, 1);
    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivering);

    Ok(())
}

#[laravel::test]
async fn a_shift_with_a_delivered_but_uncompleted_trip_past_its_deadline_stays_open(
    app: Application,
) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = Vehicle::factory().create().await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    let trip = create!(Trip::factory().delivered() { vehicle: &vehicle, driver: &driver }).await?;
    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    shifts::auto_end_due().await?;

    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_shift_whose_only_trip_was_already_handed_over_is_not_blocked(app: Application) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = Vehicle::factory().create().await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    let trip = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Handover,
        started_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(50),
        started_at: at("2026-10-21T09:00:00+07:00"),
        end_km: km(100),
        ended_at: at("2026-10-21T10:00:00+07:00"),
    })
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    let summary = shifts::auto_end_due().await?;

    assert_eq!(summary.ended, 1);
    assert_eq!(
        DriverShift::find_or_fail(shift.id).await?.ended_at,
        Some(at("2026-10-21T20:00:00+07:00"))
    );

    Ok(())
}

#[laravel::test]
async fn one_shifts_failure_does_not_block_another(app: Application) -> laravel::Result<()> {
    let broken_driver = active_driver().await?;
    let ok_driver = active_driver().await?;
    let broken_shift = open_shift_at(
        broken_driver.id,
        ShiftType::MorningHalf,
        at("2026-10-21T08:30:00+07:00"),
    )
    .await?;
    let ok_shift = open_shift_at(ok_driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    // Simulate a save failure for exactly the first shift with a temporary trigger; it rolls back
    // with the test's own transaction, so the other shift's auto-end must still succeed.
    let create_function = format!(
        "CREATE OR REPLACE FUNCTION fail_for_one_shift() RETURNS trigger AS $$
         BEGIN
             IF NEW.id = {} THEN
                 RAISE EXCEPTION 'simulated failure';
             END IF;
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql",
        broken_shift.id
    );
    db::default_connection()?
        .query(AssertSqlSafe(create_function))
        .statement()
        .await?;
    db::query!(
        "CREATE TRIGGER fail_for_one_shift BEFORE UPDATE ON driver_shifts FOR EACH ROW EXECUTE FUNCTION fail_for_one_shift()"
    )
    .statement()
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    let summary = shifts::auto_end_due().await?;

    assert_eq!(summary.failed, 1);
    assert_eq!(summary.ended, 1);
    assert!(DriverShift::find_or_fail(ok_shift.id).await?.ended_at.is_some());
    assert!(DriverShift::find_or_fail(broken_shift.id).await?.ended_at.is_none());

    Ok(())
}

// ---- Km trả xe khi hệ thống tự kết thúc ca ----

#[laravel::test]
async fn auto_ending_a_shift_with_a_completed_trip_returns_the_vehicle_at_the_last_logged_km(
    app: Application,
) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(1_080) }).await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    create!(ShiftVehicle::factory() {
        shift_id: shift.id,
        vehicle: &vehicle,
        start_km: km(1_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
    })
    .await?;
    let trip = create!(Trip::factory().delivered() { vehicle: &vehicle }).await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(1_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
        end_km: km(1_080),
        ended_at: at("2026-10-21T10:00:00+07:00"),
    })
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    shifts::auto_end_due().await?;

    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(1_080)));

    Ok(())
}

#[laravel::test]
async fn auto_ending_a_shift_that_never_logged_km_does_not_take_another_drivers_mileage(
    app: Application,
) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(1_200) }).await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    create!(ShiftVehicle::factory() {
        shift_id: shift.id,
        vehicle: &vehicle,
        start_km: km(1_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
    })
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    shifts::auto_end_due().await?;

    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(1_000)));
    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(1_200)));

    Ok(())
}

#[laravel::test]
async fn auto_ending_a_shift_that_already_returned_both_vehicles_changes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let driver = active_driver().await?;
    let first_vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
    let second_vehicle = create!(Vehicle::factory() { odometer_km: km(60) }).await?;
    let shift = open_shift_at(driver.id, ShiftType::MorningHalf, at("2026-10-21T08:30:00+07:00")).await?;
    create!(ShiftVehicle::factory() {
        shift_id: shift.id,
        vehicle: &first_vehicle,
        start_km: km(10_000),
        started_at: at("2026-10-21T08:30:00+07:00"),
        end_km: km(10_050),
        ended_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;
    create!(ShiftVehicle::factory() {
        shift_id: shift.id,
        vehicle: &second_vehicle,
        start_km: km(0),
        started_at: at("2026-10-21T09:00:00+07:00"),
        end_km: km(60),
        ended_at: at("2026-10-21T09:30:00+07:00"),
    })
    .await?;
    app.travel_to(at("2026-10-21T20:30:00+07:00"));

    shifts::auto_end_due().await?;

    assert_eq!(
        Vehicle::find_or_fail(first_vehicle.id).await?.odometer_km,
        Some(km(10_050))
    );
    assert_eq!(
        Vehicle::find_or_fail(second_vehicle.id).await?.odometer_km,
        Some(km(60))
    );

    Ok(())
}

// ---- Cùng lúc ----

#[laravel::test]
async fn opening_a_shift_twice_at_once_opens_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let driver = Driver::factory().create().await?;

        let outcome = overlap(
            async || {
                shifts::open(OpenShift {
                    driver_id: driver.id,
                    shift_type: ShiftType::Full,
                    vehicle_id: None,
                    lat: None,
                    lng: None,
                })
                .await
            },
            async || {
                shifts::open(OpenShift {
                    driver_id: driver.id,
                    shift_type: ShiftType::MorningHalf,
                    vehicle_id: None,
                    lat: None,
                    lng: None,
                })
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("the second concurrent open must fail");
        assert!(matches!(
            error.downcast_ref::<ShiftError>(),
            Some(ShiftError::AlreadyOpen { .. })
        ));
        assert_eq!(
            DriverShift::query()
                .filter(DriverShift::driver_id.eq(driver.id))
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn returning_a_vehicle_while_a_trip_starts_at_once_rejects_the_return_if_the_trip_wins(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let vehicle = create!(Vehicle::factory() { odometer_km: km(1_000) }).await?;
        let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
        let trip = create!(Trip::factory() { vehicle: &vehicle, driver: &driver }).await?;

        let outcome = overlap(
            // Simulates `checkpoints::record` starting a trip: lock the shift, then open a leg.
            async || {
                db::transaction(async |_| {
                    DriverShift::query().lock_for_update().find_or_fail(shift.id).await?;
                    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await
                })
                .await
            },
            async || shifts::leave_vehicle(shift.id, driver.id, km(1_050)).await,
        )
        .await?;

        let error = outcome.expect_err("returning a vehicle while a trip starts must fail");
        assert!(matches!(
            error.downcast_ref::<ShiftError>(),
            Some(ShiftError::HasUnfinishedTrip { .. })
        ));
        assert!(
            ShiftVehicle::query()
                .filter(ShiftVehicle::shift_id.eq(shift.id))
                .filter(ShiftVehicle::ended_at.is_null())
                .exists()
                .await?
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn auto_ending_while_a_trip_starts_at_once_leaves_the_shift_open(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let driver = Driver::factory().create().await?;
        let vehicle = Vehicle::factory().create().await?;
        // Started long enough ago (relative to real time) that its deadline has already passed.
        let long_ago = laravel::now()
            .checked_sub(2.days())
            .expect("valid timestamp")
            .timestamp();
        let shift = open_shift_at(driver.id, ShiftType::MorningHalf, long_ago).await?;
        let trip = create!(Trip::factory() { vehicle: &vehicle, driver: &driver }).await?;

        let outcome = overlap(
            async || {
                db::transaction(async |_| {
                    DriverShift::query().lock_for_update().find_or_fail(shift.id).await?;
                    create!(TripLeg::factory() { trip: &trip, driver: &driver, shift_id: shift.id }).await
                })
                .await
            },
            async || shifts::auto_end_due().await,
        )
        .await?;

        outcome?;
        assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());

        Ok(())
    })
    .await
}

// ---- Bắt đầu chuyến thì ca nhận luôn xe của chuyến ----

#[laravel::test]
async fn starting_a_trip_on_a_second_vehicle_returns_the_first_at_its_last_logged_km(
    _app: Application,
) -> laravel::Result<()> {
    let first_vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
    let second_vehicle = create!(Vehicle::factory() { odometer_km: km(50_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&first_vehicle).await?;
    let mut first_holding = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    update!(first_holding { start_km: km(10_000) }).await?;

    let first_trip = create!(Trip::factory().delivered() {
        vehicle: &first_vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-21T08:00:00+07:00"),
        delivered_at: at("2026-10-21T08:45:00+07:00"),
        completed_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &first_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(10_000),
        end_km: km(10_050),
        started_at: at("2026-10-21T08:00:00+07:00"),
        ended_at: at("2026-10-21T09:00:00+07:00"),
    })
    .await?;

    let order = Order::factory().create().await?;
    let second_trip = create!(Trip::factory() { order: &order, vehicle: &second_vehicle, driver: &driver }).await?;

    checkpoints::record(RecordCheckpoint {
        trip_id: second_trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Started,
        stop_id: None,
        km_reading: Some(km(50_000)),
        occurred_at: Some(at("2026-10-21T10:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;

    let records = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .order_by(ShiftVehicle::id.asc())
        .get()
        .await?;
    assert_eq!(records.len(), 2);
    assert_eq!(
        (records[0].vehicle_id, records[0].end_km.clone()),
        (first_vehicle.id, Some(km(10_050)))
    );
    assert_eq!(
        (records[1].vehicle_id, records[1].start_km.clone()),
        (second_vehicle.id, Some(km(50_000)))
    );

    Ok(())
}

#[laravel::test]
async fn starting_a_cargo_trip_on_a_second_vehicle_while_running_an_empty_trip_on_the_first_is_rejected(
    _app: Application,
) -> laravel::Result<()> {
    let first_vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let second_vehicle = create!(Vehicle::factory() { odometer_km: km(50_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&first_vehicle).await?;

    let empty_trip = create!(Trip::factory().empty_run() {
        vehicle: &first_vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &empty_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(10_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let order = Order::factory().create().await?;
    let cargo_trip = create!(Trip::factory() { order: &order, vehicle: &second_vehicle, driver: &driver }).await?;

    let error = checkpoints::record(RecordCheckpoint {
        trip_id: cargo_trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Started,
        stop_id: None,
        km_reading: Some(km(50_000)),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await
    .expect_err("starting a cargo trip while running an empty trip on the first vehicle must fail");

    assert!(matches!(
        error.downcast_ref::<ShiftError>(),
        Some(ShiftError::HasUnfinishedTrip { .. })
    ));
    assert_eq!(Trip::find_or_fail(cargo_trip.id).await?.status, TripStatus::Pending);

    Ok(())
}

// ---- Điều hành kết thúc ca hộ ----

#[laravel::test]
async fn ending_a_shift_on_behalf_hands_over_an_in_progress_trip_at_the_entered_km(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let _delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(1_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;

    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Started,
        stop_id: None,
        km_reading: Some(km(1_000)),
        occurred_at: Some(at("2026-10-21T08:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::ArrivedPickup,
        stop_id: Some(pickup.id),
        km_reading: Some(km(1_020)),
        occurred_at: Some(at("2026-10-21T08:15:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::LeftPickup,
        stop_id: Some(pickup.id),
        km_reading: Some(km(1_020)),
        occurred_at: Some(at("2026-10-21T08:30:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    let ended = shifts::end_on_behalf(shift.id, km(1_040), &dispatcher).await?;

    assert!(ended.ended_at.is_some());
    let updated_trip = Trip::find_or_fail(trip.id).await?;
    assert_eq!(updated_trip.status, TripStatus::Handover);
    assert!(updated_trip.driver_id.is_none());

    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(
        (leg.start_km, leg.end_km, leg.loaded_km),
        (Some(km(1_000)), Some(km(1_040)), km(20))
    );
    assert_eq!(leg.total_km, km(40));

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_on_behalf_completes_a_delivered_trip_at_the_entered_km(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(1_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;

    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Started,
        stop_id: None,
        km_reading: Some(km(1_000)),
        occurred_at: Some(at("2026-10-21T08:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::ArrivedPickup,
        stop_id: Some(pickup.id),
        km_reading: Some(km(1_010)),
        occurred_at: Some(at("2026-10-21T08:10:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::LeftPickup,
        stop_id: Some(pickup.id),
        km_reading: Some(km(1_010)),
        occurred_at: Some(at("2026-10-21T08:20:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Completed,
        stop_id: Some(delivery.id),
        km_reading: Some(km(1_090)),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    let ended = shifts::end_on_behalf(shift.id, km(1_100), &dispatcher).await?;

    assert!(ended.ended_at.is_some());
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Completed);
    let vehicle_row = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle_row.end_km, Some(km(1_100)));

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_on_behalf_with_an_invalid_km_leaves_shift_and_trip_unchanged(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(1_000) }).await?;
    let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver }).await?;

    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::Started,
        stop_id: None,
        km_reading: Some(km(1_000)),
        occurred_at: Some(at("2026-10-21T08:00:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;
    checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: CheckpointType::LeftPickup,
        stop_id: Some(pickup.id),
        km_reading: Some(km(1_020)),
        occurred_at: Some(at("2026-10-21T08:20:00+07:00")),
        voice_note: None,
        photo_paths: Vec::new(),
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    let error = shifts::end_on_behalf(shift.id, km(1_010), &dispatcher)
        .await
        .expect_err("ending on behalf below latest km must fail");

    assert!(matches!(
        error.downcast_ref::<handovers::HandoverError>(),
        Some(handovers::HandoverError::KmBelowBaseline { .. })
    ));
    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_none());
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivering);

    Ok(())
}

// ---- Cùng lúc (bổ sung) ----

#[laravel::test]
async fn ending_a_shift_and_receiving_a_trip_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let order = Order::factory().create().await?;
        let vehicle =
            create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(1_000) }).await?;
        let (driver_a, shift_a) = open_shift_with_vehicle(&vehicle).await?;
        let (driver_b, shift_b) = {
            let driver = active_driver().await?;
            let shift = shifts::open(OpenShift {
                driver_id: driver.id,
                shift_type: ShiftType::Full,
                vehicle_id: None,
                lat: None,
                lng: None,
            })
            .await?;
            (driver, shift)
        };
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            driver: &driver_b,
            status: TripStatus::Handover,
            started_at: at("2026-10-21T08:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            sequence: 1_i16,
            driver: &driver_a,
            shift_id: shift_a.id,
            start_km: km(1_000),
            end_km: km(1_040),
            started_at: at("2026-10-21T08:00:00+07:00"),
            ended_at: at("2026-10-21T09:00:00+07:00"),
        })
        .await?;
        create!(TripCheckpoint::factory() {
            trip: &trip,
            checkpoint_type: CheckpointType::Started,
            km_reading: km(1_000),
            occurred_at: at("2026-10-21T08:00:00+07:00"),
        })
        .await?;

        let outcome = overlap(
            async || shifts::end(driver_b.id, None, None, None).await,
            async || handovers::receive(trip.id, driver_b.id).await,
        )
        .await?;

        let error = outcome.expect_err("receiving after shift end must fail");
        assert!(matches!(
            error.downcast_ref::<HandoverError>(),
            Some(HandoverError::ShiftRequired)
        ));
        assert!(DriverShift::find_or_fail(shift_b.id).await?.ended_at.is_some());
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Handover);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn driver_and_dispatcher_ending_the_same_shift_at_once_ends_it_once(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let vehicle = create!(Vehicle::factory() { odometer_km: km(10_050) }).await?;
        let (driver, shift) = open_shift_with_vehicle(&vehicle).await?;
        let dispatcher = User::factory().create().await?;

        let outcome = overlap(
            async || shifts::end(driver.id, Some(km(10_080)), None, None).await,
            async || shifts::end_on_behalf(shift.id, km(10_090), &dispatcher).await,
        )
        .await?;

        let second = outcome?;
        assert!(second.ended_at.is_some());
        let vehicle_row = ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .first_or_fail()
            .await?;
        assert_eq!(vehicle_row.end_km, Some(km(10_080)));
        assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(10_080)));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn auto_ending_and_driver_ending_a_shift_at_once_keeps_the_drivers_end_time_and_km(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let driver = active_driver().await?;
        let vehicle = create!(Vehicle::factory() { odometer_km: km(1_050) }).await?;
        let long_ago = laravel::now()
            .checked_sub(2.days())
            .expect("valid timestamp")
            .timestamp();
        let deadline = shifts::deadline_for(ShiftType::MorningHalf, long_ago);
        let shift = open_shift_at(driver.id, ShiftType::MorningHalf, long_ago).await?;
        create!(ShiftVehicle::factory() {
            shift_id: shift.id,
            vehicle: &vehicle,
            start_km: km(1_000),
            started_at: long_ago,
        })
        .await?;
        let trip = create!(Trip::factory().empty_run() {
            vehicle: &vehicle,
            driver: &driver,
            status: TripStatus::Completed,
            started_at: long_ago,
            completed_at: long_ago,
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: &driver,
            shift_id: shift.id,
            start_km: km(1_000),
            end_km: km(1_050),
            started_at: long_ago,
            ended_at: long_ago,
        })
        .await?;

        let outcome = overlap(
            async || shifts::end(driver.id, Some(km(1_080)), None, None).await,
            async || shifts::auto_end_due().await,
        )
        .await?;

        outcome?;
        let saved_shift = DriverShift::find_or_fail(shift.id).await?;
        assert!(saved_shift.ended_at.is_some_and(|ended_at| ended_at > deadline));
        let vehicle_row = ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .first_or_fail()
            .await?;
        assert_eq!(vehicle_row.end_km, Some(km(1_080)));
        assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(1_080)));

        Ok(())
    })
    .await
}
