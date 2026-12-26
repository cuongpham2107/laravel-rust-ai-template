use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use app::actions::charges::calculate;
use app::actions::roles;
use app::actions::settlements::settle;
use app::admin::pages::TripStatisticsReport;
use app::models::{
    Area, CargoType, CheckpointType, Customer, FeeType, Location, Order, Role, RouteStop, StopKind, Trip, TripCharge,
    TripChargeFee, TripChargeWait, TripCheckpoint, TripSettlement, TripStatus, User, Vehicle, VehicleType,
    WaitingFeeRate, WaitingFeeTier, WaitingMode, Zone,
};
use app::seeders;
use halogen::custom::CustomPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn tons(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

async fn user_with_role(role_name: &str) -> laravel::Result<User> {
    seeders::roles().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

fn read_xlsx_shared_strings(bytes: &[u8]) -> String {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("tms_http_statement_{}_{}.xlsx", std::process::id(), seq));
    std::fs::write(&path, bytes).expect("write temp xlsx");
    let output = Command::new("unzip")
        .args(["-p", path.to_str().expect("utf8 path"), "xl/sharedStrings.xml"])
        .output()
        .expect("run unzip");
    let _ = std::fs::remove_file(&path);
    assert!(
        output.status.success(),
        "unzip failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8 xml")
}

#[laravel::test]
async fn default_this_month_filter_uses_vietnam_timezone_at_01_00_on_first_day(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;

    let order_dec = create!(Order::factory() {
        order_code: "ASG-DEC-01",
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip_dec = create!(Trip::factory() {
        order: &order_dec,
        status: TripStatus::Completed,
        started_at: at("2026-11-30T23:00:00+07:00"),
        delivered_at: at("2026-12-01T00:30:00+07:00"),
        completed_at: at("2026-12-01T00:30:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip_dec,
        customer: &customer,
        adjusted_price: vnd(1_500_000),
        subtotal: vnd(1_500_000),
        total: vnd(1_500_000),
    })
    .await?;

    let order_nov = create!(Order::factory() {
        order_code: "ASG-NOV-30",
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip_nov = create!(Trip::factory() {
        order: &order_nov,
        status: TripStatus::Completed,
        started_at: at("2026-11-30T20:00:00+07:00"),
        delivered_at: at("2026-11-30T23:30:00+07:00"),
        completed_at: at("2026-11-30T23:30:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip_nov,
        customer: &customer,
        adjusted_price: vnd(1_200_000),
        subtotal: vnd(1_200_000),
        total: vnd(1_200_000),
    })
    .await?;

    let response = app
        .get("/admin/trip-statistics")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();

    assert_eq!(response.page().component, TripStatisticsReport::COMPONENT);
    let rows = response.page().props["props"]["rows"].as_array().expect("rows array");
    let visible_trip_ids: Vec<u64> = rows
        .iter()
        .filter_map(|row| row.get("trip_id").and_then(Value::as_u64))
        .collect();

    assert!(visible_trip_ids.contains(&trip_dec.id));
    assert!(!visible_trip_ids.contains(&trip_nov.id));

    Ok(())
}

#[laravel::test]
async fn selecting_engine_off_updates_waiting_fee_to_50000_immediately(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;
    let vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Cold,
        load_capacity: tons("1.25"),
    })
    .await?;

    let engine_on = create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOn,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_on,
        tonnage: tons("1.25"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    let engine_off = create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOff,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_off,
        tonnage: tons("1.25"),
        fee: vnd(50_000),
        free_minutes: 60,
    })
    .await?;

    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: at("2026-12-10T08:00:00+07:00"),
        creator: &accountant,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_loc,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_loc,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-12-10T11:30:00+07:00"),
    })
    .await?;

    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-12-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-12-10T11:30:00+07:00"),
    })
    .await?;

    let charge = calculate(trip.id).await?;
    let delivery_wait = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge.id) & TripChargeWait::stop_id.eq(delivery_stop.id))
        .first_or_fail()
        .await?;

    let response = app
        .post("/admin/trip-statistics/set-waiting-mode")
        .acting_as(&accountant)
        .json(json!({
            "trip_charge_wait_id": delivery_wait.id,
            "waiting_mode": "engine_off",
        }))
        .await;
    response.assert_ok();

    let payload: Value = response.json();
    assert_eq!(payload["charge"]["waiting_fee"], "50000.00");
    assert_eq!(payload["charge"]["waiting_minutes"], 30);

    let saved = TripCharge::find_or_fail(charge.id).await?;
    assert_eq!(saved.waiting_fee, vnd(50_000));
    assert_eq!(saved.waiting_minutes, 30);

    Ok(())
}

