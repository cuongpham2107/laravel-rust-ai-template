use app::actions::maintenance::{self, NewMaintenanceJob};
use app::actions::{overtime, roles};
use app::admin::resources::{
    ActivityLogResource, CompleteMaintenanceJobAction, CompleteMaintenanceJobInput, ConfirmOvertime,
    CreateMaintenanceJobWithTrip, DriverShiftResource, EndShiftAction, EndShiftOnBehalf, EndShiftOnBehalfInput,
    OvertimeRegistrationResource, RejectOvertime, UpdateMaintenancePlanAction, VehicleMaintenanceJobResource,
    ViewActivityLogDetail,
};
use app::models::{
    ActivityLog, Driver, DriverShift, MaintenanceJobType, MaintenancePriority, MaintenanceStatus, OvertimeRegistration,
    OvertimeStatus, Permission, Role, ShiftType, User, Vehicle, VehicleAvailability, VehicleMaintenanceJob,
};
use app::seeders;
use app::testing::overlap;
use halogen::Status;
use halogen::testing::{EntryName, prelude::*};
use laravel::http::StatusCode;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::{Value, json};

fn at(value: &str) -> Timestamp {
    value.parse().expect("valid timestamp")
}

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

async fn admin(role_name: &str) -> laravel::Result<User> {
    seeders::roles().await?;
    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, role_name).await?;
    Ok(admin)
}

fn component_named<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if map.get("name").and_then(Value::as_str) == Some(name) && map.contains_key("component") {
                return Some(value);
            }
            map.values().find_map(|child| component_named(child, name))
        }
        Value::Array(items) => items.iter().find_map(|child| component_named(child, name)),
        _ => None,
    }
}

async fn driver(name: &str) -> laravel::Result<(Driver, User)> {
    let user = create!(User::factory() {
        name: name,
        is_active: true,
    })
    .await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    Ok((driver, user))
}

async fn viewer_with(permissions: &[&str]) -> laravel::Result<User> {
    let role = create!(Role {
        name: format!("Chỉ xem {}", permissions.join(",")),
    })
    .await?;
    let permission_rows = Permission::query()
        .filter(Permission::name.is_in(permissions.iter().map(|name| (*name).to_owned())))
        .get()
        .await?;
    let ids = permission_rows
        .iter()
        .map(|permission| permission.id)
        .collect::<Vec<_>>();
    roles::sync_permissions(role.id, &ids).await?;
    let viewer = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(viewer.id, &[role.id]).await?;
    Ok(viewer)
}

