use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::admin::pages::reports::{month_range, next_month_first, period};
use crate::models::{Driver, DriverShift, DriverShiftPolicy, ShiftType, ShiftVehicle, TripLeg, User};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[laravel::query]
pub struct ShiftCalendarQuery {
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub driver_id: Option<u64>,
    pub shift_type: Option<String>,
}

#[derive(Serialize)]
struct CalendarDriverRow {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct CalendarShiftRow {
    id: u64,
    driver_id: u64,
    driver_name: String,
    shift_type: &'static str,
    shift_type_label: &'static str,
    started_at: laravel::time::Timestamp,
    ended_at: Option<laravel::time::Timestamp>,
    work_date: String,
    total_km: String,
    loaded_km: String,
    empty_km: String,
    status: &'static str,
    vehicles: Vec<String>,
}

fn shift_type_slug(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "full",
        ShiftType::MorningHalf => "morning_half",
        ShiftType::NightHalf => "night_half",
    }
}

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ca",
        ShiftType::MorningHalf => "Nửa ca sáng",
        ShiftType::NightHalf => "Nửa ca đêm",
    }
}

fn parse_shift_type(raw: &str) -> Option<ShiftType> {
    match raw.trim() {
        "full" => Some(ShiftType::Full),
        "morning_half" => Some(ShiftType::MorningHalf),
        "night_half" => Some(ShiftType::NightHalf),
        _ => None,
    }
}

fn previous_month(year: i32, month: u8) -> (i32, u8) {
    if month <= 1 { (year - 1, 12) } else { (year, month - 1) }
}

fn next_month(year: i32, month: u8) -> (i32, u8) {
    if month >= 12 { (year + 1, 1) } else { (year, month + 1) }
}

fn calendar_url(year: i32, month: u8, driver_id: Option<u64>, shift_type: Option<&str>) -> String {
    let mut url = format!("/admin/driver-shifts/calendar?year={year}&month={month}");
    if let Some(driver_id) = driver_id {
        url.push_str(&format!("&driver_id={driver_id}"));
    }
    if let Some(shift_type) = shift_type {
        url.push_str(&format!("&shift_type={shift_type}"));
    }
    url
}

/// Trang lịch ca trực lái xe theo tháng giờ Việt Nam, cho phép lọc tài xế/loại ca và xem chi tiết ca.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ShiftCalendarQuery>,
) -> laravel::Result<Page> {
    if !DriverShiftPolicy::view_any(&user).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xem lịch ca trực."));
    }

    let (year, month) = period(query.year, query.month);
    let (first, _) = month_range(year, month);
    let next = next_month_first(year, month);
    let from_ts = first
        .at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp();
    let to_ts = next
        .at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp();

    let mut query_builder = DriverShift::query()
        .filter(DriverShift::started_at.ge(from_ts) & DriverShift::started_at.lt(to_ts))
        .with((
            DriverShift::driver.with(Driver::user),
            DriverShift::legs.with(TripLeg::trip),
            DriverShift::vehicles.with(ShiftVehicle::vehicle),
        ))
        .order_by(DriverShift::started_at.asc());
    if let Some(driver_id) = query.driver_id {
        query_builder = query_builder.filter(DriverShift::driver_id.eq(driver_id));
    }
    if let Some(shift_type) = query.shift_type.as_deref().and_then(parse_shift_type) {
        query_builder = query_builder.filter(DriverShift::shift_type.eq(shift_type));
    }
    let shifts = query_builder.get().await?;

    let mut drivers = Driver::query()
        .with(Driver::user)
        .get()
        .await?
        .into_iter()
        .map(|driver| {
            let name = driver
                .user
                .try_loaded()
                .map_or_else(|| format!("Lái xe #{}", driver.id), |user| user.name.clone());
            CalendarDriverRow { id: driver.id, name }
        })
        .collect::<Vec<_>>();
    drivers.sort_by(|left, right| left.name.cmp(&right.name));

    let shift_rows = shifts
        .into_iter()
        .map(|shift| {
            let mut total = Decimal::from(0);
            let mut loaded = Decimal::from(0);
            let mut empty = Decimal::from(0);
            for leg in shift.legs.iter() {
                total += leg.total_km.clone();
                loaded += leg.loaded_km.clone();
                empty += leg.empty_km.clone();
            }
            let driver_name = shift
                .driver
                .try_loaded()
                .and_then(|driver| driver.user.try_loaded())
                .map_or_else(|| format!("Lái xe #{}", shift.driver_id), |user| user.name.clone());
            let vehicles = shift
                .vehicles
                .iter()
                .filter_map(|item| item.vehicle.try_loaded().map(|vehicle| vehicle.plate_number.clone()))
                .collect::<Vec<_>>();
            CalendarShiftRow {
                id: shift.id,
                driver_id: shift.driver_id,
                driver_name,
                shift_type: shift_type_slug(shift.shift_type),
                shift_type_label: shift_type_label(shift.shift_type),
                started_at: shift.started_at,
                ended_at: shift.ended_at,
                work_date: shift.work_date.to_string(),
                total_km: total.to_string(),
                loaded_km: loaded.to_string(),
                empty_km: empty.to_string(),
                status: if shift.ended_at.is_none() {
                    "active"
                } else {
                    "completed"
                },
                vehicles,
            }
        })
        .collect::<Vec<_>>();

    let (prev_year, prev_month) = previous_month(year, month);
    let (next_year, next_month) = next_month(year, month);
    let selected_driver_id = query.driver_id;
    let selected_shift_type = query.shift_type;
    let shift_type_filter = selected_shift_type.as_deref();
    let prev_url = calendar_url(prev_year, prev_month, selected_driver_id, shift_type_filter);
    let next_url = calendar_url(next_year, next_month, selected_driver_id, shift_type_filter);

    Ok(inertia::render(
        "Admin/DriverShiftCalendar",
        props! {
            year => year,
            month => month,
            month_label => format!("Tháng {month}/{year}"),
            prev_url => prev_url,
            next_url => next_url,
            drivers => drivers,
            shifts => shift_rows,
            selected_driver_id => selected_driver_id,
            selected_shift_type => selected_shift_type.clone(),
            table_url => "/admin/driver-shifts",
            calendar_url => calendar_url(year, month, selected_driver_id, shift_type_filter),
        },
    ))
}
