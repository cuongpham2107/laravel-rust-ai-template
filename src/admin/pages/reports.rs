use std::collections::BTreeMap;

use halogen::{Icon, NavigationItem, Panel};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};

use crate::admin::AdminNavGroup;
use crate::admin::pages::{
    driver_duty, driver_monthly_km, driver_shift_calendar, driver_timesheet, google_map_tracking, trip_timeline,
    vehicle_km, vehicle_km_cycle,
};
use crate::admin::resources::ActivityLogResource;
use crate::models::{AdminPolicy, User};
use halogen::table::FilterValue;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[laravel::query]
pub struct ReportQuery {
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub station: Option<String>,
    pub tab: Option<String>,
    pub search: Option<String>,
    pub plate: Option<String>,
    pub page: Option<usize>,
    pub per_page: Option<usize>,
    pub background: Option<String>,
}

/// Các lựa chọn năm cho bộ lọc bảng nguồn của báo cáo.
pub fn year_options() -> Vec<(i32, String)> {
    (2020..=2035).map(|year| (year, year.to_string())).collect()
}

/// Các lựa chọn tháng cho bộ lọc bảng nguồn của báo cáo.
pub fn month_options() -> Vec<(i32, String)> {
    (1..=12).map(|month| (month, format!("Tháng {month}"))).collect()
}

/// Các lựa chọn ngày cho bộ lọc bảng nguồn của báo cáo.
pub fn day_options() -> Vec<(i32, String)> {
    (1..=31).map(|day| (day, day.to_string())).collect()
}

pub fn vn_today() -> Date {
    laravel::now()
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .date()
}

pub fn period(year: Option<i32>, month: Option<u8>) -> (i32, u8) {
    let today = vn_today();
    let year = year.unwrap_or_else(|| i32::from(today.year()));
    let month = month
        .filter(|month| (1..=12).contains(month))
        .unwrap_or_else(|| u8::try_from(today.month()).unwrap_or(1));
    (year, month)
}

/// Đọc `(year, month, day)` từ `filter[year]`/`filter[month]`/`filter[day]`, mặc định kỳ hiện tại theo giờ Việt Nam.
pub fn selected_period(filters: &BTreeMap<String, FilterValue>) -> (i32, u8, Option<u8>) {
    let value = |key: &str| {
        filters
            .get(key)
            .and_then(FilterValue::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    let year = value("year").and_then(|value| value.parse::<i32>().ok());
    let month = value("month").and_then(|value| value.parse::<u8>().ok());
    let day = value("day")
        .and_then(|value| value.parse::<u8>().ok())
        .filter(|day| (1..=31).contains(day));
    let (year, month) = period(year, month);
    (year, month, day)
}

pub fn selected_date_bounds(year: i32, month: u8, day: Option<u8>) -> (Date, Date) {
    if let Some(day) = day {
        let selected = date(
            i16::try_from(year).unwrap_or(2000),
            i8::try_from(month).unwrap_or(1),
            i8::try_from(day).unwrap_or(1),
        );
        (selected, selected)
    } else {
        month_range(year, month)
    }
}

pub fn month_range(year: i32, month: u8) -> (Date, Date) {
    let year = i16::try_from(year).unwrap_or(2000);
    let month = i8::try_from(month).unwrap_or(1);
    let first = date(year, month, 1);
    let last = first.plus(1.month()).yesterday().unwrap_or(first);
    (first, last)
}

pub fn next_month_first(year: i32, month: u8) -> Date {
    let year = i16::try_from(year).unwrap_or(2000);
    let month = i8::try_from(month).unwrap_or(1);
    date(year, month, 1).plus(1.month())
}

pub fn filter_text<'a>(filters: &'a BTreeMap<String, FilterValue>, name: &str) -> Option<&'a str> {
    filters
        .get(name)
        .and_then(FilterValue::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Chuẩn hóa biển số (bỏ dấu gạch/chấm, không phân biệt hoa thường) để tìm kiếm.
pub fn normalize_plate(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase()
}

pub fn plate_matches(plate: &str, search: &str) -> bool {
    let needle = normalize_plate(search);
    needle.is_empty() || normalize_plate(plate).contains(&needle)
}

pub fn text_matches(value: &str, search: &str) -> bool {
    let needle = search.trim().to_lowercase();
    needle.is_empty() || value.to_lowercase().contains(&needle)
}

pub async fn require_permission(user: &User, permission: &str) -> laravel::Result<()> {
    if !user.has_permission(permission).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền truy cập chức năng này."));
    }
    Ok(())
}

pub fn credit_symbol(credit: Option<crate::models::ShiftType>, is_short: bool) -> &'static str {
    use crate::models::ShiftType;
    if is_short {
        return "!";
    }
    match credit {
        Some(ShiftType::Full) => "X",
        Some(ShiftType::MorningHalf) => "X/2",
        Some(ShiftType::NightHalf) => "Y/2",
        None => "!",
    }
}

/// Giới hạn mặc định cho bảng nguồn `PageTable::source`.
pub fn source_per_page() -> u64 {
    25
}

