use halogen::widgets::{ChartWidget, Context, Dataset, Stat, StatsOverviewWidget, Widget};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, date};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Document, Order, Trip, TripKmReport, TripLeg, TripSettlement, User, VehicleKmCycle};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const EXPIRING_DAYS: i64 = 30;

/// Thống kê tổng quan vận hành của Dashboard, tính theo ngày và tháng giờ Việt Nam.
#[derive(Clone, Debug)]
pub struct DashboardStats {
    pub today_trips: usize,
    pub month_trips: usize,
    pub month_km: Decimal,
    pub pending_handovers: usize,
    pub pending_km_reports: usize,
    pub expiring_documents: usize,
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

/// Thống kê vận hành cho Dashboard.
pub async fn dashboard_stats() -> laravel::Result<DashboardStats> {
    let (today, month_start) = vn_now();
    let today_start = vn_midnight(today);
    let tomorrow_start = vn_midnight(today.plus(1.day()));
    let month_start_ts = vn_midnight(month_start);
    let month_end = month_start.plus(1.month());
    let month_end_ts = vn_midnight(month_end);

    let today_trips = Trip::query()
        .filter(Trip::completed_at.ge(today_start) & Trip::completed_at.lt(tomorrow_start))
        .count()
        .await?;

    let month_trips_rows = Trip::query()
        .filter(Trip::completed_at.ge(month_start_ts) & Trip::completed_at.lt(month_end_ts))
        .get()
        .await?;
    let month_trip_ids: Vec<u64> = month_trips_rows.iter().map(|trip| trip.id).collect();

    let month_km = if month_trip_ids.is_empty() {
        Decimal::from(0)
    } else {
        let legs = TripLeg::query()
            .filter(TripLeg::trip_id.is_in(&month_trip_ids))
            .get()
            .await?;
        legs.iter()
            .fold(Decimal::from(0), |total, leg| total + &leg.loaded_km + &leg.empty_km)
    };

    let pending_handovers = Trip::query()
        .filter(Trip::status.eq(crate::models::TripStatus::Handover))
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

    Ok(DashboardStats {
        today_trips: usize::try_from(today_trips)?,
        month_trips: month_trip_ids.len(),
        month_km,
        pending_handovers: usize::try_from(pending_handovers)?,
        pending_km_reports: usize::try_from(pending_km_reports)?,
        expiring_documents: usize::try_from(expiring_documents)?,
    })
}

/// Người dùng có được xem nhóm widget tài chính (Cước vận chuyển) hay không.
pub async fn can_view_financial_widgets(user: &User) -> laravel::Result<bool> {
    crate::models::AdminPolicy::view_financial_widgets(user).await
}

#[derive(Widget)]
pub struct OperationalStatsWidget;

impl Widget for OperationalStatsWidget {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Thống kê vận hành");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let stats = dashboard_stats().await?;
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
        ]))
    }
}

#[derive(Widget)]
pub struct DocumentExpiryAlertWidget;

impl Widget for DocumentExpiryAlertWidget {
    type User = User;
    type Filters = ();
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
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Việc điều phối cần xử lý");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let stats = dashboard_stats().await?;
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
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng chuyến theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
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
pub struct KmTrendChartWidget;

impl Widget for KmTrendChartWidget {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng km theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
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
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xu hướng giờ chạy theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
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
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Xe thuê ngoài theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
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
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Sản lượng hàng hóa theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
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
    type Filters = ();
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
pub struct BillingOverviewStatsWidget;

impl Widget for BillingOverviewStatsWidget {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Doanh thu vận chuyển");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));

        let settlements = TripSettlement::query()
            .filter(
                TripSettlement::voided_at.is_null()
                    & TripSettlement::settled_at.ge(from)
                    & TripSettlement::settled_at.lt(to),
            )
            .get()
            .await?;
        let revenue = settlements
            .iter()
            .fold(Decimal::from(0), |total, settlement| total + &settlement.total);
        let trip_count = Trip::query()
            .filter(Trip::completed_at.ge(from) & Trip::completed_at.lt(to))
            .count()
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::new("Doanh thu tháng này", revenue.to_f64().unwrap_or(0.0)),
            Stat::new("Phiếu chốt cước", i64::try_from(settlements.len())?),
            Stat::new("Chuyến hoàn thành", i64::try_from(trip_count)?),
        ]))
    }
}

#[derive(Widget)]
pub struct ExternalRevenueChartWidget;

impl Widget for ExternalRevenueChartWidget {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Doanh thu theo ngày");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
        let rows: Vec<DailyMoneyRow> = db::query!(
            "SELECT to_char(s.settled_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD') AS day,
                    COALESCE(SUM(s.total), 0)::double precision AS total
             FROM trip_settlements s
             WHERE s.voided_at IS NULL AND s.settled_at >= {from} AND s.settled_at < {to}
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
pub struct TopCustomerBillingWidget;

impl Widget for TopCustomerBillingWidget {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Khách hàng doanh thu cao nhất");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (_, month_start) = vn_now();
        let from = vn_midnight(month_start);
        let to = vn_midnight(month_start.plus(1.month()));
        let rows: Vec<CustomerMoneyRow> = db::query!(
            "SELECT s.customer_name AS customer_name,
                    COALESCE(SUM(s.total), 0)::double precision AS total
             FROM trip_settlements s
             WHERE s.voided_at IS NULL AND s.settled_at >= {from} AND s.settled_at < {to}
             GROUP BY s.customer_name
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
