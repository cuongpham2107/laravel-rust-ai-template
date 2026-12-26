use app::actions::checkpoints::{self, RecordCheckpoint};
use app::actions::km_reports::{self, NewKmReport};
use app::actions::overtime;
use app::actions::roles;
use app::actions::shifts::{self, OpenShift};
use app::admin::resources::{
    BulkCreateShifts, BulkCreateShiftsInput, CancelRunningTrip, CancelRunningTripInput, CompleteMaintenanceJobAction,
    CompleteMaintenanceJobInput, ConfirmOvertime, CreateMaintenanceJobInput, CreateMaintenanceJobWithTrip,
    CreateTrackingLink, DeleteDraftOrder, DriverShiftResource, EditTripCheckpoint, EditTripCheckpointInput,
    EndShiftOnBehalf, EndShiftOnBehalfInput, HandoverTrip, HandoverTripInput, ImportOrderPackagesAction,
    ImportOrderPackagesInput, OrderResource, OvertimeRegistrationResource, RejectOvertime, ReplicateOrder,
    ResolveKmReportActionInput, ResolveTripKmReport, TripResource, VehicleMaintenanceJobResource,
};
use app::models::{
    CheckpointType, Driver, DriverShift, MaintenanceStatus, Order, OvertimeRegistration, OvertimeStatus, Permission,
    Role, RouteStop, ShiftType, StopKind, Trip, TripCheckpoint, TripKmReport, TripLeg, TripStatus, User, Vehicle,
    VehicleAvailability, VehicleMaintenanceJob, VehicleOwnership,
};
use app::seeders;
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn run_large_test(name: &'static str, test: impl AsyncFnOnce(Application) -> laravel::Result<()> + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(move || {
            laravel::testing::__run(async move {
                let application = app::testing::create();
                laravel::testing::__seed_test(&application, name);
                application
                    .scope(async || test(application.clone()).await)
                    .await
                    .expect("test failed");
            });
        })
        .expect("spawn test thread")
        .join()
        .expect("test thread panicked");
}

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

async fn admin() -> laravel::Result<User> {
    seeders::roles().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    assign_role(&user, "Quản lý điều phối").await?;
    Ok(user)
}

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;
    create!(Driver::factory() { user: &user }).await
}

async fn driver_for_vehicle(vehicle: &Vehicle) -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;
    create!(Driver::factory() { user: &user, vehicle: vehicle }).await
}

fn mark(
    trip_id: u64,
    driver_id: u64,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
    km_reading: Decimal,
    occurred_at: Timestamp,
) -> RecordCheckpoint {
    RecordCheckpoint {
        trip_id,
        driver_id,
        checkpoint_type,
        stop_id,
        km_reading: Some(km_reading),
        occurred_at: Some(occurred_at),
        voice_note: None,
        photo_paths: Vec::new(),
    }
}

struct RunningCargo {
    trip: Trip,
    driver: Driver,
    arrived_pickup: TripCheckpoint,
}

async fn start_cargo_at_pickup() -> laravel::Result<RunningCargo> {
    Box::pin(async {
        let order = Order::factory().create().await?;
        let pickup = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
        let _delivery =
            create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
        let vehicle = create!(Vehicle::factory() {
            ownership: VehicleOwnership::Company,
            odometer_km: km(1_000),
        })
        .await?;
        let driver = driver_for_vehicle(&vehicle).await?;
        shifts::open(OpenShift {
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
        })
        .await?;
        checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::Started,
            None,
            km(1_000),
            at("2026-10-21T08:00:00+07:00"),
        ))
        .await?;
        let arrived_pickup = checkpoints::record(mark(
            trip.id,
            driver.id,
            CheckpointType::ArrivedPickup,
            Some(pickup.id),
            km(1_020),
            at("2026-10-21T08:10:00+07:00"),
        ))
        .await?;

        Ok(RunningCargo {
            trip,
            driver,
            arrived_pickup,
        })
    })
    .await
}

