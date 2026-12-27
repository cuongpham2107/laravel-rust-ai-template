use std::io::Cursor;

use app::actions::roles;
use app::models::{
    Driver, DriverShift, Order, Role, Trip, TripLeg, TripStatus, User, Vehicle, VehicleKmCycle, VehicleOwner,
};
use app::seeders;
use app::testing::xlsx;
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

fn sheet_text(cell: &Data) -> String {
    match cell {
        Data::String(value) => value.clone(),
        other => other.to_string(),
    }
}

async fn create_accountant() -> laravel::Result<User> {
    let accountant = create!(User::factory() { is_active: true }).await?;
    assign_role(&accountant, "Trưởng nhóm thanh toán").await?;
    Ok(accountant)
}

#[laravel::test]
async fn driver_timesheet_shows_x_and_short_marker_and_export_matches(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let accountant = create_accountant().await?;
    let driver_user = create!(User::factory() {
        name: "Nguyễn Văn A",
        employee_code: Some("NV010"),
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;

    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-21T08:00:00+07:00"),
        ended_at: at("2026-10-21T16:00:00+07:00"),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-21T20:00:00+07:00"),
        ended_at: at("2026-10-22T05:00:00+07:00"),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-22T09:00:00+07:00"),
        ended_at: at("2026-10-22T10:00:00+07:00"),
    })
    .await?;

    let response = app
        .get("/admin/driver-timesheet-reports?year=2026&month=10")
        .acting_as(&accountant)
        .await;
    let page = response.assert_ok().assert_inertia();
    page.component("Admin/DriverTimesheetReport").has("rows");
    let props = page.page().props.clone();
    let rows = props["rows"].as_array().expect("rows array");
    let row = rows
        .iter()
        .find(|row| row["driver_name"] == "Nguyễn Văn A")
        .expect("driver row");
    let days = row["days"].as_array().expect("days array");
    let symbol = |day: i64| {
        days.iter()
            .find(|cell| cell["day"] == day)
            .map(|cell| cell["symbol"].as_str().unwrap_or_default().to_owned())
            .expect("day cell")
    };
    assert_eq!(symbol(21), "X");
    assert_eq!(symbol(22), "!");

    assert!(props["raw_shifts"].as_array().is_some_and(|logs| !logs.is_empty()));
    let totals = props["daily_totals"].as_array().expect("daily totals array");
    let day_21 = totals.iter().find(|total| total["day"] == 21).expect("day 21 totals");
    assert_eq!(day_21["full"], 1);
    assert_eq!(day_21["day_total"], 1);
    assert_eq!(day_21["night_total"], 1);

    let export = app
        .get("/admin/driver-timesheet-reports/export?year=2026&month=10")
        .acting_as(&accountant)
        .await;
    export.assert_ok().assert_download("bang-cong-2026-10.xlsx");
    let bytes = export.bytes();
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes.to_vec())).expect("valid xlsx");
    let logs_range = workbook
        .worksheet_range("Dữ liệu chấm vào-ra")
        .expect("sheet Dữ liệu chấm vào-ra");
    let log_rows: Vec<Vec<Data>> = logs_range.rows().map(<[Data]>::to_vec).collect();
    assert_eq!(sheet_text(&log_rows[0][0]), "Mã NV");
    assert!(log_rows.len() >= 4);

    let range = workbook.worksheet_range("BangCong").expect("sheet BangCong");
    let rows: Vec<Vec<Data>> = range.rows().map(<[Data]>::to_vec).collect();
    let header = &rows[0];
    let day_col = |day: i64| {
        header
            .iter()
            .position(|cell| sheet_text(cell) == day.to_string())
            .expect("day column")
    };
    let driver_row = rows
        .iter()
        .find(|row| row.iter().any(|cell| sheet_text(cell) == "Nguyễn Văn A"))
        .expect("driver row in export");
    assert_eq!(sheet_text(&driver_row[day_col(21)]), "X");
    assert_eq!(sheet_text(&driver_row[day_col(22)]), "!");
    let labels: Vec<String> = rows.iter().map(|row| sheet_text(&row[0])).collect();
    for label in [
        "Tổng X",
        "Tổng X/2",
        "Tổng Y/2",
        "Tổng làm ca ngày (X + X/2)",
        "Tổng làm ca đêm (X + Y/2)",
    ] {
        assert!(labels.iter().any(|value| value == label), "missing total row {label}");
    }

    Ok(())
}

