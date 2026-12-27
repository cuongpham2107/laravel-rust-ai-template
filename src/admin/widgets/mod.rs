use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::marker::PhantomData;

use halogen::widgets::{ChartWidget, Context, CustomWidget, Dataset, Stat, StatsOverviewWidget, Widget};

use crate::support::km::{ShiftWindow, ShiftWork};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::admin::pages::dashboard::DashboardPeriodFilter;
use crate::models::{
    Document, Driver, DriverShift, Order, OrderStatus, Trip, TripCharge, TripKmReport, TripLeg, TripStatus, User,
    Vehicle, VehicleAvailability, VehicleKmCycle, VehicleOwnership,
};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const EXPIRING_DAYS: i64 = 30;

/// Thống kê tổng quan vận hành của Dashboard, tính theo ngày và kỳ lọc giờ Việt Nam.
#[derive(Clone, Debug)]
pub struct DashboardStats {
    pub today_trips: usize,
    pub month_trips: usize,
    pub month_km: Decimal,
    pub pending_handovers: usize,
    pub pending_km_reports: usize,
    pub expiring_documents: usize,
    pub company_vehicles_ready: usize,
    pub company_vehicles_total: usize,
    pub active_drivers: usize,
    pub total_drivers: usize,
    pub in_process_orders: usize,
    pub completed_today_orders: usize,
}

/// Định dạng số tiền VNĐ dạng `3.500.000 đ`.
fn format_vnd(value: f64) -> String {
    let rounded = value.round() as i64;
    let negative = rounded < 0;
    let digits = rounded.abs().to_string();
    let mut grouped = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    if negative {
        format!("-{grouped} đ")
    } else {
        format!("{grouped} đ")
    }
}

/// Hàng thẻ tóm tắt ca trực lái xe hiển thị trên báo cáo trực ca (kỳ tháng hiện tại giờ Việt Nam).
#[derive(Widget)]
pub struct DriverDutySummaryWidget;

impl Widget for DriverDutySummaryWidget {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Tổng hợp ca trực lái xe");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let today = laravel::now()
            .in_tz(VIETNAM_TZ)
            .expect("Asia/Ho_Chi_Minh is a valid timezone")
            .date();
        let year = i32::from(today.year());
        let month = u8::try_from(today.month()).unwrap_or(1);
        let (from_date, _) = crate::admin::pages::reports::month_range(year, month);
        let next = crate::admin::pages::reports::next_month_first(year, month);
        let shifts = DriverShift::query()
            .filter(DriverShift::work_date.ge(from_date) & DriverShift::work_date.lt(next))
            .get()
            .await?;
        let now = laravel::now().timestamp();
        let mut total_credit_x = 0.0;
        let mut total_work_hours = 0.0;
        for shift in &shifts {
            let work = ShiftWork::classify(&ShiftWindow {
                shift_id: shift.id,
                started_at: shift.started_at,
                ended_at: shift.ended_at,
                as_of: now,
            });
            total_credit_x += work.credit_value().to_f64().unwrap_or(0.0);
            total_work_hours += f64::from(work.day_minutes + work.night_minutes) / 60.0;
        }
        let shift_ids: Vec<u64> = shifts.iter().map(|shift| shift.id).collect();
        let mut trip_ids: BTreeSet<u64> = BTreeSet::new();
        if !shift_ids.is_empty() {
            let legs = TripLeg::query()
                .filter(TripLeg::shift_id.is_in(&shift_ids))
                .get()
                .await?;
            trip_ids.extend(legs.into_iter().map(|leg| leg.trip_id));
        }
        let trip_id_list: Vec<u64> = trip_ids.into_iter().collect();
        let total_wait_minutes = if trip_id_list.is_empty() {
            0
        } else {
            TripCharge::query()
                .filter(TripCharge::trip_id.is_in(&trip_id_list))
                .get()
                .await?
                .iter()
                .map(|charge| i64::from(charge.waiting_minutes))
                .sum::<i64>()
        };
        let total_km_reports = if trip_id_list.is_empty() {
            0
        } else {
            TripKmReport::query()
                .filter(TripKmReport::trip_id.is_in(&trip_id_list))
                .count()
                .await?
        };
        Ok(StatsOverviewWidget::new([
            Stat::new("Tổng ca", i64::try_from(shifts.len()).unwrap_or(i64::MAX)),
            Stat::new("Tổng công X", total_credit_x),
            Stat::new("Tổng giờ làm", format!("{total_work_hours:.1} giờ")),
            Stat::new(
                "Tổng giờ chờ kho",
                format!("{:.1} giờ", total_wait_minutes as f64 / 60.0),
            ),
            Stat::new("Tổng báo sai km", i64::try_from(total_km_reports).unwrap_or(i64::MAX)),
        ]))
    }
}

#[derive(db::FromRow)]
struct DailyTripRow {
    day: String,
    total: i64,
}

#[derive(db::FromRow)]
struct DailyKmRow {
    day: String,
    total: f64,
}

