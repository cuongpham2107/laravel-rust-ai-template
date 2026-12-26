use std::io::Cursor;

use app::actions::{auth, roles};
use app::admin::resources::{
    CustomerResource, DocumentResource, DriverResource, FeeRateResource, FeeTypeResource, FreightRateResource,
    LocationResource, LockDriverAccount, LockStaffAccount, ResetDriverPassword, ResetStaffPassword,
    RouteTravelTimeResource, StaffAccountResource, UnlockDriverAccount, UnlockStaffAccount, VehicleInput,
    VehicleResource, WaitingFeeRateResource,
};
use app::models::{
    Area, CargoType, Customer, Document, DocumentType, Driver, FeeCalcMethod, FeeRate, FeeType, FreightRate,
    GeofenceType, Location, LocationMatchMode, LocationType, MaintenanceJobType, Order, PricingMethod, Role,
    RouteTravelTime, ShiftType, User, Vehicle, VehicleAvailability, VehicleOwner, VehicleOwnership, VehicleType,
    WaitingFeeRate, WaitingMode, WaitingStops, WorkShift, Zone,
};
use app::seeders;
use app::services::exports::templates::{
    ImportTemplateKind, VehicleExportFilter, build_import_template, export_vehicles_xlsx,
};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use halogen::Status;
use halogen::testing::{EntryName, prelude::*};
use laravel::db;
use laravel::hash;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};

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

async fn viewer_with(permissions: &[&str]) -> laravel::Result<User> {
    let role = create!(Role {
        name: format!("Chỉ xem {}", permissions.join(",")),
    })
    .await?;
    let rows = app::models::Permission::query()
        .filter(app::models::Permission::name.is_in(permissions.iter().map(|name| (*name).to_owned())))
        .get()
        .await?;
    let ids = rows.iter().map(|permission| permission.id).collect::<Vec<_>>();
    roles::sync_permissions(role.id, &ids).await?;
    let viewer = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(viewer.id, &[role.id]).await?;
    Ok(viewer)
}

fn sheet_rows(bytes: &[u8], sheet: &str) -> Vec<Vec<Data>> {
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes.to_vec())).expect("valid xlsx");
    let range = workbook.worksheet_range(sheet).expect("sheet exists");
    range.rows().map(<[Data]>::to_vec).collect()
}

fn row_text(row: &[Data]) -> Vec<String> {
    row.iter()
        .map(|cell| match cell {
            Data::String(text) => text.clone(),
            other => other.to_string(),
        })
        .collect()
}

fn header_has(bytes: &[u8], sheet: &str, expected: &str) -> bool {
    let rows = sheet_rows(bytes, sheet);
    let header = rows.first().map(|row| row_text(row)).unwrap_or_default();
    header.iter().any(|cell| cell == expected)
}

