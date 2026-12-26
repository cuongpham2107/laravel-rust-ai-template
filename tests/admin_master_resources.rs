use app::actions::roles;
use app::admin::db_errors::describe_constraint;
use app::admin::resources::{
    AreaResource, CustomerInput, CustomerResource, DocumentResource, DriverInput, DriverResource,
    ImportDocumentsAction, ImportDocumentsInput, LocationResource, StaffAccountResource, VehicleResource, ZoneResource,
};
use app::models::{
    Area, Customer, CustomerLocation, Document, DocumentType, Driver, FreightRate, GeofenceType, Location,
    LocationType, OrderType, Role, User, Vehicle, VehicleAvailability, VehicleOwner, VehicleOwnership, VehicleType,
    WorkShift, Zone,
};
use app::seeders;
use halogen::Status;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::json;

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

#[laravel::test]
async fn master_data_hierarchy_creates_area_zone_location_and_default_customer_location(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    app.halogen()
        .store::<AreaResource>(
            FormData::new()
                .set(Area::code, "NBA")
                .set(Area::name, "Nội Bài")
                .set(Area::order_type, Some(OrderType::Hhhk))
                .set(Area::sort_order, 1)
                .set(Area::is_active, true)
                .set(Area::excess_travel_as_loading, false),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo khu vực");

    let area = Area::query().filter(Area::code.eq("NBA")).first_or_fail().await?;

    app.halogen()
        .store::<ZoneResource>(
            FormData::new()
                .set(Zone::area_id, area.id)
                .set(Zone::code, "NB")
                .set(Zone::name, "NỘI BÀI")
                .set(Zone::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo vùng");

    let zone = Zone::query().filter(Zone::code.eq("NB")).first_or_fail().await?;

    app.halogen()
        .store::<LocationResource>(
            FormData::new()
                .set(Location::loc_type, LocationType::Warehouse)
                .set(Location::zone_id, Some(zone.id))
                .set(Location::code, Some("DBG".to_owned()))
                .set(Location::name, "Kho DBG")
                .set(Location::address, Some("Sóc Sơn, Hà Nội".to_owned()))
                .set(Location::statement_address, Some("Kho hàng DBG - Nội Bài".to_owned()))
                .set(Location::geofence_type, GeofenceType::Circle)
                .set(Location::geofence_radius_m, Some(200))
                .set(Location::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo địa điểm");

    let location = Location::query()
        .filter(Location::code.eq("DBG"))
        .first_or_fail()
        .await?;
    assert_eq!(location.zone_id, Some(zone.id));

    app.halogen()
        .store::<CustomerResource>(
            FormData::new()
                .set(Customer::code, "ASG")
                .set(Customer::name, "Công ty ASG")
                .set(Customer::is_active, true)
                .set(CustomerInput::default_location_id, Some(location.id)),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo khách hàng");

    let customer = Customer::query()
        .filter(Customer::code.eq("ASG"))
        .first_or_fail()
        .await?;
    let default_link = CustomerLocation::query()
        .filter(CustomerLocation::customer_id.eq(customer.id) & CustomerLocation::is_default.eq(true))
        .first_or_fail()
        .await?;
    assert_eq!(default_link.location_id, location.id);

    app.halogen()
        .index::<AreaResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<AreaResource>()
        .assert_can_see_table_records([area.id]);

    app.halogen()
        .index::<ZoneResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ZoneResource>()
        .assert_can_see_table_records([zone.id]);

    app.halogen()
        .index::<LocationResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<LocationResource>()
        .assert_can_see_table_records([location.id]);

    app.halogen()
        .index::<CustomerResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<CustomerResource>()
        .assert_can_see_table_records([customer.id]);

    Ok(())
}

#[laravel::test]
async fn location_requires_zone_unless_bdsc_and_unique_constraints_return_422(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    let existing_area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let existing_zone = create!(Zone::factory() { area: &existing_area, code: "NB", name: "NỘI BÀI" }).await?;

    app.halogen()
        .store::<LocationResource>(
            FormData::new()
                .set(Location::loc_type, LocationType::Warehouse)
                .set(Location::zone_id, None::<u64>)
                .set(Location::name, "Kho thiếu vùng")
                .set(Location::geofence_type, GeofenceType::Circle)
                .set(Location::is_active, true),
        )
        .acting_as(&admin)
        .await
        .assert_invalid(&["zone_id"]);

    app.halogen()
        .store::<LocationResource>(
            FormData::new()
                .set(Location::loc_type, LocationType::Bdsc)
                .set(Location::zone_id, None::<u64>)
                .set(Location::name, "Xưởng BDSC")
                .set(Location::geofence_type, GeofenceType::Circle)
                .set(Location::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo địa điểm");

    app.halogen()
        .store::<ZoneResource>(
            FormData::new()
                .set(Zone::area_id, existing_area.id)
                .set(Zone::code, existing_zone.code.clone())
                .set(Zone::name, "Vùng khác")
                .set(Zone::is_active, true),
        )
        .acting_as(&admin)
        .await
        .assert_invalid(&["code"]);

    assert!(describe_constraint("freight_rates_origin_zone_id_foreign").is_some());
    assert!(describe_constraint("freight_rates_dates_exclude").is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_zone_referenced_by_freight_rate_shows_friendly_error_never_500(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    let zone = create!(Zone::factory() { code: "NB", name: "NỘI BÀI" }).await?;
    create!(FreightRate::factory() { origin_zone: &zone }).await?;

    let response = app
        .halogen()
        .call_action::<ZoneResource, DeleteAction>(zone.id, ())
        .from("/admin/zones")
        .acting_as(&admin)
        .follow_redirects()
        .await;

    assert_ne!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    response.assert_halogen().assert_notified(
        Status::Danger,
        "Không thể xóa vùng vì đang được sử dụng trong bảng giá cước.",
    );

    assert!(Zone::find(zone.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn staff_without_delete_permission_gets_403_on_master_delete(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let billing_lead = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_lead, "Trưởng nhóm thanh toán").await?;

    let customer = Customer::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;

    app.post(format!("/admin/customers/{}/actions/delete", customer.id))
        .json(json!({}))
        .acting_as(&billing_lead)
        .await
        .assert_forbidden();

    app.post(format!("/admin/vehicles/{}/actions/delete", vehicle.id))
        .json(json!({}))
        .acting_as(&billing_lead)
        .await
        .assert_forbidden();

    assert!(Customer::find(customer.id).await?.is_some());
    assert!(Vehicle::find(vehicle.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn vehicle_and_drivers_manage_even_odd_shifts_and_hide_drivers_from_staff_list(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    let owner = create!(VehicleOwner::factory() { name: "ASGL", tracks_km_over: true }).await?;

    app.halogen()
        .store::<VehicleResource>(
            FormData::new()
                .set(Vehicle::plate_number, "29C-12345")
                .set(Vehicle::vehicle_type, VehicleType::BatWing)
                .set(Vehicle::owner_id, owner.id)
                .set(Vehicle::ownership, VehicleOwnership::Company)
                .set(Vehicle::availability, VehicleAvailability::Available)
                .set(Vehicle::km_limit, 3000)
                .set(Vehicle::is_active, true),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo xe");

    let vehicle = Vehicle::query()
        .filter(Vehicle::plate_number.eq("29C-12345"))
        .first_or_fail()
        .await?;

    app.halogen()
        .store::<DriverResource>(
            FormData::new()
                .set(DriverInput::name, "Nguyễn Văn Chẵn")
                .set(DriverInput::email, "driver.even@tms.local")
                .set(DriverInput::phone, Some("0911111111".to_owned()))
                .set(DriverInput::employee_code, Some("LX001".to_owned()))
                .set(DriverInput::password, Some("Driver@123".to_owned()))
                .set(DriverInput::is_active, true)
                .set(Driver::vehicle_id, Some(vehicle.id))
                .set(Driver::work_shift, Some(WorkShift::Even)),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo lái xe");

    app.halogen()
        .store::<DriverResource>(
            FormData::new()
                .set(DriverInput::name, "Nguyễn Văn Lẻ")
                .set(DriverInput::email, "driver.odd@tms.local")
                .set(DriverInput::phone, Some("0922222222".to_owned()))
                .set(DriverInput::employee_code, Some("LX002".to_owned()))
                .set(DriverInput::password, Some("Driver@123".to_owned()))
                .set(DriverInput::is_active, true)
                .set(Driver::vehicle_id, Some(vehicle.id))
                .set(Driver::work_shift, Some(WorkShift::Odd)),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo lái xe");

    app.halogen()
        .store::<DriverResource>(
            FormData::new()
                .set(DriverInput::name, "Trùng ca chẵn")
                .set(DriverInput::email, "driver.dup@tms.local")
                .set(DriverInput::phone, Some("0933333333".to_owned()))
                .set(DriverInput::employee_code, Some("LX003".to_owned()))
                .set(DriverInput::password, Some("Driver@123".to_owned()))
                .set(DriverInput::is_active, true)
                .set(Driver::vehicle_id, Some(vehicle.id))
                .set(Driver::work_shift, Some(WorkShift::Even)),
        )
        .acting_as(&admin)
        .await
        .assert_invalid(&["work_shift"]);

    let even_user = User::query()
        .filter(User::email.eq("driver.even@tms.local"))
        .first_or_fail()
        .await?;
    assert!(even_user.has_role("driver").await?);
    assert!(!even_user.can_access_admin_panel().await?);

    app.halogen()
        .index::<StaffAccountResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<StaffAccountResource>()
        .assert_can_not_see_table_records([even_user.id]);

    Ok(())
}

#[laravel::test]
async fn expiring_documents_filter_uses_vietnam_date_at_01_00_first_of_month(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let vn_morning: Timestamp = "2026-12-01T01:00:00+07:00".parse()?;
    app.travel_to(vn_morning);

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let soon_doc = create!(Document::factory() {
        vehicle: &vehicle,
        doc_type: DocumentType::Inspection,
        number: "DK-12345",
        expires_on: date(2026, 12, 15),
    })
    .await?;
    let later_doc = create!(Document::factory() {
        vehicle: &vehicle,
        doc_type: DocumentType::Registration,
        number: "DK-99999",
        expires_on: date(2027, 1, 15),
    })
    .await?;

    let page = app
        .halogen()
        .filter_named("expiring_days", "30")
        .index::<DocumentResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    page.resource::<DocumentResource>()
        .assert_can_see_table_records([soon_doc.id])
        .assert_can_not_see_table_records([later_doc.id]);

    let rows = page
        .prop("records.data")
        .and_then(|v| v.as_array())
        .expect("table rows");
    let matched = rows
        .iter()
        .find(|row| row.get("id").and_then(|id| id.as_u64()) == Some(soon_doc.id))
        .expect("soon_doc row present");
    assert_eq!(matched.get("days_remaining").and_then(|v| v.as_str()), Some("14 ngày"));

    app.halogen()
        .store::<DocumentResource>(
            FormData::new()
                .set(Document::vehicle_id, Some(vehicle.id))
                .set(Document::driver_id, None::<u64>)
                .set(Document::doc_type, DocumentType::DrivingLicense),
        )
        .acting_as(&admin)
        .await
        .assert_invalid(&["doc_type"]);

    Ok(())
}

#[laravel::test]
async fn document_import_action_enforces_authorization(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let viewer = create!(User::factory() { is_active: true }).await?;
    assign_role(&viewer, "Nhân viên điều phối").await?;

    app.halogen()
        .call_resource_action::<DocumentResource, ImportDocumentsAction>(ImportDocumentsInput { file: None })
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn document_import_excel_action_imports_valid_rows(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&admin, "Phó TP Vận Tải").await?;

    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let bytes = app::testing::xlsx(
        "Giấy tờ xe",
        &[
            &["Biển số xe", "Loại giấy tờ", "Số giấy tờ", "Ngày hết hạn", "Ghi chú"],
            &["29C-12345", "Đăng kiểm", "DK-12345", "15/12/2026", "Nhập từ Excel"],
        ],
    );

    let upload = app
        .post(format!(
            "/admin/uploads?resource=documents&action={}&field=file",
            <ImportDocumentsAction as halogen::action::ActionName>::NAME
        ))
        .acting_as(&admin)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(bytes, "documents.xlsx"),
        )
        .await;
    let token = upload.assert_upload_token();

    app.halogen()
        .call_resource_action::<DocumentResource, ImportDocumentsAction>(ImportDocumentsInput { file: Some(token) })
        .acting_as(&admin)
        .with_cookies_from(&upload)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Nhập giấy tờ xe: 1 dòng thành công");

    let document = Document::query()
        .filter(Document::vehicle_id.eq(vehicle.id) & Document::doc_type.eq(DocumentType::Inspection))
        .first_or_fail()
        .await?;
    assert_eq!(document.number.as_deref(), Some("DK-12345"));
    assert_eq!(document.expires_on, Some(date(2026, 12, 15)));

    Ok(())
}