#[derive(db::FromRow)]
struct DailyHoursRow {
    day: String,
    total: f64,
}

#[derive(db::FromRow)]
struct DailyMoneyRow {
    day: String,
    total: f64,
}

#[derive(db::FromRow)]
struct CustomerMoneyRow {
    customer_name: String,
    total: f64,
}

#[derive(db::FromRow)]
struct OverCycleRow {
    plate_number: String,
    over_km: f64,
    over_fee: f64,
}

#[derive(db::FromRow)]
struct LabelCountRow {
    label: String,
    total: i64,
}

#[derive(db::FromRow)]
struct PeriodMoneyRow {
    period: String,
    total: f64,
}

#[derive(db::FromRow)]
struct KpiTripRow {
    kind: String,
    ownership: String,
    vehicle_type: String,
    began_at: Timestamp,
    finished_at: Option<Timestamp>,
    trip_km: Option<f64>,
    order_type: Option<String>,
    order_active: bool,
    total_weight: f64,
}

#[derive(db::FromRow)]
struct ShiftOrderCountRow {
    day: String,
    order_type: String,
    total: i64,
}

#[derive(db::FromRow)]
struct CycleFeeRow {
    cycle_start: Timestamp,
    total: f64,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum VehicleKmCycleWindow {
    #[default]
    #[label("6 tháng gần nhất")]
    #[serde(rename = "6")]
    SixMonths,
    #[label("3 tháng gần nhất")]
    #[serde(rename = "3")]
    ThreeMonths,
    #[label("1 năm gần nhất")]
    #[serde(rename = "12")]
    TwelveMonths,
}

impl VehicleKmCycleWindow {
    fn months(self) -> usize {
        match self {
            Self::ThreeMonths => 3,
            Self::SixMonths => 6,
            Self::TwelveMonths => 12,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::ThreeMonths => "3",
            Self::SixMonths => "6",
            Self::TwelveMonths => "12",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NullableChart {
    #[serde(rename = "type")]
    pub chart_type: String,
    pub labels: Vec<String>,
    pub datasets: Vec<NullableDataset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<NullableChartFilter>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NullableDataset {
    pub label: String,
    pub data: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NullableChartFilter {
    pub value: String,
    pub options: Vec<NullableChartFilterOption>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NullableChartFilterOption {
    pub value: String,
    pub label: String,
}

impl CustomWidget for NullableChart {
    const COMPONENT: &'static str = "ChartWidget";
    const WHEN_VISIBLE: bool = true;
}

fn vn_now() -> (Date, Date) {
    let local = laravel::now()
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone");
    let today = local.date();
    (today, date(today.year(), local.month(), 1))
}

fn vn_midnight(day: Date) -> Timestamp {
    day.at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}

fn vn_noon(day: Date) -> Timestamp {
    day.at(12, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}

fn shift_day(at: Timestamp) -> Date {
    let local = at.in_tz(VIETNAM_TZ).expect("Asia/Ho_Chi_Minh is a valid timezone");
    if local.hour() < 8 {
        local.date().yesterday().expect("civil dates always have a yesterday")
    } else {
        local.date()
    }
}

fn shift_window(filters: &DashboardPeriodFilter) -> (Timestamp, Timestamp) {
    let (from, to) = filters.bounds();
    (from.plus(8.hours()), to.plus(8.hours()))
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Mốc ngày đầu tháng và ngày đầu tháng sau theo giờ Việt Nam.
pub fn month_bounds(year: i32, month: u8) -> (Timestamp, Timestamp) {
    let first = date(i16::try_from(year).unwrap_or(2000), i8::try_from(month).unwrap_or(1), 1);
    let next = first.plus(1.month());

    (vn_midnight(first), vn_midnight(next))
}

/// Thống kê vận hành cho Dashboard theo kỳ mặc định (tháng này).
pub async fn dashboard_stats() -> laravel::Result<DashboardStats> {
    dashboard_stats_for(&DashboardPeriodFilter::default()).await
}

/// Thống kê vận hành cho Dashboard theo kỳ lọc đã chọn.
pub async fn dashboard_stats_for(filters: &DashboardPeriodFilter) -> laravel::Result<DashboardStats> {
    let (today, _) = vn_now();
    let today_start = vn_midnight(today);
    let tomorrow_start = vn_midnight(today.plus(1.day()));
    let (period_start, period_end) = filters.bounds();

    let today_trips = Trip::query()
        .filter(
            (Trip::started_at.ge(today_start) & Trip::started_at.lt(tomorrow_start))
                | (Trip::completed_at.ge(today_start) & Trip::completed_at.lt(tomorrow_start))
                | (Trip::started_at.is_null() & Trip::created_at.ge(today_start) & Trip::created_at.lt(tomorrow_start)),
        )
        .count()
        .await?;

    let period_trips = Trip::query()
        .filter(Trip::completed_at.ge(period_start) & Trip::completed_at.lt(period_end))
        .get()
        .await?;
    let period_trip_ids: Vec<u64> = period_trips.iter().map(|trip| trip.id).collect();

    let period_km = if period_trip_ids.is_empty() {
        Decimal::from(0)
    } else {
        let legs = TripLeg::query()
            .filter(TripLeg::trip_id.is_in(&period_trip_ids))
            .get()
            .await?;
        legs.iter()
            .fold(Decimal::from(0), |total, leg| total + &leg.loaded_km + &leg.empty_km)
    };

    let pending_handovers = Trip::query()
        .filter(Trip::status.eq(TripStatus::Handover))
        .count()
        .await?;

    let pending_km_reports = TripKmReport::query()
        .filter(TripKmReport::status.eq(crate::models::KmReportStatus::Pending))
        .count()
        .await?;

    let expires_until = today.checked_add(EXPIRING_DAYS.days()).unwrap_or(today);
    let expiring_documents = Document::query()
        .filter(
            Document::is_not_deleted() & Document::expires_on.is_not_null() & Document::expires_on.le(expires_until),
        )
        .count()
        .await?;

    let company_vehicles = Vehicle::query()
        .filter(
            Vehicle::is_not_deleted() & Vehicle::is_active.eq(true) & Vehicle::ownership.eq(VehicleOwnership::Company),
        )
        .get()
        .await?;
    let company_vehicle_ids: Vec<u64> = company_vehicles.iter().map(|vehicle| vehicle.id).collect();
    let running_company: HashSet<u64> = if company_vehicle_ids.is_empty() {
        HashSet::new()
    } else {
        Trip::query()
            .filter(
                Trip::vehicle_id.is_in(&company_vehicle_ids)
                    & Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]),
            )
            .get()
            .await?
            .into_iter()
            .map(|trip| trip.vehicle_id)
            .collect()
    };
    let company_vehicles_ready = company_vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.availability == VehicleAvailability::Available && !running_company.contains(&vehicle.id)
        })
        .count();

    let active_drivers = DriverShift::query()
        .filter(DriverShift::ended_at.is_null())
        .count()
        .await?;
    let drivers = Driver::query().with(Driver::user).get().await?;
    let total_drivers = drivers.iter().filter(|driver| driver.user.is_active).count();

    let orders = Order::query().with(Order::trip).get().await?;
    let in_process_orders = orders
        .iter()
        .filter(|order| {
            matches!(
                order.status(),
                OrderStatus::Assigned | OrderStatus::Sent | OrderStatus::InTransit | OrderStatus::Handover
            )
        })
        .count();
    let completed_today_orders = orders
        .iter()
        .filter(|order| {
            if order.status() != OrderStatus::Completed {
                return false;
            }
            let Some(trip) = order.trip.as_ref() else {
                return false;
            };
            trip.completed_at
                .or(trip.delivered_at)
                .is_some_and(|at| at >= today_start && at < tomorrow_start)
        })
        .count();

    Ok(DashboardStats {
        today_trips: usize::try_from(today_trips)?,
        month_trips: period_trip_ids.len(),
        month_km: period_km,
        pending_handovers: usize::try_from(pending_handovers)?,
        pending_km_reports: usize::try_from(pending_km_reports)?,
        expiring_documents: usize::try_from(expiring_documents)?,
        company_vehicles_ready,
        company_vehicles_total: company_vehicles.len(),
        active_drivers: usize::try_from(active_drivers)?,
        total_drivers,
        in_process_orders,
        completed_today_orders,
    })
}

/// Người dùng có được xem nhóm widget tài chính (Cước vận chuyển) hay không.
pub async fn can_view_financial_widgets(user: &User) -> laravel::Result<bool> {
    crate::models::AdminPolicy::view_financial_widgets(user).await
}

pub type OperationsStatsWidget = OperationalStatsWidget;
pub type FleetComplianceAlertWidget = DocumentExpiryAlertWidget;
pub type DispatchActionRequiredWidget = DispatchAlertWidget;
pub type TripKmTrendChartWidget = KmTrendChartWidget;
pub type TripOperatingTimeChartWidget = WorkHoursTrendChartWidget;
pub type RentedVehicleTrendChartWidget = ExternalVehicleChartWidget;
pub type HhhkVolumeTrendChartWidget = CargoVolumeChartWidget;

#[derive(Widget)]
pub struct OperationalStatsWidget;

impl Widget for OperationalStatsWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Thống kê vận hành");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let stats = dashboard_stats_for(context.filters()).await?;
        let km = stats.month_km.to_f64().unwrap_or(0.0);

        Ok(StatsOverviewWidget::new([
            Stat::new("Chuyến hôm nay", i64::try_from(stats.today_trips).unwrap_or(i64::MAX)),
            Stat::new("Chuyến tháng này", i64::try_from(stats.month_trips).unwrap_or(i64::MAX)),
            Stat::new("Km tháng này", km),
            Stat::new(
                "Chờ bàn giao",
                i64::try_from(stats.pending_handovers).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Báo sai km chờ xử lý",
                i64::try_from(stats.pending_km_reports).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Giấy tờ sắp hết hạn",
                i64::try_from(stats.expiring_documents).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Xe công ty sẵn sàng",
                format!("{} / {}", stats.company_vehicles_ready, stats.company_vehicles_total),
            ),
            Stat::new(
                "Tài xế trong ca",
                format!("{} / {}", stats.active_drivers, stats.total_drivers),
            ),
            Stat::new(
                "Đơn hàng đang xử lý",
                i64::try_from(stats.in_process_orders).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Hoàn thành hôm nay",
                i64::try_from(stats.completed_today_orders).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Chuyến xe hôm nay",
                i64::try_from(stats.today_trips).unwrap_or(i64::MAX),
            ),
        ]))
    }
}

#[derive(Widget)]
pub struct DocumentExpiryAlertWidget;

impl Widget for DocumentExpiryAlertWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Cảnh báo giấy tờ");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let (today, _) = vn_now();
        let week = today.checked_add(7.days()).unwrap_or(today);
        let month = today.checked_add(EXPIRING_DAYS.days()).unwrap_or(today);

        let expired = Document::query()
            .filter(Document::is_not_deleted() & Document::expires_on.lt(today))
            .count()
            .await?;
        let in_week = Document::query()
            .filter(Document::is_not_deleted() & Document::expires_on.ge(today) & Document::expires_on.le(week))
            .count()
            .await?;
        let in_month = Document::query()
            .filter(Document::is_not_deleted() & Document::expires_on.ge(today) & Document::expires_on.le(month))
            .count()
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::new("Đã hết hạn", i64::try_from(expired)?),
            Stat::new("Trong 7 ngày", i64::try_from(in_week)?),
            Stat::new("Trong 30 ngày", i64::try_from(in_month)?),
        ]))
    }
}

