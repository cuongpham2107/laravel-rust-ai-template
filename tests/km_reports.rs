use app::actions::checkpoints::{self, RecordCheckpoint};
use app::actions::handovers::{self, HandOver};
use app::actions::km_reports::{self, CheckpointCorrection, KmReportError, NewKmReport, ResolveKmReport};
use app::actions::shifts::{self, OpenShift};
use app::models::{
    CheckpointType, Driver, HandoverReason, KmReportStatus, Order, RouteStop, ShiftType, StopKind, Trip,
    TripCheckpoint, TripKmReport, TripLeg, TripStatus, User, Vehicle, VehicleOwnership,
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

fn assert_km_report_error(error: &laravel::Error, expected: &KmReportError) {
    let actual = error
        .downcast_ref::<KmReportError>()
        .unwrap_or_else(|| panic!("expected KmReportError, got: {error:?}"));
    assert_eq!(actual, expected);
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

struct SixMarkTrip {
    trip: Trip,
    driver: Driver,
    started_cp: TripCheckpoint,
    arrived_pickup_cp: TripCheckpoint,
    left_pickup_cp: TripCheckpoint,
    arrived_delivery_cp: TripCheckpoint,
    completed_cp: TripCheckpoint,
    end_cp: TripCheckpoint,
}

async fn create_six_mark_completed_trip() -> laravel::Result<SixMarkTrip> {
    Box::pin(async {
        let order = Order::factory().create().await?;
        let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
        let delivery =
            create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle =
            create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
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

        let started_cp = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::Started,
            None,
            Some(km(108_000)),
            at("2026-10-21T08:00:00+07:00"),
        ))
        .await?;
        let arrived_pickup_cp = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::ArrivedPickup,
            Some(pickup.id),
            Some(km(108_020)),
            at("2026-10-21T08:10:00+07:00"),
        ))
        .await?;
        let left_pickup_cp = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::LeftPickup,
            Some(pickup.id),
            Some(km(108_020)),
            at("2026-10-21T08:20:00+07:00"),
        ))
        .await?;
        let arrived_delivery_cp = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::ArrivedDelivery,
            Some(delivery.id),
            Some(km(108_080)),
            at("2026-10-21T09:00:00+07:00"),
        ))
        .await?;
        let completed_cp = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::Completed,
            Some(delivery.id),
            Some(km(108_080)),
            at("2026-10-21T09:10:00+07:00"),
        ))
        .await?;
        checkpoints::complete(
            trip.id,
            driver.id,
            km(108_090),
            Some(at("2026-10-21T09:20:00+07:00")),
            Vec::new(),
        )
        .await?;
        let end_cp = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::End))
            .first_or_fail()
            .await?;

        Ok(SixMarkTrip {
            trip: Trip::find_or_fail(trip.id).await?,
            driver,
            started_cp,
            arrived_pickup_cp,
            left_pickup_cp,
            arrived_delivery_cp,
            completed_cp,
            end_cp,
        })
    })
    .await
}

// ---- Lái xe báo sai số km và tạm dừng chuyến ----