/// Sắp xếp các dòng theo các cấp `(field, direction)` của `SourceQuery`.
pub fn apply_sorts<T>(
    rows: &mut [T],
    sorts: &[(&'static str, halogen::table::SortDirection)],
    compare: impl Fn(&T, &T, &'static str) -> std::cmp::Ordering,
) {
    use std::cmp::Ordering;

    rows.sort_by(|left, right| {
        for &(field, direction) in sorts {
            let order = compare(left, right, field);
            if order != Ordering::Equal {
                return if direction == halogen::table::SortDirection::Desc {
                    order.reverse()
                } else {
                    order
                };
            }
        }
        Ordering::Equal
    });
}

/// Lấy một trang `SourcePage` từ danh sách đã lọc và sắp xếp.
pub fn source_page<T>(rows: Vec<T>, offset: u64, per_page: u64) -> halogen::table::SourcePage<T> {
    let total = u64::try_from(rows.len()).unwrap_or(u64::MAX);
    let rows = rows
        .into_iter()
        .skip(usize::try_from(offset).unwrap_or(usize::MAX))
        .take(usize::try_from(per_page).unwrap_or(usize::MAX))
        .collect();
    halogen::table::SourcePage {
        rows,
        total: Some(total),
    }
}

pub fn source_page_size(query: &halogen::table::SourceQuery) -> (u64, u64) {
    (query.offset(), query.per_page.max(1))
}

/// Đăng ký Dashboard, 5 trang báo cáo, `ActivityLogResource` và trang `GoogleMapTracking` vào Panel `/admin`.
pub fn register_dashboard_reports_and_maps(panel: Panel<User, halogen::Admin>) -> Panel<User, halogen::Admin> {
    panel
        .resource::<ActivityLogResource>()
        .page::<vehicle_km::VehicleKmReport>()
        .page::<vehicle_km::VehicleKmReportsAlias>()
        .page::<vehicle_km_cycle::VehicleKmCycleReport>()
        .page::<vehicle_km_cycle::VehicleKmCycleReportsAlias>()
        .page::<driver_monthly_km::DriverMonthlyKmReport>()
        .page::<driver_monthly_km::DriverMonthlyKmReportsAlias>()
        .page::<driver_duty::DriverDutyReport>()
        .page::<driver_duty::DriverDutyReportsAlias>()
        .page::<trip_timeline::TripTimeline>()
        .authenticated_routes(|route| {
            route.get("/driver-shifts/calendar", driver_shift_calendar::show);
            route.get("/driver-timesheet-reports", driver_timesheet::show);
            route.get("/driver-timesheet-reports/export", driver_timesheet::export);
            route.get("/driver-monthly-km-reports/export", driver_monthly_km::export);
            route.get(
                "/driver-monthly-km-reports/export/{export_id}/status",
                driver_monthly_km::export_status,
            );
            route.get(
                "/driver-monthly-km-reports/exports/{export_id}/status",
                driver_monthly_km::export_status,
            );
            route.get(
                "/driver-monthly-km-reports/export/{export_id}/download",
                driver_monthly_km::export_download,
            );
            route.get(
                "/driver-monthly-km-reports/exports/{export_id}/download",
                driver_monthly_km::export_download,
            );
            route.get(
                "/driver-monthly-km-reports/trips/{trip}/timeline",
                driver_monthly_km::timeline,
            );
            route.get(
                "/driver-monthly-km-reports/{trip}/timeline",
                driver_monthly_km::timeline,
            );
            route.get("/driver-duty-report/export", driver_duty::export);
            route.get("/driver-duty-reports/export", driver_duty::export);
            route.get("/vehicle-km-report/export", vehicle_km::export);
            route.get("/vehicle-km-reports/export", vehicle_km::export);
            route.get("/vehicle-km-cycle-report/export", vehicle_km_cycle::export);
            route.get("/vehicle-km-cycle-reports/export", vehicle_km_cycle::export);
            route.post(
                "/vehicle-km-cycle-reports/{cycle}/limit",
                vehicle_km_cycle::update_limit,
            );
            route.post("/vehicle-km-cycle-reports/import", vehicle_km_cycle::import);
            route.post("/vehicle-km-cycle-reports/import-start-km", vehicle_km_cycle::import);
            route.get("/trips/{trip}/timeline", trip_timeline::show);
            google_map_tracking::routes(route);
        })
        .navigation_item(
            NavigationItem::new("Ca trực lái xe")
                .url("/admin/driver-duty-report")
                .icon(Icon::ClipboardList)
                .group(AdminNavGroup::Operations)
                .sort(4)
                .visible_for(AdminPolicy::view_driver_duty_report),
        )
        .navigation_item(
            NavigationItem::new("Báo cáo tài xế")
                .url("/admin/driver-monthly-km-report")
                .icon(Icon::Truck)
                .group(AdminNavGroup::Operations)
                .sort(5)
                .visible_for(AdminPolicy::view_driver_monthly_km_report),
        )
        .navigation_item(
            NavigationItem::new("Bảng công lái xe")
                .url("/admin/driver-timesheet-reports")
                .icon(Icon::CalendarDays)
                .group(AdminNavGroup::Operations)
                .sort(6)
                .visible_for(AdminPolicy::view_driver_timesheet_report),
        )
        .navigation_item(
            NavigationItem::new("Báo cáo km xe")
                .url("/admin/vehicle-km-report")
                .icon(Icon::ChartColumn)
                .group(AdminNavGroup::Maintenance)
                .sort(0)
                .visible_for(AdminPolicy::view_vehicle_km_report),
        )
        .navigation_item(
            NavigationItem::new("Chốt KM over")
                .url("/admin/vehicle-km-cycle-report")
                .icon(Icon::Calculator)
                .group(AdminNavGroup::Operations)
                .sort(6)
                .visible_for(AdminPolicy::view_vehicle_km_cycle),
        )
}
