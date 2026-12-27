use app::actions::km_cycles::update_cycle_limit;
use app::actions::roles;
use app::admin::widgets::{
    BillingOverviewStatsWidget, CargoVolumeChartWidget, DispatchAlertWidget, DocumentExpiryAlertWidget,
    ExternalMonthlyRevenueChartWidget, ExternalRevenueChartWidget, ExternalVehicleChartWidget, KmTrendChartWidget,
    OperationalStatsWidget, OperationsKpiTrendChartWidget, OrderAreaChartWidget, OrderTypeChartWidget,
    TopCustomerBillingWidget, TripTrendChartWidget, VehicleKmOverChartWidget, VehicleKmOverCostTrendChartWidget,
    VehicleStatusChartWidget, WorkHoursTrendChartWidget,
};
use app::models::{
    Area, CheckpointType, Customer, Driver, DriverShift, Order, OrderType, Role, ShiftType, Trip, TripCharge,
    TripCheckpoint, TripKmReport, TripLeg, TripStatus, User, Vehicle, VehicleAvailability, VehicleKmCycle,
    VehicleOwner, VehicleOwnership, VehiclePosition,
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
async fn dashboard_shows_all_18_widgets_and_hides_all_five_billing_widgets_from_dispatcher(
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
        page.assert_widget_visible::<ExternalMonthlyRevenueChartWidget>(),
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
    dispatcher_page.assert_widget_hidden::<ExternalMonthlyRevenueChartWidget>();
    dispatcher_page.assert_widget_hidden::<VehicleKmOverCostTrendChartWidget>();
    dispatcher_page.assert_widget_hidden::<TopCustomerBillingWidget>();

    let props = serde_json::to_string(&dispatcher_page.page().props)?;
    for forbidden in [
        "widget:billing-overview-stats-widget",
        "widget:external-revenue-chart-widget",
        "widget:external-monthly-revenue-chart-widget",
        "widget:vehicle-km-over-cost-trend-chart-widget",
        "widget:top-customer-billing-widget",
        "Doanh thu vận chuyển",
        "Doanh thu theo ngày",
        "So sánh cước Hàng ngoài theo tháng",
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
        .get("/admin/driver-monthly-km-report?year=2026&month=10")
        .acting_as(&admin)
        .await;
    let page = page_response.assert_ok().assert_halogen();
    page.schema_page::<app::admin::pages::driver_monthly_km::DriverMonthlyKmReport>();
    let rows = page.page().props["table"]["records"]["data"]
        .as_array()
        .cloned()
        .expect("table rows");
    let row = rows
        .iter()
        .find(|row| row["driver_name"] == "Trần Văn B")
        .expect("driver monthly row");
    assert_eq!(row["total_km"], 80.0);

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
    app.travel_to(at("2026-10-20T10:00:00+07:00"));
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

    let page = app
        .get("/admin/driver-duty-report?year=2026&month=10")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    page.schema_page::<app::admin::pages::driver_duty::DriverDutyReport>();
    let summary = serde_json::to_value(page.widget_data::<app::admin::widgets::DriverDutySummaryWidget>().await)?;
    assert_eq!(stat_value(&summary, "Tổng ca"), json!(1));
    assert_eq!(stat_value(&summary, "Tổng công X"), json!(0.5));
    assert_eq!(stat_value(&summary, "Tổng giờ làm"), json!("8.0 giờ"));
    assert_eq!(stat_value(&summary, "Tổng giờ chờ kho"), json!("1.5 giờ"));
    assert_eq!(stat_value(&summary, "Tổng báo sai km"), json!(1));

    Ok(())
}

#[laravel::test]
async fn billing_widget_reads_trip_charges_total_and_revenue_charts_use_it(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-10T09:00:00+07:00"));
    let vehicle = Vehicle::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;

    for _ in 0..2 {
        let order = create!(Order::factory() {
            area: &area,
            customer: &customer,
            order_type: OrderType::External,
            chargeable_weight: Some(dec("1000")),
            planned_loading_at: Some(at("2026-12-05T08:00:00+07:00")),
        })
        .await?;
        let trip = create!(Trip::factory() {
            order: &order,
            vehicle: &vehicle,
            status: TripStatus::Completed,
            started_at: at("2026-12-05T08:00:00+07:00"),
            delivered_at: at("2026-12-05T10:00:00+07:00"),
            completed_at: at("2026-12-05T10:00:00+07:00"),
        })
        .await?;
        create!(TripCharge::factory() {
            trip: &trip,
            customer: &customer,
            base_price: Some(dec("1750000")),
            adjusted_price: Some(dec("1750000")),
            subtotal: dec("1750000"),
            total: dec("1750000"),
        })
        .await?;
    }

    let cancelled_order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::External,
        chargeable_weight: Some(dec("1000")),
        planned_loading_at: Some(at("2026-12-06T08:00:00+07:00")),
    })
    .await?;
    let cancelled_trip = create!(Trip::factory() {
        order: &cancelled_order,
        vehicle: &vehicle,
        status: TripStatus::Cancelled,
        cancelled_at: Some(at("2026-12-06T08:30:00+07:00")),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &cancelled_trip,
        customer: &customer,
        base_price: Some(dec("999000")),
        adjusted_price: Some(dec("999000")),
        subtotal: dec("999000"),
        total: dec("999000"),
    })
    .await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();

    let billing = serde_json::to_value(page.widget_data::<BillingOverviewStatsWidget>().await)?;
    assert_eq!(stat_value(&billing, "Tổng cước Hàng ngoài"), json!("3.500.000 đ"));
    assert_eq!(stat_value(&billing, "Đơn thiếu giá / tải trọng"), json!(0));
    assert_eq!(stat_value(&billing, "Chưa khoá bảng kê"), json!(2));
    assert_eq!(stat_value(&billing, "Đã khoá bảng kê"), json!(0));

    let daily = serde_json::to_value(page.widget_data::<ExternalRevenueChartWidget>().await)?;
    assert_eq!(daily["labels"], json!(["2026-12-05"]));
    assert_eq!(daily["datasets"][0]["data"], json!([3_500_000.0]));

    let monthly = serde_json::to_value(page.widget_data::<ExternalMonthlyRevenueChartWidget>().await)?;
    assert_eq!(monthly["labels"][2], json!("T12/2026"));
    assert_eq!(monthly["datasets"][0]["data"][2], json!(3_500_000.0));

    Ok(())
}

