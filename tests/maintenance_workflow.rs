use app::actions::maintenance::{
    CompleteMaintenanceJob, MaintenanceError, NewMaintenanceJob, UpdateMaintenancePlan, complete_job,
    create_job_with_trip, sync_from_trip_status, update_planned_trip,
};
use app::actions::trips;
use app::admin::resources::{CreateBdscTripAction, CreateBdscTripInput, TripResource};
use app::models::{
    Driver, Location, MaintenanceJobType, MaintenancePriority, MaintenanceStatus, Role, RouteStop, StopKind, Trip,
    TripKind, TripStatus, User, Vehicle, VehicleAvailability, VehicleMaintenanceJob,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn date(text: &str) -> Date {
    text.parse().expect("valid date")
}

fn assert_maintenance_error<T: std::fmt::Debug>(result: laravel::Result<T>, expected: MaintenanceError) {
    let error = result.expect_err("expected MaintenanceError");
    let actual = error
        .downcast_ref::<MaintenanceError>()
        .unwrap_or_else(|| panic!("expected MaintenanceError, got: {error:?}"));
    assert_eq!(*actual, expected);
}

#[laravel::test]
async fn creates_maintenance_job_with_pending_maintenance_trip(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver_user = create!(User::factory() { is_active: true }).await?;
    let driver_a = create!(Driver::factory() { user: &driver_user }).await?;
    let workshop = create!(Location::factory().workshop() {
        name: "Gara Mỹ Đình",
        address: "Mỹ Đình, Hà Nội",
    })
    .await?;

    let trip = create_job_with_trip(
        NewMaintenanceJob {
            vehicle_id: vehicle.id,
            driver_id: Some(driver_a.id),
            job_type: MaintenanceJobType::PeriodicMaintenance,
            priority: Some(MaintenancePriority::High),
            title: "Bảo dưỡng định kỳ 125.000 km".to_owned(),
            description: Some("Thay dầu và kiểm tra phanh".to_owned()),
            planned_date: date("2026-12-28"),
            planned_at: None,
            remind_before_days: Some(3),
            estimated_cost: Some(Decimal::from(4_000_000)),
            garage: Some("Gara Mỹ Đình".to_owned()),
            technician: None,
            notes: None,
            destination_location_id: Some(workshop.id),
            destination_address: None,
        },
        &creator,
    )
    .await?;

    assert_eq!(trip.kind, TripKind::Maintenance);
    assert_eq!(trip.status, TripStatus::Pending);
    assert!(trip.order_id.is_none());
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver_a.id));
    let job_id = trip.maintenance_job_id.expect("trip must link maintenance job");

    let job = VehicleMaintenanceJob::find_or_fail(job_id).await?;
    assert_eq!(job.vehicle_id, vehicle.id);
    assert_eq!(job.job_type, MaintenanceJobType::PeriodicMaintenance);
    assert_eq!(job.priority, MaintenancePriority::High);
    assert_eq!(job.status, MaintenanceStatus::Pending);
    assert_eq!(job.planned_date, date("2026-12-28"));
    assert_eq!(job.garage.as_deref(), Some("Gara Mỹ Đình"));
    assert_eq!(job.created_by, creator.id);

    let end_stop = RouteStop::query()
        .filter(RouteStop::trip_id.eq(trip.id) & RouteStop::kind.eq(StopKind::End))
        .first_or_fail()
        .await?;
    assert_eq!(end_stop.location_id, Some(workshop.id));
    assert_eq!(end_stop.address.as_deref(), Some("Mỹ Đình, Hà Nội"));
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Available
    );

    Ok(())
}

