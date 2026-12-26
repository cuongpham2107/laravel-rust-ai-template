use halogen::widgets::Widgets;

use crate::admin::widgets::{
    BillingOverviewStatsWidget, CargoVolumeChartWidget, DispatchAlertWidget, DocumentExpiryAlertWidget,
    ExternalRevenueChartWidget, ExternalVehicleChartWidget, KmTrendChartWidget, OperationalStatsWidget,
    TopCustomerBillingWidget, TripTrendChartWidget, VehicleKmOverChartWidget, WorkHoursTrendChartWidget,
};
use crate::models::{AdminPolicy, User};

/// Danh sách widget của bảng điều hành tổng quan; nhóm tài chính chỉ hiện với vai trò có quyền Cước.
pub fn widgets(widgets: Widgets<User, ()>) -> Widgets<User, ()> {
    widgets
        .add::<OperationalStatsWidget>()
        .add::<DocumentExpiryAlertWidget>()
        .add::<DispatchAlertWidget>()
        .add::<TripTrendChartWidget>()
        .add::<KmTrendChartWidget>()
        .add::<WorkHoursTrendChartWidget>()
        .add::<ExternalVehicleChartWidget>()
        .add::<CargoVolumeChartWidget>()
        .add::<VehicleKmOverChartWidget>()
        .add_with::<BillingOverviewStatsWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add_with::<ExternalRevenueChartWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add_with::<TopCustomerBillingWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
}
