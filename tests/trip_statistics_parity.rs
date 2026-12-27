use app::actions::charges::{self, ChargeError};
use app::actions::checkpoint_edits::{CheckpointEdit, CheckpointEdits};
use app::actions::roles;
use app::actions::settlements::settle;
use app::admin::pages::TripStatisticsReport;
use app::admin::pages::trip_statistics::save_timestamps;
use app::models::{
    ActivityLog, Area, CargoType, CheckpointType, Customer, DriverShift, FreightRate, FreightRateTier, Location, Order,
    OrderType, PricingMethod, Role, RouteStop, StopKind, Trip, TripCharge, TripCheckpoint, TripLeg, TripSettlement,
    TripStatus, User, Vehicle, VehicleType, Zone,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::custom::CustomPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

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

fn attachment(bytes: Vec<u8>, filename: &str) -> laravel::http::client::Attachment {
    laravel::http::client::Attachment::from_data(bytes, filename)
}

struct CargoTripFixture {
    customer: Customer,
    origin_zone: Zone,
    dest_zone: Zone,
    order: Order,
    trip: Trip,
    checkpoints: Vec<TripCheckpoint>,
}

async fn cargo_trip_with_three_marks() -> laravel::Result<CargoTripFixture> {
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let pickup = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let vehicle = create!(Vehicle::factory() { odometer_km: vnd(10_000) }).await?;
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
        start_km: vnd(10_000),
        started_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let started = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        km_reading: vnd(10_000),
        occurred_at: at("2026-10-21T08:00:00+07:00"),
    })
    .await?;
    let arrived_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::ArrivedPickup,
        stop_id: Some(pickup.id),
        km_reading: vnd(10_020),
        occurred_at: at("2026-10-21T08:10:00+07:00"),
    })
    .await?;
    let left_pickup = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::LeftPickup,
        stop_id: Some(pickup.id),
        km_reading: vnd(10_040),
        occurred_at: at("2026-10-21T08:20:00+07:00"),
    })
    .await?;

    Ok(CargoTripFixture {
        customer,
        origin_zone,
        dest_zone,
        order,
        trip,
        checkpoints: vec![started, arrived_pickup, left_pickup],
    })
}

#[laravel::test]
async fn adding_quick_freight_rate_saves_rate_and_recalculates_trip_charge_immediately(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup = create!(app::models::Location::factory() { zone: &origin_zone }).await?;
    let delivery = create!(app::models::Location::factory() { zone: &dest_zone }).await?;
    let vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Cold,
        load_capacity: tons("1.25"),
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
        sequence: 1_i16,
        location: &pickup,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &delivery,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-12-10T11:30:00+07:00"),
    })
    .await?;
    let charge = charges::calculate(trip.id).await?;
    assert_eq!(charge.base_price, None);

    let response = app
        .post("/admin/trip-statistics/add-freight-rate")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": trip.id,
            "customer_id": customer.id,
            "origin_zone_id": origin_zone.id,
            "destination_zone_id": dest_zone.id,
            "vehicle_type": "cold",
            "unit_price": "1500000",
            "effective_from": "2026-12-10",
        }))
        .await;
    response.assert_ok();
    let payload: Value = response.json();
    let base_price: Decimal = payload["charge"]["base_price"]
        .as_str()
        .expect("base_price string")
        .parse()
        .expect("valid decimal");
    assert_eq!(base_price, vnd(1_500_000));
    assert!(payload["charge"]["freight_rate_id"].as_u64().is_some());
    let adjusted_price: Decimal = payload["charge"]["adjusted_price"]
        .as_str()
        .expect("adjusted_price string")
        .parse()
        .expect("valid decimal");
    assert_eq!(adjusted_price, vnd(1_500_000));

    let saved = TripCharge::find_or_fail(charge.id).await?;
    assert_eq!(saved.base_price, Some(vnd(1_500_000)));
    assert_eq!(saved.adjusted_price, Some(vnd(1_500_000)));
    assert_eq!(saved.total, vnd(1_500_000));
    assert!(saved.freight_rate_id.is_some());
    assert!(
        app::models::FreightRate::query()
            .filter(app::models::FreightRate::customer_id.eq(customer.id))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn save_timestamps_updates_adjusted_at_and_keeps_occurred_at(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let fixture = cargo_trip_with_three_marks().await?;
    let arrived_pickup = fixture.checkpoints[1].clone();
    let new_at = at("2026-10-21T08:12:00+07:00");

    let timestamps_resp = app
        .post("/admin/trip-statistics/save-timestamps")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": fixture.trip.id,
            "checkpoints": [{
                "checkpoint_id": arrived_pickup.id,
                "adjusted_at": "2026-10-21T08:12:00+07:00",
            }],
        }))
        .await;
    timestamps_resp.assert_ok();
    let saved_checkpoint = TripCheckpoint::find_or_fail(arrived_pickup.id).await?;
    assert_eq!(saved_checkpoint.adjusted_at, Some(new_at));
    assert_eq!(saved_checkpoint.occurred_at, arrived_pickup.occurred_at);
    let timestamps_json: Value = timestamps_resp.json();
    assert!(
        timestamps_json["checkpoints"]
            .as_array()
            .expect("checkpoints array")
            .iter()
            .any(|row| row["id"].as_u64() == Some(arrived_pickup.id) && row["adjusted_at"].is_string())
    );

    Ok(())
}