#[laravel::test]
async fn driver_shift_calendar_infolist_filters_and_forbidden_end_shift(app: Application) -> laravel::Result<()> {
    let admin = admin("Quản lý điều phối").await?;
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let (driver_a, _) = driver("Tài xế ca tháng 12").await?;
    let (driver_b, _) = driver("Tài xế ca tháng 11").await?;
    let december = create!(DriverShift::factory() {
        driver: &driver_a,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-02T08:00:00+07:00"),
        ended_at: Some(at("2026-12-02T16:00:00+07:00")),
    })
    .await?;
    let november = create!(DriverShift::factory() {
        driver: &driver_a,
        shift_type: ShiftType::Full,
        started_at: at("2026-11-30T08:00:00+07:00"),
    })
    .await?;
    let other_driver_dec = create!(DriverShift::factory() {
        driver: &driver_b,
        shift_type: ShiftType::MorningHalf,
        started_at: at("2026-12-03T08:00:00+07:00"),
    })
    .await?;
    let morning = create!(DriverShift::factory() {
        driver: &driver_a,
        shift_type: ShiftType::MorningHalf,
        started_at: at("2026-12-04T08:00:00+07:00"),
        ended_at: Some(at("2026-12-04T12:00:00+07:00")),
    })
    .await?;

    let response = app
        .get(format!(
            "/admin/driver-shifts/calendar?year=2026&month=12&driver_id={}",
            driver_a.id
        ))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    response.component("Admin/DriverShiftCalendar").has("shifts");
    let props = response.page().props.clone();
    assert_eq!(props["year"].as_i64(), Some(2026));
    assert_eq!(props["month"].as_i64(), Some(12));
    let shifts = props["shifts"].as_array().expect("shifts array");
    let ids: Vec<u64> = shifts.iter().filter_map(|row| row["id"].as_u64()).collect();
    assert!(ids.contains(&december.id));
    assert!(ids.contains(&morning.id));
    assert!(!ids.contains(&november.id));
    assert!(!ids.contains(&other_driver_dec.id));
    assert!(
        shifts
            .iter()
            .any(|row| row["driver_name"].as_str() == Some("Tài xế ca tháng 12"))
    );

    let page = app
        .halogen()
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let serialized = serde_json::to_string(&page.page().props)?;
    assert!(serialized.contains("Xem dạng lịch"), "calendar button missing");
    page.resource::<DriverShiftResource>()
        .assert_table_filter_exists("search")
        .assert_table_filter_exists("driver_id")
        .assert_table_filter_exists("shift_type")
        .assert_table_filter_exists("status")
        .assert_table_filter_exists("start_date")
        .assert_table_filter_exists("end_date");

    let show = app
        .halogen()
        .show::<DriverShiftResource>(december.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    show.resource::<DriverShiftResource>()
        .assert_infolist_entry_exists(EntryName::computed("driver_name"))
        .assert_infolist_entry_exists(EntryName::computed("shift_type_label"))
        .assert_infolist_entry_exists(EntryName::computed("total_km"))
        .assert_infolist_entry_exists(EntryName::computed("legs"));
    let show_props = serde_json::to_value(show.page().props.clone())?;
    let legs_entry = component_named(&show_props, "legs").expect("legs repeatable entry");
    assert_eq!(legs_entry["component"], json!("RepeatableEntry"));
    let legs_labels = legs_entry["table"]
        .as_array()
        .expect("driver shift legs table")
        .iter()
        .filter_map(|column| column["label"].as_str())
        .collect::<Vec<_>>();
    for expected in ["Xe", "Mã chuyến", "Bắt đầu", "Kết thúc", "Km đầu", "Km cuối"] {
        assert!(
            legs_labels.contains(&expected),
            "missing shift trip column {expected}: {legs_labels:?}"
        );
    }

    let filtered = app
        .halogen()
        .filter_named("driver_id", driver_a.id)
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverShiftResource>()
        .assert_can_see_table_records([december.id, november.id])
        .assert_can_not_see_table_records([other_driver_dec.id]);

    let filtered = app
        .halogen()
        .filter_named("driver_id", driver_a.id)
        .filter_named("shift_type", "morning_half")
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverShiftResource>()
        .assert_can_see_table_records([morning.id])
        .assert_can_not_see_table_records([december.id]);

    let filtered = app
        .halogen()
        .filter_named("status", "ended")
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverShiftResource>()
        .assert_can_see_table_records([december.id, morning.id])
        .assert_can_not_see_table_records([november.id, other_driver_dec.id]);

    let filtered = app
        .halogen()
        .filter_named("start_date", "2026-12-02")
        .filter_named("end_date", "2026-12-02")
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverShiftResource>()
        .assert_can_see_table_records([december.id])
        .assert_can_not_see_table_records([november.id, other_driver_dec.id]);

    let filtered = app
        .halogen()
        .filter_named("search", "Tài xế ca tháng 11")
        .index::<DriverShiftResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverShiftResource>()
        .assert_can_see_table_records([other_driver_dec.id])
        .assert_can_not_see_table_records([december.id, november.id]);

    let viewer = viewer_with(&["ViewAny:DriverShift", "View:DriverShift"]).await?;
    app.get("/admin/driver-shifts/calendar?year=2026&month=12")
        .acting_as(&viewer)
        .await
        .assert_ok();
    app.halogen()
        .call_action::<DriverShiftResource, EndShiftAction>(
            november.id,
            EndShiftOnBehalfInput {
                end_km: Decimal::from(1_500),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<DriverShiftResource, EndShiftOnBehalf>(
            november.id,
            EndShiftOnBehalfInput {
                end_km: Decimal::from(1_500),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn overtime_filters_modals_and_concurrent_review(app: Application) -> laravel::Result<()> {
    let admin = admin("Quản lý điều phối").await?;
    let (driver_a, _) = driver("Tài xế tăng ca A").await?;
    let (driver_b, _) = driver("Tài xế tăng ca B").await?;

    let pending = overtime::register(
        driver_a.id,
        ShiftType::Full,
        date(2026, 12, 5),
        Some("Tăng cường cuối năm".to_owned()),
    )
    .await?;
    let confirmed = create!(OvertimeRegistration::factory() {
        driver: &driver_b,
        shift_type: ShiftType::MorningHalf,
        overtime_date: date(2026, 12, 6),
        status: OvertimeStatus::Confirmed,
        confirmed_at: Some(at("2026-12-05T09:00:00+07:00")),
        confirmed_by: Some(admin.id),
        notes: Some("Đã duyệt sớm".to_owned()),
    })
    .await?;
    let rejected = create!(OvertimeRegistration::factory() {
        driver: &driver_a,
        shift_type: ShiftType::NightHalf,
        overtime_date: date(2026, 12, 7),
        status: OvertimeStatus::Rejected,
        notes: Some("Không đủ xe".to_owned()),
    })
    .await?;

    let page = app
        .halogen()
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<OvertimeRegistrationResource>()
        .assert_table_filter_exists("search")
        .assert_table_filter_exists("driver_id")
        .assert_table_filter_exists("shift_type")
        .assert_table_filter_exists("status")
        .assert_table_filter_exists("start_date")
        .assert_table_filter_exists("end_date");

    let filtered = app
        .halogen()
        .filter_named("driver_id", driver_a.id)
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OvertimeRegistrationResource>()
        .assert_can_see_table_records([pending.id, rejected.id])
        .assert_can_not_see_table_records([confirmed.id]);

    let filtered = app
        .halogen()
        .filter_named("shift_type", "morning_half")
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OvertimeRegistrationResource>()
        .assert_can_see_table_records([confirmed.id])
        .assert_can_not_see_table_records([pending.id, rejected.id]);

    let filtered = app
        .halogen()
        .filter_named("status", "pending")
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OvertimeRegistrationResource>()
        .assert_can_see_table_records([pending.id])
        .assert_can_not_see_table_records([confirmed.id, rejected.id]);

    let filtered = app
        .halogen()
        .filter_named("start_date", "2026-12-06")
        .filter_named("end_date", "2026-12-06")
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OvertimeRegistrationResource>()
        .assert_can_see_table_records([confirmed.id])
        .assert_can_not_see_table_records([pending.id, rejected.id]);

    let filtered = app
        .halogen()
        .filter_named("search", "cuối năm")
        .index::<OvertimeRegistrationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OvertimeRegistrationResource>()
        .assert_can_see_table_records([pending.id])
        .assert_can_not_see_table_records([confirmed.id, rejected.id]);

    app.halogen()
        .call_action::<OvertimeRegistrationResource, ConfirmOvertime>(pending.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã duyệt đơn tăng ca.");
    assert_eq!(
        OvertimeRegistration::find_or_fail(pending.id).await?.status,
        OvertimeStatus::Confirmed
    );

    let reject_candidate = create!(OvertimeRegistration::factory() {
        driver: &driver_a,
        shift_type: ShiftType::Full,
        overtime_date: date(2026, 12, 8),
    })
    .await?;
    app.halogen()
        .call_action::<OvertimeRegistrationResource, RejectOvertime>(reject_candidate.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã từ chối đơn tăng ca.");
    assert_eq!(
        OvertimeRegistration::find_or_fail(reject_candidate.id).await?.status,
        OvertimeStatus::Rejected
    );

    let viewer = viewer_with(&["ViewAny:OvertimeRegistration", "View:OvertimeRegistration"]).await?;
    app.halogen()
        .call_action::<OvertimeRegistrationResource, ConfirmOvertime>(reject_candidate.id, ())
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<OvertimeRegistrationResource, RejectOvertime>(reject_candidate.id, ())
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn concurrent_overtime_review_allows_only_one_decision(_app: Application) -> laravel::Result<()> {
    app::testing::on_own_database(async || {
        seeders::roles().await?;
        let reviewer = create!(User::factory() { is_active: true }).await?;
        let role = Role::query()
            .filter(Role::name.eq("Quản lý điều phối"))
            .first_or_fail()
            .await?;
        roles::sync_user_roles(reviewer.id, &[role.id]).await?;
        let driver_user = create!(User::factory() { is_active: true }).await?;
        let driver = create!(Driver::factory() { user: &driver_user }).await?;
        let registration = overtime::register(driver.id, ShiftType::Full, date(2026, 12, 9), None).await?;

        let second = overlap(
            async || overtime::review(registration.id, true, &reviewer).await,
            async || overtime::review(registration.id, false, &reviewer).await,
        )
        .await?;

        let error = second.expect_err("second review must be refused after the first commits");
        assert_eq!(error.status(), StatusCode::CONFLICT);
        let saved = OvertimeRegistration::find_or_fail(registration.id).await?;
        assert_eq!(saved.status, OvertimeStatus::Confirmed);
        assert_eq!(saved.confirmed_by, Some(reviewer.id));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn maintenance_job_form_infolist_complete_modal_and_filters(app: Application) -> laravel::Result<()> {
    let admin = admin("Quản lý điều phối").await?;
    let vehicle = create!(Vehicle::factory() { availability: VehicleAvailability::Available }).await?;

    let trip = maintenance::create_job_with_trip(
        NewMaintenanceJob {
            vehicle_id: vehicle.id,
            driver_id: None,
            job_type: MaintenanceJobType::PeriodicMaintenance,
            priority: Some(MaintenancePriority::High),
            title: "Bảo dưỡng định kỳ 85.000 km".to_owned(),
            description: Some("Thay dầu và kiểm tra phanh".to_owned()),
            planned_date: date(2026, 12, 28),
            planned_at: None,
            remind_before_days: Some(3_i16),
            estimated_cost: Some(Decimal::from(4_000_000)),
            garage: Some("Gara Mỹ Đình".to_owned()),
            technician: Some("Nguyễn Văn Thợ".to_owned()),
            notes: Some("Ghi chú tạo phiếu".to_owned()),
            destination_location_id: None,
            destination_address: None,
        },
        &admin,
    )
    .await?;
    let mut job = VehicleMaintenanceJob::find_or_fail(trip.maintenance_job_id.expect("job link")).await?;
    update!(job {
        actual_cost: Some(Decimal::from(4_500_000)),
        km_at_service: Some(Decimal::from(85_000)),
        next_service_date: Some(date(2027, 3, 28)),
    })
    .await?;
    assert_eq!(job.actual_cost, Some(Decimal::from(4_500_000).with_scale(2)));
    assert_eq!(job.km_at_service, Some(Decimal::from(85_000).with_scale(1)));
    assert_eq!(job.garage.as_deref(), Some("Gara Mỹ Đình"));
    assert_eq!(job.technician.as_deref(), Some("Nguyễn Văn Thợ"));
    assert_eq!(job.next_service_date, Some(date(2027, 3, 28)));
    assert_eq!(trip.kind, app::models::TripKind::Maintenance);

    let show = app
        .halogen()
        .show::<VehicleMaintenanceJobResource>(job.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    show.resource::<VehicleMaintenanceJobResource>()
        .assert_infolist_entry_exists(VehicleMaintenanceJob::title)
        .assert_infolist_entry_exists(VehicleMaintenanceJob::status)
        .assert_infolist_entry_exists(VehicleMaintenanceJob::priority)
        .assert_infolist_entry_exists(VehicleMaintenanceJob::garage)
        .assert_infolist_entry_exists(VehicleMaintenanceJob::km_at_service)
        .assert_infolist_entry_exists(VehicleMaintenanceJob::next_service_date);

    let update_modal = app
        .halogen()
        .action_modal::<VehicleMaintenanceJobResource, UpdateMaintenancePlanAction>(job.id)
        .acting_as(&admin)
        .await
        .assert_action_modal();
    let fill = update_modal.fill.expect("update maintenance plan fill");
    assert_eq!(fill["planned_date"], json!("2026-12-28"));
    assert_eq!(fill["priority"], json!("high"));
    assert_eq!(fill["description"], json!("Thay dầu và kiểm tra phanh"));
    assert_eq!(fill["notes"], json!("Ghi chú tạo phiếu"));
    assert_eq!(fill["garage"], json!("Gara Mỹ Đình"));

    app.halogen()
        .call_action::<VehicleMaintenanceJobResource, CompleteMaintenanceJobAction>(
            job.id,
            CompleteMaintenanceJobInput {
                completed_at: Some(date(2026, 12, 26)),
                km_at_service: Some(Decimal::from(85_000)),
                actual_cost: Some(Decimal::from(4_500_000)),
                garage: Some("Gara Thăng Long".to_owned()),
                technician: Some("Trần Văn Sửa".to_owned()),
                notes: Some("Đã hoàn thành BDSC".to_owned()),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã hoàn thành phiếu bảo dưỡng.");

    let completed = VehicleMaintenanceJob::find_or_fail(job.id).await?;
    assert_eq!(completed.status, MaintenanceStatus::Completed);
    assert_eq!(completed.km_at_service, Some(Decimal::from(85_000).with_scale(1)));
    assert_eq!(completed.actual_cost, Some(Decimal::from(4_500_000).with_scale(2)));
    assert_eq!(completed.garage.as_deref(), Some("Gara Thăng Long"));
    assert_eq!(completed.technician.as_deref(), Some("Trần Văn Sửa"));
    assert_eq!(completed.notes.as_deref(), Some("Đã hoàn thành BDSC"));
    assert!(completed.completed_at.is_some());
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Available
    );

    let repair = create!(VehicleMaintenanceJob::factory() {
        vehicle: &vehicle,
        job_type: MaintenanceJobType::Repair,
        priority: MaintenancePriority::Urgent,
        title: "Sửa gấp hệ thống phanh".to_owned(),
        planned_date: date(2027, 1, 5),
        creator: &admin,
    })
    .await?;

    let page = app
        .halogen()
        .index::<VehicleMaintenanceJobResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<VehicleMaintenanceJobResource>()
        .assert_header_action_hidden::<CreateMaintenanceJobWithTrip>()
        .assert_computed_column_exists("bdsc_trip_code")
        .assert_table_filter_exists("search")
        .assert_table_filter_exists("status")
        .assert_table_filter_exists("job_type")
        .assert_table_filter_exists("priority")
        .assert_table_filter_exists("planned_from")
        .assert_table_filter_exists("planned_to");

    let filtered = app
        .halogen()
        .filter_named("status", "completed")
        .index::<VehicleMaintenanceJobResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleMaintenanceJobResource>()
        .assert_can_see_table_records([job.id])
        .assert_can_not_see_table_records([repair.id]);

    let filtered = app
        .halogen()
        .filter_named("job_type", "repair")
        .index::<VehicleMaintenanceJobResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleMaintenanceJobResource>()
        .assert_can_see_table_records([repair.id])
        .assert_can_not_see_table_records([job.id]);

    let filtered = app
        .halogen()
        .filter_named("priority", "urgent")
        .index::<VehicleMaintenanceJobResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleMaintenanceJobResource>()
        .assert_can_see_table_records([repair.id])
        .assert_can_not_see_table_records([job.id]);

    let viewer = viewer_with(&["ViewAny:VehicleMaintenanceJob", "View:VehicleMaintenanceJob"]).await?;
    app.halogen()
        .call_action::<VehicleMaintenanceJobResource, CompleteMaintenanceJobAction>(
            repair.id,
            CompleteMaintenanceJobInput {
                completed_at: None,
                km_at_service: None,
                actual_cost: None,
                garage: None,
                technician: None,
                notes: None,
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn activity_log_filters_detail_modal_and_forbidden(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;
    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;
    app.travel_to(at("2026-12-15T10:00:00+07:00"));

    let updated = create!(ActivityLog::factory() {
        actor: &super_admin,
        subject_type: "order",
        subject_id: 42_u64,
        event: "updated",
        description: "Cập nhật đơn hàng ASG-100",
        properties: json!({
            "order_code": "ASG-100",
            "attributes": { "status": { "old": "pending", "new": "confirmed" } }
        }),
    })
    .await?;
    let created = create!(ActivityLog::factory() {
        actor: &super_admin,
        subject_type: "order",
        subject_id: 42_u64,
        event: "created",
        description: "Tạo đơn hàng ASG-100",
        properties: json!({ "order_code": "ASG-100" }),
    })
    .await?;
    let other = create!(ActivityLog::factory() {
        actor: &billing_staff,
        subject_type: "vehicle",
        subject_id: 9_u64,
        event: "updated",
        description: "Cập nhật xe khác",
        properties: json!({ "plate_number": "29C-99999" }),
    })
    .await?;

    app.get("/admin/activity-log")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();

    let page = app
        .halogen()
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    page.resource::<ActivityLogResource>()
        .assert_table_filter_exists("search")
        .assert_table_filter_exists("event")
        .assert_table_filter_exists("subject_type")
        .assert_table_filter_exists("causer_id")
        .assert_table_filter_exists("created_from")
        .assert_table_filter_exists("created_until");

    let filtered = app
        .halogen()
        .filter_named("event", "updated")
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    filtered
        .resource::<ActivityLogResource>()
        .assert_can_see_table_records([updated.id, other.id])
        .assert_can_not_see_table_records([created.id]);

    let filtered = app
        .halogen()
        .filter_named("subject_type", "order")
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    filtered
        .resource::<ActivityLogResource>()
        .assert_can_see_table_records([updated.id, created.id])
        .assert_can_not_see_table_records([other.id]);

    let filtered = app
        .halogen()
        .filter_named("causer_id", super_admin.id)
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    filtered
        .resource::<ActivityLogResource>()
        .assert_can_see_table_records([updated.id, created.id])
        .assert_can_not_see_table_records([other.id]);

    let filtered = app
        .halogen()
        .filter_named("created_from", "2026-12-15")
        .filter_named("created_until", "2026-12-15")
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    filtered
        .resource::<ActivityLogResource>()
        .assert_can_see_table_records([updated.id, created.id, other.id]);

    let filtered = app
        .halogen()
        .filter_named("search", "ASG-100")
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    filtered
        .resource::<ActivityLogResource>()
        .assert_can_see_table_records([updated.id, created.id])
        .assert_can_not_see_table_records([other.id]);

    let listing = app
        .halogen()
        .index::<ActivityLogResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen();
    listing
        .resource::<ActivityLogResource>()
        .assert_record_action_visible::<ViewActivityLogDetail>(updated.id);

    let modal_response = app
        .halogen()
        .action_modal::<ActivityLogResource, ViewActivityLogDetail>(updated.id)
        .acting_as(&super_admin)
        .await;
    let modal_response = modal_response.assert_ok();
    let body = String::from_utf8_lossy(modal_response.bytes()).to_string();
    assert!(body.contains("Trường dữ liệu"), "missing diff table: {body}");
    assert!(body.contains("Trạng thái"), "missing Vietnamese field label: {body}");
    assert!(body.contains("pending"), "missing old value: {body}");
    assert!(body.contains("confirmed"), "missing new value: {body}");
    assert!(
        body.contains("Cập nhật đơn hàng ASG-100"),
        "missing modal description: {body}"
    );
    assert!(body.contains("Tạo đơn hàng ASG-100"), "missing timeline event: {body}");

    let viewer = viewer_with(&["ViewAny:ActivityLog", "View:ActivityLog"]).await?;
    let _ = viewer;

    Ok(())
}