#[laravel::test]
async fn order_resource_filters_status_and_imports_packages(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let now = laravel::now().timestamp();

        let completed = create!(Order::factory() { order_code: "ASG-COMPLETED" }).await?;
        create!(Trip::factory() {
            order: &completed,
            status: TripStatus::Cancelled,
            delivered_at: now,
            cancelled_at: now,
        })
        .await?;
        let cancelled = create!(Order::factory() { order_code: "ASG-CANCELLED" }).await?;
        create!(Trip::factory() {
            order: &cancelled,
            status: TripStatus::Cancelled,
            cancelled_at: now,
        })
        .await?;

        let page = app
            .halogen()
            .filter_named("status", "completed")
            .index::<OrderResource>()
            .acting_as(&admin)
            .await
            .assert_halogen();
        page.resource::<OrderResource>()
            .assert_can_see_table_records([completed.id])
            .assert_can_not_see_table_records([cancelled.id]);

        let page = app
            .halogen()
            .filter_named("status", "cancelled")
            .index::<OrderResource>()
            .acting_as(&admin)
            .await
            .assert_halogen();
        page.resource::<OrderResource>()
            .assert_can_see_table_records([cancelled.id])
            .assert_can_not_see_table_records([completed.id]);

        let importable = create!(Order::factory() { order_code: "ASG-100" }).await?;
        let bytes = app::testing::xlsx(
            "1.1 Mẫu Upload dữ liệu cân kiện",
            &[&["PCS", "Mã đơn hàng", "GW"], &["12", "ASG-100", "450"]],
        );
        let upload = app
            .post(format!(
                "/admin/uploads?resource=orders&action={}&field=file",
                <ImportOrderPackagesAction as halogen::action::ActionName>::NAME
            ))
            .acting_as(&admin)
            .attach("file", Attachment::from_data(bytes, "orders.xlsx"))
            .await;
        let token = upload.assert_upload_token();

        app.halogen()
            .call_resource_action::<OrderResource, ImportOrderPackagesAction>(ImportOrderPackagesInput { file: token })
            .acting_as(&admin)
            .with_cookies_from(&upload)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã nhập 1 dòng cân kiện.");

        let refreshed = Order::find_or_fail(importable.id).await?;
        assert_eq!(refreshed.total_packages, Some(12));
        assert_eq!(refreshed.total_weight, Some(km(450)));

        Ok(())
    })
    .await
}