#[laravel::test]
async fn operational_stats_show_company_fleet_ready_drivers_and_today_orders(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-26T10:00:00+07:00"));

    create!(Vehicle::factory() {
        plate_number: "29C-30001",
        availability: VehicleAvailability::Available,
    })
    .await?;
    let working_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-30002",
        availability: VehicleAvailability::Available,
    })
    .await?;
    create!(Vehicle::factory() {
        plate_number: "29C-30003",
        ownership: VehicleOwnership::Rent,
    })
    .await?;

    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let active_order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::External,
    })
    .await?;
    create!(Trip::factory() {
        order: &active_order,
        vehicle: &working_vehicle,
        status: TripStatus::Started,
        started_at: at("2026-12-26T09:30:00+07:00"),
    })
    .await?;
    let done_order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::External,
    })
    .await?;
    create!(Trip::factory() {
        order: &done_order,
        vehicle: &working_vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-26T08:00:00+07:00"),
        delivered_at: at("2026-12-26T08:30:00+07:00"),
        completed_at: at("2026-12-26T09:00:00+07:00"),
    })
    .await?;

    let active_driver_user = create!(User::factory() {
        name: "Tài xế trong ca",
        phone: Some("0909123456"),
        is_active: true,
    })
    .await?;
    let active_driver = create!(Driver::factory() { user: &active_driver_user }).await?;
    create!(DriverShift::factory() {
        driver: &active_driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-12-26T08:00:00+07:00"),
    })
    .await?;
    let idle_driver_user = create!(User::factory() {
        name: "Tài xế chờ ca",
        is_active: true,
    })
    .await?;
    create!(Driver::factory() { user: &idle_driver_user }).await?;
    let inactive_driver_user = create!(User::factory() {
        name: "Tài xế nghỉ việc",
        is_active: false,
    })
    .await?;
    create!(Driver::factory() { user: &inactive_driver_user }).await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let data = serde_json::to_value(page.widget_data::<OperationalStatsWidget>().await)?;
    assert_eq!(stat_value(&data, "Xe công ty sẵn sàng"), json!("1 / 2"));
    assert_eq!(stat_value(&data, "Tài xế trong ca"), json!("1 / 2"));
    assert_eq!(stat_value(&data, "Đơn hàng đang xử lý"), json!(1));
    assert_eq!(stat_value(&data, "Hoàn thành hôm nay"), json!(1));
    assert_eq!(stat_value(&data, "Chuyến xe hôm nay"), json!(2));
    assert_eq!(stat_value(&data, "Chuyến hôm nay"), json!(2));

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
    create!(Vehicle::factory() {
        plate_number: "29C-33333",
        ownership: VehicleOwnership::Rent,
    })
    .await?;

    app.get("/admin/google-map-tracking")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/GoogleMapTracking")
        .equals("fleet_scope", "company")
        .equals("stats.moving_vehicles", 1)
        .equals("stats.stopped_vehicles", 1)
        .equals("stats.stale_gps_vehicles", 1)
        .equals("stats.active_trips", 1)
        .equals("stats.total_vehicles", 2)
        .equals("stats.running_count", 1)
        .equals("stats.available_count", 1)
        .equals("stats.maintenance_count", 0)
        .equals("stats.off_count", 0)
        .satisfies("vehicles", |vehicles: Vec<Value>| {
            vehicles.len() == 2 && vehicles.iter().all(|vehicle| vehicle["plate_number"] != "29C-33333")
        });

    app.get("/admin/google-map-tracking?ownership=all")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/GoogleMapTracking")
        .equals("fleet_scope", "all")
        .equals("stats.total_vehicles", 3);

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