#[laravel::test]
async fn edit_customer_updates_customer_quickly(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let fixture = cargo_trip_with_three_marks().await?;

    let customer_resp = app
        .post("/admin/trip-statistics/edit-customer")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": fixture.trip.id,
            "name": "Khách hàng sửa nhanh",
            "phone": "0909123456",
            "fuel_adjustment_percent": "5",
        }))
        .await;
    customer_resp.assert_ok();
    let customer = Customer::find_or_fail(fixture.customer.id).await?;
    assert_eq!(customer.name, "Khách hàng sửa nhanh");
    assert_eq!(customer.phone.as_deref(), Some("0909123456"));
    assert_eq!(customer.fuel_adjustment_percent, vnd(5));
    let customer_json: Value = customer_resp.json();
    assert_eq!(customer_json["customer"]["name"].as_str(), Some("Khách hàng sửa nhanh"));

    Ok(())
}

#[laravel::test]
async fn edit_order_updates_order_quickly(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let fixture = cargo_trip_with_three_marks().await?;

    let order_resp = app
        .post("/admin/trip-statistics/edit-order")
        .acting_as(&accountant)
        .json(json!({
            "trip_id": fixture.trip.id,
            "cargo_name": "Hàng sửa nhanh",
            "cargo_type": "DGR",
            "total_packages": 25,
            "notes": "Ghi chú đơn hàng mới",
        }))
        .await;
    order_resp.assert_ok();
    let order = Order::find_or_fail(fixture.order.id).await?;
    assert_eq!(order.cargo_name.as_deref(), Some("Hàng sửa nhanh"));
    assert_eq!(order.cargo_type, CargoType::Dgr);
    assert_eq!(order.total_packages, Some(25));
    assert_eq!(order.notes.as_deref(), Some("Ghi chú đơn hàng mới"));
    let order_json: Value = order_resp.json();
    assert_eq!(order_json["order"]["cargo_name"].as_str(), Some("Hàng sửa nhanh"));

    Ok(())
}

async fn expect_conflict(app: &Application, url: &str, user: &User, body: Value) {
    app.post(url).acting_as(user).json(body).await.assert_conflict();
}