#[laravel::test]
async fn driver_monthly_km_and_duty_reports_load_with_export(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let accountant = create_accountant().await?;
    let driver_user = create!(User::factory() { name: "Trần Văn B" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let trip = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        started_at: at("2026-10-15T08:00:00+07:00"),
        completed_at: at("2026-10-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        start_km: Decimal::from(1_000),
        end_km: Decimal::from(1_080),
        loaded_km: Decimal::from(60),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-15T08:00:00+07:00"),
        ended_at: at("2026-10-15T16:00:00+07:00"),
    })
    .await?;

    app.get("/admin/driver-monthly-km-reports?year=2026&month=10")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/DriverMonthlyKmReport")
        .has("rows")
        .equals("rows.0.driver_name", "Trần Văn B")
        .equals("rows.0.total_km", 80.0);

    app.get("/admin/driver-monthly-km-reports/export?year=2026&month=10")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_download("km-lai-xe-2026-10.xlsx");

    app.get("/admin/driver-duty-reports?year=2026&month=10")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/DriverDutyReport")
        .has("rows")
        .equals("rows.0.driver_name", "Trần Văn B");

    Ok(())
}

#[laravel::test]
async fn driver_monthly_km_filters_by_plate_paginates_and_queues_large_export(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let accountant = create_accountant().await?;
    let disk = laravel::storage::fake("local")?;
    let driver_user = create!(User::factory() { name: "Trần Văn B" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let first_vehicle = create!(Vehicle::factory() { plate_number: "29H-12345" }).await?;
    let other_vehicle = create!(Vehicle::factory() { plate_number: "29H-99999" }).await?;

    for (index, vehicle) in [&first_vehicle, &first_vehicle, &other_vehicle].into_iter().enumerate() {
        let trip = create!(Trip::factory().empty_run() {
            trip_code: format!("KM-PAGE-{index}"),
            vehicle: vehicle,
            driver: &driver,
            status: TripStatus::Completed,
            started_at: at("2026-10-15T08:00:00+07:00"),
            completed_at: at("2026-10-15T10:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: &driver,
            start_km: Decimal::from(1_000),
            end_km: Decimal::from(1_040 + index as i64),
            loaded_km: Decimal::from(40 + index as i64),
        })
        .await?;
    }

    let page_response = app
        .get("/admin/driver-monthly-km-reports?year=2026&month=10&plate=29H-123.45&page=1&per_page=1")
        .acting_as(&accountant)
        .await;
    let page = page_response.assert_ok().assert_inertia();
    page.component("Admin/DriverMonthlyKmReport")
        .equals("plate", "29H-123.45")
        .equals("page", 1)
        .equals("perPage", 1)
        .equals("totalTrips", 2)
        .equals("lastPage", 2);
    let props = page.page().props.clone();
    let trips = props["trips"].as_array().expect("trips array");
    assert_eq!(trips.len(), 1);
    assert_eq!(trips[0]["plate_number"], "29H-12345");
    let rows = props["rows"].as_array().expect("rows array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["trip_count"], 2);
    assert_eq!(rows[0]["total_km"], 81.0);

    let second_page = app
        .get("/admin/driver-monthly-km-reports?year=2026&month=10&plate=29H-12345&page=2&per_page=1")
        .acting_as(&accountant)
        .await;
    let second_page = second_page.assert_ok().assert_inertia();
    let second_props = second_page.page().props.clone();
    let second_trips = second_props["trips"].as_array().expect("trips array");
    assert_eq!(second_trips.len(), 1);
    assert_eq!(second_trips[0]["trip_code"], "KM-PAGE-1");

    let queued = app
        .get("/admin/driver-monthly-km-reports/export?year=2026&month=10&plate=29H-12345&background=1")
        .acting_as(&accountant)
        .await;
    queued.assert_ok();
    let body = queued.json();
    let export_id = body["export_id"].as_str().expect("export_id").to_owned();
    let status_url = body["status_url"].as_str().expect("status_url").to_owned();
    disk.assert_exists(&format!("exports/trip-excel/{export_id}.xlsx"))
        .await;

    let status = app.get(&status_url).acting_as(&accountant).await;
    status.assert_ok().assert_json_path("status", "completed");
    let download_url = status.json()["download_url"]
        .as_str()
        .expect("signed download url")
        .to_owned();
    assert!(download_url.contains(&export_id));

    let download = app
        .get(format!("/admin/driver-monthly-km-reports/export/{export_id}/download"))
        .acting_as(&accountant)
        .await;
    download.assert_ok().assert_download("km-lai-xe-2026-10.xlsx");
    let bytes = download.bytes();
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes.to_vec())).expect("valid xlsx");
    let statement = workbook.worksheet_range("2. Bảng kê chuyến").expect("statement sheet");
    let rows: Vec<Vec<Data>> = statement.rows().map(<[Data]>::to_vec).collect();
    assert_eq!(sheet_text(&rows[0][3]), "Biển số");
    assert_eq!(rows.len(), 4, "header + 2 matching trips + total row");
    assert!(rows[1..3].iter().all(|row| sheet_text(&row[3]) == "29H-12345"));

    Ok(())
}

#[laravel::test]
async fn vehicle_km_report_counts_cancelled_trips_and_audits_km(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let accountant = create_accountant().await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-555.55",
    })
    .await?;
    let order = Order::factory().create().await?;
    let cancelled = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Cancelled,
        started_at: at("2026-10-10T08:00:00+07:00"),
        cancelled_at: at("2026-10-10T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &cancelled,
        start_km: Decimal::from(1_000),
        end_km: Decimal::from(1_050),
        loaded_km: Decimal::from(20),
    })
    .await?;

    let spaced = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-10-12T08:00:00+07:00"),
        completed_at: at("2026-10-12T12:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &spaced,
        start_km: Decimal::from(2_000),
        end_km: Decimal::from(2_250),
        loaded_km: Decimal::from(250),
    })
    .await?;

    app.get("/admin/vehicle-km-reports?year=2026&month=10&tab=km")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/VehicleKmReport")
        .equals("rows.0.plate_number", "29C-555.55")
        .equals("rows.0.total_km", 300.0);

    app.get("/admin/vehicle-km-reports?year=2026&month=10&tab=audit&search=29C-555")
        .acting_as(&accountant)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/VehicleKmReport")
        .has("findings")
        .equals("findings.0.plate_number", "29C-555.55")
        .equals("findings.0.kind", "Quãng đường chuyến cảnh báo");

    Ok(())
}

