use halogen::{Icon, NavigationItem, Panel};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::{Date, date};

use crate::admin::AdminNavGroup;
use crate::admin::pages::{
    driver_duty, driver_monthly_km, driver_shift_calendar, driver_timesheet, google_map_tracking, vehicle_km,
    vehicle_km_cycle,
};
use crate::admin::resources::ActivityLogResource;
use crate::models::{AdminPolicy, User};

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

/// Đăng ký Dashboard, 5 trang báo cáo, `ActivityLogResource` và trang `GoogleMapTracking` vào Panel `/admin`.
pub fn register_dashboard_reports_and_maps(panel: Panel<User, halogen::Admin>) -> Panel<User, halogen::Admin> {
    panel
        .resource::<ActivityLogResource>()
        .authenticated_routes(|route| {
            route.get("/driver-duty-reports", driver_duty::show);
            route.get("/driver-monthly-km-reports", driver_monthly_km::show);
            route.get("/driver-shifts/calendar", driver_shift_calendar::show);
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
            route.get("/driver-timesheet-reports", driver_timesheet::show);
            route.get("/driver-timesheet-reports/export", driver_timesheet::export);
            route.get("/vehicle-km-reports", vehicle_km::show);
            route.get("/vehicle-km-cycle-reports", vehicle_km_cycle::show);
            route.post(
                "/vehicle-km-cycle-reports/{cycle}/limit",
                vehicle_km_cycle::update_limit,
            );
            route.post("/vehicle-km-cycle-reports/import", vehicle_km_cycle::import);
            route.post("/vehicle-km-cycle-reports/import-start-km", vehicle_km_cycle::import);
            google_map_tracking::routes(route);
        })
        .navigation_item(
            NavigationItem::new("Ca trực lái xe")
                .url("/admin/driver-duty-reports")
                .icon(Icon::ClipboardList)
                .group(AdminNavGroup::Operations)
                .sort(4)
                .visible_for(AdminPolicy::view_driver_duty_report),
        )
        .navigation_item(
            NavigationItem::new("Báo cáo tài xế")
                .url("/admin/driver-monthly-km-reports")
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
                .url("/admin/vehicle-km-reports")
                .icon(Icon::ChartColumn)
                .group(AdminNavGroup::Maintenance)
                .sort(0)
                .visible_for(AdminPolicy::view_vehicle_km_report),
        )
        .navigation_item(
            NavigationItem::new("Chốt KM over")
                .url("/admin/vehicle-km-cycle-reports")
                .icon(Icon::Calculator)
                .group(AdminNavGroup::Operations)
                .sort(6)
                .visible_for(AdminPolicy::view_vehicle_km_cycle),
        )
}
