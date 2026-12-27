use app::actions::roles;
use app::admin::pages::VehicleDispatchBoard;
use app::models::{
    Driver, DriverShift, Order, Permission, Role, ShiftType, ShiftVehicle, Trip, TripKmReport, TripStatus, User,
    Vehicle, VehicleAvailability,
};
use app::seeders;
use halogen::testing::prelude::*;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

fn strings(value: &Value, pointer: &str) -> Vec<String> {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("tripCode").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn dispatch_board_props_filter_today_group_vehicles_and_show_action_required(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-01T01:00:00+07:00"));
    seeders::roles().await?;
    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Quản lý điều phối").await?;

    let today_order = create!(Order::factory() {
        order_code: "TODAY-001",
        planned_loading_at: Some(at("2026-12-01T06:00:00+07:00")),
    })
    .await?;
    let yesterday_order = create!(Order::factory() {
        order_code: "YEST-001",
        planned_loading_at: Some(at("2026-11-30T23:00:00+07:00")),
    })
    .await?;

    let running_vehicle = create!(Vehicle::factory() { plate_number: "29C-RUN" }).await?;
    let running_trip = create!(Trip::factory() {
        vehicle: &running_vehicle,
        status: TripStatus::Delivering,
        started_at: at("2026-12-01T00:30:00+07:00"),
    })
    .await?;
    let idle_vehicle = create!(Vehicle::factory() { plate_number: "29C-IDLE" }).await?;
    let maintenance_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-MAINT",
        availability: VehicleAvailability::Maintenance,
    })
    .await?;
    let handover_vehicle = create!(Vehicle::factory() { plate_number: "29C-HAND" }).await?;
    let handover_order = create!(Order::factory() { order_code: "HAND-001" }).await?;
    let handover_trip = create!(Trip::factory() {
        order: &handover_order,
        vehicle: &handover_vehicle,
        status: TripStatus::Handover,
        started_at: at("2026-12-01T00:10:00+07:00"),
    })
    .await?;

    let driver = Driver::factory().create().await?;
    let km_report = create!(TripKmReport::factory() {
        trip: &running_trip,
        driver: &driver,
        vehicle_id: Some(running_vehicle.id),
        reported_km: Decimal::from(1_020),
        system_km: Some(Decimal::from(1_000)),
    })
    .await?;

    let page = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page
        .page()
        .props
        .get("props")
        .cloned()
        .expect("custom page props are present");

    assert_eq!(props.get("date").and_then(Value::as_str), Some("2026-12-01"));
    assert_eq!(props.get("dateLabel").and_then(Value::as_str), Some("Hôm nay"));
    assert_eq!(props.get("today").and_then(Value::as_str), Some("2026-12-01"));
    let props_value = props.clone();

    let orders = props
        .get("orders")
        .and_then(Value::as_array)
        .expect("orders prop is present");
    let order_codes = orders
        .iter()
        .filter_map(|row| row.get("orderCode").and_then(Value::as_str))
        .collect::<Vec<_>>();
    assert!(order_codes.contains(&today_order.order_code.as_str()));
    assert!(!order_codes.contains(&yesterday_order.order_code.as_str()));

    let groups = props
        .get("vehicleGroups")
        .and_then(Value::as_array)
        .expect("vehicleGroups prop is present");
    let group_plates = |key: &str| {
        groups
            .iter()
            .find(|group| group.get("key").and_then(Value::as_str) == Some(key))
            .and_then(|group| group.get("vehicles").and_then(Value::as_array))
            .into_iter()
            .flatten()
            .filter_map(|vehicle| vehicle.get("plateNumber").and_then(Value::as_str))
            .collect::<Vec<_>>()
    };
    let running = group_plates("running");
    let idle = group_plates("idle");
    let maintenance = group_plates("maintenance");
    assert!(running.contains(&running_vehicle.plate_number.as_str()));
    assert!(!running.contains(&handover_vehicle.plate_number.as_str()));
    assert!(idle.contains(&idle_vehicle.plate_number.as_str()));
    assert!(idle.contains(&handover_vehicle.plate_number.as_str()));
    assert!(maintenance.contains(&maintenance_vehicle.plate_number.as_str()));

    assert!(
        strings(&props_value, "/actionRequired/handoverTrips").contains(&handover_trip.trip_code),
        "handover trip must be listed"
    );
    let pending_reports = props_value
        .pointer("/actionRequired/pendingKmReports")
        .and_then(Value::as_array)
        .expect("pendingKmReports prop is present");
    assert!(
        pending_reports
            .iter()
            .any(|report| report.get("id").and_then(Value::as_u64) == Some(km_report.id)),
        "pending km report must be listed"
    );
    let _ = running_trip;

    Ok(())
}