#[derive(Widget)]
pub struct DispatchAlertWidget;

impl Widget for DispatchAlertWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Việc điều phối cần xử lý");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let stats = dashboard_stats_for(context.filters()).await?;
        let pending_orders = Order::query().filter(Order::cancelled_at.is_null()).count().await?;
        let open_cycles = VehicleKmCycle::query()
            .filter(VehicleKmCycle::cycle_end.is_null())
            .count()
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::new(
                "Chuyến chờ bàn giao",
                i64::try_from(stats.pending_handovers).unwrap_or(i64::MAX),
            ),
            Stat::new(
                "Báo sai km chờ xử lý",
                i64::try_from(stats.pending_km_reports).unwrap_or(i64::MAX),
            ),
            Stat::new("Đơn hàng đang quản lý", i64::try_from(pending_orders)?),
            Stat::new("Kỳ km đang mở", i64::try_from(open_cycles)?),
        ]))
    }
}

#[derive(Widget)]
pub struct TripTrendChartWidget;

impl Widget for TripTrendChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng chuyến theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM trips
             WHERE completed_at >= {from} AND completed_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total as f64).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Số chuyến", values)))
    }
}

#[derive(Widget)]
pub struct VehicleStatusChartWidget;

impl Widget for VehicleStatusChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Cơ cấu trạng thái phương tiện");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let vehicles = Vehicle::query()
            .filter(Vehicle::is_not_deleted() & Vehicle::is_active.eq(true))
            .get()
            .await?;
        let running_vehicle_ids: BTreeSet<u64> = Trip::query()
            .filter(Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]))
            .get()
            .await?
            .into_iter()
            .map(|trip| trip.vehicle_id)
            .collect();

        let active = vehicles
            .iter()
            .filter(|vehicle| running_vehicle_ids.contains(&vehicle.id))
            .count();
        let available = vehicles
            .iter()
            .filter(|vehicle| {
                vehicle.availability == VehicleAvailability::Available && !running_vehicle_ids.contains(&vehicle.id)
            })
            .count();
        let off = vehicles
            .iter()
            .filter(|vehicle| vehicle.availability == VehicleAvailability::Off)
            .count();
        let maintenance = vehicles
            .iter()
            .filter(|vehicle| vehicle.availability == VehicleAvailability::Maintenance)
            .count();

        Ok(ChartWidget::bar()
            .labels(["Đang chạy", "Sẵn sàng", "Nghỉ", "Bảo dưỡng"])
            .dataset(Dataset::new(
                "Số xe",
                [active as f64, available as f64, off as f64, maintenance as f64],
            )))
    }
}