#[test]
fn trip_resource_hands_over_running_trip() {
    run_large_test("trip_resource_hands_over_running_trip", async |app: Application| {
        let admin = admin().await?;
        let handover_run = start_cargo_at_pickup().await?;
        app.halogen()
            .call_action::<TripResource, HandoverTrip>(
                handover_run.trip.id,
                HandoverTripInput {
                    km: km(1_040),
                    reason: Some("shift_handover".to_owned()),
                    note: Some("Bàn giao ca".to_owned()),
                    receiver_id: None,
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã bàn giao chuyến.");
        let handed = Trip::find_or_fail(handover_run.trip.id).await?;
        assert_eq!(handed.status, TripStatus::Handover);
        assert_eq!(handed.driver_id, None);
        let leg = TripLeg::query()
            .filter(TripLeg::trip_id.eq(handover_run.trip.id))
            .first_or_fail()
            .await?;
        assert_eq!(leg.end_km, Some(km(1_040)));

        Ok(())
    });
}

#[laravel::test]
async fn trip_resource_edits_historical_checkpoint(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let edit_run = start_cargo_at_pickup().await?;
        app.halogen()
            .call_action::<TripResource, EditTripCheckpoint>(
                edit_run.trip.id,
                EditTripCheckpointInput {
                    checkpoint_id: edit_run.arrived_pickup.id,
                    km_reading: Some(km(1_025)),
                    adjusted_at: None,
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã sửa mốc lịch sử.");
        let edited = TripCheckpoint::find_or_fail(edit_run.arrived_pickup.id).await?;
        assert_eq!(edited.km_reading, Some(km(1_025)));

        Ok(())
    })
    .await
}

#[test]
fn trip_resource_cancels_running_trip_with_km() {
    run_large_test(
        "trip_resource_cancels_running_trip_with_km",
        async |app: Application| {
            let admin = admin().await?;
            let cancel_run = start_cargo_at_pickup().await?;
            app.halogen()
                .call_action::<TripResource, CancelRunningTrip>(
                    cancel_run.trip.id,
                    CancelRunningTripInput {
                        km: km(1_040),
                        reason: "Khách hủy".to_owned(),
                    },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã hủy chuyến đang chạy.");
            let cancelled = Trip::find_or_fail(cancel_run.trip.id).await?;
            assert_eq!(cancelled.status, TripStatus::Cancelled);
            assert_eq!(cancelled.cancel_reason.as_deref(), Some("Khách hủy"));

            Ok(())
        },
    );
}

#[laravel::test]
async fn trip_resource_resolves_pending_km_report(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let report_run = start_cargo_at_pickup().await?;
        let report = km_reports::report(NewKmReport {
            trip_id: report_run.trip.id,
            driver_id: report_run.driver.id,
            checkpoint_id: Some(report_run.arrived_pickup.id),
            reported_km: km(1_030),
            note: None,
            photo_path: None,
        })
        .await?;
        app.halogen()
            .call_action::<TripResource, ResolveTripKmReport>(
                report_run.trip.id,
                ResolveKmReportActionInput {
                    report_id: Some(report.id),
                    checkpoint_id: Some(report_run.arrived_pickup.id),
                    new_km: Some(km(1_030)),
                    pending_start_km: None,
                    previous_checkpoint_id: None,
                    previous_new_km: None,
                    admin_note: Some("Sửa theo đồng hồ".to_owned()),
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã xử lý báo sai km.");
        let resolved = TripKmReport::find_or_fail(report.id).await?;
        assert_eq!(resolved.status, app::models::KmReportStatus::Resolved);
        assert_eq!(resolved.resolved_by, Some(admin.id));
        let corrected = TripCheckpoint::find_or_fail(report_run.arrived_pickup.id).await?;
        assert_eq!(corrected.km_reading, Some(km(1_030)));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn trip_resource_creates_public_tracking_link(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let link_trip = Trip::factory().create().await?;
        app.halogen()
            .call_action::<TripResource, CreateTrackingLink>(link_trip.id, ())
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã tạo link theo dõi");

        Ok(())
    })
    .await
}

#[test]
fn driver_shift_resource_bulk_creates_and_ends_shifts_on_behalf() {
    run_large_test(
        "driver_shift_resource_bulk_creates_and_ends_shifts_on_behalf",
        async |app: Application| {
            let admin = admin().await?;
            let driver_a = active_driver().await?;
            let driver_b = active_driver().await?;

            app.halogen()
                .call_resource_action::<DriverShiftResource, BulkCreateShifts>(BulkCreateShiftsInput {
                    driver_ids: vec![driver_a.id, driver_b.id],
                    shift_type: "full".to_owned(),
                    vehicle_id: None,
                })
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã tạo 2 ca.");
            assert_eq!(
                DriverShift::query()
                    .filter(DriverShift::driver_id.is_in([driver_a.id, driver_b.id]))
                    .count()
                    .await?,
                2
            );

            let order = Order::factory().create().await?;
            let pickup =
                create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1_i16 }).await?;
            let _delivery =
                create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1_i16 }).await?;
            let vehicle = create!(Vehicle::factory() {
                ownership: VehicleOwnership::Company,
                odometer_km: km(1_000),
            })
            .await?;
            let driver = driver_for_vehicle(&vehicle).await?;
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
            })
            .await?;
            checkpoints::record(mark(
                trip.id,
                driver.id,
                CheckpointType::Started,
                None,
                km(1_000),
                at("2026-10-21T08:00:00+07:00"),
            ))
            .await?;
            checkpoints::record(mark(
                trip.id,
                driver.id,
                CheckpointType::ArrivedPickup,
                Some(pickup.id),
                km(1_020),
                at("2026-10-21T08:10:00+07:00"),
            ))
            .await?;
            checkpoints::record(mark(
                trip.id,
                driver.id,
                CheckpointType::LeftPickup,
                Some(pickup.id),
                km(1_020),
                at("2026-10-21T08:20:00+07:00"),
            ))
            .await?;

            app.halogen()
                .call_action::<DriverShiftResource, EndShiftOnBehalf>(
                    shift.id,
                    EndShiftOnBehalfInput { end_km: km(1_040) },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã kết thúc ca hộ.");

            assert!(DriverShift::find_or_fail(shift.id).await?.ended_at.is_some());
            let handed = Trip::find_or_fail(trip.id).await?;
            assert_eq!(handed.status, TripStatus::Handover);
            assert_eq!(handed.driver_id, None);
            let leg = TripLeg::query()
                .filter(TripLeg::trip_id.eq(trip.id))
                .first_or_fail()
                .await?;
            assert_eq!(leg.end_km, Some(km(1_040)));

            Ok(())
        },
    );
}