#[laravel::test]
async fn dispatch_board_denies_users_without_dispatch_permission(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let outsider = create!(User::factory() { is_active: true }).await?;

    app.halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&outsider)
        .await
        .assert_forbidden();

    let role = create!(Role {
        name: "Chỉ xem điều phối",
    })
    .await?;
    let permissions = Permission::query()
        .filter(Permission::name.is_in(["ViewAny:Order", "ViewAny:Trip", "View:VehicleDispatchBoard"]))
        .get()
        .await?;
    roles::sync_permissions(
        role.id,
        &permissions.iter().map(|permission| permission.id).collect::<Vec<_>>(),
    )
    .await?;
    let viewer = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(viewer.id, &[role.id]).await?;
    let order = Order::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;

    app.halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&viewer)
        .await
        .assert_ok();
    app.post("/admin/vehicle-dispatch-board/assign-order")
        .json(json!({ "order_id": order.id, "vehicle_id": vehicle.id }))
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn dispatch_board_keeps_sent_pending_plan_and_resets_ended_shift_vehicle(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-01T09:00:00+07:00"));
    seeders::roles().await?;
    let manager = create!(User::factory() { is_active: true }).await?;
    assign_role(&manager, "Quản lý điều phối").await?;
    let order = create!(Order::factory() {
        order_code: "PLAN-SENT-01",
        planned_loading_at: Some(at("2026-12-01T08:30:00+07:00")),
        creator: &manager,
    })
    .await?;
    let planned_vehicle = create!(Vehicle::factory() { plate_number: "29C-PLAN" }).await?;
    let _trip = create!(Trip::factory() {
        order: &order,
        vehicle: &planned_vehicle,
        status: TripStatus::Pending,
        sent_at: Some(at("2026-12-01T08:00:00+07:00")),
    })
    .await?;
    let idle_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-READY",
        availability: VehicleAvailability::Available,
    })
    .await?;
    let driver = create!(Driver::factory() {
        user: &create!(User::factory() { name: "Lái xe ca sáng".to_owned() }).await?,
    })
    .await?;
    let shift = create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-01T07:30:00+07:00"),
    })
    .await?;
    create!(ShiftVehicle::factory() {
        shift: &shift,
        vehicle: &idle_vehicle,
        started_at: at("2026-12-01T07:30:00+07:00"),
    })
    .await?;

    let page = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props["props"].clone();
    assert!(
        props["plans"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["orderCode"].as_str() == Some("PLAN-SENT-01"))
    );
    let idle = props["vehicles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-READY"))
        .cloned()
        .expect("idle vehicle row");
    assert_eq!(idle["driverName"].as_str(), Some("Lái xe ca sáng"));
    assert_eq!(idle["boardStatus"].as_str(), Some("ready"));
    assert_eq!(idle["boardStatusLabel"].as_str(), Some("Sẵn sàng"));

    let mut shift = DriverShift::find_or_fail(shift.id).await?;
    update!(shift {
        ended_at: Some(at("2026-12-01T08:30:00+07:00"))
    })
    .await?;
    let page = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props["props"].clone();
    let idle = props["vehicles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-READY"))
        .cloned()
        .expect("idle vehicle row after shift ended");
    assert_eq!(idle["driverName"].as_str(), None);
    assert_eq!(idle["boardStatusLabel"].as_str(), Some("Chờ chạy"));

    Ok(())
}