#[laravel::test]
async fn settled_trip_rejects_manual_fee_edit_with_409(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    let toll = create!(FeeType::factory() { code: "toll", name: "Vé cao tốc" }).await?;
    settle(trip.id, &accountant).await?;

    let response = app
        .post("/admin/trip-statistics/save-manual-fee")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": trip.id,
            "fee_type_id": toll.id,
            "amount": "90000",
            "note": "Vé cầu đường",
        }))
        .await;

    assert_eq!(response.status(), 409);
    assert_eq!(
        TripChargeFee::query()
            .filter(TripChargeFee::trip_charge_id.eq(charge.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn settles_two_trips_and_exports_asgl_statement_while_rejecting_mixed_unsettled_with_422(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = create!(Customer::factory() { code: "ASG", name: "Công ty ASG" }).await?;
    let area = Area::factory().create().await?;

    let order1 = create!(Order::factory() {
        order_code: "ASG-001",
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip1 = create!(Trip::factory() {
        order: &order1,
        started_at: at("2026-12-10T08:00:00+07:00"),
        delivered_at: at("2026-12-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip1,
        customer: &customer,
        adjusted_price: vnd(1_500_000),
        subtotal: vnd(1_500_000),
        total: vnd(1_500_000),
    })
    .await?;

    let order2 = create!(Order::factory() {
        order_code: "ASG-002",
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip2 = create!(Trip::factory() {
        order: &order2,
        started_at: at("2026-12-11T08:00:00+07:00"),
        delivered_at: at("2026-12-11T10:00:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip2,
        customer: &customer,
        adjusted_price: vnd(2_000_000),
        subtotal: vnd(2_000_000),
        total: vnd(2_000_000),
    })
    .await?;

    let unsettled_order = create!(Order::factory() {
        order_code: "ASG-003",
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let unsettled_trip = create!(Trip::factory() {
        order: &unsettled_order,
        started_at: at("2026-12-12T08:00:00+07:00"),
    })
    .await?;

    let settle_resp = app
        .post("/admin/trip-statistics/settle-batch")
        .acting_as(&accountant)
        .json(json!({
            "trip_ids": [trip1.id, trip2.id],
        }))
        .await;
    settle_resp.assert_ok();

    let settle_json: Value = settle_resp.json();
    assert_eq!(settle_json["settled_ids"], json!([trip1.id, trip2.id]));
    assert_eq!(settle_json["failures"], json!([]));
    assert_eq!(
        TripSettlement::query()
            .filter(TripSettlement::trip_id.is_in([trip1.id, trip2.id]) & TripSettlement::voided_at.is_null())
            .count()
            .await?,
        2
    );

    let export_resp = app
        .post("/admin/trip-statistics/export-statement")
        .acting_as(&accountant)
        .json(json!({
            "customer_id": customer.id,
            "template": "ASGL",
            "trip_ids": [trip1.id, trip2.id],
        }))
        .await;
    export_resp.assert_ok();

    let content_type = export_resp
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.contains("spreadsheetml.sheet"),
        "content-type: {content_type}"
    );

    let shared_strings = read_xlsx_shared_strings(export_resp.bytes());
    assert!(shared_strings.contains("Công ty ASG"));
    assert!(shared_strings.contains("Ba triệu, năm trăm nghìn đồng chẵn"));

    let mixed_resp = app
        .post("/admin/trip-statistics/export-statement")
        .acting_as(&accountant)
        .json(json!({
            "customer_id": customer.id,
            "template": "ASGL",
            "trip_ids": [trip1.id, unsettled_trip.id],
        }))
        .await;
    assert_eq!(mixed_resp.status(), 422);

    Ok(())
}

#[laravel::test]
async fn view_only_dispatch_manager_can_view_page_but_gets_403_on_mutations(app: Application) -> laravel::Result<()> {
    let dispatch_manager = user_with_role("Quản lý điều phối").await?;
    let dispatcher = user_with_role("Nhân viên điều phối").await?;
    let accountant = user_with_role("Nhân viên thanh toán").await?;

    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    let toll = create!(FeeType::factory() { code: "toll", name: "Vé cao tốc" }).await?;

    app.get("/admin/trip-statistics")
        .acting_as(&dispatcher)
        .await
        .assert_forbidden();

    app.get("/admin/trip-statistics")
        .acting_as(&dispatch_manager)
        .await
        .assert_ok();

    app.post("/admin/trip-statistics/trip-detail")
        .acting_as(&dispatch_manager)
        .json(json!({ "trip_id": trip.id }))
        .await
        .assert_ok();

    app.post("/admin/trip-statistics/settle-batch")
        .acting_as(&dispatch_manager)
        .json(json!({ "trip_ids": [trip.id] }))
        .await
        .assert_forbidden();

    app.post("/admin/trip-statistics/save-manual-fee")
        .acting_as(&dispatch_manager)
        .json(json!({
            "trip_id": trip.id,
            "fee_type_id": toll.id,
            "amount": "50000",
        }))
        .await
        .assert_forbidden();

    let settled = settle(trip.id, &accountant).await?;

    app.post("/admin/trip-statistics/void-settlement")
        .acting_as(&dispatch_manager)
        .json(json!({
            "settlement_id": settled.id,
            "reason": "Thử hủy",
        }))
        .await
        .assert_forbidden();

    app.post("/admin/trip-statistics/attach-invoice")
        .acting_as(&dispatch_manager)
        .json(json!({
            "settlement_id": settled.id,
            "invoice_number": "0001",
            "invoice_date": "2026-12-25",
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn accountant_can_edit_notes_override_amounts_attach_invoice_void_and_export_or_import_excel(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        base_price: vnd(1_000_000),
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;

    let notes_resp = app
        .post("/admin/trip-statistics/save-notes")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": trip.id,
            "notes": [
                { "number": "PGH-01", "actual_kg": "1200", "chargeable_kg": "1500" },
            ],
        }))
        .await;
    notes_resp.assert_ok();
    let notes_json: Value = notes_resp.json();
    assert_eq!(notes_json["notes"].as_array().map(Vec::len), Some(1));

    let override_resp = app
        .post("/admin/trip-statistics/override-amounts")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": trip.id,
            "base_price": "1400000",
            "vat_percent": "8",
            "note": "Điều chỉnh tay",
        }))
        .await;
    override_resp.assert_ok();
    let override_json: Value = override_resp.json();
    assert_eq!(override_json["charge"]["total"], "1512000.00");

    let settled = settle(trip.id, &accountant).await?;

    let invoice_resp = app
        .post("/admin/trip-statistics/attach-invoice")
        .acting_as(&accountant)
        .json(json!({
            "settlement_id": settled.id,
            "invoice_symbol": "1C26TAA",
            "invoice_number": "00000999",
            "invoice_date": "2026-12-26",
        }))
        .await;
    invoice_resp.assert_ok();

    let blank_void_resp = app
        .post("/admin/trip-statistics/void-settlement")
        .acting_as(&accountant)
        .json(json!({
            "settlement_id": settled.id,
            "reason": "   ",
        }))
        .await;
    assert_eq!(blank_void_resp.status(), 422);

    let void_resp = app
        .post("/admin/trip-statistics/void-settlement")
        .acting_as(&accountant)
        .json(json!({
            "settlement_id": settled.id,
            "reason": "Hủy để sửa lại đơn giá",
        }))
        .await;
    void_resp.assert_ok();

    let re_edit_resp = app
        .post("/admin/trip-statistics/override-amounts")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": trip.id,
            "base_price": "1500000",
        }))
        .await;
    re_edit_resp.assert_ok();
    let saved = TripCharge::find_or_fail(charge.id).await?;
    assert_eq!(saved.base_price, Some(vnd(1_500_000)));

    let export_trips_resp = app
        .post("/admin/trip-statistics/export-trips")
        .acting_as(&accountant)
        .json(json!({ "trip_ids": [trip.id] }))
        .await;
    export_trips_resp.assert_ok();
    let trips_content_type = export_trips_resp
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        trips_content_type.contains("spreadsheetml.sheet"),
        "content-type: {trips_content_type}"
    );
    let trips_shared_strings = read_xlsx_shared_strings(export_trips_resp.bytes());
    assert!(trips_shared_strings.contains("Biển số"));
    assert!(trips_shared_strings.contains("Tổng chờ (phút)"));

    let import_xlsx = app::testing::xlsx(
        "ChuyenBoSung",
        &[&[
            "Loại hình phục vụ",
            "BSX",
            "Hành trình",
            "Thời gian đóng hàng",
            "Thời gian xe chạy",
            "Thời gian vào kho",
            "Thời gian hạ hàng",
            "Khách hàng",
            "Khu vực",
        ]],
    );
    let import_trips_resp = app
        .post("/admin/trip-statistics/import-completed-trips")
        .acting_as(&accountant)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(import_xlsx, "completed-trips.xlsx"),
        )
        .await;
    import_trips_resp.assert_ok();
    let import_json: Value = import_trips_resp.json();
    assert_eq!(import_json["succeeded"], 0);
    assert_eq!(import_json["errors"], json!([]));

    let missing_file_resp = app
        .post("/admin/trip-statistics/import-completed-trips")
        .acting_as(&accountant)
        .header("accept", "application/json")
        .await;
    assert_eq!(missing_file_resp.status(), 422);

    Ok(())
}
