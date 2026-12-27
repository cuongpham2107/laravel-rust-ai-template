use app::actions::checkpoint_edits::{
    CheckpointEdit, CheckpointEditError, CheckpointEdits, apply_checkpoint_edits, is_checkpoint_allowed,
    validate_checkpoint_sequence,
};
use app::actions::orders::NewStop;
use app::actions::roles;
use app::actions::special_trips::{NewSpecialTrip, SpecialTripError, SpecialTripKind, create_special_trip};
use app::admin::resources::{AddTripCheckpoint, AddTripCheckpointInput, TripResource};
use app::models::{
    CheckpointType, Driver, DriverShift, KmReportStatus, Location, Order, Role, RouteStop, StopKind, Trip,
    TripCheckpoint, TripKind, TripKmReport, TripLeg, TripStatus, User, Vehicle, VehicleAvailability,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::Status;
use halogen::testing::prelude::*;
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

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;

    create!(Driver::factory() { user: &user }).await
}

#[laravel::test]
async fn creating_an_empty_trip_with_start_and_end_stops(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = active_driver().await?;
    let creator = User::factory().create().await?;
    let start_location = create!(Location::factory() { name: "Kho NCTS" }).await?;
    let end_location = create!(Location::factory() { name: "Bãi xe ASGT" }).await?;

    let trip = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Empty,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: None,
            start: Some(NewStop {
                location_id: Some(start_location.id),
                address: None,
            }),
            end: Some(NewStop {
                location_id: Some(end_location.id),
                address: None,
            }),
        },
        &creator,
    )
    .await?;

    assert_eq!(trip.kind, TripKind::Empty);
    assert_eq!(trip.status, TripStatus::Pending);
    assert!(trip.order_id.is_none());
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver.id));

    let stops = RouteStop::query().filter(RouteStop::trip_id.eq(trip.id)).get().await?;
    assert_eq!(stops.len(), 2);
    assert!(stops.iter().any(|stop| stop.kind == StopKind::Start));
    assert!(stops.iter().any(|stop| stop.kind == StopKind::End));

    Ok(())
}

#[laravel::test]
async fn creating_a_maintenance_trip_without_stops(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    let driver = active_driver().await?;
    let creator = User::factory().create().await?;

    let trip = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Maintenance,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: Some("Bảo dưỡng định kỳ".to_owned()),
            start: None,
            end: None,
        },
        &creator,
    )
    .await?;

    assert_eq!(trip.kind, TripKind::Maintenance);
    assert!(trip.order_id.is_none());

    Ok(())
}

#[laravel::test]
async fn an_unavailable_vehicle_cannot_get_a_special_trip(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { availability: VehicleAvailability::Maintenance }).await?;
    let driver = Driver::factory().create().await?;
    let creator = User::factory().create().await?;

    let error = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Empty,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: None,
            start: None,
            end: None,
        },
        &creator,
    )
    .await
    .expect_err("an unavailable vehicle must be refused");

    assert_eq!(
        error.downcast_ref::<SpecialTripError>(),
        Some(&SpecialTripError::VehicleUnavailable)
    );

    Ok(())
}

struct CargoTripFixture {
    trip: Trip,
    checkpoints: Vec<TripCheckpoint>,
    admin: User,
}

async fn cargo_trip_with_three_marks() -> laravel::Result<CargoTripFixture> {
    let admin = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: km(10_000) }).await?;
    let shift = DriverShift::factory().create().await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver_id: Some(shift.driver_id),
        status: TripStatus::Delivering,
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver_id: Some(shift.driver_id),
        shift_id: Some(shift.id),
        start_km: km(10_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;

    let started = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: km(10_000),
        occurred_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let arrived_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::ArrivedPickup,
        stop_id: Some(pickup.id),
        km_reading: km(10_020),
        occurred_at: at("2026-10-21T08:10:00+07:00"),
    })
    .await?;
    let left_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::LeftPickup,
        stop_id: Some(pickup.id),
        km_reading: km(10_040),
        occurred_at: at("2026-10-21T08:20:00+07:00"),
    })
    .await?;

    Ok(CargoTripFixture {
        trip,
        checkpoints: vec![started, arrived_pickup, left_pickup],
        admin,
    })
}

