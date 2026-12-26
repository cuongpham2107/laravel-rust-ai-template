use halogen::form::{Form, Select, TextInput};
use halogen::widgets::Widgets;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use serde::{Deserialize, Serialize};

use crate::admin::widgets::{
    BillingOverviewStatsWidget, CargoVolumeChartWidget, DispatchAlertWidget, DocumentExpiryAlertWidget,
    ExternalMonthlyRevenueChartWidget, ExternalRevenueChartWidget, ExternalVehicleChartWidget, KmTrendChartWidget,
    OperationalStatsWidget, OperationsKpiTrendChartWidget, OrderAreaChartWidget, OrderTypeChartWidget,
    TopCustomerBillingWidget, TripTrendChartWidget, VehicleKmOverChartWidget, VehicleKmOverCostTrendChartWidget,
    VehicleStatusChartWidget, WorkHoursTrendChartWidget,
};
use crate::models::{AdminPolicy, User};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Các mốc kỳ chọn nhanh giống `period-select` của `tms-asgt`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum DashboardPeriodPreset {
    #[default]
    #[label("Tháng này")]
    ThisMonth,
    #[label("Tháng trước")]
    LastMonth,
    #[label("Quý này")]
    ThisQuarter,
    #[label("Năm nay")]
    ThisYear,
    #[label("Tùy chọn")]
    Custom,
}

/// Bộ lọc kỳ hiển thị trên Trang tổng quan, quy đổi ranh giới ngày theo giờ Việt Nam.
#[derive(Clone, Debug, Default, halogen::Input, Serialize, Deserialize)]
#[serde(default)]
pub struct DashboardPeriodFilter {
    pub preset: DashboardPeriodPreset,
    pub from_date: Option<String>,
    pub to_date: Option<String>,
}

impl DashboardPeriodFilter {
    /// Khoảng thời gian `[from, to)` theo giờ Việt Nam tại thời điểm hiện tại.
    #[must_use]
    pub fn bounds(&self) -> (Timestamp, Timestamp) {
        self.bounds_at(laravel::now().timestamp())
    }

    /// Khoảng thời gian `[from, to)` theo giờ Việt Nam tại thời điểm `now`.
    #[must_use]
    pub fn bounds_at(&self, now: Timestamp) -> (Timestamp, Timestamp) {
        let local = now.in_tz(VIETNAM_TZ).expect("Asia/Ho_Chi_Minh is a valid timezone");
        self.bounds_for(local.date())
    }

    /// Khoảng thời gian `[from, to)` theo giờ Việt Nam quanh ngày `today`.
    #[must_use]
    pub fn bounds_for(&self, today: Date) -> (Timestamp, Timestamp) {
        let (start, end) = match self.preset {
            DashboardPeriodPreset::ThisMonth => {
                let start = date(today.year(), today.month(), 1);
                (start, add_months(start, 1))
            }
            DashboardPeriodPreset::LastMonth => {
                let end = date(today.year(), today.month(), 1);
                (add_months(end, -1), end)
            }
            DashboardPeriodPreset::ThisQuarter => {
                let quarter_month = (i16::from(today.month()) - 1) / 3 * 3 + 1;
                let start = date(today.year(), i8::try_from(quarter_month).unwrap_or(1), 1);
                (start, add_months(start, 3))
            }
            DashboardPeriodPreset::ThisYear => {
                let start = date(today.year(), 1, 1);
                (start, add_months(start, 12))
            }
            DashboardPeriodPreset::Custom => {
                let from = self.from_date.as_deref().and_then(parse_date);
                let to = self.to_date.as_deref().and_then(parse_date);
                match (from, to) {
                    (Some(from), Some(to)) if from <= to => {
                        let end = to.tomorrow().unwrap_or(to);
                        (from, end)
                    }
                    _ => {
                        let start = date(today.year(), today.month(), 1);
                        (start, add_months(start, 1))
                    }
                }
            }
        };
        (vn_midnight(start), vn_midnight(end))
    }
}

fn add_months(mut day: Date, months: i32) -> Date {
    if months >= 0 {
        for _ in 0..months {
            day = day.plus(1.month());
        }
    } else {
        for _ in 0..months.unsigned_abs() {
            day = day.minus(1.month());
        }
    }
    day
}

fn parse_date(raw: &str) -> Option<Date> {
    let mut parts = raw.trim().split('-');
    let year: i16 = parts.next()?.parse().ok()?;
    let month: i8 = parts.next()?.parse().ok()?;
    let day: i8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Date::new(year, month, day).ok()
}

fn vn_midnight(day: Date) -> Timestamp {
    day.at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}

/// Form bộ lọc kỳ của Dashboard.
pub fn filters(form: Form<DashboardPeriodFilter>) -> Form<DashboardPeriodFilter> {
    form.components((
        Select::new(DashboardPeriodFilter::preset)
            .label("Kỳ báo cáo")
            .enum_options(),
        TextInput::new(DashboardPeriodFilter::from_date).label("Từ ngày (YYYY-MM-DD)"),
        TextInput::new(DashboardPeriodFilter::to_date).label("Đến ngày (YYYY-MM-DD)"),
    ))
}

/// Danh sách 17 widget của bảng điều hành tổng quan; nhóm tài chính chỉ hiện với vai trò có quyền Cước.
pub fn widgets(widgets: Widgets<User, DashboardPeriodFilter>) -> Widgets<User, DashboardPeriodFilter> {
    widgets
        .add::<OperationalStatsWidget>()
        .add_with::<BillingOverviewStatsWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add_with::<ExternalRevenueChartWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add_with::<ExternalMonthlyRevenueChartWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add::<DispatchAlertWidget>()
        .add::<DocumentExpiryAlertWidget>()
        .add::<TripTrendChartWidget>()
        .add::<VehicleStatusChartWidget>()
        .add::<OrderAreaChartWidget>()
        .add::<OrderTypeChartWidget>()
        .add::<VehicleKmOverChartWidget>()
        .add_with::<VehicleKmOverCostTrendChartWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
        .add::<KmTrendChartWidget>()
        .add::<WorkHoursTrendChartWidget>()
        .add::<ExternalVehicleChartWidget>()
        .add::<CargoVolumeChartWidget>()
        .add::<OperationsKpiTrendChartWidget>()
        .add_with::<TopCustomerBillingWidget>(|widget| widget.visible_for(AdminPolicy::view_financial_widgets))
}