#[derive(Widget)]
pub struct OrderAreaChartWidget;

impl Widget for OrderAreaChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Đơn hàng theo khu vực");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<LabelCountRow> = db::query!(
            "SELECT COALESCE(a.name, 'Chưa xác định') AS label,
                    COUNT(*)::bigint AS total
             FROM orders o
             LEFT JOIN areas a ON a.id = o.area_id
             WHERE o.cancelled_at IS NULL
               AND ((o.planned_loading_at >= {from} AND o.planned_loading_at < {to})
                    OR (o.planned_loading_at IS NULL AND o.created_at >= {from} AND o.created_at < {to}))
             GROUP BY 1
             ORDER BY total DESC, label ASC"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.label.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total as f64).collect();

        Ok(ChartWidget::bar()
            .horizontal()
            .labels(labels)
            .dataset(Dataset::new("Số đơn", values)))
    }
}

#[derive(Widget)]
pub struct OrderTypeChartWidget;

impl Widget for OrderTypeChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Cơ cấu loại hàng hoá");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = shift_window(context.filters());
        let rows: Vec<ShiftOrderCountRow> = db::query!(
            "SELECT to_char((COALESCE(o.planned_loading_at, o.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh') - interval '8 hours', 'YYYY-MM-DD') AS day,
                    o.type::text AS order_type,
                    COUNT(*)::bigint AS total
             FROM orders o
             WHERE o.cancelled_at IS NULL
               AND COALESCE(o.planned_loading_at, o.created_at) >= {from}
               AND COALESCE(o.planned_loading_at, o.created_at) < {to}
             GROUP BY 1, 2
             ORDER BY 1, 2"
        )
        .select_as()
        .await?;

        let mut series: BTreeMap<String, [f64; 2]> = BTreeMap::new();
        for row in rows {
            let index = if row.order_type == "HHHK" { 0 } else { 1 };
            series.entry(row.day).or_default()[index] = row.total as f64;
        }
        let labels: Vec<String> = series.keys().cloned().collect();
        let values_at = |index: usize| -> Vec<f64> { series.values().map(|values| values[index]).collect() };

        Ok(ChartWidget::line()
            .labels(labels)
            .dataset(Dataset::new("HHHK", values_at(0)))
            .dataset(Dataset::new("Hàng ngoài", values_at(1))))
    }
}