#[laravel::test]
async fn overtime_resource_confirms_and_rejects_registrations(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let driver = active_driver().await?;
        let confirmed = overtime::register(driver.id, ShiftType::Full, date(2026, 12, 5), None).await?;
        let rejected = overtime::register(driver.id, ShiftType::Full, date(2026, 12, 6), None).await?;

        app.halogen()
            .call_action::<OvertimeRegistrationResource, ConfirmOvertime>(confirmed.id, ())
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã duyệt đơn tăng ca.");
        let confirmed_saved = OvertimeRegistration::find_or_fail(confirmed.id).await?;
        assert_eq!(confirmed_saved.status, OvertimeStatus::Confirmed);
        assert_eq!(confirmed_saved.confirmed_by, Some(admin.id));

        app.halogen()
            .call_action::<OvertimeRegistrationResource, RejectOvertime>(rejected.id, ())
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã từ chối đơn tăng ca.");
        let rejected_saved = OvertimeRegistration::find_or_fail(rejected.id).await?;
        assert_eq!(rejected_saved.status, OvertimeStatus::Rejected);
        assert_eq!(rejected_saved.confirmed_by, Some(admin.id));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn maintenance_resource_creates_job_with_trip_and_completes_it(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        let admin = admin().await?;
        let vehicle = Vehicle::factory().create().await?;

        app.halogen()
            .call_resource_action::<VehicleMaintenanceJobResource, CreateMaintenanceJobWithTrip>(
                CreateMaintenanceJobInput {
                    vehicle_id: vehicle.id,
                    title: "Bảo dưỡng định kỳ 125.000 km".to_owned(),
                    planned_date: date(2026, 12, 28),
                    driver_id: None,
                    job_type: Some("periodic_maintenance".to_owned()),
                    priority: Some("high".to_owned()),
                    description: Some("Thay dầu và kiểm tra phanh".to_owned()),
                    remind_before_days: Some(3),
                    estimated_cost: Some(km(4_000_000)),
                    garage: Some("Gara Mỹ Đình".to_owned()),
                    technician: None,
                    notes: None,
                    destination_location_id: None,
                    destination_address: None,
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen();

        let job = VehicleMaintenanceJob::query()
            .filter(VehicleMaintenanceJob::title.eq("Bảo dưỡng định kỳ 125.000 km"))
            .first_or_fail()
            .await?;
        assert_eq!(job.status, MaintenanceStatus::Pending);
        assert_eq!(job.vehicle_id, vehicle.id);
        let trip = Trip::query()
            .filter(Trip::maintenance_job_id.eq(job.id))
            .first_or_fail()
            .await?;
        assert_eq!(trip.status, TripStatus::Pending);

        app.halogen()
            .call_action::<VehicleMaintenanceJobResource, CompleteMaintenanceJobAction>(
                job.id,
                CompleteMaintenanceJobInput {
                    completed_at: Some(laravel::time::civil::date(2026, 10, 22)),
                    actual_cost: Some(km(4_200_000)),
                    km_at_service: Some(km(125_000)),
                    garage: Some("Gara Nội Bài".to_owned()),
                    technician: Some("Anh Nam".to_owned()),
                    notes: Some("Đã thay dầu".to_owned()),
                },
            )
            .acting_as(&admin)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Success, "Đã hoàn thành phiếu bảo dưỡng.");

        let completed = VehicleMaintenanceJob::find_or_fail(job.id).await?;
        assert_eq!(completed.status, MaintenanceStatus::Completed);
        assert_eq!(completed.actual_cost, Some(km(4_200_000)));
        assert_eq!(completed.notes.as_deref(), Some("Đã thay dầu"));
        assert!(completed.completed_at.is_some());
        assert_eq!(
            Vehicle::find_or_fail(vehicle.id).await?.availability,
            VehicleAvailability::Available
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn viewer_only_role_is_forbidden_on_operations_actions(app: Application) -> laravel::Result<()> {
    Box::pin(async {
        seeders::roles().await?;
        let role = create!(Role {
            name: "Chỉ xem vận hành",
        })
        .await?;
        let permission_names = [
            "ViewAny:Order",
            "View:Order",
            "ViewAny:Trip",
            "View:Trip",
            "ViewAny:DriverShift",
            "View:DriverShift",
            "ViewAny:OvertimeRegistration",
            "View:OvertimeRegistration",
            "ViewAny:VehicleMaintenanceJob",
            "View:VehicleMaintenanceJob",
            "ViewAny:TripKmReport",
            "View:TripKmReport",
        ];
        let permissions = Permission::query()
            .filter(Permission::name.is_in(permission_names))
            .get()
            .await?;
        let permission_ids = permissions.iter().map(|permission| permission.id).collect::<Vec<_>>();
        roles::sync_permissions(role.id, &permission_ids).await?;
        let viewer = create!(User::factory() { is_active: true }).await?;
        roles::sync_user_roles(viewer.id, &[role.id]).await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as(&viewer)
            .await
            .assert_ok();
        app.halogen()
            .index::<TripResource>()
            .acting_as(&viewer)
            .await
            .assert_ok();
        app.halogen()
            .index::<DriverShiftResource>()
            .acting_as(&viewer)
            .await
            .assert_ok();
        app.halogen()
            .index::<OvertimeRegistrationResource>()
            .acting_as(&viewer)
            .await
            .assert_ok();
        app.halogen()
            .index::<VehicleMaintenanceJobResource>()
            .acting_as(&viewer)
            .await
            .assert_ok();

        let order = Order::factory().create().await?;
        let trip = Trip::factory().create().await?;
        let shift = DriverShift::factory().create().await?;
        let overtime = OvertimeRegistration::factory().create().await?;
        let job = VehicleMaintenanceJob::factory().create().await?;

        app.halogen()
            .call_action::<OrderResource, DeleteDraftOrder>(order.id, ())
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<OrderResource, ReplicateOrder>(order.id, ())
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_resource_action::<OrderResource, ImportOrderPackagesAction>(ImportOrderPackagesInput {
                file: "missing.xlsx".to_owned(),
            })
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<TripResource, ResolveTripKmReport>(
                trip.id,
                ResolveKmReportActionInput {
                    report_id: None,
                    checkpoint_id: None,
                    new_km: None,
                    pending_start_km: None,
                    previous_checkpoint_id: None,
                    previous_new_km: None,
                    admin_note: None,
                },
            )
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<DriverShiftResource, EndShiftOnBehalf>(shift.id, EndShiftOnBehalfInput { end_km: km(1_000) })
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_resource_action::<DriverShiftResource, BulkCreateShifts>(BulkCreateShiftsInput {
                driver_ids: vec![shift.driver_id],
                shift_type: "full".to_owned(),
                vehicle_id: None,
            })
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<OvertimeRegistrationResource, ConfirmOvertime>(overtime.id, ())
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_resource_action::<VehicleMaintenanceJobResource, CreateMaintenanceJobWithTrip>(
                CreateMaintenanceJobInput {
                    vehicle_id: job.vehicle_id,
                    title: "Không được tạo".to_owned(),
                    planned_date: date(2026, 12, 28),
                    driver_id: None,
                    job_type: None,
                    priority: None,
                    description: None,
                    remind_before_days: None,
                    estimated_cost: None,
                    garage: None,
                    technician: None,
                    notes: None,
                    destination_location_id: None,
                    destination_address: None,
                },
            )
            .acting_as(&viewer)
            .await
            .assert_forbidden();
        app.halogen()
            .call_action::<VehicleMaintenanceJobResource, CompleteMaintenanceJobAction>(
                job.id,
                CompleteMaintenanceJobInput {
                    completed_at: None,
                    actual_cost: None,
                    km_at_service: None,
                    garage: None,
                    technician: None,
                    notes: None,
                },
            )
            .acting_as(&viewer)
            .await
            .assert_forbidden();

        Ok(())
    })
    .await
}