#[laravel::test]
async fn filing_a_km_report_records_system_km_and_pauses_the_trip(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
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
        Some(km(108_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let report = km_reports::report(NewKmReport {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_id: None,
        reported_km: km(108_150),
        note: Some("Đọc nhầm số 0".to_owned()),
        photo_path: None,
    })
    .await?;

    assert_eq!(report.status, KmReportStatus::Pending);
    assert_eq!(report.system_km, Some(km(108_000)));
    assert_eq!(report.reported_km, km(108_150));

    let error = checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(108_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await
    .expect_err("paused trip must block new checkpoints");
    assert!(matches!(
        error.downcast_ref::<checkpoints::CheckpointError>(),
        Some(checkpoints::CheckpointError::TripPaused)
    ));

    Ok(())
}

#[laravel::test]
async fn a_driver_who_handed_over_can_still_report_their_handover_checkpoint(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
    let user_a = create!(User::factory() { is_active: true }).await?;
    let user_b = create!(User::factory() { is_active: true }).await?;
    let driver_a = create!(Driver::factory() { user: &user_a, vehicle: &vehicle }).await?;
    let driver_b = create!(Driver::factory() { user: &user_b }).await?;
    let trip = create!(Trip::factory() { order: &order, vehicle: &vehicle, driver: &driver_a }).await?;
    shifts::open(OpenShift {
        driver_id: driver_a.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;
    shifts::open(OpenShift {
        driver_id: driver_b.id,
        shift_type: ShiftType::Full,
        vehicle_id: None,
        lat: None,
        lng: None,
    })
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver_a.id,
        CheckpointType::Started,
        None,
        Some(km(108_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;
    checkpoints::record(mark(
        trip.id,
        driver_a.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(108_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;

    handovers::hand_over(HandOver {
        trip_id: trip.id,
        km: km(108_050),
        reason: HandoverReason::ShiftHandover,
        note: None,
        receiver_id: Some(driver_b.id),
        occurred_at: Some(at("2026-10-21T09:00:00+07:00")),
        photo_paths: Vec::new(),
    })
    .await?;

    let swap_cp = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::DriverSwap))
        .first_or_fail()
        .await?;

    let report = km_reports::report(NewKmReport {
        trip_id: trip.id,
        driver_id: driver_a.id,
        checkpoint_id: Some(swap_cp.id),
        reported_km: km(108_040),
        note: None,
        photo_path: None,
    })
    .await?;

    assert_eq!(report.checkpoint_id, Some(swap_cp.id));
    assert_eq!(report.system_km, Some(km(108_050)));
    assert_eq!(report.reported_km, km(108_040));

    Ok(())
}

#[laravel::test]
async fn reporting_the_same_km_as_the_system_record_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = create_six_mark_completed_trip().await?;

    let error = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: setup.driver.id,
        checkpoint_id: Some(setup.started_cp.id),
        reported_km: km(108_000),
        note: None,
        photo_path: None,
    })
    .await
    .expect_err("reporting the same km as system_km must fail");

    assert_km_report_error(&error, &KmReportError::SameAsSystemKm { system_km: km(108_000) });

    Ok(())
}

#[laravel::test]
async fn negative_km_or_a_note_over_500_characters_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = create_six_mark_completed_trip().await?;

    let negative_error = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: setup.driver.id,
        checkpoint_id: None,
        reported_km: km(-1),
        note: None,
        photo_path: None,
    })
    .await
    .expect_err("negative km must fail");
    assert_km_report_error(&negative_error, &KmReportError::NegativeKm);

    let long_note = "a".repeat(501);
    let note_error = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: setup.driver.id,
        checkpoint_id: None,
        reported_km: km(108_100),
        note: Some(long_note),
        photo_path: None,
    })
    .await
    .expect_err("note over 500 chars must fail");
    assert_km_report_error(&note_error, &KmReportError::NoteTooLong);
    assert_eq!(TripKmReport::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_unrelated_driver_cannot_file_a_km_report(_app: Application) -> laravel::Result<()> {
    let setup = create_six_mark_completed_trip().await?;
    let outsider = Driver::factory().create().await?;

    let error = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: outsider.id,
        checkpoint_id: None,
        reported_km: km(108_150),
        note: None,
        photo_path: None,
    })
    .await
    .expect_err("an unrelated driver must be rejected");

    assert_km_report_error(&error, &KmReportError::NotTripParticipant);
    assert_eq!(TripKmReport::query().count().await?, 0);

    Ok(())
}

// ---- Điều hành xử lý sửa km và tính lại chặng ----