#[laravel::test]
async fn deleting_the_left_pickup_mark_moves_the_trip_back_to_started(_app: Application) -> laravel::Result<()> {
    let fixture = cargo_trip_with_three_marks().await?;
    let left_pickup = fixture.checkpoints[2].clone();

    let updated = apply_checkpoint_edits(
        fixture.trip.id,
        CheckpointEdits::new().delete(left_pickup.id),
        &fixture.admin,
    )
    .await?;

    assert_eq!(updated.status, TripStatus::Started);
    assert!(TripCheckpoint::find(left_pickup.id).await?.is_none());
    let leg = TripLeg::query()
        .filter(TripLeg::trip_id.eq(fixture.trip.id))
        .first()
        .await?
        .expect("the trip keeps one leg");
    assert_eq!(leg.end_km, Some(km(10_020)));

    Ok(())
}

#[laravel::test]
async fn editing_a_mark_so_km_runs_backwards_is_rejected_without_saving(_app: Application) -> laravel::Result<()> {
    let fixture = cargo_trip_with_three_marks().await?;
    let arrived_pickup = fixture.checkpoints[1].clone();

    let error = apply_checkpoint_edits(
        fixture.trip.id,
        CheckpointEdits::new().edit(CheckpointEdit::new(arrived_pickup.id).km_reading(km(10_090))),
        &fixture.admin,
    )
    .await
    .expect_err("km going backwards must be rejected");

    assert!(matches!(
        error.downcast_ref::<CheckpointEditError>(),
        Some(CheckpointEditError::KmOrderViolation { .. })
    ));
    let unchanged = TripCheckpoint::find_or_fail(arrived_pickup.id).await?;
    assert_eq!(unchanged.km_reading, Some(km(10_020)));
    let trip = Trip::find_or_fail(fixture.trip.id).await?;
    assert_eq!(trip.status, TripStatus::Delivering);

    Ok(())
}

#[laravel::test]
async fn editing_adjusted_at_keeps_the_original_occurred_at(_app: Application) -> laravel::Result<()> {
    let fixture = cargo_trip_with_three_marks().await?;
    let arrived_pickup = fixture.checkpoints[1].clone();
    let new_at = at("2026-10-21T08:12:00+07:00");

    apply_checkpoint_edits(
        fixture.trip.id,
        CheckpointEdits::new().edit(CheckpointEdit::new(arrived_pickup.id).adjusted_at(new_at)),
        &fixture.admin,
    )
    .await?;

    let saved = TripCheckpoint::find_or_fail(arrived_pickup.id).await?;
    assert_eq!(saved.adjusted_at, Some(new_at));
    assert_eq!(saved.occurred_at, at("2026-10-21T08:10:00+07:00"));

    Ok(())
}