#[laravel::test]
async fn updates_planned_trip_while_pending_and_rejects_once_started(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver_a_user = create!(User::factory() { is_active: true }).await?;
    let driver_a = create!(Driver::factory() { user: &driver_a_user }).await?;
    let driver_b_user = create!(User::factory() { is_active: true }).await?;
    let driver_b = create!(Driver::factory() { user: &driver_b_user }).await?;
    let old_workshop = create!(Location::factory().workshop() {
        name: "Gara cũ",
        address: "Cầu Giấy",
    })
    .await?;
    let new_workshop = create!(Location::factory().workshop() {
        name: "Gara mới",
        address: "Long Biên",
    })
    .await?;

    let trip = create_job_with_trip(
        NewMaintenanceJob {
            vehicle_id: vehicle.id,
            driver_id: Some(driver_a.id),
            job_type: MaintenanceJobType::Repair,
            priority: None,
            title: "Sửa chữa hệ thống lạnh".to_owned(),
            description: None,
            planned_date: date("2026-12-28"),
            planned_at: None,
            remind_before_days: None,
            estimated_cost: None,
            garage: Some("Gara cũ".to_owned()),
            technician: None,
            notes: None,
            destination_location_id: Some(old_workshop.id),
            destination_address: None,
        },
        &creator,
    )
    .await?;

    let updated = update_planned_trip(
        trip.id,
        UpdateMaintenancePlan {
            planned_date: Some(date("2026-12-29")),
            planned_at: None,
            garage: Some("Gara mới".to_owned()),
            driver_id: Some(driver_b.id),
            destination_location_id: Some(new_workshop.id),
            destination_address: None,
        },
    )
    .await?;

    assert_eq!(updated.driver_id, Some(driver_b.id));
    let job = VehicleMaintenanceJob::find_or_fail(updated.maintenance_job_id.expect("job id")).await?;
    assert_eq!(job.planned_date, date("2026-12-29"));
    assert_eq!(job.garage.as_deref(), Some("Gara mới"));
    let stop = RouteStop::query()
        .filter(RouteStop::trip_id.eq(trip.id) & RouteStop::kind.eq(StopKind::End))
        .first_or_fail()
        .await?;
    assert_eq!(stop.location_id, Some(new_workshop.id));
    assert_eq!(stop.address.as_deref(), Some("Long Biên"));

    trips::change_status(trip.id, TripStatus::Started, at("2026-12-29T08:00:00+07:00")).await?;

    let rejected = update_planned_trip(
        trip.id,
        UpdateMaintenancePlan {
            planned_date: Some(date("2026-12-30")),
            planned_at: None,
            garage: Some("Gara khác".to_owned()),
            driver_id: Some(driver_a.id),
            destination_location_id: None,
            destination_address: Some("Địa chỉ khác".to_owned()),
        },
    )
    .await;
    assert_maintenance_error(rejected, MaintenanceError::TripAlreadyStarted);

    let saved_trip = Trip::find_or_fail(trip.id).await?;
    let saved_job = VehicleMaintenanceJob::find_or_fail(job.id).await?;
    assert_eq!(saved_trip.driver_id, Some(driver_b.id));
    assert_eq!(saved_job.planned_date, date("2026-12-29"));
    assert_eq!(saved_job.garage.as_deref(), Some("Gara mới"));

    Ok(())
}

