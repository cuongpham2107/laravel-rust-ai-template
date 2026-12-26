use app::actions::roles;
use app::admin::widgets::{
    BillingOverviewStatsWidget, CargoVolumeChartWidget, DispatchAlertWidget, DocumentExpiryAlertWidget,
    ExternalRevenueChartWidget, ExternalVehicleChartWidget, KmTrendChartWidget, OperationalStatsWidget,
    TopCustomerBillingWidget, TripTrendChartWidget, VehicleKmOverChartWidget, WorkHoursTrendChartWidget,
};
use app::models::{Role, Trip, TripLeg, User, Vehicle};
use app::seeders;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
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
async fn dashboard_uses_vietnam_month_boundary_at_one_am_first_day(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let vehicle = Vehicle::factory().create().await?;
    let december_trip = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: app::models::TripStatus::Completed,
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
            status: app::models::TripStatus::Completed,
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

    let page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();

    for widget in [
        page.assert_widget_visible::<OperationalStatsWidget>(),
        page.assert_widget_visible::<DocumentExpiryAlertWidget>(),
        page.assert_widget_visible::<DispatchAlertWidget>(),
        page.assert_widget_visible::<TripTrendChartWidget>(),
        page.assert_widget_visible::<KmTrendChartWidget>(),
        page.assert_widget_visible::<WorkHoursTrendChartWidget>(),
        page.assert_widget_visible::<ExternalVehicleChartWidget>(),
        page.assert_widget_visible::<CargoVolumeChartWidget>(),
        page.assert_widget_visible::<VehicleKmOverChartWidget>(),
        page.assert_widget_visible::<BillingOverviewStatsWidget>(),
        page.assert_widget_visible::<ExternalRevenueChartWidget>(),
        page.assert_widget_visible::<TopCustomerBillingWidget>(),
    ] {
        let _ = widget;
    }

    let data = serde_json::to_value(page.widget_data::<OperationalStatsWidget>().await)?;
    assert_eq!(stat_value(&data, "Chuyến tháng này"), json!(1));
    assert_eq!(stat_value(&data, "Km tháng này"), json!(50.0));
    assert_eq!(stat_value(&data, "Chuyến hôm nay"), json!(1));

    Ok(())
}

#[laravel::test]
async fn billing_widgets_are_hidden_from_roles_without_billing_permission(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatcher, "Nhân viên điều phối").await?;

    let page = app
        .get("/admin")
        .acting_as(&dispatcher)
        .await
        .assert_ok()
        .assert_halogen();

    page.assert_widget_visible::<OperationalStatsWidget>();
    page.assert_widget_hidden::<BillingOverviewStatsWidget>();
    page.assert_widget_hidden::<ExternalRevenueChartWidget>();
    page.assert_widget_hidden::<TopCustomerBillingWidget>();

    let props = serde_json::to_string(&page.page().props)?;
    for forbidden in [
        "widget:billing-overview-stats-widget",
        "widget:external-revenue-chart-widget",
        "widget:top-customer-billing-widget",
        "Doanh thu vận chuyển",
        "Doanh thu theo ngày",
        "Khách hàng doanh thu cao nhất",
    ] {
        assert!(!props.contains(forbidden), "leaked billing widget data: {forbidden}");
    }

    Ok(())
}