#[laravel::test]
async fn resolving_a_mid_trip_report_updates_checkpoints_and_recalculates_legs(
    _app: Application,
) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;

    // Case 1: repair arrived_pickup & left_pickup from 108.020 -> 108.030 => loaded 50, total 90.
    let setup_1 = Box::pin(create_six_mark_completed_trip()).await?;
    let report_1 = km_reports::report(NewKmReport {
        trip_id: setup_1.trip.id,
        driver_id: setup_1.driver.id,
        checkpoint_id: Some(setup_1.arrived_pickup_cp.id),
        reported_km: km(108_030),
        note: None,
        photo_path: None,
    })
    .await?;
    let resolved_1 = km_reports::resolve(
        report_1.id,
        ResolveKmReport {
            corrections: vec![
                CheckpointCorrection {
                    checkpoint_id: setup_1.arrived_pickup_cp.id,
                    new_km: km(108_030),
                },
                CheckpointCorrection {
                    checkpoint_id: setup_1.left_pickup_cp.id,
                    new_km: km(108_030),
                },
            ],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: Some("Sửa 2 mốc lấy hàng".to_owned()),
        },
        &dispatcher,
    )
    .await?;
    assert_eq!(resolved_1.status, KmReportStatus::Resolved);
    let leg_1 = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup_1.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!((leg_1.loaded_km, leg_1.total_km), (km(50), km(90)));

    // Case 2: repair started 108.000 -> 107.990 => loaded 60, total 100.
    let setup_2 = Box::pin(create_six_mark_completed_trip()).await?;
    let report_2 = km_reports::report(NewKmReport {
        trip_id: setup_2.trip.id,
        driver_id: setup_2.driver.id,
        checkpoint_id: Some(setup_2.started_cp.id),
        reported_km: km(107_990),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        report_2.id,
        ResolveKmReport {
            corrections: vec![CheckpointCorrection {
                checkpoint_id: setup_2.started_cp.id,
                new_km: km(107_990),
            }],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;
    let leg_2 = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup_2.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!((leg_2.loaded_km, leg_2.total_km), (km(60), km(100)));

    // Case 3: repair arrived_delivery & completed 108.080 -> 108.070 => loaded 50, total 90.
    let setup_3 = Box::pin(create_six_mark_completed_trip()).await?;
    let report_3 = km_reports::report(NewKmReport {
        trip_id: setup_3.trip.id,
        driver_id: setup_3.driver.id,
        checkpoint_id: Some(setup_3.completed_cp.id),
        reported_km: km(108_070),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        report_3.id,
        ResolveKmReport {
            corrections: vec![
                CheckpointCorrection {
                    checkpoint_id: setup_3.arrived_delivery_cp.id,
                    new_km: km(108_070),
                },
                CheckpointCorrection {
                    checkpoint_id: setup_3.completed_cp.id,
                    new_km: km(108_070),
                },
            ],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;
    let leg_3 = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup_3.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!((leg_3.loaded_km, leg_3.total_km), (km(50), km(90)));

    // Case 4: repair end 108.090 -> 108.120 => loaded 60, total 120.
    let setup_4 = Box::pin(create_six_mark_completed_trip()).await?;
    let report_4 = km_reports::report(NewKmReport {
        trip_id: setup_4.trip.id,
        driver_id: setup_4.driver.id,
        checkpoint_id: Some(setup_4.end_cp.id),
        reported_km: km(108_120),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        report_4.id,
        ResolveKmReport {
            corrections: vec![CheckpointCorrection {
                checkpoint_id: setup_4.end_cp.id,
                new_km: km(108_120),
            }],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;
    let leg_4 = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup_4.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!((leg_4.loaded_km, leg_4.total_km), (km(60), km(120)));

    // Case 5: repair arrived_pickup 108.010, left_pickup 108.025, completed 108.085 => loaded 75, total 90.
    let setup_5 = Box::pin(create_six_mark_completed_trip()).await?;
    let report_5 = km_reports::report(NewKmReport {
        trip_id: setup_5.trip.id,
        driver_id: setup_5.driver.id,
        checkpoint_id: Some(setup_5.arrived_pickup_cp.id),
        reported_km: km(108_010),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        report_5.id,
        ResolveKmReport {
            corrections: vec![
                CheckpointCorrection {
                    checkpoint_id: setup_5.arrived_pickup_cp.id,
                    new_km: km(108_010),
                },
                CheckpointCorrection {
                    checkpoint_id: setup_5.left_pickup_cp.id,
                    new_km: km(108_025),
                },
                CheckpointCorrection {
                    checkpoint_id: setup_5.arrived_delivery_cp.id,
                    new_km: km(108_085),
                },
                CheckpointCorrection {
                    checkpoint_id: setup_5.completed_cp.id,
                    new_km: km(108_085),
                },
            ],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;
    let leg_5 = TripLeg::query()
        .filter(TripLeg::trip_id.eq(setup_5.trip.id))
        .first_or_fail()
        .await?;
    assert_eq!((leg_5.loaded_km, leg_5.total_km), (km(75), km(90)));

    Ok(())
}

#[laravel::test]
async fn repairing_the_first_checkpoint_along_with_lowering_the_previous_trips_end_km(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    let prev_trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-21T06:00:00+07:00"),
        completed_at: at("2026-10-21T07:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &prev_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(107_900),
        end_km: km(108_100),
        started_at: at("2026-10-21T06:00:00+07:00"),
        ended_at: at("2026-10-21T07:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &prev_trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: km(107_900),
        occurred_at: at("2026-10-21T06:00:00+07:00"),
    })
    .await?;
    let prev_end_cp = create!(TripCheckpoint::factory() {
        trip: &prev_trip,
        checkpoint_type: CheckpointType::End,
        km_reading: km(108_100),
        occurred_at: at("2026-10-21T07:00:00+07:00"),
    })
    .await?;

    let curr_trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &curr_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(108_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let curr_start_cp = create!(TripCheckpoint::factory() {
        trip: &curr_trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: km(108_000),
        occurred_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let report = km_reports::report(NewKmReport {
        trip_id: curr_trip.id,
        driver_id: driver.id,
        checkpoint_id: Some(curr_start_cp.id),
        reported_km: km(107_950),
        note: None,
        photo_path: None,
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    km_reports::resolve(
        report.id,
        ResolveKmReport {
            corrections: vec![],
            pending_start_km: None,
            previous_trip_correction: Some(CheckpointCorrection {
                checkpoint_id: prev_end_cp.id,
                new_km: km(107_950),
            }),
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;

    let prev_leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(prev_trip.id))
        .first_or_fail()
        .await?;
    assert_eq!(prev_leg.end_km, Some(km(107_950)));
    assert_eq!(prev_leg.total_km, km(50));
    assert_eq!(
        TripCheckpoint::find_or_fail(curr_start_cp.id).await?.km_reading,
        Some(km(108_000))
    );

    Ok(())
}

#[laravel::test]
async fn resolving_a_report_on_a_pending_trip_updates_the_vehicle_odometer(_app: Application) -> laravel::Result<()> {
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let trip = create!(Trip::factory() { vehicle: &vehicle, driver: &driver }).await?;

    let report = km_reports::report(NewKmReport {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_id: None,
        reported_km: km(108_150),
        note: None,
        photo_path: None,
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    let resolved = km_reports::resolve(
        report.id,
        ResolveKmReport {
            corrections: Vec::new(),
            pending_start_km: Some(km(108_150)),
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(resolved.status, KmReportStatus::Resolved);
    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(108_150)));

    Ok(())
}

#[laravel::test]
async fn resolving_can_lower_the_odometer_only_for_the_vehicles_latest_trip(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_200) }).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &user, vehicle: &vehicle }).await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: ShiftType::Full,
        vehicle_id: Some(vehicle.id),
        lat: None,
        lng: None,
    })
    .await?;

    let latest_trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-21T08:00:00+07:00"),
        delivered_at: at("2026-10-21T09:00:00+07:00"),
        completed_at: at("2026-10-21T09:10:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &latest_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(108_000),
        end_km: km(108_200),
        started_at: at("2026-10-21T08:00:00+07:00"),
        ended_at: at("2026-10-21T09:10:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &latest_trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: km(108_000),
        occurred_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let end_cp = create!(TripCheckpoint::factory() {
        trip: &latest_trip,
        checkpoint_type: CheckpointType::End,
        km_reading: km(108_200),
        occurred_at: at("2026-10-21T09:10:00+07:00"),
    })
    .await?;

    let report = km_reports::report(NewKmReport {
        trip_id: latest_trip.id,
        driver_id: driver.id,
        checkpoint_id: Some(end_cp.id),
        reported_km: km(108_090),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        report.id,
        ResolveKmReport {
            corrections: vec![CheckpointCorrection {
                checkpoint_id: end_cp.id,
                new_km: km(108_090),
            }],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(108_090)));

    // Now add a newer trip raising the odometer to 108.300; repairing the older trip must not lower it.
    let newer_trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-21T10:00:00+07:00"),
        completed_at: at("2026-10-21T11:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &newer_trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: km(108_200),
        end_km: km(108_300),
        started_at: at("2026-10-21T10:00:00+07:00"),
        ended_at: at("2026-10-21T11:00:00+07:00"),
    })
    .await?;
    let mut vehicle_row = Vehicle::find_or_fail(vehicle.id).await?;
    laravel::model::update!(vehicle_row {
        odometer_km: km(108_300),
    })
    .await?;

    let second_report = km_reports::report(NewKmReport {
        trip_id: latest_trip.id,
        driver_id: driver.id,
        checkpoint_id: Some(end_cp.id),
        reported_km: km(108_085),
        note: None,
        photo_path: None,
    })
    .await?;
    km_reports::resolve(
        second_report.id,
        ResolveKmReport {
            corrections: vec![CheckpointCorrection {
                checkpoint_id: end_cp.id,
                new_km: km(108_085),
            }],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(108_300)));

    Ok(())
}

#[laravel::test]
async fn resolving_into_a_backwards_km_order_is_rejected_without_changing_checkpoints(
    _app: Application,
) -> laravel::Result<()> {
    let setup = create_six_mark_completed_trip().await?;
    let report = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: setup.driver.id,
        checkpoint_id: Some(setup.arrived_pickup_cp.id),
        reported_km: km(108_100),
        note: None,
        photo_path: None,
    })
    .await?;
    let dispatcher = User::factory().create().await?;

    let error = km_reports::resolve(
        report.id,
        ResolveKmReport {
            corrections: vec![CheckpointCorrection {
                checkpoint_id: setup.arrived_pickup_cp.id,
                new_km: km(108_100),
            }],
            pending_start_km: None,
            previous_trip_correction: None,
            admin_note: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("making checkpoints go backwards must fail");

    assert_km_report_error(
        &error,
        &KmReportError::KmOrderViolation {
            from: km(108_100),
            to: km(108_020),
        },
    );
    assert_eq!(
        TripKmReport::find_or_fail(report.id).await?.status,
        KmReportStatus::Pending
    );
    assert_eq!(
        TripCheckpoint::find_or_fail(setup.arrived_pickup_cp.id)
            .await?
            .km_reading,
        Some(km(108_020))
    );

    Ok(())
}

// ---- Điều hành từ chối báo sai km ----

#[laravel::test]
async fn rejecting_a_km_report_with_a_reason_resumes_the_trip_without_changing_km(
    _app: Application,
) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle =
        create!(Vehicle::factory() { ownership: VehicleOwnership::Company, odometer_km: km(108_000) }).await?;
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
        Some(km(108_000)),
        at("2026-10-21T08:00:00+07:00"),
    ))
    .await?;

    let report = km_reports::report(NewKmReport {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_id: None,
        reported_km: km(108_150),
        note: None,
        photo_path: None,
    })
    .await?;

    let dispatcher = User::factory().create().await?;
    let rejected = km_reports::reject(report.id, "Ảnh mờ, đồng hồ vẫn là 108.000".to_owned(), &dispatcher).await?;
    assert_eq!(rejected.status, KmReportStatus::Rejected);
    assert_eq!(Vehicle::find_or_fail(vehicle.id).await?.odometer_km, Some(km(108_000)));

    checkpoints::record(mark(
        trip.id,
        driver.id,
        CheckpointType::ArrivedPickup,
        Some(pickup.id),
        Some(km(108_010)),
        at("2026-10-21T08:10:00+07:00"),
    ))
    .await?;

    Ok(())
}

#[laravel::test]
async fn rejecting_without_a_reason_or_with_only_whitespace_is_rejected(_app: Application) -> laravel::Result<()> {
    let setup = create_six_mark_completed_trip().await?;
    let report = km_reports::report(NewKmReport {
        trip_id: setup.trip.id,
        driver_id: setup.driver.id,
        checkpoint_id: None,
        reported_km: km(108_150),
        note: None,
        photo_path: None,
    })
    .await?;
    let dispatcher = User::factory().create().await?;

    let empty_error = km_reports::reject(report.id, String::new(), &dispatcher)
        .await
        .expect_err("empty reason must fail");
    assert_km_report_error(&empty_error, &KmReportError::MissingRejectReason);

    let blank_error = km_reports::reject(report.id, "   \t  ".to_owned(), &dispatcher)
        .await
        .expect_err("whitespace-only reason must fail");
    assert_km_report_error(&blank_error, &KmReportError::MissingRejectReason);
    assert_eq!(
        TripKmReport::find_or_fail(report.id).await?.status,
        KmReportStatus::Pending
    );

    Ok(())
}

// ---- Cùng lúc ----

#[laravel::test]
async fn filing_two_km_reports_at_once_for_the_same_trip_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let setup = create_six_mark_completed_trip().await?;

        let outcome = overlap(
            async || {
                km_reports::report(NewKmReport {
                    trip_id: setup.trip.id,
                    driver_id: setup.driver.id,
                    checkpoint_id: None,
                    reported_km: km(108_150),
                    note: None,
                    photo_path: None,
                })
                .await
            },
            async || {
                km_reports::report(NewKmReport {
                    trip_id: setup.trip.id,
                    driver_id: setup.driver.id,
                    checkpoint_id: None,
                    reported_km: km(108_160),
                    note: None,
                    photo_path: None,
                })
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("second concurrent km report must fail");
        assert_km_report_error(&error, &KmReportError::AlreadyPending);
        assert_eq!(
            TripKmReport::query()
                .filter(TripKmReport::trip_id.eq(setup.trip.id))
                .filter(TripKmReport::status.eq(KmReportStatus::Pending))
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_dispatchers_handling_the_same_km_report_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let setup = create_six_mark_completed_trip().await?;
        let report = km_reports::report(NewKmReport {
            trip_id: setup.trip.id,
            driver_id: setup.driver.id,
            checkpoint_id: Some(setup.arrived_pickup_cp.id),
            reported_km: km(108_030),
            note: None,
            photo_path: None,
        })
        .await?;
        let dispatcher_a = create!(User::factory() { name: "Điều hành A" }).await?;
        let dispatcher_b = create!(User::factory() { name: "Điều hành B" }).await?;

        let outcome = overlap(
            async || {
                km_reports::resolve(
                    report.id,
                    ResolveKmReport {
                        corrections: vec![
                            CheckpointCorrection {
                                checkpoint_id: setup.arrived_pickup_cp.id,
                                new_km: km(108_030),
                            },
                            CheckpointCorrection {
                                checkpoint_id: setup.left_pickup_cp.id,
                                new_km: km(108_030),
                            },
                        ],
                        pending_start_km: None,
                        previous_trip_correction: None,
                        admin_note: None,
                    },
                    &dispatcher_a,
                )
                .await
            },
            async || km_reports::reject(report.id, "Từ chối".to_owned(), &dispatcher_b).await,
        )
        .await?;

        let error = outcome.expect_err("second dispatcher must fail");
        assert_km_report_error(
            &error,
            &KmReportError::AlreadyHandled {
                handled_by: "Điều hành A".to_owned(),
            },
        );
        assert_eq!(
            TripKmReport::find_or_fail(report.id).await?.status,
            KmReportStatus::Resolved
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn driver_km_report_page_filters_by_plate_without_losing_other_trips(_app: Application) -> laravel::Result<()> {
    use app::services::reports::{driver_monthly_km_filtered, driver_monthly_trips_page};
    use laravel::time::civil::date;

    let driver = Driver::factory().create().await?;
    let matching_vehicle = create!(Vehicle::factory() { plate_number: "29H-12345" }).await?;
    let other_vehicle = create!(Vehicle::factory() { plate_number: "29H-54321" }).await?;
    for (index, vehicle) in [&matching_vehicle, &other_vehicle].into_iter().enumerate() {
        let trip = create!(Trip::factory().empty_run() {
            trip_code: format!("KM-REPORT-{index}"),
            vehicle: vehicle,
            driver: &driver,
            status: TripStatus::Completed,
            started_at: at("2026-10-15T08:00:00+07:00"),
            completed_at: at("2026-10-15T10:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: &driver,
            start_km: km(1_000),
            end_km: km(1_050),
            loaded_km: km(50),
        })
        .await?;
    }

    let summary = driver_monthly_km_filtered(date(2026, 10, 1), date(2026, 10, 31), Some("29H12345")).await?;
    assert_eq!(summary.len(), 1);
    assert_eq!(summary[0].trip_count, 1);

    let page = driver_monthly_trips_page(date(2026, 10, 1), date(2026, 10, 31), Some("29h-123.45"), 1, 25).await?;
    assert_eq!(page.total, 1);
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.rows[0].plate_number, "29H-12345");

    let all = driver_monthly_trips_page(date(2026, 10, 1), date(2026, 10, 31), None, 1, 1).await?;
    assert_eq!(all.total, 2);
    assert_eq!(all.last_page, 2);
    assert_eq!(all.rows.len(), 1);

    Ok(())
}