#[laravel::test]
async fn editing_a_mark_closes_a_pending_km_report_and_updates_the_latest_odometer(
    _app: Application,
) -> laravel::Result<()> {
    let fixture = cargo_trip_with_three_marks().await?;
    let driver = Driver::find_or_fail(fixture.trip.driver_id.expect("cargo trip has a driver")).await?;
    let report = create!(TripKmReport::factory() {
        trip: &fixture.trip,
        driver: &driver,
        vehicle_id: Some(fixture.trip.vehicle_id),
        reported_km: km(10_030),
        system_km: Some(km(10_020)),
    })
    .await?;
    let arrived_pickup = fixture.checkpoints[1].clone();

    apply_checkpoint_edits(
        fixture.trip.id,
        CheckpointEdits::new().edit(CheckpointEdit::new(arrived_pickup.id).km_reading(km(10_025))),
        &fixture.admin,
    )
    .await?;

    let report = TripKmReport::find_or_fail(report.id).await?;
    assert_eq!(report.status, KmReportStatus::Resolved);
    assert_eq!(report.resolved_by, Some(fixture.admin.id));
    assert!(report.resolved_at.is_some());
    let vehicle = Vehicle::find_or_fail(fixture.trip.vehicle_id).await?;
    assert_eq!(vehicle.odometer_km, Some(km(10_040)));

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_editing_the_same_trip_at_once_are_serialized(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let fixture = cargo_trip_with_three_marks().await?;
        let order = Order::find_or_fail(fixture.trip.order_id.expect("cargo trip has an order")).await?;
        let second_pickup =
            create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 2_i16 }).await?;
        let fourth_mark = create!(TripCheckpoint::factory() {
            trip: &fixture.trip,
            checkpoint_type: CheckpointType::ArrivedPickup,
            stop_id: Some(second_pickup.id),
            km_reading: km(10_045),
            occurred_at: at("2026-10-21T08:30:00+07:00"),
        })
        .await?;
        let other_admin = User::factory().create().await?;
        let arrived_pickup_id = fixture.checkpoints[1].id;
        let new_adjusted_at = at("2026-10-21T08:12:00+07:00");

        let outcome = overlap(
            async || {
                apply_checkpoint_edits(
                    fixture.trip.id,
                    CheckpointEdits::new().edit(CheckpointEdit::new(arrived_pickup_id).adjusted_at(new_adjusted_at)),
                    &fixture.admin,
                )
                .await
            },
            async || {
                apply_checkpoint_edits(
                    fixture.trip.id,
                    CheckpointEdits::new().edit(CheckpointEdit::new(fourth_mark.id).km_reading(km(10_050))),
                    &other_admin,
                )
                .await
            },
        )
        .await?;
        outcome?;

        let arrived_pickup = TripCheckpoint::find_or_fail(arrived_pickup_id).await?;
        assert_eq!(arrived_pickup.adjusted_at, Some(new_adjusted_at));
        let fourth_mark = TripCheckpoint::find_or_fail(fourth_mark.id).await?;
        assert_eq!(fourth_mark.km_reading, Some(km(10_050)));

        Ok(())
    })
    .await
}