#[derive(Widget)]
pub struct KmTrendChartWidget;

impl Widget for KmTrendChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng km theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<DailyKmRow> = db::query!(
            "SELECT to_char(t.completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COALESCE(SUM(l.loaded_km + l.empty_km), 0)::double precision AS total
             FROM trips t
             INNER JOIN trip_legs l ON l.trip_id = t.id
             WHERE t.completed_at >= {from} AND t.completed_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::line().labels(labels).dataset(Dataset::new("Km", values)))
    }
}

#[derive(Widget)]
pub struct WorkHoursTrendChartWidget;

impl Widget for WorkHoursTrendChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng giờ chạy theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let now = laravel::now();
        let rows: Vec<DailyHoursRow> = db::query!(
            "SELECT to_char(started_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COALESCE(SUM(EXTRACT(EPOCH FROM (COALESCE(ended_at, {now}) - started_at)) / 3600.0), 0)::double precision AS total
             FROM driver_shifts
             WHERE started_at >= {from} AND started_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Giờ chạy", values)))
    }
}

#[derive(Widget)]
pub struct ExternalVehicleChartWidget;

impl Widget for ExternalVehicleChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xe thuê ngoài theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(t.completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM trips t
             INNER JOIN vehicles v ON v.id = t.vehicle_id
             WHERE t.completed_at >= {from} AND t.completed_at < {to}
               AND v.ownership = 'rent'
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total as f64).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Xe thuê ngoài", values)))
    }
}

#[derive(Widget)]
pub struct CargoVolumeChartWidget;

impl Widget for CargoVolumeChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Sản lượng HHHK theo ngày (tấn)");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = shift_window(context.filters());
        let rows: Vec<DailyKmRow> = db::query!(
            "SELECT to_char((COALESCE(o.planned_loading_at, o.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh') - interval '8 hours', 'YYYY-MM-DD') AS day,
                    (COALESCE(SUM(GREATEST(COALESCE(o.total_weight, 0), 0)), 0)::double precision / 1000.0) AS total
             FROM orders o
             WHERE o.cancelled_at IS NULL
               AND o.type = 'HHHK'
               AND COALESCE(o.planned_loading_at, o.created_at) >= {from}
               AND COALESCE(o.planned_loading_at, o.created_at) < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| round2(row.total)).collect();

        Ok(ChartWidget::area()
            .labels(labels)
            .dataset(Dataset::new("Sản lượng HHHK (tấn)", values)))
    }
}

#[derive(Widget)]
pub struct VehicleKmOverChartWidget;

impl Widget for VehicleKmOverChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Km vượt định mức theo xe");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let config = laravel::config();
        let tms = config.section::<crate::config::tms::TmsConfig>();
        let default_limit = i64::from(tms.default_km_limit);
        let default_fee = tms.over_fee_per_km.to_f64().unwrap_or(0.0);

        let rows: Vec<OverCycleRow> = db::query!(
            "SELECT v.plate_number AS plate_number,
                    COALESCE(c.over_km,
                        GREATEST(COALESCE(v.odometer_km, 0)
                            - COALESCE(c.start_km, COALESCE(v.odometer_km, 0))
                            - COALESCE(c.km_limit, {default_limit}), 0)
                    )::double precision AS over_km,
                    COALESCE(c.over_fee,
                        GREATEST(COALESCE(v.odometer_km, 0)
                            - COALESCE(c.start_km, COALESCE(v.odometer_km, 0))
                            - COALESCE(c.km_limit, {default_limit}), 0)
                        * COALESCE(c.over_fee_per_km, {default_fee})
                    )::double precision AS over_fee
             FROM vehicles v
             LEFT JOIN vehicle_km_cycles c ON c.vehicle_id = v.id AND c.cycle_end IS NULL
             WHERE v.deleted_at IS NULL
             ORDER BY over_km DESC, v.plate_number ASC
             LIMIT 10"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.plate_number.clone()).collect();
        let km_values: Vec<f64> = rows.iter().map(|row| row.over_km).collect();
        let fee_values: Vec<f64> = rows.iter().map(|row| row.over_fee).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Km vượt", km_values))
            .dataset(Dataset::new("Phí vượt", fee_values)))
    }
}

