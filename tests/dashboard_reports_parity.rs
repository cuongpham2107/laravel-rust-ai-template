use app::actions::km_cycles::update_cycle_limit;
use app::actions::roles;
use app::admin::widgets::{
    BillingOverviewStatsWidget, CargoVolumeChartWidget, DispatchAlertWidget, DocumentExpiryAlertWidget,
    ExternalRevenueChartWidget, ExternalVehicleChartWidget, KmTrendChartWidget, OperationalStatsWidget,
    OperationsKpiTrendChartWidget, OrderAreaChartWidget, OrderTypeChartWidget, TopCustomerBillingWidget,
    TripTrendChartWidget, VehicleKmOverChartWidget, VehicleKmOverCostTrendChartWidget, VehicleStatusChartWidget,
    WorkHoursTrendChartWidget,
};
use app::models::{
    CheckpointType, Driver, DriverShift, Role, ShiftType, Trip, TripCharge, TripCheckpoint, TripKmReport, TripLeg,
    TripStatus, User, Vehicle, VehicleKmCycle, VehicleOwner, VehiclePosition,
};
use app::seeders;
use app::testing::on_own_database;
use halogen::testing::prelude::*;
use laravel::model::create;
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

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

async fn super_admin() -> laravel::Result<User> {
    let user = create!(User::factory() { is_active: true }).await?;
    assign_role(&user, "super_admin").await?;
    Ok(user)
}

fn stat_value(stats: &Value, label: &str) -> Value {
    stats["stats"]
        .as_array()
        .expect("stats array")
        .iter()
        .find(|stat| stat["label"] == label)
        .unwrap_or_else(|| panic!("missing stat {label}"))["value"]
        .clone()
}

#[laravel::test]
async fn dashboard_filter_switches_between_this_month_and_last_month_at_one_am_vietnam(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let vehicle = Vehicle::factory().create().await?;
    let december_trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-01T00:00:00+07:00"),
        completed_at: at("2026-12-01T00:30:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &december_trip,
        start_km: Decimal::from(1_000),
        end_km: Decimal::from(1_050),
        loaded_km: Decimal::from(50),
    })
    .await?;
    for index in 1..=10 {
        let trip = create!(Trip::factory().empty_run() {
            vehicle: &vehicle,
            status: TripStatus::Completed,
            started_at: at("2026-11-15T08:00:00+07:00"),
            completed_at: at("2026-11-15T10:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            start_km: Decimal::from(2_000 + index * 10),
            end_km: Decimal::from(2_010 + index * 10),
            loaded_km: Decimal::from(10),
        })
        .await?;
    }

    let this_month_page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let this_month = serde_json::to_value(this_month_page.widget_data::<OperationalStatsWidget>().await)?;
    assert_eq!(stat_value(&this_month, "Chuyến tháng này"), json!(1));
    assert_eq!(stat_value(&this_month, "Km tháng này"), json!(50.0));

    let last_month_page = app
        .get("/admin?filters%5Bpreset%5D=last_month")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    let last_month = serde_json::to_value(last_month_page.widget_data::<OperationalStatsWidget>().await)?;
    assert_eq!(stat_value(&last_month, "Chuyến tháng này"), json!(10));
    assert_eq!(stat_value(&last_month, "Km tháng này"), json!(100.0));

    Ok(())
}

#[laravel::test]
async fn dashboard_shows_all_17_widgets_and_hides_all_four_billing_widgets_from_dispatcher(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    for _ in [
        page.assert_widget_visible::<OperationalStatsWidget>(),
        page.assert_widget_visible::<DocumentExpiryAlertWidget>(),
        page.assert_widget_visible::<DispatchAlertWidget>(),
        page.assert_widget_visible::<TripTrendChartWidget>(),
        page.assert_widget_visible::<VehicleStatusChartWidget>(),
        page.assert_widget_visible::<OrderAreaChartWidget>(),
        page.assert_widget_visible::<OrderTypeChartWidget>(),
        page.assert_widget_visible::<KmTrendChartWidget>(),
        page.assert_widget_visible::<WorkHoursTrendChartWidget>(),
        page.assert_widget_visible::<ExternalVehicleChartWidget>(),
        page.assert_widget_visible::<CargoVolumeChartWidget>(),
        page.assert_widget_visible::<VehicleKmOverChartWidget>(),
        page.assert_widget_visible::<OperationsKpiTrendChartWidget>(),
        page.assert_widget_visible::<BillingOverviewStatsWidget>(),
        page.assert_widget_visible::<ExternalRevenueChartWidget>(),
        page.assert_widget_visible::<VehicleKmOverCostTrendChartWidget>(),
        page.assert_widget_visible::<TopCustomerBillingWidget>(),
    ] {}

    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatcher, "Nhân viên điều phối").await?;
    let dispatcher_page = app
        .get("/admin")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_halogen();
    dispatcher_page.assert_widget_visible::<OperationalStatsWidget>();
    dispatcher_page.assert_widget_hidden::<BillingOverviewStatsWidget>();
    dispatcher_page.assert_widget_hidden::<ExternalRevenueChartWidget>();
    dispatcher_page.assert_widget_hidden::<VehicleKmOverCostTrendChartWidget>();
    dispatcher_page.assert_widget_hidden::<TopCustomerBillingWidget>();

    let props = serde_json::to_string(&dispatcher_page.page().props)?;
    for forbidden in [
        "widget:billing-overview-stats-widget",
        "widget:external-revenue-chart-widget",
        "widget:vehicle-km-over-cost-trend-chart-widget",
        "widget:top-customer-billing-widget",
        "Doanh thu vận chuyển",
        "Doanh thu theo ngày",
        "Tiền vượt KM theo tháng",
        "Khách hàng doanh thu cao nhất",
    ] {
        assert!(!props.contains(forbidden), "leaked billing widget data: {forbidden}");
    }

    Ok(())
}

