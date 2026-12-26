use std::collections::{BTreeMap, BTreeSet, HashSet};

use halogen::widgets::{ChartWidget, Context, Dataset, Stat, StatsOverviewWidget, Widget};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::admin::pages::dashboard::DashboardPeriodFilter;
use crate::models::{
    Document, Driver, DriverShift, Order, OrderStatus, Trip, TripKmReport, TripLeg, TripStatus, User, Vehicle,
    VehicleAvailability, VehicleKmCycle, VehicleOwnership,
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

/// Hàng thẻ tóm tắt ca trực lái xe hiển thị trên báo cáo trực ca.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DriverDutySummaryWidget {
    pub total_shifts: usize,
    pub total_credit_x: f64,
    pub total_work_hours: f64,
    pub total_wait_hours: f64,
    pub total_km_reports: usize,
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
        let (from, to) = context.filters().bounds();
        let rows: Vec<LabelCountRow> = db::query!(
            "SELECT CASE WHEN o.order_type = 'HHHK' THEN 'HHHK' ELSE 'Hàng ngoài' END AS label,
                    COUNT(*)::bigint AS total
             FROM orders o
             WHERE o.cancelled_at IS NULL
               AND ((o.planned_loading_at >= {from} AND o.planned_loading_at < {to})
                    OR (o.planned_loading_at IS NULL AND o.created_at >= {from} AND o.created_at < {to}))
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.label.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total as f64).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Số đơn", values)))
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

    const HEADING: Option<&'static str> = Some("Sản lượng hàng hóa theo ngày");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<DailyKmRow> = db::query!(
            "SELECT to_char(t.completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COALESCE(SUM(COALESCE(o.chargeable_weight, o.total_weight, 0)), 0)::double precision AS total
             FROM trips t
             INNER JOIN orders o ON o.id = t.order_id
             WHERE t.completed_at >= {from} AND t.completed_at < {to}
               AND o.order_type = 'HHHK'
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.day.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::area()
            .labels(labels)
            .dataset(Dataset::new("Sản lượng", values)))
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
        let (from, to) = context.filters().bounds();
        let mut series: BTreeMap<String, [f64; 6]> = BTreeMap::new();

        let trips: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(completed_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM trips
             WHERE completed_at >= {from} AND completed_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;
        for row in trips {
            series.entry(row.day).or_default()[0] = row.total as f64;
        }

        let km_rows: Vec<DailyKmRow> = db::query!(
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
        for row in km_rows {
            series.entry(row.day).or_default()[1] = row.total;
        }

        let shifts: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(started_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM driver_shifts
             WHERE started_at >= {from} AND started_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;
        for row in shifts {
            series.entry(row.day).or_default()[2] = row.total as f64;
        }

        let orders: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(COALESCE(planned_loading_at, created_at) AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM orders
             WHERE cancelled_at IS NULL
               AND ((planned_loading_at >= {from} AND planned_loading_at < {to})
                    OR (planned_loading_at IS NULL AND created_at >= {from} AND created_at < {to}))
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;
        for row in orders {
            series.entry(row.day).or_default()[3] = row.total as f64;
        }

        let km_reports: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM trip_km_reports
             WHERE created_at >= {from} AND created_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;
        for row in km_reports {
            series.entry(row.day).or_default()[4] = row.total as f64;
        }

        let overtime: Vec<DailyTripRow> = db::query!(
            "SELECT to_char(created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COUNT(*)::bigint AS total
             FROM overtime_registrations
             WHERE created_at >= {from} AND created_at < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;
        for row in overtime {
            series.entry(row.day).or_default()[5] = row.total as f64;
        }

        let labels: Vec<String> = series.keys().cloned().collect();
        let values_at = |index: usize| -> Vec<f64> { series.values().map(|values| values[index]).collect() };

        Ok(ChartWidget::line()
            .labels(labels)
            .dataset(Dataset::new("Chuyến", values_at(0)))
            .dataset(Dataset::new("Km", values_at(1)))
            .dataset(Dataset::new("Ca trực", values_at(2)))
            .dataset(Dataset::new("Đơn hàng", values_at(3)))
            .dataset(Dataset::new("Báo sai km", values_at(4)))
            .dataset(Dataset::new("Tăng ca", values_at(5))))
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
pub struct VehicleKmOverCostTrendChartWidget;

impl Widget for VehicleKmOverCostTrendChartWidget {
    type User = User;
    type Filters = DashboardPeriodFilter;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Tiền vượt KM theo tháng");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().bounds();
        let rows: Vec<PeriodMoneyRow> = db::query!(
            "SELECT to_char(cycle_start AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM') AS period,
                    COALESCE(SUM(over_fee), 0)::double precision AS total
             FROM vehicle_km_cycles
             WHERE tracks_km_over = true AND cycle_start >= {from} AND cycle_start < {to}
             GROUP BY 1
             ORDER BY 1"
        )
        .select_as()
        .await?;

        let labels: Vec<String> = rows.iter().map(|row| row.period.clone()).collect();
        let values: Vec<f64> = rows.iter().map(|row| row.total).collect();

        Ok(ChartWidget::bar()
            .labels(labels)
            .dataset(Dataset::new("Tiền vượt", values)))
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
            "SELECT COALESCE(cu.name, 'Khác') AS customer_name,
                    COALESCE(SUM(c.total), 0)::double precision AS total
             FROM trip_charges c
             JOIN trips t ON t.id = c.trip_id
             LEFT JOIN orders o ON o.id = t.order_id
             LEFT JOIN customers cu ON cu.id = c.customer_id
             WHERE t.status <> 'cancelled'
               AND o.cancelled_at IS NULL
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) >= {from}
               AND COALESCE(t.completed_at, t.delivered_at, t.started_at, t.planned_at, o.planned_loading_at, t.created_at) < {to}
             GROUP BY COALESCE(cu.name, 'Khác')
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