async fn admin_with_dispatch_role() -> laravel::Result<User> {
    seeders::roles().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let role = Role::query()
        .filter(Role::name.eq("Quản lý điều phối"))
        .first_or_fail()
        .await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

#[laravel::test]
async fn admin_add_checkpoint_rejects_bad_sequence_and_defaults_bdsc_flow(app: Application) -> laravel::Result<()> {
    let admin = admin_with_dispatch_role().await?;
    let vehicle = Vehicle::factory().create().await?;
    let bdsc = create!(Trip {
        kind: TripKind::Maintenance,
        status: TripStatus::Pending,
        vehicle_id: vehicle.id,
        planned_at: Some(at("2026-12-27T08:00:00+07:00")),
    })
    .await?;

    let rejected = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "arrived_pickup".to_owned(),
                occurred_at: Some(at("2026-12-26T08:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .await;
    rejected.assert_unprocessable();

    app.halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "started".to_owned(),
                occurred_at: Some(at("2026-12-26T08:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã thêm mốc hành trình.");
    let started = Trip::find_or_fail(bdsc.id).await?;
    assert_eq!(started.status, TripStatus::Started);

    let modal = app
        .halogen()
        .action_modal::<TripResource, AddTripCheckpoint>(bdsc.id)
        .acting_as(&admin)
        .await;
    modal.assert_ok();
    let body = modal.text();
    assert!(
        body.contains("\"end\"") || body.contains("Kết thúc"),
        "modal body: {body}"
    );

    let future = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "end".to_owned(),
                occurred_at: Some(at("2027-01-01T08:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .await;
    future.assert_unprocessable();

    app.halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "end".to_owned(),
                occurred_at: Some(at("2026-12-26T09:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    let completed = Trip::find_or_fail(bdsc.id).await?;
    assert_eq!(completed.status, TripStatus::Completed);

    let duplicate = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "end".to_owned(),
                occurred_at: Some(at("2026-12-26T09:30:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .await;
    duplicate.assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn admin_add_checkpoint_enforces_cargo_prerequisites_and_future_time(app: Application) -> laravel::Result<()> {
    let admin = admin_with_dispatch_role().await?;
    let vehicle = Vehicle::factory().create().await?;
    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Pending,
    })
    .await?;

    let missing_delivery = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            trip.id,
            AddTripCheckpointInput {
                checkpoint_type: "completed".to_owned(),
                occurred_at: Some(at("2026-12-26T09:00:00+07:00")),
                stop_id: Some(delivery.id),
            },
        )
        .acting_as(&admin)
        .await;
    missing_delivery.assert_unprocessable();

    let future = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            trip.id,
            AddTripCheckpointInput {
                checkpoint_type: "started".to_owned(),
                occurred_at: Some(at("2027-01-01T08:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .await;
    future.assert_unprocessable();

    for (checkpoint_type, stop_id, occurred_at) in [
        ("started", None, "2026-12-26T08:00:00+07:00"),
        ("arrived_pickup", Some(pickup.id), "2026-12-26T08:10:00+07:00"),
        ("left_pickup", Some(pickup.id), "2026-12-26T08:20:00+07:00"),
        ("arrived_delivery", Some(delivery.id), "2026-12-26T08:40:00+07:00"),
        ("completed", Some(delivery.id), "2026-12-26T08:50:00+07:00"),
    ] {
        app.halogen()
            .call_action::<TripResource, AddTripCheckpoint>(
                trip.id,
                AddTripCheckpointInput {
                    checkpoint_type: checkpoint_type.to_owned(),
                    occurred_at: Some(at(occurred_at)),
                    stop_id,
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen();
    }
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Delivered);
    assert_eq!(
        TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .count()
            .await?,
        5
    );

    let stopped = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            trip.id,
            AddTripCheckpointInput {
                checkpoint_type: "completed".to_owned(),
                occurred_at: Some(at("2026-12-26T09:00:00+07:00")),
                stop_id: Some(delivery.id),
            },
        )
        .acting_as(&admin)
        .await;
    stopped.assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn validate_checkpoint_sequence_helper_checks_prerequisites_and_duplicates(
    _app: Application,
) -> laravel::Result<()> {
    assert!(is_checkpoint_allowed(TripKind::Empty, CheckpointType::End));
    assert!(!is_checkpoint_allowed(TripKind::Maintenance, CheckpointType::Completed));
    assert!(is_checkpoint_allowed(TripKind::Cargo, CheckpointType::Completed));

    let order = Order::factory().create().await?;
    let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
    let delivery = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let started = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-20T08:00:00+07:00"),
    })
    .await?;
    let arrived_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        stop_id: Some(pickup.id),
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-12-20T08:10:00+07:00"),
    })
    .await?;
    let left_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        stop_id: Some(pickup.id),
        checkpoint_type: CheckpointType::LeftPickup,
        occurred_at: at("2026-12-20T08:20:00+07:00"),
    })
    .await?;
    let arrived_delivery = create!(TripCheckpoint::factory() {
        trip: &trip,
        stop_id: Some(delivery.id),
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-12-20T08:40:00+07:00"),
    })
    .await?;
    let now = at("2026-12-27T08:00:00+07:00");

    let valid = [
        started.clone(),
        arrived_pickup.clone(),
        left_pickup.clone(),
        arrived_delivery.clone(),
    ];
    validate_checkpoint_sequence(TripKind::Cargo, &valid, now)?;

    let future = [started.clone(), arrived_pickup.clone(), {
        let mut mark = left_pickup.clone();
        mark.occurred_at = at("2027-01-01T08:00:00+07:00");
        mark
    }];
    assert!(validate_checkpoint_sequence(TripKind::Cargo, &future, now).is_err());

    let missing_pickup = [started.clone(), left_pickup.clone()];
    assert!(validate_checkpoint_sequence(TripKind::Cargo, &missing_pickup, now).is_err());

    let duplicate = [started.clone(), arrived_pickup.clone(), arrived_pickup.clone()];
    assert!(validate_checkpoint_sequence(TripKind::Cargo, &duplicate, now).is_err());

    Ok(())
}