#[laravel::test]
async fn driver_monthly_km_report_returns_trips_and_trip_timeline_modal_data(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    let driver_user = create!(User::factory() { name: "Trần Văn B" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-777.77" }).await?;
    let trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-15T08:00:00+07:00"),
        completed_at: at("2026-10-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        start_km: dec("1000"),
        end_km: dec("1080"),
        loaded_km: Decimal::from(60),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-10-15T08:00:00+07:00"),
        km_reading: Some(dec("1000")),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::End,
        occurred_at: at("2026-10-15T10:00:00+07:00"),
        km_reading: Some(dec("1080")),
    })
    .await?;

    let page_response = app
        .get("/admin/driver-monthly-km-reports?year=2026&month=10")
        .acting_as(&admin)
        .await;
    let page = page_response.assert_ok().assert_inertia();
    page.component("Admin/DriverMonthlyKmReport")
        .equals("trips.0.trip_code", trip.trip_code.clone())
        .equals("trips.0.plate_number", "29C-777.77")
        .equals("trips.0.total_km", 80.0);

    app.get(format!("/admin/driver-monthly-km-reports/trips/{}/timeline", trip.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("trip_code", trip.trip_code.clone())
        .assert_json_path("plate_number", "29C-777.77")
        .assert_json_path("total_km", 80.0)
        .assert_json_path("checkpoints.0.label", "Bắt đầu")
        .assert_json_path("checkpoints.0.km_reading", 1000.0)
        .assert_json_path("checkpoints.1.label", "Kết thúc");

    Ok(())
}

#[laravel::test]
async fn edit_km_limit_action_updates_limit_and_recalculates_over_fee(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-888.88",
        owner: &owner,
        km_limit: 4_000_i32,
    })
    .await?;
    let cycle_start = at("2026-11-23T12:00:00+07:00");
    let cycle = create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_start,
        cycle_end: Some(at("2026-12-23T12:00:00+07:00")),
        start_km: dec("100000"),
        end_km: Some(dec("105000")),
        km_run: Some(dec("5000")),
        tracks_km_over: true,
        km_limit: 4_000_i32,
        over_km: dec("1000"),
        over_fee_per_km: dec("10000"),
        over_fee: dec("10000000"),
    })
    .await?;

    app.post(format!("/admin/vehicle-km-cycle-reports/{}/limit", cycle.id))
        .acting_as(&admin)
        .form([("km_limit", "4500")])
        .await
        .assert_redirect_to("/admin/vehicle-km-cycle-reports?year=2026&month=11");

    let updated = VehicleKmCycle::query().find_or_fail(cycle.id).await?;
    assert_eq!(updated.km_limit, 4_500);
    assert_eq!(updated.over_fee_per_km, dec("10000"));
    assert_eq!(updated.over_km, dec("500"));
    assert_eq!(updated.over_fee, dec("5000000"));

    Ok(())
}

#[laravel::test]
async fn update_cycle_limit_directly_updates_running_cycle_and_vehicle_limit(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-11-25T09:00:00+07:00"));
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let vehicle = create!(Vehicle::factory() {
        owner: &owner,
        km_limit: 4_000_i32,
    })
    .await?;
    let cycle_start = at("2026-11-23T12:00:00+07:00");
    let cycle = create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_start,
        start_km: dec("100000"),
        km_run: Some(dec("5000")),
        tracks_km_over: true,
        km_limit: 4_000_i32,
        over_km: dec("1000"),
        over_fee_per_km: dec("10000"),
        over_fee: dec("10000000"),
    })
    .await?;

    let updated = update_cycle_limit(cycle.id, dec("4500"), dec("12000"), &admin).await?;
    assert_eq!(updated.km_limit, 4_500);
    assert_eq!(updated.over_km, dec("500"));
    assert_eq!(updated.over_fee, dec("6000000"));

    let refreshed_vehicle = Vehicle::query().find_or_fail(vehicle.id).await?;
    assert_eq!(refreshed_vehicle.km_limit, 4_500);

    Ok(())
}