#[derive(Widget)]
pub struct OperationsKpiTrendChartWidget;

impl Widget for OperationsKpiTrendChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("So sánh 6 chỉ số vận hành");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = shift_window(context.filters());
        let trips: Vec<KpiTripRow> = db::query!(
            "SELECT t.kind::text AS kind,
                    v.ownership::text AS ownership,
                    v.vehicle_type::text AS vehicle_type,
                    began.at AS began_at,
                    finished.at AS finished_at,
                    (SELECT SUM(l.loaded_km + l.empty_km)::double precision
                     FROM trip_legs l WHERE l.trip_id = t.id) AS trip_km,
                    o.type::text AS order_type,
                    (o.id IS NOT NULL AND o.cancelled_at IS NULL) AS order_active,
                    COALESCE(o.total_weight, 0)::double precision AS total_weight
             FROM trips t
             INNER JOIN vehicles v ON v.id = t.vehicle_id
             LEFT JOIN orders o ON o.id = t.order_id
             JOIN LATERAL (
                 SELECT MIN(COALESCE(tc.adjusted_at, tc.occurred_at)) AS at
                 FROM trip_checkpoints tc
                 WHERE tc.trip_id = t.id AND tc.checkpoint_type = 'started'
             ) began ON began.at IS NOT NULL
             LEFT JOIN LATERAL (
                 SELECT MAX(COALESCE(tc.adjusted_at, tc.occurred_at)) AS at
                 FROM trip_checkpoints tc
                 WHERE tc.trip_id = t.id AND tc.checkpoint_type = 'completed'
             ) finished ON true
             WHERE t.status NOT IN ('pending', 'cancelled')
               AND began.at >= {from} AND began.at < {to}
             ORDER BY began.at, t.id"
        )
        .select_as()
        .await?;

        #[derive(Default)]
        struct KpiSums {
            hhhk_minutes: f64,
            hhhk_timed_trips: f64,
            hhhk_kg: f64,
            hhhk_weighed_trips: f64,
            rent_trips: f64,
            external_orders: f64,
            company_km: f64,
            company_trips: f64,
        }

        let mut buckets: BTreeMap<String, KpiSums> = BTreeMap::new();
        for trip in trips {
            let is_goods = trip.kind == "cargo";
            if !is_goods && !(trip.kind == "empty" && trip.ownership == "company") {
                continue;
            }
            let label = shift_day(trip.began_at).to_string();
            let sums = buckets.entry(label).or_default();
            if !is_goods {
                if let Some(km) = trip.trip_km {
                    sums.company_km += km.max(0.0);
                }
                continue;
            }

            let is_hhhk = trip.order_active && trip.order_type.as_deref() == Some("HHHK");
            if is_hhhk {
                if let Some(finished) = trip.finished_at {
                    let seconds = finished.as_second() - trip.began_at.as_second();
                    if seconds >= 0 {
                        sums.hhhk_timed_trips += 1.0;
                        sums.hhhk_minutes += seconds as f64 / 60.0;
                    }
                }
                let kg = trip.total_weight.max(0.0);
                if kg > 0.0 {
                    sums.hhhk_weighed_trips += 1.0;
                    sums.hhhk_kg += kg;
                }
            }
            if trip.order_active && trip.order_type.as_deref() == Some("external") {
                sums.external_orders += 1.0;
            }
            if trip.ownership == "rent" && matches!(trip.vehicle_type.as_str(), "normal" | "aviation_security") {
                sums.rent_trips += 1.0;
            }
            if trip.ownership == "company"
                && let Some(km) = trip.trip_km
            {
                sums.company_trips += 1.0;
                sums.company_km += km.max(0.0);
            }
        }

        let ratio = |numerator: f64, denominator: f64, divisor: f64| -> f64 {
            if denominator > 0.0 {
                round2(numerator / denominator / divisor)
            } else {
                0.0
            }
        };
        let labels: Vec<String> = buckets.keys().cloned().collect();
        let mut series: [Vec<f64>; 6] = std::array::from_fn(|_| Vec::with_capacity(labels.len()));
        for sums in buckets.values() {
            series[0].push(ratio(sums.hhhk_minutes, sums.hhhk_timed_trips, 60.0));
            // Daily shift buckets are one day each, so per-day rent/external counts keep divisor 1.
            series[1].push(ratio(sums.rent_trips, 1.0, 1.0));
            series[2].push(ratio(sums.hhhk_kg, sums.hhhk_weighed_trips, 1_000.0));
            series[3].push(ratio(sums.external_orders, 1.0, 1.0));
            series[4].push(ratio(sums.company_km, sums.company_trips, 1.0));
            series[5].push(round2(sums.hhhk_kg / 100_000.0));
        }

        Ok(ChartWidget::line()
            .labels(labels)
            .dataset(Dataset::new("Giờ/chuyến HHHK", std::mem::take(&mut series[0])))
            .dataset(Dataset::new("Chuyến xe thuê/ngày", std::mem::take(&mut series[1])))
            .dataset(Dataset::new("Tấn/chuyến HHHK", std::mem::take(&mut series[2])))
            .dataset(Dataset::new("Đơn hàng ngoài/ngày", std::mem::take(&mut series[3])))
            .dataset(Dataset::new("Km/chuyến xe công ty", std::mem::take(&mut series[4])))
            .dataset(Dataset::new(
                "Tổng sản lượng HHHK (trăm tấn)",
                std::mem::take(&mut series[5]),
            )))
    }
}

