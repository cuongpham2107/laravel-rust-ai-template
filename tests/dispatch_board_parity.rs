use app::actions::orders::{self, Assignment, DispatchError};
use app::admin::pages::VehicleDispatchBoard;
use app::models::{
    Area, Customer, Driver, DriverShift, Location, MaintenanceJobType, MaintenanceType, Order, Permission, Role,
    RouteStop, ShiftType, ShiftVehicle, StopKind, Trip, TripCheckpoint, TripKind, TripStatus, User, Vehicle,
    VehicleAvailability, VehicleOwnership, VehiclePosition, VehicleType,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::testing::prelude::*;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

async fn user_with_role(role_name: &str) -> laravel::Result<User> {
    seeders::roles().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    app::actions::roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

async fn active_driver(name: &str) -> laravel::Result<Driver> {
    let user = create!(User::factory() {
        name: name.to_owned(),
        is_active: true,
    })
    .await?;
    create!(Driver::factory() { user: &user }).await
}

fn plates(props: &Value) -> Vec<String> {
    props["vehicles"]
        .as_array()
        .expect("vehicles array")
        .iter()
        .filter_map(|row| row.get("plateNumber").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

fn plan_kinds(props: &Value, order_code: &str) -> Vec<String> {
    props["plans"]
        .as_array()
        .expect("plans array")
        .iter()
        .filter(|row| row.get("orderCode").and_then(Value::as_str) == Some(order_code))
        .filter_map(|row| row.get("kind").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn dispatch_board_filters_vehicles_and_keeps_plan_rows(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T09:00:00+07:00"));
    let manager = user_with_role("Quản lý điều phối").await?;
    let area = create!(Area::factory() {
        code: "NBA",
        name: "Nội Bài",
    })
    .await?;
    let customer = create!(Customer::factory() {
        code: "ASG",
        name: "Công ty ASG",
    })
    .await?;

    let draft_order = create!(Order::factory() {
        order_code: "DRAFT-01",
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-12-26T08:00:00+07:00"),
        creator: &manager,
    })
    .await?;
    let assigned_order = create!(Order::factory() {
        order_code: "ASSIGNED-01",
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-12-26T08:30:00+07:00"),
        creator: &manager,
    })
    .await?;
    let running_order = create!(Order::factory() {
        order_code: "RUNNING-01",
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-12-26T08:40:00+07:00"),
        creator: &manager,
    })
    .await?;

    let available = create!(Vehicle::factory() {
        plate_number: "29C-11111",
        vehicle_type: VehicleType::Normal,
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let running = create!(Vehicle::factory() {
        plate_number: "29C-22222",
        vehicle_type: VehicleType::Normal,
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let cold = create!(Vehicle::factory() {
        plate_number: "29C-33333",
        vehicle_type: VehicleType::Cold,
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let rent = create!(Vehicle::factory() {
        plate_number: "29H-44444",
        vehicle_type: VehicleType::Normal,
        ownership: VehicleOwnership::Rent,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let maintenance = create!(Vehicle::factory() {
        plate_number: "29C-55555",
        vehicle_type: VehicleType::Normal,
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Maintenance,
    })
    .await?;

    let pending_trip = create!(Trip::factory() {
        order: &assigned_order,
        vehicle: &available,
        status: TripStatus::Pending,
        planned_at: at("2026-12-26T08:30:00+07:00"),
    })
    .await?;
    let running_trip = create!(Trip::factory() {
        order: &running_order,
        vehicle: &running,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T08:45:00+07:00"),
    })
    .await?;
    let bdsc_trip = create!(Trip {
        kind: TripKind::Maintenance,
        status: TripStatus::Pending,
        vehicle_id: cold.id,
        planned_at: Some(at("2026-12-27T08:00:00+07:00")),
        maintenance_types: vec![MaintenanceType::Repair],
        note: Some("Đưa xe đi sửa".to_owned()),
    })
    .await?;

    let url = format!(
        "/admin/vehicle-dispatch-board?ownership=company&vehicle_status=available&vehicle_type=normal&area_id={}&search=29C-111",
        area.id
    );
    let response = app.get(&url).acting_as(&manager).await;
    let page = response.assert_ok().assert_halogen();
    let props = page.page().props["props"].clone();

    assert_eq!(plates(&props), vec!["29C-11111".to_owned()]);
    assert_eq!(props["filters"]["ownership"].as_str(), Some("company"));
    assert_eq!(props["filters"]["vehicleStatus"].as_str(), Some("available"));
    assert_eq!(props["filters"]["vehicleType"].as_str(), Some("normal"));
    assert_eq!(props["filters"]["areaId"].as_u64(), Some(area.id));
    assert_eq!(props["filters"]["search"].as_str(), Some("29c-111"));

    let vehicle = &props["vehicles"][0];
    assert_eq!(vehicle["plateNumber"].as_str(), Some("29C-11111"));
    assert_eq!(vehicle["status"].as_str(), Some("available"));
    assert_eq!(vehicle["tripCode"], pending_trip.trip_code);
    assert_eq!(vehicle["orderCode"].as_str(), Some("ASSIGNED-01"));
    assert_eq!(vehicle["areaId"].as_u64(), Some(area.id));

    assert_eq!(plan_kinds(&props, &draft_order.order_code), vec!["draft_order"]);
    assert_eq!(plan_kinds(&props, &assigned_order.order_code), vec!["waiting_send"]);
    let bdsc_plan = props["plans"]
        .as_array()
        .expect("plans array")
        .iter()
        .find(|row| row.get("tripId").and_then(Value::as_u64) == Some(bdsc_trip.id))
        .expect("bdsc plan row present");
    assert_eq!(bdsc_plan["kind"].as_str(), Some("bdsc_no_driver"));
    assert_eq!(bdsc_plan["vehiclePlate"].as_str(), Some("29C-33333"));
    assert_eq!(bdsc_plan["maintenanceTypes"][0].as_str(), Some("repair"));

    assert!(running_trip.id > 0);
    assert!(rent.id > 0);
    assert!(maintenance.id > 0);
    Ok(())
}

#[laravel::test]
async fn dispatch_board_groups_company_vehicles_by_station_and_exposes_rented_shift_tabs(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T09:00:00+07:00"));
    seeders::roles().await?;
    let manager = user_with_role("Quản lý điều phối").await?;
    let area = create!(Area::factory() {
        code: "NB",
        name: "Nội Bài",
    })
    .await?;
    let customer = create!(Customer::factory() {
        code: "ASG",
        name: "Công ty ASG",
    })
    .await?;

    let order_one = create!(Order::factory() {
        order_code: "NB-ORDER-01",
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    let pickup_one = create!(RouteStop::factory() {
        order: &order_one,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        address: Some("Kho Nội Bài".to_owned()),
    })
    .await?;
    let delivery_one = create!(RouteStop::factory() {
        order: &order_one,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        address: Some("Kho Thái Nguyên".to_owned()),
    })
    .await?;
    let order_two = create!(Order::factory() {
        order_code: "NB-ORDER-02",
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    let delivery_two = create!(RouteStop::factory() {
        order: &order_two,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        address: Some("Kho Bắc Ninh".to_owned()),
    })
    .await?;

    let company_one = create!(Vehicle::factory() {
        plate_number: "29C-90001",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
        load_capacity: Some(dec("1.25")),
        door_count: Some(2_i16),
    })
    .await?;
    let company_two = create!(Vehicle::factory() {
        plate_number: "29C-90002",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let driver = create!(Driver::factory() {
        user: &create!(User::factory() { name: "Lái xe trực NB".to_owned() }).await?,
        station: Some("NB".to_owned()),
        vehicle_id: Some(company_one.id),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;

    let trip_one = create!(Trip::factory() {
        trip_code: "TR-NB-01",
        order: &order_one,
        vehicle: &company_one,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_one,
        stop: &pickup_one,
        checkpoint_type: app::models::CheckpointType::ArrivedPickup,
        occurred_at: at("2026-12-26T07:40:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_one,
        stop: &delivery_one,
        checkpoint_type: app::models::CheckpointType::LeftPickup,
        occurred_at: at("2026-12-26T07:50:00+07:00"),
    })
    .await?;
    let trip_two = create!(Trip::factory() {
        trip_code: "TR-NB-02",
        order: &order_two,
        vehicle: &company_two,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_two,
        stop: &delivery_two,
        checkpoint_type: app::models::CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-12-26T08:30:00+07:00"),
    })
    .await?;

    for index in 0..5 {
        create!(Vehicle::factory() {
            plate_number: format!("29H-9100{index}"),
            ownership: VehicleOwnership::Rent,
            availability: VehicleAvailability::Available,
        })
        .await?;
    }
    create!(Trip {
        kind: TripKind::Maintenance,
        status: TripStatus::Pending,
        vehicle_id: company_two.id,
        planned_at: Some(at("2026-12-27T08:00:00+07:00")),
        maintenance_types: vec![MaintenanceType::Repair],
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

    let groups = props["stationGroups"].as_array().expect("stationGroups array");
    let group = groups
        .iter()
        .find(|group| group["label"].as_str() == Some("Nội Bài (NB)"))
        .expect("company vehicles grouped under Nội Bài (NB)");
    let group_plates: Vec<&str> = group["vehicles"]
        .as_array()
        .expect("vehicles array")
        .iter()
        .filter_map(|row| row["plateNumber"].as_str())
        .collect();
    assert_eq!(group_plates, vec!["29C-90001", "29C-90002"]);
    assert!(
        group["vehicles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["ownership"].as_str() == Some("company"))
    );

    let rented = props["rentedVehicles"].as_array().expect("rentedVehicles array");
    assert_eq!(rented.len(), 5);
    assert!(rented.iter().all(|row| row["ownership"].as_str() == Some("rent")));

    let rows = group["vehicles"].as_array().unwrap();
    let delivering = rows
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-90001"))
        .expect("delivering vehicle row");
    assert_eq!(delivering["boardStatus"].as_str(), Some("delivering"));
    assert_eq!(delivering["boardStatusLabel"].as_str(), Some("Đi giao hàng"));
    assert_eq!(delivering["stationLabel"].as_str(), Some("Nội Bài (NB)"));
    assert_eq!(delivering["onDuty"].as_bool(), Some(true));
    assert_eq!(delivering["doorCount"].as_i64(), Some(2));
    assert_eq!(delivering["loadCapacity"].as_str(), Some("1.25"));
    assert_eq!(delivering["waitingAlert"].as_bool(), Some(true));
    assert!(delivering["waitingMinutes"].as_i64().unwrap_or_default() > 60);
    assert!(delivering["pickupName"].as_str().is_some_and(|name| !name.is_empty()));
    assert!(delivering["deliveryName"].as_str().is_some_and(|name| !name.is_empty()));
    assert_eq!(delivering["customerName"].as_str(), Some("Công ty ASG"));
    assert_eq!(delivering["orderTypeLabel"].as_str(), Some("HHHK"));

    let arrived = rows
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-90002"))
        .expect("arrived vehicle row");
    assert_eq!(arrived["boardStatus"].as_str(), Some("arrived_delivery"));
    assert_eq!(arrived["boardStatusLabel"].as_str(), Some("Đến giao hàng"));
    assert_eq!(arrived["onDuty"].as_bool(), Some(false));

    let shift_summary = &props["shiftSummary"];
    assert_eq!(shift_summary["activeShifts"].as_u64(), Some(1));
    assert_eq!(shift_summary["rows"][0]["driverName"].as_str(), Some("Lái xe trực NB"));
    assert_eq!(shift_summary["rows"][0]["station"].as_str(), Some("NB"));
    assert_eq!(shift_summary["rows"][0]["shiftTypeLabel"].as_str(), Some("Cả ca"));

    assert_eq!(props["tabCounts"]["control"].as_u64(), Some(2));
    assert_eq!(props["tabCounts"]["rented"].as_u64(), Some(5));
    assert_eq!(props["tabCounts"]["shifts"].as_u64(), Some(1));
    assert_eq!(props["tabCounts"]["maintenance"].as_u64(), Some(1));
    Ok(())
}

#[laravel::test]
async fn gps_modal_marks_signals_older_than_15_minutes_as_stale(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let manager = user_with_role("Quản lý điều phối").await?;
    let stale = create!(Vehicle::factory() { plate_number: "29C-STALE" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &stale,
        lat: dec("21.123"),
        lng: dec("105.456"),
        speed: Some(dec("35")),
        recorded_at: at("2026-12-26T09:40:00+07:00"),
    })
    .await?;
    let fresh = create!(Vehicle::factory() { plate_number: "29C-FRESH" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &fresh,
        lat: dec("21.2"),
        lng: dec("105.5"),
        speed: Some(dec("20")),
        recorded_at: at("2026-12-26T09:50:00+07:00"),
    })
    .await?;

    let stale_resp = app
        .post("/admin/vehicle-dispatch-board/vehicle-gps-modal")
        .acting_as(&manager)
        .json(json!({ "vehicle_id": stale.id }))
        .await;
    stale_resp.assert_ok();
    let stale_json: Value = stale_resp.json();
    assert_eq!(stale_json["vehicle_id"].as_u64(), Some(stale.id));
    assert_eq!(stale_json["plate_number"].as_str(), Some("29C-STALE"));
    assert_eq!(stale_json["is_stale"].as_bool(), Some(true));
    assert!((stale_json["lat"].as_f64().unwrap_or_default() - 21.123).abs() < 0.000001);
    assert!((stale_json["lng"].as_f64().unwrap_or_default() - 105.456).abs() < 0.000001);
    assert!((stale_json["speed_kmh"].as_f64().unwrap_or_default() - 35.0).abs() < 0.000001);
    assert!(stale_json["recorded_at"].as_str().is_some());

    let fresh_resp = app
        .post("/admin/vehicle-dispatch-board/vehicle-gps-modal")
        .acting_as(&manager)
        .json(json!({ "vehicle_id": fresh.id }))
        .await;
    fresh_resp.assert_ok();
    let fresh_json: Value = fresh_resp.json();
    assert_eq!(fresh_json["is_stale"].as_bool(), Some(false));

    let page = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props["props"].clone();
    let rows = props["vehicles"].as_array().expect("vehicles array");
    let stale_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(stale.id))
        .expect("stale vehicle row");
    assert_eq!(stale_row["isGpsStale"].as_bool(), Some(true));
    let fresh_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(fresh.id))
        .expect("fresh vehicle row");
    assert_eq!(fresh_row["isGpsStale"].as_bool(), Some(false));

    Ok(())
}

#[laravel::test]
async fn trip_timeline_edit_swap_transport_and_bdsc_modals_work_end_to_end(app: Application) -> laravel::Result<()> {
    let manager = user_with_role("Quản lý điều phối").await?;
    let area = create!(Area::factory() { code: "NBA" }).await?;
    let customer = create!(Customer::factory() { code: "ASG" }).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-70001",
        ownership: VehicleOwnership::Company,
    })
    .await?;
    let driver = active_driver("Lái xe hiện tại").await?;
    let order = create!(Order::factory() {
        order_code: "TRIP-ORDER-01",
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    let pickup = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let delivery = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
    })
    .await?;
    let trip = create!(Trip::factory() {
        trip_code: "TR-PARITY-01",
        order: &order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        planned_at: at("2026-12-26T07:00:00+07:00"),
        started_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: app::models::CheckpointType::Started,
        occurred_at: at("2026-12-26T08:00:00+07:00"),
        km_reading: Some(dec("1000")),
    })
    .await?;
    let _ = (pickup, delivery);

    let trip_resp = app
        .post("/admin/vehicle-dispatch-board/vehicle-trip-modal")
        .acting_as(&manager)
        .json(json!({ "vehicle_id": vehicle.id }))
        .await;
    trip_resp.assert_ok();
    let trip_json: Value = trip_resp.json();
    assert_eq!(trip_json["vehicleId"].as_u64(), Some(vehicle.id));
    let first_trip = &trip_json["trips"][0];
    assert_eq!(first_trip["tripCode"].as_str(), Some("TR-PARITY-01"));
    assert_eq!(first_trip["orderCode"].as_str(), Some("TRIP-ORDER-01"));
    assert_eq!(first_trip["customerName"].as_str(), Some(customer.name.as_str()));

    let timeline_resp = app
        .post("/admin/vehicle-dispatch-board/trip-timeline-modal")
        .acting_as(&manager)
        .json(json!({ "trip_id": trip.id }))
        .await;
    timeline_resp.assert_ok();
    let timeline_json: Value = timeline_resp.json();
    assert_eq!(timeline_json["tripCode"].as_str(), Some("TR-PARITY-01"));
    assert_eq!(
        timeline_json["checkpoints"][0]["checkpointType"].as_str(),
        Some("started")
    );
    let timeline_km: Decimal = timeline_json["checkpoints"][0]["kmReading"]
        .as_str()
        .expect("kmReading string")
        .parse()
        .expect("valid decimal");
    assert_eq!(timeline_km, dec("1000"));

    let edit_resp = app
        .post("/admin/vehicle-dispatch-board/edit-trip-modal")
        .acting_as(&manager)
        .json(json!({
            "trip_id": trip.id,
            "note": "Ghi chú điều phối mới",
            "planned_at": "2026-12-26T07:30:00+07:00",
        }))
        .await;
    edit_resp.assert_ok();
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.note.as_deref(), Some("Ghi chú điều phối mới"));
    assert_eq!(saved.planned_at, Some(at("2026-12-26T07:30:00+07:00")));

    let next_driver = active_driver("Lái xe nhận ca").await?;
    let handover_order = create!(Order::factory() {
        order_code: "HANDOVER-ORDER-01",
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    let handover_trip = create!(Trip::factory() {
        order: &handover_order,
        vehicle: &vehicle,
        status: TripStatus::Handover,
        started_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;
    let swap_resp = app
        .post("/admin/vehicle-dispatch-board/driver-swap-modal")
        .acting_as(&manager)
        .json(json!({
            "trip_id": handover_trip.id,
            "new_driver_id": next_driver.id,
        }))
        .await;
    swap_resp.assert_ok();
    let swapped = Trip::find_or_fail(handover_trip.id).await?;
    assert_eq!(swapped.driver_id, Some(next_driver.id));

    let transport_order = create!(Order::factory() {
        order_code: "TRANSPORT-01",
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &transport_order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let transport_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-70002",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let transport_driver = active_driver("Lái xe gán").await?;
    let transport_resp = app
        .post("/admin/vehicle-dispatch-board/assign-transport-modal")
        .acting_as(&manager)
        .json(json!({
            "order_id": transport_order.id,
            "vehicle_id": transport_vehicle.id,
            "driver_id": transport_driver.id,
            "send": true,
        }))
        .await;
    transport_resp.assert_ok();
    let transport_json: Value = transport_resp.json();
    assert_eq!(transport_json["status"].as_str(), Some("sent"));
    assert!(transport_json["tripCode"].as_str().is_some());
    let assigned_trip = Trip::query()
        .filter(Trip::order_id.eq(transport_order.id))
        .first_or_fail()
        .await?;
    assert_eq!(assigned_trip.status, TripStatus::Pending);
    assert!(assigned_trip.sent_at.is_some());
    assert_eq!(assigned_trip.vehicle_id, transport_vehicle.id);

    let bdsc_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-70003",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let end_location = Location::factory().create().await?;
    let create_resp = app
        .post("/admin/vehicle-dispatch-board/bdsc-trip-modal")
        .acting_as(&manager)
        .json(json!({
            "mode": "create",
            "vehicle_id": bdsc_vehicle.id,
            "job_type": "repair",
            "maintenance_types": ["repair"],
            "planned_date": "2026-12-27",
            "planned_at": "2026-12-27T08:00:00+07:00",
            "note": "Đưa xe đi sửa",
            "end_location_id": end_location.id,
        }))
        .await;
    create_resp.assert_ok();
    let create_json: Value = create_resp.json();
    let bdsc_trip_id = create_json["tripId"].as_u64().expect("bdsc trip id");
    let bdsc_trip = Trip::find_or_fail(bdsc_trip_id).await?;
    assert_eq!(bdsc_trip.kind, TripKind::Maintenance);
    assert_eq!(bdsc_trip.status, TripStatus::Pending);
    assert_eq!(bdsc_trip.driver_id, None);
    assert_eq!(bdsc_trip.note.as_deref(), Some("Đưa xe đi sửa"));
    let job =
        app::models::VehicleMaintenanceJob::find_or_fail(bdsc_trip.maintenance_job_id.expect("maintenance job link"))
            .await?;
    assert_eq!(job.job_type, MaintenanceJobType::Repair);
    assert_eq!(job.planned_date.to_string(), "2026-12-27");

    let board = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_halogen();
    let props = board.page().props["props"].clone();
    assert!(
        props["plans"]
            .as_array()
            .expect("plans array")
            .iter()
            .any(|row| row["tripId"].as_u64() == Some(bdsc_trip_id) && row["kind"].as_str() == Some("bdsc_no_driver"))
    );

    let edit_resp = app
        .post("/admin/vehicle-dispatch-board/bdsc-trip-modal")
        .acting_as(&manager)
        .json(json!({
            "mode": "edit",
            "trip_id": bdsc_trip_id,
            "vehicle_id": bdsc_vehicle.id,
            "job_type": "inspection",
            "maintenance_types": ["inspection"],
            "planned_date": "2026-12-28",
            "planned_at": "2026-12-28T09:00:00+07:00",
            "note": "Đổi lịch kiểm tra",
        }))
        .await;
    edit_resp.assert_ok();
    let edited = Trip::find_or_fail(bdsc_trip_id).await?;
    assert_eq!(edited.planned_at, Some(at("2026-12-28T09:00:00+07:00")));
    assert_eq!(edited.note.as_deref(), Some("Đổi lịch kiểm tra"));
    assert_eq!(
        edited.maintenance_types.as_ref().map(|json| json.0.clone()),
        Some(vec![MaintenanceType::Inspection])
    );

    let bdsc_driver = active_driver("Lái xe BDSC").await?;
    let assign_resp = app
        .post("/admin/vehicle-dispatch-board/bdsc-trip-modal")
        .acting_as(&manager)
        .json(json!({
            "mode": "assign_driver",
            "trip_id": bdsc_trip_id,
            "driver_id": bdsc_driver.id,
        }))
        .await;
    assign_resp.assert_ok();
    let assigned = Trip::find_or_fail(bdsc_trip_id).await?;
    assert_eq!(assigned.driver_id, Some(bdsc_driver.id));

    Ok(())
}

#[laravel::test]
async fn dispatch_board_view_only_account_gets_403_for_write_modals(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let area = create!(Area::factory() { code: "NBA" }).await?;
    let customer = create!(Customer::factory() { code: "ASG" }).await?;
    let manager = create!(User::factory() { is_active: true }).await?;
    let role = create!(Role {
        name: "Chỉ xem điều phối"
    })
    .await?;
    let permissions = Permission::query()
        .filter(Permission::name.is_in([
            "ViewAny:Order",
            "ViewAny:Trip",
            "View:VehicleDispatchBoard",
            "View:Order",
            "View:Trip",
        ]))
        .get()
        .await?;
    app::actions::roles::sync_permissions(
        role.id,
        &permissions.iter().map(|permission| permission.id).collect::<Vec<_>>(),
    )
    .await?;
    let viewer = create!(User::factory() { is_active: true }).await?;
    app::actions::roles::sync_user_roles(viewer.id, &[role.id]).await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &manager,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let vehicle = create!(Vehicle::factory() { ownership: VehicleOwnership::Company }).await?;
    let driver = active_driver("Lái xe").await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Pending,
    })
    .await?;

    app.halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&viewer)
        .await
        .assert_ok();
    app.post("/admin/vehicle-dispatch-board/assign-transport-modal")
        .acting_as(&viewer)
        .json(json!({
            "order_id": order.id,
            "vehicle_id": vehicle.id,
            "driver_id": driver.id,
        }))
        .await
        .assert_forbidden();
    app.post("/admin/vehicle-dispatch-board/edit-trip-modal")
        .acting_as(&viewer)
        .json(json!({ "trip_id": trip.id, "note": "Không được sửa" }))
        .await
        .assert_forbidden();
    app.post("/admin/vehicle-dispatch-board/bdsc-trip-modal")
        .acting_as(&viewer)
        .json(json!({
            "mode": "create",
            "vehicle_id": vehicle.id,
            "planned_date": "2026-12-27",
        }))
        .await
        .assert_forbidden();
    app.post("/admin/vehicle-dispatch-board/driver-swap-modal")
        .acting_as(&viewer)
        .json(json!({ "trip_id": trip.id, "new_driver_id": driver.id }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_assigning_same_vehicle_at_once_allow_only_first(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        seeders::roles().await?;
        let dispatcher = User::factory().create().await?;
        let area = Area::factory().create().await?;
        let customer = Customer::factory().create().await?;
        let order = create!(Order::factory() {
            area: &area,
            customer: &customer,
            creator: &dispatcher,
        })
        .await?;
        create!(RouteStop::factory() {
            order: &order,
            kind: StopKind::Pickup,
            sequence: 1_i16,
        })
        .await?;
        let vehicle = create!(Vehicle::factory() {
            ownership: VehicleOwnership::Company,
            availability: VehicleAvailability::Available,
        })
        .await?;
        let driver = active_driver("Lái xe cạnh tranh").await?;

        let outcome = overlap(
            async || {
                orders::assign(
                    order.id,
                    Assignment {
                        vehicle_id: vehicle.id,
                        driver_id: Some(driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                    &dispatcher,
                )
                .await
            },
            async || {
                orders::assign(
                    order.id,
                    Assignment {
                        vehicle_id: vehicle.id,
                        driver_id: Some(driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                    &dispatcher,
                )
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("second concurrent assign must fail");
        assert_eq!(
            error.downcast_ref::<DispatchError>(),
            Some(&DispatchError::AlreadyAssigned)
        );
        let trip = Trip::query()
            .filter(Trip::order_id.eq(order.id))
            .first_or_fail()
            .await?;
        assert_eq!(trip.vehicle_id, vehicle.id);
        assert_eq!(Trip::query().filter(Trip::vehicle_id.eq(vehicle.id)).count().await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn pending_sent_orders_stay_on_plan_and_open_shift_controls_driver_and_ready_state(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T09:00:00+07:00"));
    let manager = user_with_role("Quản lý điều phối").await?;
    let area = create!(Area::factory() { code: "NB", name: "Nội Bài" }).await?;
    let customer = create!(Customer::factory() { code: "ASG", name: "Công ty ASG" }).await?;
    let order = create!(Order::factory() {
        order_code: "SENT-PENDING-01",
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-12-26T08:30:00+07:00"),
        creator: &manager,
    })
    .await?;
    let sent_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-SENT",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let sent_trip = create!(Trip::factory() {
        order: &order,
        vehicle: &sent_vehicle,
        status: TripStatus::Pending,
        sent_at: at("2026-12-26T08:00:00+07:00"),
        planned_at: at("2026-12-26T08:30:00+07:00"),
    })
    .await?;

    let shift_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-SHIFT",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let elapsed_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-ELAPSED",
        ownership: VehicleOwnership::Company,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let driver = create!(Driver::factory() {
        user: &create!(User::factory() { name: "Lái xe ca mở".to_owned() }).await?,
        station: Some("NB".to_owned()),
    })
    .await?;
    let el_driver = create!(Driver::factory() {
        user: &create!(User::factory() { name: "Lái xe thời gian".to_owned() }).await?,
        station: Some("NB".to_owned()),
    })
    .await?;
    let shift = create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;
    create!(ShiftVehicle::factory() {
        shift: &shift,
        vehicle: &shift_vehicle,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;
    let el_shift = create!(DriverShift::factory() {
        driver: &el_driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;
    create!(ShiftVehicle::factory() {
        shift: &el_shift,
        vehicle: &elapsed_vehicle,
        started_at: at("2026-12-26T07:30:00+07:00"),
    })
    .await?;
    let el_order = create!(Order::factory() {
        order_code: "ELAPSED-01",
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-12-26T08:00:00+07:00"),
        creator: &manager,
    })
    .await?;
    let el_pickup = create!(RouteStop::factory() {
        order: &el_order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let el_trip = create!(Trip::factory() {
        order: &el_order,
        vehicle: &elapsed_vehicle,
        driver: &el_driver,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &el_trip,
        stop: &el_pickup,
        checkpoint_type: app::models::CheckpointType::ArrivedPickup,
        driver_id: Some(el_driver.id),
        occurred_at: at("2026-12-26T08:10:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &el_trip,
        stop: &el_pickup,
        checkpoint_type: app::models::CheckpointType::LeftPickup,
        driver_id: Some(el_driver.id),
        occurred_at: at("2026-12-26T08:20:00+07:00"),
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

    let plan = props["plans"]
        .as_array()
        .expect("plans array")
        .iter()
        .find(|row| row["orderCode"].as_str() == Some("SENT-PENDING-01"))
        .expect("sent but pending order remains on Plan tab");
    assert_eq!(plan["tripId"].as_u64(), Some(sent_trip.id));
    assert_eq!(plan["kindLabel"].as_str(), Some("Đã gán · chờ chạy"));

    let rows = props["vehicles"].as_array().expect("vehicles array");
    let shift_row = rows
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-SHIFT"))
        .expect("shift-selected vehicle row");
    assert_eq!(shift_row["driverName"].as_str(), Some("Lái xe ca mở"));
    assert_eq!(shift_row["boardStatus"].as_str(), Some("ready"));
    assert_eq!(shift_row["boardStatusLabel"].as_str(), Some("Sẵn sàng"));
    assert_eq!(shift_row["onDuty"].as_bool(), Some(true));

    let elapsed_row = rows
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-ELAPSED"))
        .expect("elapsed vehicle row");
    assert_eq!(elapsed_row["elapsedMinutes"].as_i64(), Some(50));
    assert_eq!(elapsed_row["driverWaitMinutes"].as_i64(), Some(40));
    let shift_summary = &props["shiftSummary"];
    let summary_row = shift_summary["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["driverId"].as_u64() == Some(el_driver.id))
        .expect("elapsed driver shift row");
    assert_eq!(summary_row["driverWaitMinutes"].as_i64(), Some(40));
    assert_eq!(summary_row["driverWaitLabel"].as_str(), Some("40p"));

    let mut ended_shift = DriverShift::find_or_fail(shift.id).await?;
    update!(ended_shift {
        ended_at: Some(at("2026-12-26T08:50:00+07:00"))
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
    let ended_row = props["vehicles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["plateNumber"].as_str() == Some("29C-SHIFT"))
        .cloned()
        .expect("ended shift vehicle row");
    assert_eq!(ended_row["driverName"].as_str(), None);
    assert_eq!(ended_row["boardStatus"].as_str(), Some("waiting"));
    assert_eq!(ended_row["boardStatusLabel"].as_str(), Some("Chờ chạy"));
    assert_eq!(ended_row["onDuty"].as_bool(), Some(false));

    Ok(())
}

#[laravel::test]
async fn rented_sheet_lists_one_row_per_trip_with_notes_and_completed_last(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T09:00:00+07:00"));
    let manager = user_with_role("Quản lý điều phối").await?;
    let area = create!(Area::factory() { code: "NB", name: "Nội Bài" }).await?;
    let customer = create!(Customer::factory() { code: "ASG", name: "Công ty ASG" }).await?;
    let rent = create!(Vehicle::factory() {
        plate_number: "29H-RENT-01",
        ownership: VehicleOwnership::Rent,
        availability: VehicleAvailability::Available,
    })
    .await?;
    let make_order = |code: &'static str, planned: &'static str| {
        let area = area.clone();
        let customer = customer.clone();
        let manager = manager.clone();
        async move {
            create!(Order::factory() {
                order_code: code.to_owned(),
                area: &area,
                customer: &customer,
                planned_loading_at: Some(at(planned)),
                creator: &manager,
            })
            .await
        }
    };
    let completed_order = make_order("RENT-DONE", "2026-12-26T08:00:00+07:00").await?;
    let delivered_order = make_order("RENT-RUN", "2026-12-26T10:00:00+07:00").await?;
    let pending_order = make_order("RENT-WAIT", "2026-12-26T09:00:00+07:00").await?;
    let completed = create!(Trip::factory() {
        trip_code: "TR-RENT-DONE".to_owned(),
        order: &completed_order,
        vehicle: &rent,
        status: TripStatus::Completed,
        note: Some("Bàn giao ca sáng".to_owned()),
        started_at: at("2026-12-26T08:00:00+07:00"),
        delivered_at: Some(at("2026-12-26T08:30:00+07:00")),
        completed_at: Some(at("2026-12-26T08:30:00+07:00")),
    })
    .await?;
    let delivering = create!(Trip::factory() {
        trip_code: "TR-RENT-RUN".to_owned(),
        order: &delivered_order,
        vehicle: &rent,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T10:00:00+07:00"),
    })
    .await?;
    let pending = create!(Trip::factory() {
        trip_code: "TR-RENT-WAIT".to_owned(),
        order: &pending_order,
        vehicle: &rent,
        status: TripStatus::Pending,
        planned_at: at("2026-12-26T09:00:00+07:00"),
    })
    .await?;
    assert!(delivering.id != pending.id);
    let _ = &completed;

    let page = app
        .halogen()
        .page::<VehicleDispatchBoard>()
        .acting_as(&manager)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props["props"].clone();
    let rented = props["rentedVehicles"].as_array().expect("rentedVehicles array");
    assert_eq!(rented.len(), 3);
    let trip_ids: Vec<u64> = rented.iter().filter_map(|row| row["tripId"].as_u64()).collect();
    assert_eq!(trip_ids, vec![pending.id, delivering.id, completed.id]);
    let pending_key = format!("trip-{}", pending.id);
    assert_eq!(rented[0]["rowKey"].as_str(), Some(pending_key.as_str()));
    assert_eq!(rented[2]["isCompleted"].as_bool(), Some(true));
    assert_eq!(rented[2]["note"].as_str(), Some("Bàn giao ca sáng"));
    assert_eq!(rented[1]["plannedLoadingAt"].as_str(), Some("2026-12-26T03:00:00Z"));
    assert_eq!(props["tabCounts"]["rented"].as_u64(), Some(3));

    Ok(())
}

#[laravel::test]
async fn vehicle_trip_modal_sorts_trips_chronologically_ascending(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-26T09:00:00+07:00"));
    let manager = user_with_role("Quản lý điều phối").await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-MODAL",
        ownership: VehicleOwnership::Company,
    })
    .await?;
    let done = create!(Trip::factory() {
        trip_code: "TRIP-MORNING-DONE".to_owned(),
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-26T08:00:00+07:00"),
        delivered_at: Some(at("2026-12-26T08:30:00+07:00")),
        completed_at: Some(at("2026-12-26T08:30:00+07:00")),
    })
    .await?;
    let running = create!(Trip::factory() {
        trip_code: "TRIP-MID-RUN".to_owned(),
        vehicle: &vehicle,
        status: TripStatus::Delivering,
        started_at: at("2026-12-26T08:40:00+07:00"),
    })
    .await?;
    let waiting = create!(Trip::factory() {
        trip_code: "TRIP-LATE-PENDING".to_owned(),
        vehicle: &vehicle,
        status: TripStatus::Pending,
        planned_at: at("2026-12-26T11:00:00+07:00"),
    })
    .await?;
    let _ = (done.id, running.id, waiting.id);

    let response = app
        .post("/admin/vehicle-dispatch-board/vehicle-trip-modal")
        .acting_as(&manager)
        .json(json!({ "vehicle_id": vehicle.id }))
        .await;
    response.assert_ok();
    let body: Value = response.json();
    let codes: Vec<&str> = body["trips"]
        .as_array()
        .expect("trips array")
        .iter()
        .filter_map(|trip| trip["tripCode"].as_str())
        .collect();
    assert_eq!(codes, vec!["TRIP-MORNING-DONE", "TRIP-MID-RUN", "TRIP-LATE-PENDING"]);

    Ok(())
}