#[laravel::test]
async fn operations_kpi_groups_0730_vn_trip_into_previous_shift_day_and_converts_hhhk_units(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-15T12:00:00+07:00"));

    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29K-10001",
        ownership: VehicleOwnership::Company,
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::Hhhk,
        total_weight: Some(dec("10000")),
        planned_loading_at: Some(at("2026-12-15T07:30:00+07:00")),
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-12-15T07:30:00+07:00"),
        delivered_at: at("2026-12-15T09:30:00+07:00"),
        completed_at: at("2026-12-15T09:30:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        start_km: Some(dec("1000")),
        end_km: Some(dec("1050")),
        loaded_km: Decimal::from(50),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-15T07:30:00+07:00"),
    })
    .await?;
    let delivery_stop = create!(app::models::RouteStop::factory() {
        order: &order,
        kind: app::models::StopKind::Delivery,
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-12-15T09:30:00+07:00"),
    })
    .await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let chart = serde_json::to_value(page.widget_data::<OperationsKpiTrendChartWidget>().await)?;

    assert_eq!(chart["labels"], json!(["2026-12-14"]));
    assert_eq!(chart["datasets"][0]["data"], json!([2.0]));
    assert_eq!(chart["datasets"][1]["data"], json!([0.0]));
    assert_eq!(chart["datasets"][2]["data"], json!([10.0]));
    assert_eq!(chart["datasets"][3]["data"], json!([0.0]));
    assert_eq!(chart["datasets"][4]["data"], json!([50.0]));
    assert_eq!(chart["datasets"][5]["data"], json!([0.1]));

    Ok(())
}

#[laravel::test]
async fn order_type_and_cargo_volume_trends_use_shift_days_and_hhhk_tonnes(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-15T12:00:00+07:00"));
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;

    create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::Hhhk,
        total_weight: Some(dec("10000")),
        planned_loading_at: Some(at("2026-12-15T07:30:00+07:00")),
    })
    .await?;
    create!(Order::factory() {
        area: &area,
        customer: &customer,
        order_type: OrderType::External,
        planned_loading_at: Some(at("2026-12-15T09:30:00+07:00")),
    })
    .await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let order_types = serde_json::to_value(page.widget_data::<OrderTypeChartWidget>().await)?;
    assert_eq!(order_types["labels"], json!(["2026-12-14", "2026-12-15"]));
    assert_eq!(order_types["datasets"][0]["label"], json!("HHHK"));
    assert_eq!(order_types["datasets"][0]["data"], json!([1.0, 0.0]));
    assert_eq!(order_types["datasets"][1]["label"], json!("Hàng ngoài"));
    assert_eq!(order_types["datasets"][1]["data"], json!([0.0, 1.0]));

    let cargo = serde_json::to_value(page.widget_data::<CargoVolumeChartWidget>().await)?;
    assert_eq!(cargo["labels"], json!(["2026-12-14"]));
    assert_eq!(cargo["datasets"][0]["data"], json!([10.0]));

    Ok(())
}

#[laravel::test]
async fn over_cost_trend_returns_null_for_missing_months_and_marks_open_cycle(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = super_admin().await?;
    app.travel_to(at("2026-12-25T10:00:00+07:00"));

    for (start, end, fee, tracked) in [
        (
            "2026-10-23T12:00:00+07:00",
            "2026-11-23T12:00:00+07:00",
            "5000000",
            true,
        ),
        (
            "2026-10-23T12:00:00+07:00",
            "2026-11-23T12:00:00+07:00",
            "2000000",
            true,
        ),
        (
            "2026-10-23T12:00:00+07:00",
            "2026-11-23T12:00:00+07:00",
            "9000000",
            false,
        ),
        ("2026-11-23T12:00:00+07:00", "2026-12-23T12:00:00+07:00", "0", true),
        ("2026-12-23T12:00:00+07:00", "2027-01-23T12:00:00+07:00", "300000", true),
    ] {
        create!(VehicleKmCycle::factory() {
            cycle_start: at(start),
            cycle_end: Some(at(end)),
            tracks_km_over: tracked,
            over_fee: dec(fee),
        })
        .await?;
    }

    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let chart = serde_json::to_value(page.widget_data::<VehicleKmOverCostTrendChartWidget>().await)?;

    assert_eq!(
        chart["labels"],
        json!([
            "T08/2026",
            "T09/2026",
            "T10/2026",
            "T11/2026",
            "T12/2026",
            "T01/2027 (tạm tính)"
        ])
    );
    assert_eq!(
        chart["datasets"][0]["data"],
        json!([null, null, null, 7_000_000.0, 0.0, 300_000.0])
    );

    Ok(())
}