#[laravel::test]
async fn location_geofence_rectangle_area_tabs_customer_and_vehicle_export(app: Application) -> laravel::Result<()> {
    let admin = admin("Phó TP Vận Tải").await?;
    let area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let zone = create!(Zone::factory() {
        area: &area,
        code: "NB",
        name: "NỘI BÀI",
    })
    .await?;

    app.halogen()
        .store::<LocationResource>(
            FormData::new()
                .set(Location::loc_type, LocationType::Warehouse)
                .set(Location::zone_id, Some(zone.id))
                .set(Location::code, Some("KHO-BG".to_owned()))
                .set(Location::name, "Kho Bắc Giang")
                .set(Location::address, Some("Khu công nghiệp Bắc Giang".to_owned()))
                .set(Location::statement_address, Some("Kho BG - bảng kê".to_owned()))
                .set(Location::old_address, Some("Địa chỉ cũ BG".to_owned()))
                .set(Location::lat, Some(Decimal::from(21)))
                .set(Location::lng, Some(Decimal::from(106)))
                .set(Location::geofence_type, GeofenceType::Rectangle)
                .set(Location::geofence_width_m, Some(120))
                .set(Location::geofence_height_m, Some(80))
                .set(Location::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo địa điểm");

    let location = Location::query()
        .filter(Location::code.eq("KHO-BG"))
        .first_or_fail()
        .await?;
    assert_eq!(location.geofence_type, GeofenceType::Rectangle);
    assert_eq!(location.geofence_width_m, Some(120));
    assert_eq!(location.geofence_height_m, Some(80));
    assert_eq!(location.old_address.as_deref(), Some("Địa chỉ cũ BG"));
    assert_eq!(location.statement_address.as_deref(), Some("Kho BG - bảng kê"));

    let other_area = create!(Area::factory() { code: "BN", name: "Bắc Ninh" }).await?;
    let other_zone = create!(Zone::factory() {
        area: &other_area,
        code: "BN-Z",
        name: "BẮC NINH",
    })
    .await?;
    let other_location = create!(Location::factory() {
        zone: &other_zone,
        code: Some("KHO-BN".to_owned()),
        name: "Kho Bắc Ninh".to_owned(),
        loc_type: LocationType::Warehouse,
    })
    .await?;

    let page = app
        .halogen()
        .query([("tab", "NBA")])
        .index::<LocationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let props = serde_json::to_string(&page.page().props)?;
    assert!(props.contains("Tất cả KV"));
    assert!(props.contains("NBA"));
    page.resource::<LocationResource>()
        .assert_can_see_table_records([location.id])
        .assert_can_not_see_table_records([other_location.id]);

    app.halogen()
        .store::<CustomerResource>(
            FormData::new()
                .set(Customer::code, "KH01")
                .set(Customer::name, "Công ty KH01")
                .set(
                    Customer::fuel_adjustment_percent,
                    "12.5".parse::<Decimal>().expect("valid decimal"),
                )
                .set(Customer::cancel_trip_percent, Decimal::from(5))
                .set(Customer::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo khách hàng");
    let customer = Customer::query()
        .filter(Customer::code.eq("KH01"))
        .first_or_fail()
        .await?;
    assert_eq!(customer.fuel_adjustment_percent.to_f64(), Some(12.5));
    let customer_page = app
        .halogen()
        .show::<CustomerResource>(customer.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    customer_page
        .resource::<CustomerResource>()
        .assert_infolist_entry_exists(Customer::fuel_adjustment_percent)
        .assert_infolist_entry_exists(EntryName::computed("default_location"))
        .assert_infolist_entry_exists(Customer::cancel_trip_percent);

    let owner = create!(VehicleOwner::factory() { name: "ASGL".to_owned() }).await?;
    let even_user = create!(User::factory() { name: "Lái chẵn".to_owned() }).await?;
    let even_driver = create!(Driver::factory() { user: &even_user }).await?;
    let odd_user = create!(User::factory() { name: "Lái lẻ".to_owned() }).await?;
    let odd_driver = create!(Driver::factory() { user: &odd_user }).await?;

    app.halogen()
        .store::<VehicleResource>(
            FormData::new()
                .set(Vehicle::plate_number, "29C-55555")
                .set(Vehicle::registration_number, Some("REG-55555".to_owned()))
                .set(Vehicle::vehicle_type, VehicleType::Cold)
                .set(Vehicle::owner_id, owner.id)
                .set(Vehicle::ownership, VehicleOwnership::Company)
                .set(Vehicle::availability, VehicleAvailability::Available)
                .set(Vehicle::make, Some("HYUNDAI".to_owned()))
                .set(Vehicle::model_year, Some(2022_i16))
                .set(Vehicle::load_capacity, Some(Decimal::from(10)))
                .set(Vehicle::door_count, Some(4_i16))
                .set(Vehicle::cargo_volume, Some(Decimal::from(25)))
                .set(Vehicle::odometer_km, Some(Decimal::from(12_345)))
                .set(Vehicle::km_limit, 3000_i32)
                .set(Vehicle::is_active, true)
                .set(VehicleInput::even_driver_id, Some(even_driver.id))
                .set(VehicleInput::odd_driver_id, Some(odd_driver.id)),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo xe");

    let vehicle = Vehicle::query()
        .filter(Vehicle::plate_number.eq("29C-55555"))
        .first_or_fail()
        .await?;
    assert_eq!(vehicle.cargo_volume, Some(Decimal::from(25).with_scale(2)));
    assert_eq!(vehicle.door_count, Some(4));
    assert_eq!(vehicle.km_limit, 3000);
    assert_eq!(
        Driver::find_or_fail(even_driver.id).await?.work_shift,
        Some(WorkShift::Even)
    );
    assert_eq!(Driver::find_or_fail(odd_driver.id).await?.vehicle_id, Some(vehicle.id));

    let other_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-66666".to_owned(),
        owner: &owner,
        ownership: VehicleOwnership::Rent,
        availability: VehicleAvailability::Off,
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &admin,
    })
    .await?;
    let _trip = create!(app::models::Trip::factory() {
        order: &order,
        vehicle: &vehicle,
    })
    .await?;

    let page = app
        .halogen()
        .index::<VehicleResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let props = serde_json::to_string(&page.page().props)?;
    assert!(props.contains("Xuất Excel"));
    page.resource::<VehicleResource>()
        .assert_table_filter_exists("status")
        .assert_table_filter_exists("type")
        .assert_table_filter_exists("place");

    let filtered = app
        .halogen()
        .filter_named("status", "on")
        .index::<VehicleResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleResource>()
        .assert_can_see_table_records([vehicle.id])
        .assert_can_not_see_table_records([other_vehicle.id]);

    let filtered = app
        .halogen()
        .filter_named("type", "company")
        .index::<VehicleResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleResource>()
        .assert_can_see_table_records([vehicle.id])
        .assert_can_not_see_table_records([other_vehicle.id]);

    let filtered = app
        .halogen()
        .filter_named("place", "NBA")
        .index::<VehicleResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<VehicleResource>()
        .assert_can_see_table_records([vehicle.id])
        .assert_can_not_see_table_records([other_vehicle.id]);

    let export_bytes = export_vehicles_xlsx(&VehicleExportFilter {
        status: Some("on".to_owned()),
        ownership: Some("company".to_owned()),
        area_code: Some("NBA".to_owned()),
    })
    .await?;
    let rows = sheet_rows(&export_bytes, "Sheet1");
    let header = row_text(rows.first().expect("header"));
    assert!(header.contains(&"Biển số".to_owned()));
    assert!(header.contains(&"Tải trọng (tấn)".to_owned()));
    assert_eq!(rows.len(), 2, "header + one filtered vehicle");
    assert!(row_text(&rows[1]).contains(&"29C-55555".to_owned()));

    let response = app
        .get("/admin/vehicles/export?status=on&ownership=company&area=NBA")
        .acting_as(&admin)
        .await;
    let response = response.assert_ok();
    assert!(
        response
            .header("content-disposition")
            .unwrap_or_default()
            .contains(".xlsx")
    );
    assert!(response.bytes().starts_with(b"PK"));

    let viewer = viewer_with(&["ViewAny:Vehicle", "View:Vehicle", "ViewAny:Customer", "View:Customer"]).await?;
    app.post(format!("/admin/customers/{}/actions/delete", customer.id))
        .json(serde_json::json!({}))
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.post(format!("/admin/vehicles/{}/actions/delete", vehicle.id))
        .json(serde_json::json!({}))
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn vehicle_document_infolist_template_and_filters(app: Application) -> laravel::Result<()> {
    let admin = admin("Phó TP Vận Tải").await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345".to_owned() }).await?;
    let document = create!(Document::factory() {
        vehicle: &vehicle,
        doc_type: DocumentType::Inspection,
        number: Some("DK-12345".to_owned()),
        issued_by: Some("Cục Đăng kiểm".to_owned()),
        expires_on: Some(date(2026, 12, 15)),
    })
    .await?;
    let registration = create!(Document::factory() {
        vehicle: &vehicle,
        doc_type: DocumentType::Registration,
        number: Some("REG-12345".to_owned()),
        expires_on: Some(date(2027, 6, 1)),
    })
    .await?;

    let page = app
        .halogen()
        .index::<DocumentResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let props = serde_json::to_string(&page.page().props)?;
    assert!(props.contains("Tải file mẫu"));
    page.resource::<DocumentResource>()
        .assert_table_filter_exists("doc_type")
        .assert_table_filter_exists("expiring_days")
        .assert_table_filter_exists("owner_type");

    let filtered = app
        .halogen()
        .filter_named("doc_type", "inspection")
        .index::<DocumentResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DocumentResource>()
        .assert_can_see_table_records([document.id])
        .assert_can_not_see_table_records([registration.id]);

    let show = app
        .halogen()
        .show::<DocumentResource>(document.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    show.resource::<DocumentResource>()
        .assert_infolist_entry_exists(EntryName::computed("owner_display"))
        .assert_infolist_entry_exists(Document::doc_type)
        .assert_infolist_entry_exists(Document::number)
        .assert_infolist_entry_exists(Document::expires_on)
        .assert_infolist_entry_exists(Document::notes);

    let response = app.get("/admin/documents/template").acting_as(&admin).await;
    let response = response.assert_ok();
    assert!(
        response
            .header("content-disposition")
            .unwrap_or_default()
            .contains("Mau-import-giay-to-xe.xlsx")
    );
    let bytes = response.bytes().to_vec();
    let rows = sheet_rows(&bytes, "Giấy tờ xe");
    assert!(rows.len() >= 2, "header and example row");
    let header = row_text(&rows[0]);
    assert!(header.contains(&"Biển số xe".to_owned()));
    assert!(header.contains(&"Loại giấy tờ".to_owned()));
    assert!(header.contains(&"Ngày hết hạn".to_owned()));

    let freight = build_import_template(ImportTemplateKind::FreightRates)?;
    assert!(header_has(&freight, "3.1 Đơn giá 1 điểm trả", "Khách hàng"));
    let routes = build_import_template(ImportTemplateKind::RouteTravelTimes)?;
    assert!(header_has(&routes, "Thời gian di chuyển TB", "Điểm đi"));
    let documents = build_import_template(ImportTemplateKind::VehicleDocuments)?;
    assert!(header_has(&documents, "Giấy tờ xe", "Số chứng nhận"));

    Ok(())
}

#[laravel::test]
async fn driver_certificate_expiry_filter_and_account_password_lock_actions(app: Application) -> laravel::Result<()> {
    let admin = admin("Phó TP Vận Tải").await?;
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let driver_user_a = create!(User::factory() { name: "Lái xe sắp hết hạn".to_owned(), is_active: true }).await?;
    let driver_a = create!(Driver::factory() { user: &driver_user_a }).await?;
    let driver_user_b = create!(User::factory() { name: "Lái xe còn hạn".to_owned(), is_active: true }).await?;
    let driver_b = create!(Driver::factory() { user: &driver_user_b }).await?;
    let driver_user_c = create!(User::factory() { name: "Lái xe hết hạn".to_owned(), is_active: true }).await?;
    let driver_c = create!(Driver::factory() { user: &driver_user_c }).await?;

    create!(Document::factory() {
        driver: &driver_a,
        vehicle_id: None::<u64>,
        doc_type: DocumentType::DrivingLicense,
        expires_on: Some(date(2026, 12, 15)),
    })
    .await?;
    create!(Document::factory() {
        driver: &driver_b,
        vehicle_id: None::<u64>,
        doc_type: DocumentType::AviationSecurity,
        expires_on: Some(date(2027, 2, 1)),
    })
    .await?;
    create!(Document::factory() {
        driver: &driver_c,
        vehicle_id: None::<u64>,
        doc_type: DocumentType::DangerousGoodsCert,
        expires_on: Some(date(2026, 11, 20)),
    })
    .await?;

    let page = app
        .halogen()
        .index::<DriverResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<DriverResource>()
        .assert_table_filter_exists("role")
        .assert_table_filter_exists("station")
        .assert_table_filter_exists("is_active")
        .assert_table_filter_exists("cert_status");

    let filtered = app
        .halogen()
        .filter_named("cert_status", "expiring_soon")
        .index::<DriverResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverResource>()
        .assert_can_see_table_records([driver_a.id])
        .assert_can_not_see_table_records([driver_b.id, driver_c.id]);

    let filtered = app
        .halogen()
        .filter_named("cert_status", "expired")
        .index::<DriverResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<DriverResource>()
        .assert_can_see_table_records([driver_c.id])
        .assert_can_not_see_table_records([driver_a.id, driver_b.id]);

    let token = auth::issue_api_token(&driver_user_a, "mobile").await?;
    app.halogen()
        .call_action::<DriverResource, ResetDriverPassword>(
            driver_a.id,
            app::admin::resources::ResetUserPasswordInput {
                new_password: "NewPass@123".to_owned(),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã đổi mật khẩu lái xe.");
    let reloaded = User::find_or_fail(driver_user_a.id).await?;
    assert!(hash::check("NewPass@123", &reloaded.password).await);
    assert!(auth::authenticate_api_token(&token).await?.is_none());

    let token = auth::issue_api_token(&reloaded, "mobile").await?;
    app.halogen()
        .call_action::<DriverResource, LockDriverAccount>(driver_a.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã khóa tài khoản lái xe.");
    assert!(!User::find_or_fail(driver_user_a.id).await?.is_active);
    assert!(auth::authenticate_api_token(&token).await?.is_none());

    app.halogen()
        .call_action::<DriverResource, UnlockDriverAccount>(driver_a.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã mở khóa tài khoản lái xe.");
    assert!(User::find_or_fail(driver_user_a.id).await?.is_active);

    let staff = create!(User::factory() {
        name: "Nhân viên cần khóa".to_owned(),
        is_active: true,
    })
    .await?;
    let staff_token = auth::issue_api_token(&staff, "mobile").await?;
    app.halogen()
        .call_action::<StaffAccountResource, ResetStaffPassword>(
            staff.id,
            app::admin::resources::ResetUserPasswordInput {
                new_password: "StaffPass@123".to_owned(),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã đổi mật khẩu tài khoản.");
    assert!(auth::authenticate_api_token(&staff_token).await?.is_none());

    let staff_token = auth::issue_api_token(&staff, "mobile").await?;
    app.halogen()
        .call_action::<StaffAccountResource, LockStaffAccount>(staff.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã khóa tài khoản.");
    assert!(!User::find_or_fail(staff.id).await?.is_active);
    assert!(auth::authenticate_api_token(&staff_token).await?.is_none());

    app.halogen()
        .call_action::<StaffAccountResource, UnlockStaffAccount>(staff.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã mở khóa tài khoản.");
    assert!(User::find_or_fail(staff.id).await?.is_active);

    let viewer = viewer_with(&["ViewAny:Driver", "View:Driver"]).await?;
    app.halogen()
        .call_action::<DriverResource, ResetDriverPassword>(
            driver_a.id,
            app::admin::resources::ResetUserPasswordInput {
                new_password: "Forbidden@123".to_owned(),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pricing_resources_filters_and_templates(app: Application) -> laravel::Result<()> {
    let admin = admin("Nhân viên thanh toán").await?;
    let customer = create!(Customer::factory() { code: "KH01", name: "Công ty KH01" }).await?;
    let origin = create!(Zone::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let destination = create!(Zone::factory() { code: "BN", name: "Bắc Ninh" }).await?;

    let by_vehicle = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin,
        destination_zone: &destination,
        cargo_type: CargoType::Gcr,
        pricing_method: PricingMethod::ByVehicle,
    })
    .await?;
    let by_weight = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin,
        destination_zone: &destination,
        cargo_type: CargoType::Dgr,
        pricing_method: PricingMethod::ByWeightRange,
    })
    .await?;

    let page = app
        .halogen()
        .index::<FreightRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<FreightRateResource>()
        .assert_table_filter_exists("customer_id")
        .assert_table_filter_exists("pricing_method")
        .assert_table_filter_exists("cargo_type")
        .assert_table_filter_exists("rate_type")
        .assert_table_filter_exists("origin_zone_id")
        .assert_table_filter_exists("destination_zone_id");

    let filtered = app
        .halogen()
        .filter_named("customer_id", customer.id)
        .filter_named("pricing_method", "by_vehicle")
        .index::<FreightRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<FreightRateResource>()
        .assert_can_see_table_records([by_vehicle.id])
        .assert_can_not_see_table_records([by_weight.id]);

    let waiting_one = create!(WaitingFeeRate::factory() {
        customer: &customer,
        stop_kind: WaitingStops::Pickup,
        waiting_mode: WaitingMode::Normal,
    })
    .await?;
    let waiting_two = create!(WaitingFeeRate::factory() {
        customer: &customer,
        stop_kind: WaitingStops::Delivery,
        waiting_mode: WaitingMode::EngineOn,
    })
    .await?;
    let page = app
        .halogen()
        .index::<WaitingFeeRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<WaitingFeeRateResource>()
        .assert_table_filter_exists("customer_id")
        .assert_table_filter_exists("surcharge_type")
        .assert_table_filter_exists("stop_kind")
        .assert_table_filter_exists("waiting_mode")
        .assert_table_filter_exists("location_id")
        .assert_table_filter_exists("zone_id");
    let filtered = app
        .halogen()
        .filter_named("waiting_mode", "engine_on")
        .index::<WaitingFeeRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<WaitingFeeRateResource>()
        .assert_can_see_table_records([waiting_two.id])
        .assert_can_not_see_table_records([waiting_one.id]);

    let fee_type = create!(FeeType::factory() {
        code: "EXTRA_DROP".to_owned(),
        name: "Phí rớt điểm".to_owned(),
        is_active: true,
    })
    .await?;
    let fee_rate = create!(FeeRate::factory() {
        fee_type: &fee_type,
        customer: &customer,
        calc_method: FeeCalcMethod::Fixed,
        auto_apply: true,
        location_match_mode: LocationMatchMode::Any,
    })
    .await?;
    let page = app
        .halogen()
        .index::<FeeTypeResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<FeeTypeResource>()
        .assert_table_filter_exists("search")
        .assert_table_filter_exists("is_active")
        .assert_table_filter_exists("has_rates");
    let filtered = app
        .halogen()
        .filter_named("has_rates", true)
        .index::<FeeTypeResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<FeeTypeResource>()
        .assert_can_see_table_records([fee_type.id]);

    let page = app
        .halogen()
        .index::<FeeRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<FeeRateResource>()
        .assert_table_filter_exists("fee_type_id")
        .assert_table_filter_exists("customer_id")
        .assert_table_filter_exists("calc_method")
        .assert_table_filter_exists("auto_apply")
        .assert_table_filter_exists("is_active")
        .assert_table_filter_exists("location_match_mode")
        .assert_table_filter_exists("pickup_location_id")
        .assert_table_filter_exists("destination_zone_id");
    let filtered = app
        .halogen()
        .filter_named("fee_type_id", fee_type.id)
        .filter_named("calc_method", "fixed")
        .index::<FeeRateResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<FeeRateResource>()
        .assert_can_see_table_records([fee_rate.id]);

    let location_a = create!(Location::factory() {
        zone: &origin,
        code: Some("A".to_owned()),
        name: "Điểm A".to_owned(),
    })
    .await?;
    let location_b = create!(Location::factory() {
        zone: &destination,
        code: Some("B".to_owned()),
        name: "Điểm B".to_owned(),
    })
    .await?;
    let route = create!(RouteTravelTime::factory() {
        from_location: &location_a,
        to_location: &location_b,
        standard_minutes: 60,
    })
    .await?;
    let reverse = create!(RouteTravelTime::factory() {
        from_location: &location_b,
        to_location: &location_a,
        standard_minutes: 75,
    })
    .await?;
    let page = app
        .halogen()
        .index::<RouteTravelTimeResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<RouteTravelTimeResource>()
        .assert_table_filter_exists("from_location_id")
        .assert_table_filter_exists("to_location_id")
        .assert_table_filter_exists("is_active");
    let filtered = app
        .halogen()
        .filter_named("from_location_id", location_a.id)
        .index::<RouteTravelTimeResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<RouteTravelTimeResource>()
        .assert_can_see_table_records([route.id])
        .assert_can_not_see_table_records([reverse.id]);

    for (path, filename, sheet, header) in [
        (
            "/admin/freight-rates/template",
            "Mau-import-bang-gia-cuoc.xlsx",
            "3.1 Đơn giá 1 điểm trả",
            "Khách hàng",
        ),
        (
            "/admin/waiting-fee-rates/template",
            "Mau-import-phi-gio-cho.xlsx",
            "Phí giờ chờ",
            "Khách hàng",
        ),
        (
            "/admin/fee-types/template",
            "Mau-import-loai-phi.xlsx",
            "Loại phí",
            "Mã",
        ),
        (
            "/admin/fee-rates/template",
            "Mau-import-don-gia-phi.xlsx",
            "Đơn giá phí khác",
            "Loại phí",
        ),
        (
            "/admin/route-travel-times/template",
            "Mau-import-dinh-muc-tuyen.xlsx",
            "Thời gian di chuyển TB",
            "Điểm đi",
        ),
    ] {
        let response = app.get(path).acting_as(&admin).await;
        let response = response.assert_ok();
        assert!(
            response
                .header("content-disposition")
                .unwrap_or_default()
                .contains(filename),
            "missing filename {filename} for {path}"
        );
        let bytes = response.bytes();
        assert!(bytes.starts_with(b"PK"));
        assert!(header_has(bytes, sheet, header), "missing header {header} for {path}");
    }

    let _ = (
        MaintenanceJobType::Repair,
        ShiftType::Full,
        db::raw!("1 = 1"),
        30.days(),
    );
    Ok(())
}
