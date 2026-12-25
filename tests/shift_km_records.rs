use app::models::{
    Driver, DriverShift, KmReportStatus, OvertimeRegistration, ShiftType, ShiftVehicle, Trip, TripKmReport, TripLeg,
};
use app::testing::{on_own_database, race, rejected_by};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

fn km(reading: i64) -> Decimal {
    Decimal::from(reading)
}

#[laravel::test]
async fn a_driver_has_one_open_shift(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    create!(DriverShift::factory() { driver: &driver, started_at: at("2026-12-01T06:00:00+07:00") }).await?;

    let constraint = rejected_by(create!(DriverShift::factory() { driver: &driver })).await;

    assert_eq!(constraint, "driver_shifts_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_twice_at_once_makes_one_shift(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let driver = Driver::factory().create().await?;
        race(
            async || create!(DriverShift::factory() { driver: &driver }).await,
            async || create!(DriverShift::factory() { driver: &driver }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "driver_shifts_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn a_shift_does_not_end_before_it_starts(_app: Application) -> laravel::Result<()> {
    let mut shift = create!(DriverShift::factory() { started_at: at("2026-12-01T06:00:00+07:00") }).await?;

    let constraint = rejected_by(update!(shift {
        ended_at: at("2026-12-01T05:00:00+07:00")
    }))
    .await;

    assert_eq!(constraint, "driver_shifts_ended_at_check");

    Ok(())
}

#[laravel::test]
async fn a_work_date_changes_at_six_in_vietnam(_app: Application) -> laravel::Result<()> {
    for (started_at, work_date) in [
        ("2026-12-02T05:59:00+07:00", date(2026, 12, 1)),
        ("2026-12-02T06:00:00+07:00", date(2026, 12, 2)),
        ("2026-12-01T01:00:00+07:00", date(2026, 11, 30)),
    ] {
        let shift = create!(DriverShift::factory() { started_at: at(started_at) }).await?;

        assert_eq!(shift.work_date, work_date, "a shift that starts at {started_at}");
    }

    Ok(())
}

#[laravel::test]
async fn a_shift_does_not_end_during_a_trip(_app: Application) -> laravel::Result<()> {
    let mut shift = DriverShift::factory().create().await?;
    create!(TripLeg::factory() { shift: &shift, driver_id: shift.driver_id }).await?;

    let constraint = rejected_by(update!(shift {
        ended_at: laravel::now()
    }))
    .await;

    assert_eq!(constraint, "driver_shifts_open_leg_check");
    assert_eq!(DriverShift::find_or_fail(shift.id).await?.ended_at, None);

    Ok(())
}

#[laravel::test]
async fn a_shift_ends_after_a_handover(_app: Application) -> laravel::Result<()> {
    let mut shift = DriverShift::factory().create().await?;
    let mut leg = create!(TripLeg::factory() { shift: &shift, driver_id: shift.driver_id }).await?;
    update!(leg {
        end_km: km(1_040),
        ended_at: laravel::now()
    })
    .await?;

    update!(shift {
        ended_at: laravel::now()
    })
    .await?;

    assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_ended_shift_takes_no_running_leg(_app: Application) -> laravel::Result<()> {
    let shift = DriverShift::factory().ended().create().await?;

    let constraint = rejected_by(create!(TripLeg::factory() { shift: &shift, driver_id: shift.driver_id })).await;

    assert_eq!(constraint, "trip_legs_shift_open_check");

    Ok(())
}

#[laravel::test]
async fn ending_a_shift_while_taking_a_trip_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let shift = DriverShift::factory().create().await?;
        let trip = Trip::factory().create().await?;
        let mut ending = shift.clone();
        race(
            async || create!(TripLeg::factory() { trip: &trip, shift: &shift, driver_id: shift.driver_id }).await,
            async || {
                update!(ending {
                    ended_at: laravel::now()
                })
                .await
            },
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "driver_shifts_open_leg_check");

    Ok(())
}

#[laravel::test]
async fn taking_a_trip_while_ending_a_shift_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let shift = DriverShift::factory().create().await?;
        let trip = Trip::factory().create().await?;
        let mut ending = shift.clone();
        race(
            async || {
                update!(ending {
                    ended_at: laravel::now()
                })
                .await
            },
            async || create!(TripLeg::factory() { trip: &trip, shift: &shift, driver_id: shift.driver_id }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "trip_legs_shift_open_check");

    Ok(())
}

#[laravel::test]
async fn a_shift_holds_one_vehicle_at_a_time(_app: Application) -> laravel::Result<()> {
    let shift = DriverShift::factory().create().await?;
    let mut first = create!(ShiftVehicle::factory() { shift: &shift }).await?;

    let constraint = rejected_by(create!(ShiftVehicle::factory() { shift: &shift })).await;
    update!(first {
        end_km: km(1_100),
        ended_at: laravel::now()
    })
    .await?;
    create!(ShiftVehicle::factory() { shift: &shift }).await?;

    assert_eq!(constraint, "shift_vehicles_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn a_vehicle_is_not_returned_with_fewer_km(_app: Application) -> laravel::Result<()> {
    let mut vehicle = create!(ShiftVehicle::factory() { start_km: km(1_000) }).await?;

    let constraint = rejected_by(update!(vehicle {
        end_km: km(990),
        ended_at: laravel::now()
    }))
    .await;

    assert_eq!(constraint, "shift_vehicles_end_km_check");

    Ok(())
}

#[laravel::test]
async fn a_leg_belongs_to_its_own_drivers_shift(_app: Application) -> laravel::Result<()> {
    let a = Driver::factory().create().await?;
    let shift_of_b = DriverShift::factory().create().await?;

    let other_driver = rejected_by(create!(TripLeg::factory() { driver: &a, shift: &shift_of_b })).await;
    let no_driver = rejected_by(create!(TripLeg::factory() { driver_id: None, shift: &shift_of_b })).await;

    assert_eq!(other_driver, "trip_legs_shift_id_driver_id_foreign");
    assert_eq!(no_driver, "trip_legs_shift_driver_check");

    Ok(())
}

#[laravel::test]
async fn a_trip_has_one_running_leg(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    create!(TripLeg::factory() { trip: &trip, sequence: 1 }).await?;

    let constraint = rejected_by(create!(TripLeg::factory() { trip: &trip, sequence: 2 })).await;

    assert_eq!(constraint, "trip_legs_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn a_trips_legs_have_their_own_sequence(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    create!(TripLeg::factory() { trip: &trip, sequence: 1, end_km: km(1_040), ended_at: laravel::now() }).await?;

    let constraint = rejected_by(create!(TripLeg::factory() { trip: &trip, sequence: 1 })).await;

    assert_eq!(constraint, "trip_legs_trip_id_sequence_unique");

    Ok(())
}

#[laravel::test]
async fn two_drivers_share_the_km_of_a_trip(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;

    let a = create!(TripLeg::factory() {
        trip: &trip,
        sequence: 1,
        start_km: km(1_000),
        end_km: km(1_040),
        loaded_km: km(20),
        ended_at: laravel::now(),
    })
    .await?;
    let b = create!(TripLeg::factory() {
        trip: &trip,
        sequence: 2,
        start_km: km(1_040),
        end_km: km(1_100),
        loaded_km: km(50),
        ended_at: laravel::now(),
    })
    .await?;

    assert_eq!((a.total_km, a.empty_km), (km(40), km(20)));
    assert_eq!((b.total_km, b.empty_km), (km(60), km(10)));

    Ok(())
}

#[laravel::test]
async fn a_leg_never_runs_backwards(_app: Application) {
    let constraint = rejected_by(create!(TripLeg::factory() { start_km: km(1_100), end_km: km(1_040) })).await;

    assert_eq!(constraint, "trip_legs_end_km_check");
}

#[laravel::test]
async fn loaded_km_stay_within_the_leg(_app: Application) {
    for loaded_km in [50, -1] {
        let constraint = rejected_by(create!(TripLeg::factory() {
            start_km: km(1_000),
            end_km: km(1_040),
            loaded_km: km(loaded_km),
        }))
        .await;

        assert_eq!(constraint, "trip_legs_loaded_km_check", "{loaded_km} loaded km");
    }
}

#[laravel::test]
async fn a_running_leg_counts_no_km_yet(_app: Application) -> laravel::Result<()> {
    let leg = create!(TripLeg::factory() { start_km: km(1_000) }).await?;

    assert_eq!((leg.total_km, leg.empty_km), (km(0), km(0)));

    Ok(())
}

#[laravel::test]
async fn a_trip_has_one_pending_km_report(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    create!(TripKmReport::factory() { trip: &trip }).await?;

    let constraint = rejected_by(create!(TripKmReport::factory() { trip: &trip })).await;

    assert_eq!(constraint, "trip_km_reports_one_pending_unique");

    Ok(())
}

#[laravel::test]
async fn a_trip_takes_a_new_km_report_after_the_last_is_settled(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    for status in [KmReportStatus::Resolved, KmReportStatus::Rejected] {
        create!(TripKmReport::factory() { trip: &trip, status: status }).await?;
    }

    let report = create!(TripKmReport::factory() { trip: &trip }).await?;

    assert_eq!(report.status, KmReportStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn a_driver_registers_for_overtime_once(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let overtime_date = date(2026, 12, 5);
    create!(OvertimeRegistration::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        overtime_date: overtime_date,
    })
    .await?;

    let constraint = rejected_by(create!(OvertimeRegistration::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        overtime_date: overtime_date,
    }))
    .await;

    assert_eq!(constraint, "overtime_registrations_once_unique");

    Ok(())
}

#[laravel::test]
async fn a_shift_with_a_leg_stays(_app: Application) -> laravel::Result<()> {
    let shift = DriverShift::factory().create().await?;
    let leg = create!(TripLeg::factory() {
        shift: &shift,
        driver_id: shift.driver_id,
        end_km: km(1_040),
        ended_at: laravel::now(),
    })
    .await?;

    let constraint = rejected_by(shift.delete()).await;

    assert_eq!(constraint, "trip_legs_shift_id_driver_id_foreign");
    assert_eq!(TripLeg::find_or_fail(leg.id).await?.total_km, km(40));

    Ok(())
}

#[laravel::test]
async fn a_driver_with_a_shift_stays(_app: Application) -> laravel::Result<()> {
    let shift = DriverShift::factory().create().await?;

    let constraint = rejected_by(Driver::find_or_fail(shift.driver_id).await?.delete()).await;

    assert_eq!(constraint, "driver_shifts_driver_id_foreign");

    Ok(())
}

#[laravel::test]
async fn an_end_reading_needs_a_start_reading(_app: Application) {
    let constraint = rejected_by(create!(TripLeg::factory() { start_km: None, end_km: km(5_000) })).await;

    assert_eq!(constraint, "trip_legs_start_km_check");
}

#[laravel::test]
async fn a_driver_ends_a_leg_with_an_end_reading(_app: Application) -> laravel::Result<()> {
    let mut leg = create!(TripLeg::factory() { start_km: km(1_000) }).await?;

    let constraint = rejected_by(update!(leg {
        ended_at: laravel::now()
    }))
    .await;

    assert_eq!(constraint, "trip_legs_ended_km_check");

    Ok(())
}

#[laravel::test]
async fn a_hired_vehicle_may_end_a_leg_without_readings(_app: Application) -> laravel::Result<()> {
    let leg = create!(TripLeg::factory() { driver_id: None, start_km: None, ended_at: laravel::now() }).await?;

    assert_eq!((leg.end_km, leg.total_km), (None, km(0)));

    Ok(())
}

#[laravel::test]
async fn shift_vehicles_and_legs_do_not_end_before_they_start_or_go_negative(_app: Application) {
    let vehicle_time = rejected_by(create!(ShiftVehicle::factory() {
        started_at: at("2026-12-01T10:00:00+07:00"),
        ended_at: at("2026-12-01T09:00:00+07:00"),
    }))
    .await;
    let vehicle_km = rejected_by(create!(ShiftVehicle::factory() { start_km: km(-1) })).await;
    let leg_time = rejected_by(create!(TripLeg::factory() {
        started_at: at("2026-12-01T10:00:00+07:00"),
        ended_at: at("2026-12-01T09:00:00+07:00"),
        end_km: km(1_050),
    }))
    .await;
    let leg_km = rejected_by(create!(TripLeg::factory() { start_km: km(-1) })).await;
    let report_km = rejected_by(create!(TripKmReport::factory() { reported_km: km(-1) })).await;

    assert_eq!(vehicle_time, "shift_vehicles_ended_at_check");
    assert_eq!(vehicle_km, "shift_vehicles_start_km_check");
    assert_eq!(leg_time, "trip_legs_ended_at_check");
    assert_eq!(leg_km, "trip_legs_start_km_non_negative_check");
    assert_eq!(report_km, "trip_km_reports_reported_km_check");
}

#[laravel::test]
async fn an_ended_shift_takes_no_new_vehicle(_app: Application) -> laravel::Result<()> {
    let shift = DriverShift::factory().ended().create().await?;

    let constraint = rejected_by(create!(ShiftVehicle::factory() { shift: &shift })).await;

    assert_eq!(constraint, "shift_vehicles_shift_open_check");

    Ok(())
}