#[laravel::test]
async fn two_cycle_limit_updates_at_once_leave_consistent_over_fee(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        seeders::roles().await?;
        let admin = super_admin().await?;
        let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
        let vehicle = create!(Vehicle::factory() {
            owner: &owner,
            km_limit: 4_000_i32,
        })
        .await?;
        let cycle = create!(VehicleKmCycle::factory() {
            vehicle: &vehicle,
            cycle_start: at("2026-11-23T12:00:00+07:00"),
            start_km: dec("100000"),
            km_run: Some(dec("5000")),
            tracks_km_over: true,
            km_limit: 4_000_i32,
            over_km: dec("1000"),
            over_fee_per_km: dec("10000"),
            over_fee: dec("10000000"),
        })
        .await?;

        let (first, second) = tokio::join!(
            update_cycle_limit(cycle.id, dec("4500"), dec("10000"), &admin),
            update_cycle_limit(cycle.id, dec("4600"), dec("10000"), &admin),
        );
        first?;
        second?;

        let fresh = VehicleKmCycle::query().find_or_fail(cycle.id).await?;
        assert!(
            (fresh.km_limit == 4_500 && fresh.over_km == dec("500") && fresh.over_fee == dec("5000000"))
                || (fresh.km_limit == 4_600 && fresh.over_km == dec("400") && fresh.over_fee == dec("4000000")),
            "inconsistent cycle after concurrent updates: limit={}, over_km={}, over_fee={}",
            fresh.km_limit,
            fresh.over_km,
            fresh.over_fee
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn driver_duty_report_includes_summary_widget_metrics(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    let driver_user = create!(User::factory() { name: "Lái xe tóm tắt" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let shift = create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-10-15T08:00:00+07:00"),
        ended_at: Some(at("2026-10-15T16:00:00+07:00")),
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-10-15T08:30:00+07:00"),
        completed_at: at("2026-10-15T10:30:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        shift_id: shift.id,
        start_km: Some(dec("1000")),
        end_km: Some(dec("1080")),
        loaded_km: Decimal::from(60),
        started_at: Some(at("2026-10-15T08:30:00+07:00")),
        ended_at: Some(at("2026-10-15T10:30:00+07:00")),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip,
        waiting_minutes: 90_i32,
    })
    .await?;
    create!(TripKmReport::factory() {
        trip: &trip,
        driver: &driver,
    })
    .await?;

    app.get("/admin/driver-duty-reports?year=2026&month=10")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/DriverDutyReport")
        .equals("summary.total_shifts", 1)
        .equals("summary.total_credit_x", 0.5)
        .equals("summary.total_work_hours", 8.0)
        .equals("summary.total_wait_hours", 1.5)
        .equals("summary.total_km_reports", 1);

    Ok(())
}

#[laravel::test]
async fn google_map_stats_overview_counts_moving_stale_gps_and_active_trips(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatcher, "Nhân viên điều phối").await?;

    let moving_vehicle = create!(Vehicle::factory() { plate_number: "29C-11111" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &moving_vehicle,
        lat: Decimal::from(21),
        lng: Decimal::from(105),
        recorded_at: at("2026-12-26T09:58:00+07:00"),
    })
    .await?;
    create!(Trip::factory().empty_run() {
        vehicle: &moving_vehicle,
        status: TripStatus::Started,
        started_at: at("2026-12-26T09:30:00+07:00"),
    })
    .await?;

    let stale_vehicle = create!(Vehicle::factory() { plate_number: "29C-22222" }).await?;
    create!(VehiclePosition::factory() {
        vehicle: &stale_vehicle,
        lat: Decimal::from(20),
        lng: Decimal::from(106),
        recorded_at: at("2026-12-26T09:35:00+07:00"),
    })
    .await?;

    app.get("/admin/google-map-tracking")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/GoogleMapTracking")
        .equals("stats.moving_vehicles", 1)
        .equals("stats.stopped_vehicles", 1)
        .equals("stats.stale_gps_vehicles", 1)
        .equals("stats.active_trips", 1);

    Ok(())
}

#[laravel::test]
async fn report_actions_and_live_map_return_403_without_permission(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    app.travel_to(at("2026-12-26T10:00:00+07:00"));
    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;

    let vehicle = Vehicle::factory().create().await?;
    let trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-15T08:00:00+07:00"),
        completed_at: at("2026-12-15T10:00:00+07:00"),
    })
    .await?;
    let cycle = create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        tracks_km_over: true,
        km_limit: 4_000_i32,
        km_run: Some(dec("5000")),
    })
    .await?;

    app.get("/admin/driver-monthly-km-reports?year=2026&month=12")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();
    app.get(format!("/admin/driver-monthly-km-reports/trips/{}/timeline", trip.id))
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();
    app.post(format!("/admin/vehicle-km-cycle-reports/{}/limit", cycle.id))
        .acting_as(&billing_staff)
        .form([("km_limit", "4500")])
        .await
        .assert_forbidden();
    let workbook = app::testing::xlsx("KmDauKy", &[&["Biển số xe", "Km đầu kỳ"]]);
    app.post("/admin/vehicle-km-cycle-reports/import")
        .acting_as(&billing_staff)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(workbook, "km.xlsx"),
        )
        .form([("year", "2026"), ("month", "12")])
        .await
        .assert_forbidden();
    app.get("/admin/google-map-tracking")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();

    Ok(())
}