#[laravel::test]
async fn starting_maintenance_trip_syncs_job_and_completing_restores_vehicle(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver_user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;

    let trip = create_job_with_trip(
        NewMaintenanceJob {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            job_type: MaintenanceJobType::PeriodicMaintenance,
            priority: None,
            title: "Bảo dưỡng định kỳ".to_owned(),
            description: None,
            planned_date: date("2026-12-28"),
            planned_at: None,
            remind_before_days: None,
            estimated_cost: None,
            garage: Some("Gara Mỹ Đình".to_owned()),
            technician: None,
            notes: None,
            destination_location_id: None,
            destination_address: Some("Mỹ Đình".to_owned()),
        },
        &creator,
    )
    .await?;
    let job_id = trip.maintenance_job_id.expect("job id");

    let started = trips::change_status(trip.id, TripStatus::Started, at("2026-12-28T08:30:00+07:00")).await?;
    assert_eq!(
        VehicleMaintenanceJob::find_or_fail(job_id).await?.status,
        MaintenanceStatus::InProgress
    );
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Maintenance
    );

    sync_from_trip_status(&started).await?;

    assert_eq!(
        VehicleMaintenanceJob::find_or_fail(job_id).await?.status,
        MaintenanceStatus::InProgress
    );
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Maintenance
    );

    let completed_job = complete_job(
        job_id,
        CompleteMaintenanceJob {
            actual_cost: Some(Decimal::from(4_500_000)),
            km_at_service: Some(Decimal::from(125_000)),
            next_service_date: Some(date("2027-03-28")),
            notes: Some("Đã thay dầu máy và lọc gió".to_owned()),
        },
    )
    .await?;

    assert_eq!(completed_job.status, MaintenanceStatus::Completed);
    assert!(completed_job.completed_at.is_some());
    assert_eq!(completed_job.actual_cost, Some(Decimal::from(4_500_000).with_scale(2)));
    assert_eq!(completed_job.km_at_service, Some(Decimal::from(125_000).with_scale(1)));
    assert_eq!(completed_job.next_service_date, Some(date("2027-03-28")));
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Available
    );

    let duplicate_complete = complete_job(
        job_id,
        CompleteMaintenanceJob {
            actual_cost: Some(Decimal::from(5_000_000)),
            km_at_service: None,
            next_service_date: None,
            notes: None,
        },
    )
    .await;
    assert_maintenance_error(duplicate_complete, MaintenanceError::AlreadyClosed);

    let cancelled_job = create!(VehicleMaintenanceJob::factory() {
        status: MaintenanceStatus::Cancelled,
    })
    .await?;
    let complete_cancelled = complete_job(
        cancelled_job.id,
        CompleteMaintenanceJob {
            actual_cost: Some(Decimal::from(1_000_000)),
            km_at_service: None,
            next_service_date: None,
            notes: None,
        },
    )
    .await;
    assert_maintenance_error(complete_cancelled, MaintenanceError::AlreadyClosed);

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_completing_same_maintenance_job_concurrently_succeed_only_once(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let creator = User::factory().create().await?;
        let vehicle = create!(Vehicle::factory() {
            plate_number: "29C-12345",
            availability: VehicleAvailability::Maintenance,
        })
        .await?;
        let job = create!(VehicleMaintenanceJob::factory() {
            vehicle: &vehicle,
            creator: &creator,
            status: MaintenanceStatus::InProgress,
        })
        .await?;

        let outcome = overlap(
            async || {
                complete_job(
                    job.id,
                    CompleteMaintenanceJob {
                        actual_cost: Some(Decimal::from(4_500_000)),
                        km_at_service: Some(Decimal::from(125_000)),
                        next_service_date: Some(date("2027-03-28")),
                        notes: None,
                    },
                )
                .await
            },
            async || {
                complete_job(
                    job.id,
                    CompleteMaintenanceJob {
                        actual_cost: Some(Decimal::from(5_200_000)),
                        km_at_service: Some(Decimal::from(125_500)),
                        next_service_date: Some(date("2027-04-01")),
                        notes: None,
                    },
                )
                .await
            },
        )
        .await?;

        assert_maintenance_error(outcome, MaintenanceError::AlreadyClosed);

        let saved_job = VehicleMaintenanceJob::find_or_fail(job.id).await?;
        assert_eq!(saved_job.status, MaintenanceStatus::Completed);
        assert_eq!(saved_job.actual_cost, Some(Decimal::from(4_500_000).with_scale(2)));
        assert_eq!(
            Vehicle::find_or_fail(vehicle.id).await?.availability,
            VehicleAvailability::Available
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn rejects_blank_or_overlong_maintenance_job_title(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;

    for invalid_title in ["   ".to_owned(), "a".repeat(256)] {
        let error = create_job_with_trip(
            NewMaintenanceJob {
                vehicle_id: vehicle.id,
                driver_id: None,
                job_type: MaintenanceJobType::Repair,
                priority: None,
                title: invalid_title,
                description: None,
                planned_date: date("2026-12-28"),
                planned_at: None,
                remind_before_days: None,
                estimated_cost: None,
                garage: None,
                technician: None,
                notes: None,
                destination_location_id: None,
                destination_address: None,
            },
            &creator,
        )
        .await;
        assert_maintenance_error(error, MaintenanceError::InvalidTitle);
    }

    Ok(())
}

#[laravel::test]
async fn bdsc_created_from_trip_resource_always_links_a_maintenance_job(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = create!(User::factory() { is_active: true }).await?;
    let role = Role::query()
        .filter(Role::name.eq("Quản lý điều phối"))
        .first_or_fail()
        .await?;
    app::actions::roles::sync_user_roles(admin.id, &[role.id]).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-BDSC-01" }).await?;
    let workshop = create!(Location::factory().workshop() { name: "Xưởng BDSC" }).await?;

    app.halogen()
        .call_resource_action::<TripResource, CreateBdscTripAction>(CreateBdscTripInput {
            vehicle_id: vehicle.id,
            driver_id: None,
            destination_location_id: Some(workshop.id),
            planned_at: Some(at("2026-12-28T08:00:00+07:00")),
            note: Some("Bảo dưỡng phanh".to_owned()),
            maintenance_types: vec!["repair".to_owned()],
            mode: "plan".to_owned(),
        })
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let trip = Trip::query()
        .filter(Trip::kind.eq(TripKind::Maintenance))
        .first_or_fail()
        .await?;
    assert_eq!(trip.status, TripStatus::Pending);
    let job_id = trip
        .maintenance_job_id
        .expect("BDSC trip must always link a maintenance job");
    let job = VehicleMaintenanceJob::find_or_fail(job_id).await?;
    assert_eq!(job.vehicle_id, vehicle.id);
    assert_eq!(job.job_type, MaintenanceJobType::Repair);
    assert_eq!(job.status, MaintenanceStatus::Pending);
    assert_eq!(job.planned_date.to_string(), "2026-12-28");
    assert_eq!(job.notes.as_deref(), Some("Bảo dưỡng phanh"));
    assert_eq!(
        Trip::query()
            .filter(Trip::maintenance_job_id.eq(job.id))
            .count()
            .await?,
        1
    );

    Ok(())
}