#[derive(db::FromRow)]
struct BillingChargeRow {
    total: f64,
    missing_price: bool,
    missing_weight: bool,
    locked: bool,
}

#[derive(Widget)]
pub struct BillingOverviewStatsWidget;

impl Widget for BillingOverviewStatsWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Doanh thu vận chuyển");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<BillingChargeRow> = db::query!(
            "SELECT c.total::double precision AS total,
                    (c.base_price IS NULL) AS missing_price,
                    COALESCE(o.chargeable_weight IS NULL, false) AS missing_weight,
                    EXISTS (
                        SELECT 1 FROM trip_settlements s
                        WHERE s.trip_id = t.id AND s.voided_at IS NULL
                    ) AS locked
             FROM trip_charges c
             JOIN trips t ON t.id = c.trip_id
             LEFT JOIN orders o ON o.id = t.order_id
             WHERE t.status <> 'cancelled'
               AND o.cancelled_at IS NULL
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) >= {from}
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) < {to}"
        )
        .select_as()
        .await?;

        let total_revenue: f64 = rows.iter().map(|row| row.total).sum();
        let locked_rows: Vec<&BillingChargeRow> = rows.iter().filter(|row| row.locked).collect();
        let unlocked_rows: Vec<&BillingChargeRow> = rows.iter().filter(|row| !row.locked).collect();
        let locked_total: f64 = locked_rows.iter().map(|row| row.total).sum();
        let unlocked_total: f64 = unlocked_rows.iter().map(|row| row.total).sum();
        let missing_price_count = rows.iter().filter(|row| row.missing_price).count();
        let missing_weight_count = rows.iter().filter(|row| row.missing_weight).count();

        Ok(StatsOverviewWidget::new([
            Stat::new("Tổng cước Hàng ngoài", format_vnd(total_revenue))
                .description(format!("{} chuyến có cước", rows.len())),
            Stat::new("Đơn thiếu giá / tải trọng", i64::try_from(missing_price_count)?).description(
                if missing_weight_count > 0 {
                    format!("{missing_weight_count} đơn chưa nhập trọng tải cước")
                } else {
                    "Theo dõi các đơn cần bổ sung đơn giá".to_owned()
                },
            ),
            Stat::new("Chưa khoá bảng kê", i64::try_from(unlocked_rows.len())?)
                .description(format!("{} chờ đối soát", format_vnd(unlocked_total))),
            Stat::new("Đã khoá bảng kê", i64::try_from(locked_rows.len())?)
                .description(format!("{} đã chốt", format_vnd(locked_total))),
        ]))
    }
}

#[derive(Widget)]
pub struct ExternalRevenueChartWidget;

impl Widget for ExternalRevenueChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Doanh thu theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<DailyMoneyRow> = db::query!(
            "SELECT to_char(COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COALESCE(SUM(c.total), 0)::double precision AS total
             FROM trip_charges c
             JOIN trips t ON t.id = c.trip_id
             LEFT JOIN orders o ON o.id = t.order_id
             WHERE t.status <> 'cancelled'
               AND o.cancelled_at IS NULL
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) >= {from}
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::area()
            .labels(labels)
            .dataset(Dataset::new("Doanh thu", values)))
    }
}

#[derive(Widget)]
pub struct ExternalMonthlyRevenueChartWidget;

impl Widget for ExternalMonthlyRevenueChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("So sánh cước Hàng ngoài theo tháng");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (today, _) = vn_now();
        let current_month = date(today.year(), today.month(), 1);
        let previous_month = current_month.minus(1.month());
        let two_months_ago = previous_month.minus(1.month());
        let next_month = current_month.plus(1.month());
        let from = vn_midnight(two_months_ago);
        let to = vn_midnight(next_month);

        let rows: Vec<PeriodMoneyRow> = db::query!(
            "SELECT to_char(COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM') AS period,
                    COALESCE(SUM(c.total), 0)::double precision AS total
             FROM trip_charges c
             JOIN trips t ON t.id = c.trip_id
             LEFT JOIN orders o ON o.id = t.order_id
             WHERE t.status <> 'cancelled'
               AND o.cancelled_at IS NULL
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) >= {from}
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let by_period: BTreeMap<String, f64> = rows.into_iter().map(|row| (row.period, row.total)).collect();
        let buckets = [two_months_ago, previous_month, current_month];
        let labels: Vec<String> = buckets
            .iter()
            .map(|day| format!("T{:02}/{}", day.month(), day.year()))
            .collect();
        let values: Vec<f64> = buckets
            .iter()
            .map(|day| {
                let key = format!("{:04}-{:02}", day.year(), day.month());
                by_period.get(&key).copied().unwrap_or(0.0)
            })
            .collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Cước Hàng ngoài (VNĐ)", values)))
    }
}

#[derive(Widget)]
pub struct VehicleKmOverCostTrendChartWidget<F = DashboardPeriodFilter>(PhantomData<fn() -> F>);

impl<F: halogen::action::Input + Sync> Widget for VehicleKmOverCostTrendChartWidget<F> {
    type User = User;
    type Filters = F;
    type Content = NullableChart;

    const HEADING: Option<&'static str> = Some("Tiền vượt KM theo tháng");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<NullableChart> {
        let window = context.chart_filter::<VehicleKmCycleWindow>();
        let month_count = window.months();
        let current_start = crate::actions::km_cycles::cycle_bounds_for(laravel::now().timestamp()).0;
        let current_day = current_start
            .in_tz(VIETNAM_TZ)
            .expect("Asia/Ho_Chi_Minh is a valid timezone")
            .date();

        let mut starts = Vec::with_capacity(month_count);
        let mut day = current_day;
        for _ in 0..month_count {
            starts.push(vn_noon(day));
            day = day.minus(1.month());
        }
        starts.reverse();

        let first = starts[0];
        let last = starts[month_count - 1];
        let rows: Vec<CycleFeeRow> = db::query!(
            "SELECT cycle_start,
                    COALESCE(SUM(over_fee), 0)::double precision AS total
             FROM vehicle_km_cycles
             WHERE tracks_km_over = true AND cycle_start >= {first} AND cycle_start <= {last}
             GROUP BY cycle_start"
        )
        .select_as()
        .await?;
        let totals: BTreeMap<i64, f64> = rows
            .into_iter()
            .map(|row| (row.cycle_start.as_second(), row.total))
            .collect();

        let labels: Vec<String> = starts
            .iter()
            .map(|start| {
                let month = start
                    .in_tz(VIETNAM_TZ)
                    .expect("Asia/Ho_Chi_Minh is a valid timezone")
                    .date()
                    .plus(1.month());
                let mut label = format!("T{:02}/{}", month.month(), month.year());
                if *start == current_start {
                    label.push_str(" (tạm tính)");
                }
                label
            })
            .collect();
        let data: Vec<Option<f64>> = starts
            .iter()
            .map(|start| totals.get(&start.as_second()).copied())
            .collect();
        let filter = Some(NullableChartFilter {
            value: window.value().to_owned(),
            options: [
                (VehicleKmCycleWindow::ThreeMonths, "3 tháng gần nhất"),
                (VehicleKmCycleWindow::SixMonths, "6 tháng gần nhất"),
                (VehicleKmCycleWindow::TwelveMonths, "1 năm gần nhất"),
            ]
            .into_iter()
            .map(|(option, label)| NullableChartFilterOption {
                value: option.value().to_owned(),
                label: label.to_owned(),
            })
            .collect(),
        });

        Ok(NullableChart {
            chart_type: "bar".to_owned(),
            labels,
            datasets: vec![NullableDataset {
                label: "Tiền vượt KM (VNĐ)".to_owned(),
                data,
            }],
            filter,
        })
    }
}

#[derive(Widget)]
pub struct TopCustomerBillingWidget;

impl Widget for TopCustomerBillingWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Khách hàng doanh thu cao nhất");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<CustomerMoneyRow> = db::query!(
            "SELECT COALESCE(NULLIF(TRIM(cu.code), ''), cu.name, 'Khác') AS customer_name,
                    COALESCE(SUM(c.total), 0)::double precision AS total
             FROM trip_charges c
             JOIN trips t ON t.id = c.trip_id
             LEFT JOIN orders o ON o.id = t.order_id
             LEFT JOIN customers cu ON cu.id = c.customer_id
             WHERE t.status <> 'cancelled'
               AND o.cancelled_at IS NULL
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) >= {from}
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) < {to}
             GROUP BY COALESCE(NULLIF(TRIM(cu.code), ''), cu.name, 'Khác')
             ORDER BY total DESC
             LIMIT 5"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.customer_name.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::bar()
            .horizontal()
            .labels(labels)
            .dataset(Dataset::new("Doanh thu", values)))
    }
}