#[laravel::test]
async fn settled_trip_rejects_all_new_edit_modals_with_409(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let fixture = cargo_trip_with_three_marks().await?;
    create!(TripCharge::factory() {
        trip: &fixture.trip,
        customer: &fixture.customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    let arrived_pickup = fixture.checkpoints[1].clone();
    settle(fixture.trip.id, &accountant).await?;
    let rate_count_before = app::models::FreightRate::query().count().await?;

    Box::pin(expect_conflict(
        &app,
        "/admin/trip-statistics/save-timestamps",
        &accountant,
        json!({
            "trip_id": fixture.trip.id,
            "checkpoints": [{
                "checkpoint_id": arrived_pickup.id,
                "adjusted_at": "2026-10-21T08:12:00+07:00",
            }],
        }),
    ))
    .await;
    Box::pin(expect_conflict(
        &app,
        "/admin/trip-statistics/edit-customer",
        &accountant,
        json!({
            "trip_id": fixture.trip.id,
            "name": "Không được sửa",
        }),
    ))
    .await;
    Box::pin(expect_conflict(
        &app,
        "/admin/trip-statistics/edit-order",
        &accountant,
        json!({
            "trip_id": fixture.trip.id,
            "notes": "Không được sửa",
        }),
    ))
    .await;
    Box::pin(expect_conflict(
        &app,
        "/admin/trip-statistics/add-freight-rate",
        &accountant,
        json!({
            "trip_id": fixture.trip.id,
            "customer_id": fixture.customer.id,
            "origin_zone_id": fixture.origin_zone.id,
            "destination_zone_id": fixture.dest_zone.id,
            "vehicle_type": "normal",
            "unit_price": "1500000",
            "effective_from": "2026-10-21",
        }),
    ))
    .await;

    let saved_checkpoint = TripCheckpoint::find_or_fail(arrived_pickup.id).await?;
    assert_eq!(saved_checkpoint.adjusted_at, None);
    assert_eq!(
        Customer::find_or_fail(fixture.customer.id).await?.name,
        fixture.customer.name
    );
    assert_eq!(Order::find_or_fail(fixture.order.id).await?.notes, fixture.order.notes);
    assert_eq!(app::models::FreightRate::query().count().await?, rate_count_before);

    Ok(())
}

#[laravel::test]
async fn settled_trip_rejects_manual_fee_edit_with_409(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let fixture = cargo_trip_with_three_marks().await?;
    create!(TripCharge::factory() {
        trip: &fixture.trip,
        customer: &fixture.customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    settle(fixture.trip.id, &accountant).await?;

    expect_conflict(
        &app,
        "/admin/trip-statistics/save-manual-fee",
        &accountant,
        json!({
            "trip_id": fixture.trip.id,
            "fee_type_id": 1,
            "amount": "50000",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn import_packages_updates_order_and_preview_completed_trips_hides_db_writes_until_confirm(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-23T09:00:00+07:00"));
    let accountant = user_with_role("Nhân viên thanh toán").await?;

    let order = create!(Order::factory() {
        order_code: "ASG-PARITY-PKG",
        creator: &accountant,
    })
    .await?;
    let packages_xlsx = app::testing::xlsx(
        "1.1 Mẫu Upload dữ liệu cân kiện",
        &[
            &["PCS", "Mã đơn hàng", "GW"],
            &["12", "ASG-PARITY-PKG", "345.5"],
            &["5", "ASG-KHONG-TON-TAI", "100"],
        ],
    );
    let packages_resp = app
        .post("/admin/trip-statistics/import-packages")
        .acting_as(&accountant)
        .attach("file", attachment(packages_xlsx, "packages.xlsx"))
        .await;
    packages_resp.assert_ok();
    let packages_json: Value = packages_resp.json();
    assert_eq!(packages_json["succeeded"].as_u64(), Some(1));
    assert_eq!(packages_json["errors"].as_array().map(Vec::len), Some(1));
    assert_eq!(packages_json["errors"][0]["row_number"].as_u64(), Some(3));
    let reloaded_order = Order::find_or_fail(order.id).await?;
    assert_eq!(reloaded_order.total_packages, Some(12));
    assert_eq!(reloaded_order.total_weight, Some(tons("345.5")));

    let nba = create!(Area::factory() {
        code: "NBA",
        name: "Nội Bài",
    })
    .await?;
    let bn = create!(Area::factory() {
        code: "BN",
        name: "Bắc Ninh",
    })
    .await?;
    let nba_zone = create!(Zone::factory() { area: &nba }).await?;
    let bn_zone = create!(Zone::factory() { area: &bn }).await?;
    create!(app::models::Location::factory() {
        zone: &nba_zone,
        code: "NCTS",
    })
    .await?;
    create!(app::models::Location::factory() {
        zone: &bn_zone,
        code: "SDV",
    })
    .await?;
    create!(Customer::factory() { code: "ALSB" }).await?;
    create!(Vehicle::factory() {
        plate_number: "29E-36355",
        ownership: app::models::VehicleOwnership::Company,
    })
    .await?;

    let trip_xlsx = app::testing::xlsx(
        "ChuyenBoSung",
        &[
            &[
                "Loại hình phục vụ",
                "Ngày",
                "BSX",
                "Hành trình",
                "Thời gian đóng hàng",
                "Thời gian xe chạy",
                "Thời gian vào kho",
                "Thời gian hạ hàng",
                "Khách hàng",
                "Loại hàng",
                "Trọng tải tính cước",
                "Khu vực",
                "Lái xe",
                "Km đầu",
                "Km cuối",
            ],
            &[
                "HHHK",
                "22/12/2026",
                "29E-36355",
                "NCTS -> SDV",
                "22/12/2026 14:30",
                "22/12/2026 15:20",
                "22/12/2026 16:00",
                "22/12/2026 16:50",
                "ALSB",
                "GCR",
                "",
                "BN",
                "",
                "10000",
                "10085",
            ],
            &[
                "HHHK",
                "22/12/2026",
                "99X-99999",
                "NCTS -> SDV",
                "22/12/2026 14:30",
                "22/12/2026 15:20",
                "22/12/2026 16:00",
                "22/12/2026 16:50",
                "ALSB",
                "GCR",
                "",
                "BN",
                "",
                "10000",
                "10085",
            ],
        ],
    );

    let order_count_before = Order::query().count().await?;
    let trip_count_before = Trip::query().count().await?;
    let preview_resp = app
        .post("/admin/trip-statistics/preview-completed-trips")
        .acting_as(&accountant)
        .attach("file", attachment(trip_xlsx.clone(), "completed-trips.xlsx"))
        .await;
    preview_resp.assert_ok();
    let preview_json: Value = preview_resp.json();
    assert_eq!(preview_json["total_rows"].as_u64(), Some(2));
    assert_eq!(preview_json["valid_count"].as_u64(), Some(1));
    assert_eq!(preview_json["error_count"].as_u64(), Some(1));
    let rows = preview_json["rows"].as_array().expect("preview rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["row_number"].as_u64(), Some(2));
    assert_eq!(rows[0]["valid"].as_bool(), Some(true));
    assert_eq!(rows[1]["row_number"].as_u64(), Some(3));
    assert_eq!(rows[1]["valid"].as_bool(), Some(false));
    assert!(
        rows[1]["error"]
            .as_str()
            .is_some_and(|error| error.contains("99X-99999"))
    );
    assert_eq!(Order::query().count().await?, order_count_before);
    assert_eq!(Trip::query().count().await?, trip_count_before);

    let confirm_resp = app
        .post("/admin/trip-statistics/import-trips")
        .acting_as(&accountant)
        .attach("file", attachment(trip_xlsx, "completed-trips.xlsx"))
        .await;
    confirm_resp.assert_ok();
    let confirm_json: Value = confirm_resp.json();
    assert_eq!(confirm_json["succeeded"].as_u64(), Some(1));
    assert_eq!(confirm_json["errors"].as_array().map(Vec::len), Some(1));
    assert_eq!(confirm_json["errors"][0]["row_number"].as_u64(), Some(3));
    assert_eq!(Order::query().count().await?, order_count_before + 1);
    assert_eq!(Trip::query().count().await?, trip_count_before + 1);
    assert!(
        Trip::query()
            .filter(Trip::status.eq(TripStatus::Completed))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn default_this_month_filter_uses_vietnam_timezone_at_01_00_first_day(app: Application) -> laravel::Result<()> {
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
    let props = response.page().props["props"].clone();
    assert_eq!(props["filters"]["preset"].as_str(), Some("this_month"));
    assert_eq!(props["filters"]["date_from"].as_str(), Some("2026-12-01"));
    assert_eq!(props["filters"]["date_to"].as_str(), Some("2026-12-31"));
    let visible_ids: Vec<u64> = props["rows"]
        .as_array()
        .expect("rows array")
        .iter()
        .filter_map(|row| row["trip_id"].as_u64())
        .collect();
    assert!(visible_ids.contains(&trip_dec.id));
    assert!(!visible_ids.contains(&trip_nov.id));

    Ok(())
}

#[laravel::test]
async fn dispatch_manager_without_charge_edit_permission_gets_403_for_all_edit_modals(
    app: Application,
) -> laravel::Result<()> {
    let manager = user_with_role("Quản lý điều phối").await?;
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        status: TripStatus::Pending,
    })
    .await?;
    let xlsx = app::testing::xlsx(
        "ChuyenBoSung",
        &[
            &[
                "BSX",
                "Hành trình",
                "Thời gian đóng hàng",
                "Thời gian xe chạy",
                "Thời gian vào kho",
                "Thời gian hạ hàng",
                "Khách hàng",
                "Khu vực",
            ],
            &["", "", "", "", "", "", "", ""],
        ],
    );

    app.get("/admin/trip-statistics").acting_as(&manager).await.assert_ok();
    app.post("/admin/trip-statistics/save-timestamps")
        .acting_as(&manager)
        .json(json!({ "trip_id": trip.id, "checkpoints": [] }))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/edit-customer")
        .acting_as(&manager)
        .json(json!({ "trip_id": trip.id, "name": "Không được phép" }))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/edit-order")
        .acting_as(&manager)
        .json(json!({ "trip_id": trip.id, "notes": "Không được phép" }))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/add-freight-rate")
        .acting_as(&manager)
        .json(json!({
            "trip_id": trip.id,
            "customer_id": customer.id,
            "origin_zone_id": origin_zone.id,
            "destination_zone_id": dest_zone.id,
            "vehicle_type": "normal",
            "unit_price": "1500000",
            "effective_from": "2026-12-10",
        }))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/import-packages")
        .acting_as(&manager)
        .attach("file", attachment(xlsx.clone(), "packages.xlsx"))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/preview-completed-trips")
        .acting_as(&manager)
        .attach("file", attachment(xlsx.clone(), "completed-trips.xlsx"))
        .await
        .assert_forbidden();
    app.post("/admin/trip-statistics/import-trips")
        .acting_as(&manager)
        .attach("file", attachment(xlsx, "completed-trips.xlsx"))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn saving_timestamps_while_trip_is_settled_at_once_rejects_with_409(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        seeders::roles().await?;
        let accountant = User::factory().create().await?;
        let role = Role::query()
            .filter(Role::name.eq("Nhân viên thanh toán"))
            .first_or_fail()
            .await?;
        roles::sync_user_roles(accountant.id, &[role.id]).await?;
        let fixture = cargo_trip_with_three_marks().await?;
        create!(TripCharge::factory() {
            trip: &fixture.trip,
            customer: &fixture.customer,
            adjusted_price: vnd(1_000_000),
            subtotal: vnd(1_000_000),
            total: vnd(1_000_000),
        })
        .await?;
        let arrived_pickup_id = fixture.checkpoints[1].id;
        let new_at = at("2026-10-21T08:12:00+07:00");

        let outcome = overlap(
            async || settle(fixture.trip.id, &accountant).await.map(|_| ()),
            async || {
                save_timestamps(
                    fixture.trip.id,
                    CheckpointEdits::new().edit(CheckpointEdit::new(arrived_pickup_id).adjusted_at(new_at)),
                    &accountant,
                )
                .await
                .map(|_| ())
            },
        )
        .await?;

        let error = outcome.expect_err("saving timestamps after settle wins must fail with 409");
        assert_eq!(error.downcast_ref::<ChargeError>(), Some(&ChargeError::AlreadySettled));
        assert_eq!(error.status().as_u16(), 409);
        assert!(
            TripSettlement::query()
                .filter(TripSettlement::trip_id.eq(fixture.trip.id) & TripSettlement::voided_at.is_null())
                .exists()
                .await?
        );
        let checkpoint = TripCheckpoint::find_or_fail(arrived_pickup_id).await?;
        assert_eq!(checkpoint.adjusted_at, None);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn trip_statistics_paginates_full_filtered_dataset_and_clamps_bounds(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    app.travel_to(at("2026-12-10T10:00:00+07:00"));
    let customer = Customer::factory().create().await?;
    let area = create!(Area::factory() {
        code: "NBA",
        name: "Nội Bài",
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    for index in 0..120 {
        let order = create!(Order::factory() {
            order_code: format!("PAGE-{index:03}"),
            area: &area,
            customer: &customer,
            creator: &accountant,
            planned_loading_at: at("2026-12-10T08:00:00+07:00"),
        })
        .await?;
        create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            status: TripStatus::Completed,
            started_at: at("2026-12-10T08:00:00+07:00"),
            delivered_at: at("2026-12-10T09:00:00+07:00"),
            completed_at: at("2026-12-10T09:00:00+07:00"),
        })
        .await?;
    }

    let page_two = app
        .get("/admin/trip-statistics?preset=this_month&per_page=50&page=2")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page_two.page().props["props"].clone();
    assert_eq!(props["rows"].as_array().unwrap().len(), 50);
    assert_eq!(props["pagination"]["current_page"].as_u64(), Some(2));
    assert_eq!(props["pagination"]["per_page"].as_u64(), Some(50));
    assert_eq!(props["pagination"]["total"].as_u64(), Some(120));
    assert_eq!(props["pagination"]["last_page"].as_u64(), Some(3));
    assert_eq!(props["pagination"]["from"].as_u64(), Some(51));
    assert_eq!(props["pagination"]["to"].as_u64(), Some(100));
    assert_eq!(props["summary"]["total_trips"].as_u64(), Some(120));

    let page_three = app
        .get("/admin/trip-statistics?period=this_month&per_page=50&page=3")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let props_three = page_three.page().props["props"].clone();
    assert_eq!(props_three["rows"].as_array().unwrap().len(), 20);
    assert_eq!(props_three["pagination"]["current_page"].as_u64(), Some(3));
    assert_eq!(props_three["pagination"]["from"].as_u64(), Some(101));
    assert_eq!(props_three["pagination"]["to"].as_u64(), Some(120));
    assert_eq!(props_three["summary"]["total_trips"].as_u64(), Some(120));

    let page_zero = app
        .get("/admin/trip-statistics?preset=this_month&page=0&per_page=10000")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let props_zero = page_zero.page().props["props"].clone();
    assert_eq!(props_zero["pagination"]["current_page"].as_u64(), Some(1));
    assert_eq!(props_zero["pagination"]["per_page"].as_u64(), Some(50));
    assert_eq!(props_zero["pagination"]["last_page"].as_u64(), Some(3));
    assert_eq!(props_zero["pagination"]["from"].as_u64(), Some(1));
    assert_eq!(props_zero["pagination"]["to"].as_u64(), Some(50));
    assert_eq!(props_zero["rows"].as_array().unwrap().len(), 50);

    let page_out_of_range = app
        .get("/admin/trip-statistics?preset=this_month&page=999999")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let props_last = page_out_of_range.page().props["props"].clone();
    assert_eq!(props_last["pagination"]["current_page"].as_u64(), Some(3));
    assert_eq!(props_last["pagination"]["last_page"].as_u64(), Some(3));
    assert_eq!(props_last["pagination"]["from"].as_u64(), Some(101));
    assert_eq!(props_last["pagination"]["to"].as_u64(), Some(120));
    assert_eq!(props_last["rows"].as_array().unwrap().len(), 20);
    Ok(())
}

#[laravel::test]
async fn bulk_update_customer_reprices_external_trip_and_skips_settled(app: Application) -> laravel::Result<()> {
    Box::pin(async move {
        let accountant = user_with_role("Nhân viên thanh toán").await?;
        let old_customer = Customer::factory().create().await?;
        let new_customer = create!(Customer::factory() {
            code: "KH-B".to_owned(),
            name: "Khách hàng B".to_owned(),
            fuel_adjustment_percent: vnd(5),
        })
        .await?;
        let area = Area::factory().create().await?;
        let origin_zone = create!(Zone::factory() { area: &area }).await?;
        let dest_zone = create!(Zone::factory() { area: &area }).await?;
        let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
        let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;
        let vehicle = create!(Vehicle::factory() {
            vehicle_type: VehicleType::Normal,
            load_capacity: tons("10"),
        })
        .await?;
        let vehicle2 = create!(Vehicle::factory() {
            vehicle_type: VehicleType::Normal,
            load_capacity: tons("10"),
        })
        .await?;
        let rate = create!(FreightRate::factory() {
            customer: &new_customer,
            origin_zone: &origin_zone,
            destination_zone: &dest_zone,
        })
        .await?;
        create!(FreightRateTier::factory() {
            freight_rate: &rate,
            vehicle_type: Some(VehicleType::Normal),
            tonnage: tons("10"),
            price: vnd(1_500_000),
        })
        .await?;

        let order1 = create!(Order::factory() {
            order_code: "EXT-BULK-1".to_owned(),
            order_type: OrderType::External,
            area: &area,
            customer: &old_customer,
            creator: &accountant,
            planned_loading_at: at("2026-12-10T08:00:00+07:00"),
        })
        .await?;
        let order2 = create!(Order::factory() {
            order_code: "EXT-BULK-2".to_owned(),
            order_type: OrderType::External,
            area: &area,
            customer: &old_customer,
            creator: &accountant,
            planned_loading_at: at("2026-12-10T08:00:00+07:00"),
        })
        .await?;
        for order in [&order1, &order2] {
            create!(RouteStop::factory() {
                order: order,
                kind: StopKind::Pickup,
                sequence: 1_i16,
                location: &pickup_loc,
            })
            .await?;
            create!(RouteStop::factory() {
                order: order,
                kind: StopKind::Delivery,
                sequence: 1_i16,
                location: &delivery_loc,
            })
            .await?;
        }
        let trip1 = create!(Trip::factory() {
            order: &order1,
            vehicle: &vehicle,
            status: TripStatus::Delivered,
            delivered_at: at("2026-12-10T11:00:00+07:00"),
        })
        .await?;
        create!(TripCharge::factory() {
            trip: &trip1,
            customer: &old_customer,
            base_price: vnd(900_000),
            adjusted_price: vnd(900_000),
            subtotal: vnd(900_000),
            total: vnd(900_000),
        })
        .await?;
        let trip2 = create!(Trip::factory() {
            order: &order2,
            vehicle: &vehicle2,
            status: TripStatus::Delivered,
            delivered_at: at("2026-12-10T11:00:00+07:00"),
        })
        .await?;
        create!(TripCharge::factory() {
            trip: &trip2,
            customer: &old_customer,
            adjusted_price: vnd(900_000),
            subtotal: vnd(900_000),
            total: vnd(900_000),
        })
        .await?;
        settle(trip2.id, &accountant).await?;

        let response = app
            .post("/admin/trip-statistics/bulk-update-customer")
            .acting_as(&accountant)
            .json(json!({
                "customer_id": new_customer.id,
                "trip_ids": [trip1.id, trip2.id],
            }))
            .await;
        response.assert_ok();
        let payload: Value = response.json();
        assert_eq!(payload["updated"].as_u64(), Some(1));
        assert_eq!(payload["skipped_settled"].as_u64(), Some(1));
        assert_eq!(payload["missing_price"].as_u64(), Some(0));

        assert_eq!(Order::find_or_fail(order1.id).await?.customer_id, new_customer.id);
        assert_eq!(Order::find_or_fail(order2.id).await?.customer_id, old_customer.id);
        let repriced = TripCharge::query()
            .filter(TripCharge::trip_id.eq(trip1.id))
            .first_or_fail()
            .await?;
        assert_eq!(repriced.customer_id, new_customer.id);
        assert_eq!(repriced.base_price, Some(vnd(1_500_000)));
        assert_eq!(repriced.adjusted_price, Some(vnd(1_575_000)));
        assert_eq!(
            ActivityLog::query()
                .filter(ActivityLog::subject_type.eq("order") & ActivityLog::subject_id.eq(order1.id))
                .count()
                .await?,
            1
        );
        assert_eq!(
            ActivityLog::query()
                .filter(ActivityLog::subject_id.eq(order1.id))
                .first_or_fail()
                .await?
                .actor_id,
            Some(accountant.id)
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn bulk_update_customer_reports_missing_price_and_requires_charge_permission_for_external(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let manager = user_with_role("Quản lý điều phối").await?;
    let old_customer = Customer::factory().create().await?;
    let new_customer = create!(Customer::factory() { code: "KH-NO-RATE".to_owned() }).await?;
    let area = Area::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let order = create!(Order::factory() {
        order_type: OrderType::External,
        area: &area,
        customer: &old_customer,
        creator: &accountant,
        planned_loading_at: at("2026-12-10T08:00:00+07:00"),
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-12-10T11:00:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer: &old_customer,
        adjusted_price: vnd(900_000),
        subtotal: vnd(900_000),
        total: vnd(900_000),
    })
    .await?;

    app.post("/admin/trip-statistics/bulk-update-customer")
        .acting_as(&manager)
        .json(json!({ "customer_id": new_customer.id, "trip_ids": [trip.id] }))
        .await
        .assert_forbidden();

    let response = app
        .post("/admin/trip-statistics/bulk-update-customer")
        .acting_as(&accountant)
        .json(json!({ "customer_id": new_customer.id, "trip_ids": [trip.id] }))
        .await;
    response.assert_ok();
    let payload: Value = response.json();
    assert_eq!(payload["updated"].as_u64(), Some(1));
    assert_eq!(payload["missing_price"].as_u64(), Some(1));
    assert_eq!(Order::find_or_fail(order.id).await?.customer_id, new_customer.id);
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(trip.id))
            .first_or_fail()
            .await?
            .base_price,
        None
    );

    Ok(())
}

#[laravel::test]
async fn bulk_update_area_updates_unsettled_orders_and_skips_settled(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let customer = Customer::factory().create().await?;
    let old_area = Area::factory().create().await?;
    let new_area = create!(Area::factory() { code: "NBA".to_owned(), name: "Nội Bài".to_owned() }).await?;
    let vehicle = Vehicle::factory().create().await?;
    let vehicle2 = Vehicle::factory().create().await?;

    let order1 = create!(Order::factory() {
        area: &old_area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip1 = create!(Trip::factory() {
        order: &order1,
        vehicle: &vehicle,
    })
    .await?;
    let order2 = create!(Order::factory() {
        area: &old_area,
        customer: &customer,
        creator: &accountant,
    })
    .await?;
    let trip2 = create!(Trip::factory() {
        order: &order2,
        vehicle: &vehicle2,
    })
    .await?;
    create!(TripSettlement::factory() {
        trip: &trip2,
        customer: &customer,
    })
    .await?;

    let response = app
        .post("/admin/trip-statistics/bulk-update-area")
        .acting_as(&accountant)
        .json(json!({
            "area_id": new_area.id,
            "trip_ids": [trip1.id, trip2.id],
        }))
        .await;
    response.assert_ok();
    let payload: Value = response.json();
    assert_eq!(payload["updated"].as_u64(), Some(1));
    assert_eq!(payload["skipped_settled"].as_u64(), Some(1));
    assert_eq!(Order::find_or_fail(order1.id).await?.area_id, new_area.id);
    assert_eq!(Order::find_or_fail(order2.id).await?.area_id, old_area.id);
    assert_eq!(
        ActivityLog::query()
            .filter(ActivityLog::subject_type.eq("order") & ActivityLog::subject_id.eq(order1.id))
            .count()
            .await?,
        1
    );

    app.post("/admin/trip-statistics/bulk-update-area")
        .acting_as(&User::factory().create().await?)
        .json(json!({ "area_id": new_area.id, "trip_ids": [trip1.id] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn trip_statistics_customer_filter_only_lists_customers_with_trips_and_exposes_cargo_type(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    app.travel_to(at("2026-12-10T10:00:00+07:00"));
    let customer_a = create!(Customer::factory() { code: "CUS-A".to_owned(), name: "Khách A".to_owned() }).await?;
    let customer_b = create!(Customer::factory() { code: "CUS-B".to_owned(), name: "Khách B".to_owned() }).await?;
    let area = Area::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let order_a = create!(Order::factory() {
        order_type: OrderType::Hhhk,
        cargo_type: CargoType::Dgr,
        area: &area,
        customer: &customer_a,
        creator: &accountant,
        planned_loading_at: at("2026-12-10T08:00:00+07:00"),
    })
    .await?;
    create!(Trip::factory() {
        order: &order_a,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-10T08:00:00+07:00"),
        delivered_at: at("2026-12-10T09:00:00+07:00"),
        completed_at: at("2026-12-10T09:00:00+07:00"),
    })
    .await?;
    let order_b = create!(Order::factory() {
        order_type: OrderType::External,
        area: &area,
        customer: &customer_b,
        creator: &accountant,
        planned_loading_at: at("2026-12-10T08:00:00+07:00"),
    })
    .await?;
    create!(Trip::factory() {
        order: &order_b,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-10T08:00:00+07:00"),
        delivered_at: at("2026-12-10T09:00:00+07:00"),
        completed_at: at("2026-12-10T09:00:00+07:00"),
    })
    .await?;

    let hhhk_page = app
        .get("/admin/trip-statistics?preset=this_month&order_type=HHHK&per_page=50")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let hhhk_props = hhhk_page.page().props["props"].clone();
    let hhhk_customer_ids: Vec<u64> = hhhk_props["options"]["customers"]
        .as_array()
        .expect("customers")
        .iter()
        .filter_map(|row| row["id"].as_u64())
        .collect();
    assert_eq!(hhhk_customer_ids, vec![customer_a.id]);
    assert_eq!(hhhk_props["rows"][0]["cargo_type"].as_str(), Some("DGR"));
    assert_eq!(hhhk_props["permissions"]["can_edit_orders"].as_bool(), Some(true));

    let external_page = app
        .get("/admin/trip-statistics?preset=this_month&order_type=external&per_page=50")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let external_props = external_page.page().props["props"].clone();
    let external_customer_ids: Vec<u64> = external_props["options"]["customers"]
        .as_array()
        .expect("customers")
        .iter()
        .filter_map(|row| row["id"].as_u64())
        .collect();
    assert_eq!(external_customer_ids, vec![customer_b.id]);

    Ok(())
}

#[laravel::test]
async fn route_rate_preview_returns_existing_tiers_and_requires_charge_edit_permission(
    app: Application,
) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    let manager = user_with_role("Quản lý điều phối").await?;
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let rate = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin_zone,
        destination_zone: &dest_zone,
        cargo_type: CargoType::Gcr,
        rate_type: String::new(),
        pricing_method: PricingMethod::ByVehicle,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        vehicle_type: Some(VehicleType::Normal),
        tonnage: tons("1.25"),
        price: vnd(1_500_000),
    })
    .await?;

    let url = format!(
        "/admin/trip-statistics/route-rate-preview?customer_id={}&origin_zone_id={}&destination_zone_id={}&cargo_type=GCR&rate_type=",
        customer.id, origin_zone.id, dest_zone.id
    );
    let response = app.get(&url).acting_as(&accountant).await;
    response.assert_ok();
    let payload: Value = response.json();
    assert_eq!(payload["found"].as_bool(), Some(true));
    assert_eq!(payload["rate_id"].as_u64(), Some(rate.id));
    let tiers = payload["tiers"].as_array().expect("tiers");
    assert_eq!(tiers.len(), 1);
    let price: Decimal = tiers[0]["price"]
        .as_str()
        .expect("price string")
        .parse()
        .expect("price");
    assert_eq!(price, vnd(1_500_000));
    let tonnage: Decimal = tiers[0]["tonnage"].as_str().expect("tonnage").parse().expect("tonnage");
    assert_eq!(tonnage, tons("1.25"));

    let missing_url = format!(
        "/admin/trip-statistics/route-rate-preview?customer_id={}&origin_zone_id={}&destination_zone_id={}&cargo_type=DGR&rate_type=",
        customer.id, origin_zone.id, dest_zone.id
    );
    let missing = app.get(&missing_url).acting_as(&accountant).await;
    missing.assert_ok();
    let missing_payload: Value = missing.json();
    assert_eq!(missing_payload["found"].as_bool(), Some(false));
    assert_eq!(missing_payload["tiers"].as_array().map(Vec::len), Some(0));

    app.get(&url).acting_as(&manager).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn trip_statistics_counts_tabs_areas_and_exposes_four_checkpoint_times(app: Application) -> laravel::Result<()> {
    let accountant = user_with_role("Nhân viên thanh toán").await?;
    app.travel_to(at("2026-12-10T10:00:00+07:00"));
    let customer = Customer::factory().create().await?;
    let area_nba = create!(Area::factory() {
        code: "NBA",
        name: "Nội Bài",
    })
    .await?;
    let area_bn = create!(Area::factory() {
        code: "BN",
        name: "Bắc Ninh",
    })
    .await?;
    let area_other = create!(Area::factory() {
        code: "PROVINCE",
        name: "Tỉnh khác",
    })
    .await?;
    let _ = &area_other;
    let vehicle = create!(Vehicle::factory() { ownership: app::models::VehicleOwnership::Company }).await?;

    let order_hhhk = create!(Order::factory() {
        order_code: "TAB-HHHK-01",
        order_type: OrderType::Hhhk,
        area: &area_nba,
        customer: &customer,
        creator: &accountant,
        planned_loading_at: at("2026-12-10T07:30:00+07:00"),
    })
    .await?;
    let pickup_location = create!(Location::factory() {
        code: Some("KA".to_owned()),
        name: "Kho A".to_owned(),
    })
    .await?;
    let delivery_location = create!(Location::factory() {
        code: Some("KB".to_owned()),
        name: "Kho B".to_owned(),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order_hhhk,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location: &pickup_location,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order_hhhk,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &delivery_location,
    })
    .await?;
    let trip_hhhk = create!(Trip::factory() {
        trip_code: "TR-TAB-HHHK",
        order: &order_hhhk,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-10T07:40:00+07:00"),
        delivered_at: at("2026-12-10T09:00:00+07:00"),
        completed_at: at("2026-12-10T09:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_hhhk,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-12-10T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_hhhk,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::LeftPickup,
        occurred_at: at("2026-12-10T08:10:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_hhhk,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-12-10T08:40:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip_hhhk,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-12-10T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip_hhhk,
        start_km: Decimal::from(1000),
        end_km: tons("1120.5"),
        loaded_km: tons("120.5"),
    })
    .await?;

    let order_external = create!(Order::factory() {
        order_code: "TAB-EXT-01",
        order_type: OrderType::External,
        area: &area_bn,
        customer: &customer,
        creator: &accountant,
        planned_loading_at: at("2026-12-10T07:30:00+07:00"),
    })
    .await?;
    create!(Trip::factory() {
        trip_code: "TR-TAB-EXT",
        order: &order_external,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-10T08:00:00+07:00"),
        delivered_at: at("2026-12-10T09:30:00+07:00"),
        completed_at: at("2026-12-10T09:30:00+07:00"),
    })
    .await?;
    create!(Trip::factory().empty_run() {
        trip_code: "TR-TAB-EMPTY",
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-10T08:00:00+07:00"),
        completed_at: at("2026-12-10T08:30:00+07:00"),
    })
    .await?;

    let response = app
        .get("/admin/trip-statistics")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let props = response.page().props["props"].clone();
    assert_eq!(props["tab_counts"]["HHHK"].as_u64(), Some(1));
    assert_eq!(props["tab_counts"]["external"].as_u64(), Some(1));
    assert_eq!(props["tab_counts"]["empty"].as_u64(), Some(1));
    let areas = props["area_counts"].as_array().expect("area_counts array");
    let nba = areas
        .iter()
        .find(|area| area["label"].as_str() == Some("NBA"))
        .expect("NBA pill");
    assert_eq!(nba["count"].as_u64(), Some(1));
    let other = areas
        .iter()
        .find(|area| area["label"].as_str() == Some("Điểm khác"))
        .expect("Điểm khác pill");
    assert_eq!(other["count"].as_u64(), Some(0));
    let bn = areas
        .iter()
        .find(|area| area["label"].as_str() == Some("BN"))
        .expect("BN pill");
    assert_eq!(bn["count"].as_u64(), Some(0));

    let rows = props["rows"].as_array().expect("rows array");
    let row = rows
        .iter()
        .find(|row| row["trip_id"].as_u64() == Some(trip_hhhk.id))
        .expect("HHHK row");
    assert_eq!(row["journey"].as_str(), Some("KA → KB"));
    assert_eq!(row["total_km"].as_str(), Some("120.5"));
    assert!(row["time_a"].as_str().is_some());
    assert!(row["time_b"].as_str().is_some());
    assert!(row["time_c"].as_str().is_some());
    assert!(row["time_d"].as_str().is_some());
    assert_eq!(props["summary"]["total_km"].as_str(), Some("120.5"));
    assert!(
        props["checkpoint_times"]
            .as_array()
            .expect("checkpoint_times array")
            .iter()
            .any(|times| times["trip_id"].as_u64() == Some(trip_hhhk.id)
                && times["time_a"].as_str().is_some()
                && times["time_d"].as_str().is_some())
    );

    let external_resp = app
        .get("/admin/trip-statistics?order_type=external")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let external_props = external_resp.page().props["props"].clone();
    assert_eq!(external_props["rows"].as_array().unwrap().len(), 1);
    let external_areas = external_props["area_counts"].as_array().unwrap();
    let bn_external = external_areas
        .iter()
        .find(|area| area["label"].as_str() == Some("BN"))
        .unwrap();
    assert_eq!(bn_external["count"].as_u64(), Some(1));

    let empty_resp = app
        .get("/admin/trip-statistics?order_type=empty")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_halogen();
    let empty_props = empty_resp.page().props["props"].clone();
    let empty_rows = empty_props["rows"].as_array().unwrap();
    assert_eq!(empty_rows.len(), 1);
    assert_eq!(empty_rows[0]["trip_code"].as_str(), Some("TR-TAB-EMPTY"));
    assert!(empty_rows[0]["order_code"].is_null());
    Ok(())
}