#[laravel::test]
async fn vehicle_km_cycle_import_updates_previous_cycle_over_fee(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let accountant = create_accountant().await?;
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-12345",
        owner: &owner,
        km_limit: 3_000_i32,
    })
    .await?;
    let nov_start = at("2026-10-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: nov_start,
        start_km: dec("100000"),
        tracks_km_over: true,
        km_limit: 3_000_i32,
        over_fee_per_km: dec("10000"),
    })
    .await?;

    let workbook = xlsx("KmDauKy", &[&["Biển số xe", "Km đầu kỳ"], &["29C-12345", "103400"]]);
    app.post("/admin/vehicle-km-cycle-reports/import")
        .acting_as(&accountant)
        .attach("file", Attachment::from_data(workbook, "km.xlsx"))
        .form([("year", "2026"), ("month", "12")])
        .await
        .assert_redirect_to("/admin/vehicle-km-cycle-reports?year=2026&month=12");

    let nov_cycle = VehicleKmCycle::query()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id) & VehicleKmCycle::cycle_start.eq(nov_start))
        .first_or_fail()
        .await?;
    assert_eq!(nov_cycle.over_km, dec("400"));
    assert_eq!(nov_cycle.over_fee, dec("4000000"));

    let response = app
        .get("/admin/vehicle-km-cycle-reports?year=2026&month=10")
        .acting_as(&accountant)
        .await;
    let page = response.assert_ok().assert_inertia();
    page.component("Admin/VehicleKmCycleReport").has("rows");
    let rows = page.page().props["rows"].as_array().expect("rows array");
    let row = rows
        .iter()
        .find(|row| row["plate_number"] == "29C-12345" && row["over_km"] == 400.0)
        .expect("previous cycle row");
    assert_eq!(row["over_fee"], 4_000_000.0);

    Ok(())
}

#[laravel::test]
async fn activity_log_resource_searches_by_order_plate_and_denies_billing_staff(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;
    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;

    for path in [
        "/admin/activity-log",
        "/admin/driver-duty-reports",
        "/admin/driver-monthly-km-reports",
        "/admin/driver-timesheet-reports",
        "/admin/vehicle-km-reports",
        "/admin/vehicle-km-cycle-reports",
    ] {
        app.get(path).acting_as(&billing_staff).await.assert_forbidden();
    }

    app.get("/admin/activity-log")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();

    app::services::activity_log::record(app::services::activity_log::ActivityEntry {
        actor_id: Some(super_admin.id),
        subject_type: "order".to_owned(),
        subject_id: 42,
        event: "updated".to_owned(),
        description: "Cập nhật đơn hàng".to_owned(),
        properties: serde_json::json!({ "order_code": "ASG-100" }),
    })
    .await?;

    let page = app
        .get("/admin/activity-log?search=ASG-100")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    page.resource::<app::admin::resources::ActivityLogResource>()
        .assert_can_see_table_records([app::models::ActivityLog::query().first_or_fail().await?.id]);

    Ok(())
}
