use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{self, Date};
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{Driver, DriverShift, ShiftType, ShiftVehicle, WorkShift};
use crate::support::km::{ShiftWindow, ShiftWork};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const SHIFT_PARITY_REFERENCE_ODD_DATE: (i16, i8, i8) = (2026, 10, 1);

/// Một ngày công của một lái xe trong bảng công tháng.
#[derive(Clone, Debug, PartialEq)]
pub struct DayEntry {
    pub credit: Option<ShiftType>,
    pub credit_value: Decimal,
    pub is_short: bool,
    pub is_mismatch: bool,
}

/// Tổng hợp một ngày trong tháng cho các dòng tổng cuối bảng công.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DailyTotal {
    pub day: i8,
    pub full: usize,
    pub morning_half: usize,
    pub night_half: usize,
    pub day_total: usize,
    pub night_total: usize,
}

/// Một dòng dữ liệu chấm vào/ra gốc của ca trên app.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RawShift {
    pub shift_id: u64,
    pub driver_id: u64,
    pub employee_code: Option<String>,
    pub driver_name: String,
    pub plate: Option<String>,
    pub date: String,
    pub day: i8,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub check_in: String,
    pub check_out: Option<String>,
    pub day_hours: f64,
    pub night_hours: f64,
    pub picked: ShiftType,
    pub computed: Option<ShiftType>,
    pub is_short: bool,
    pub is_mismatch: bool,
    pub mismatch_note: Option<String>,
}

/// Một dòng lái xe trong bảng công tháng, các ngày được gộp theo `support::km::ShiftWork::work_date`.
pub struct DriverTimesheetRow {
    pub driver_id: u64,
    pub employee_code: Option<String>,
    pub driver_name: String,
    pub days: BTreeMap<i8, DayEntry>,
    pub total_credit: Decimal,
}

/// Bảng công tổng hợp của toàn bộ lái xe trong một tháng.
pub struct MonthlyTimesheet {
    pub year: i32,
    pub month: u8,
    pub rows: Vec<DriverTimesheetRow>,
    pub daily_totals: Vec<DailyTotal>,
    pub raw_shifts: Vec<RawShift>,
}

#[derive(Default)]
struct DayAccumulator {
    has_day: bool,
    has_night: bool,
    has_mismatch: bool,
}

struct DriverAccumulator {
    employee_code: Option<String>,
    driver_name: String,
    days: BTreeMap<i8, DayAccumulator>,
    shifts: Vec<RawShift>,
}

/// Tính ca chẵn/lẻ cho một thời điểm theo mốc 01/10/2026 là ca lẻ và giờ Việt Nam 08:00–08:00.
#[must_use]
pub fn work_shift_for(at: Timestamp) -> WorkShift {
    let (year, month, day) = SHIFT_PARITY_REFERENCE_ODD_DATE;
    let reference = civil::date(year, month, day);
    let days_since_reference = shift_day(at)
        .since(reference)
        .expect("civil dates always diff")
        .get_days();

    if days_since_reference.rem_euclid(2) == 0 {
        WorkShift::Odd
    } else {
        WorkShift::Even
    }
}

/// Tổng hợp bảng công tháng cho toàn bộ lái xe, gộp hai nửa ca trong ngày và sắp xếp theo số
/// trong mã nhân viên.
pub async fn monthly_timesheet(year: i32, month: u8, station: Option<&str>) -> laravel::Result<MonthlyTimesheet> {
    let first_day = month_first_day(year, month)?;
    let next_month = first_day.plus(1.month());

    let shifts = DriverShift::query()
        .filter(DriverShift::work_date.ge(first_day))
        .filter(DriverShift::work_date.lt(next_month))
        .with((
            DriverShift::driver.with(Driver::user),
            DriverShift::vehicles.with(ShiftVehicle::vehicle),
        ))
        .oldest(DriverShift::started_at)
        .get()
        .await?;

    let mut drivers: BTreeMap<u64, DriverAccumulator> = BTreeMap::new();
    let as_of = laravel::now().timestamp();

    for shift in &shifts {
        if let Some(station) = station
            && shift.driver.station.as_deref() != Some(station)
        {
            continue;
        }

        let work = ShiftWork::classify(&ShiftWindow {
            shift_id: shift.id,
            started_at: shift.started_at,
            ended_at: shift.ended_at,
            as_of,
        });
        let driver_user = shift.driver.user.try_loaded();
        let employee_code = driver_user.and_then(|user| user.employee_code.clone());
        let driver_name = driver_user
            .map(|user| user.name.clone())
            .unwrap_or_else(|| format!("Lái xe #{}", shift.driver_id));
        let plate = shift
            .vehicles
            .iter()
            .find_map(|item| item.vehicle.try_loaded().map(|vehicle| vehicle.plate_number.clone()));

        let accumulator = drivers.entry(shift.driver_id).or_insert_with(|| DriverAccumulator {
            employee_code: employee_code.clone(),
            driver_name: driver_name.clone(),
            days: BTreeMap::new(),
            shifts: Vec::new(),
        });

        let day = work.work_date.day();
        let day_accumulator = accumulator.days.entry(day).or_default();
        match work.credit {
            Some(ShiftType::Full) => {
                day_accumulator.has_day = true;
                day_accumulator.has_night = true;
            }
            Some(ShiftType::MorningHalf) => day_accumulator.has_day = true,
            Some(ShiftType::NightHalf) => day_accumulator.has_night = true,
            None => {}
        }

        let is_short = work.credit.is_none();
        let is_mismatch = Some(shift.shift_type) != work.credit;
        if is_mismatch && !is_short {
            day_accumulator.has_mismatch = true;
        }
        let mismatch_note = match (is_short, is_mismatch) {
            (true, _) => Some("Thiếu giờ, không tính công".to_owned()),
            (false, true) => Some("Lệch ca chọn trên app".to_owned()),
            (false, false) => None,
        };

        accumulator.shifts.push(RawShift {
            shift_id: shift.id,
            driver_id: shift.driver_id,
            employee_code: employee_code.clone(),
            driver_name: driver_name.clone(),
            plate,
            date: work.work_date.to_string(),
            day,
            started_at: shift.started_at,
            ended_at: shift.ended_at,
            check_in: format_local_datetime(shift.started_at),
            check_out: shift.ended_at.map(format_local_datetime),
            day_hours: hours(work.day_minutes),
            night_hours: hours(work.night_minutes),
            picked: shift.shift_type,
            computed: work.credit,
            is_short,
            is_mismatch,
            mismatch_note,
        });
    }

    let mut entries: Vec<(DriverTimesheetRow, Vec<RawShift>)> = drivers
        .into_iter()
        .map(|(driver_id, accumulator)| driver_row(driver_id, accumulator))
        .collect();
    entries.sort_by_key(|(row, _)| employee_code_sort_key(row.employee_code.as_deref()));

    let mut rows = Vec::with_capacity(entries.len());
    let mut raw_shifts = Vec::new();
    for (row, mut shifts) in entries {
        rows.push(row);
        raw_shifts.append(&mut shifts);
    }

    let total_days = days_in_month(year, month);
    let daily_totals = (1..=total_days)
        .map(|day| {
            let mut full = 0usize;
            let mut morning_half = 0usize;
            let mut night_half = 0usize;
            for row in &rows {
                let Some(entry) = row.days.get(&day) else {
                    continue;
                };
                match entry.credit {
                    Some(ShiftType::Full) => full += 1,
                    Some(ShiftType::MorningHalf) => morning_half += 1,
                    Some(ShiftType::NightHalf) => night_half += 1,
                    None => {}
                }
            }
            DailyTotal {
                day,
                full,
                morning_half,
                night_half,
                day_total: full + morning_half,
                night_total: full + night_half,
            }
        })
        .collect();

    Ok(MonthlyTimesheet {
        year,
        month,
        rows,
        daily_totals,
        raw_shifts,
    })
}

fn driver_row(driver_id: u64, accumulator: DriverAccumulator) -> (DriverTimesheetRow, Vec<RawShift>) {
    let mut days = BTreeMap::new();
    let mut total_credit = Decimal::from(0);

    for (day, flags) in accumulator.days {
        let entry = day_entry(&flags);
        total_credit += entry.credit_value.clone();
        days.insert(day, entry);
    }

    (
        DriverTimesheetRow {
            driver_id,
            employee_code: accumulator.employee_code,
            driver_name: accumulator.driver_name,
            days,
            total_credit,
        },
        accumulator.shifts,
    )
}

fn day_entry(flags: &DayAccumulator) -> DayEntry {
    let (credit, credit_value, is_short) = match (flags.has_day, flags.has_night) {
        (true, true) => (Some(ShiftType::Full), Decimal::from(1), false),
        (true, false) => (Some(ShiftType::MorningHalf), half_credit(), false),
        (false, true) => (Some(ShiftType::NightHalf), half_credit(), false),
        (false, false) => (None, Decimal::from(0), true),
    };

    DayEntry {
        credit,
        credit_value,
        is_short,
        is_mismatch: !is_short && flags.has_mismatch,
    }
}

fn hours(minutes: u32) -> f64 {
    ((f64::from(minutes) / 60.0) * 100.0).round() / 100.0
}

fn format_local_datetime(at: Timestamp) -> String {
    at.in_tz(VIETNAM_TZ)
        .map(|local| local.format("%d/%m/%Y %H:%M"))
        .unwrap_or_default()
}

fn shift_day(at: Timestamp) -> Date {
    let local = at.in_tz(VIETNAM_TZ).expect("Asia/Ho_Chi_Minh is a valid timezone");
    if local.hour() < 8 {
        local.date().yesterday().expect("civil dates always have a yesterday")
    } else {
        local.date()
    }
}

fn half_credit() -> Decimal {
    "0.5".parse().expect("valid decimal")
}

fn month_first_day(year: i32, month: u8) -> laravel::Result<Date> {
    let year = i16::try_from(year).map_err(|_| laravel::Error::msg("năm không hợp lệ"))?;
    let month = i8::try_from(month).map_err(|_| laravel::Error::msg("tháng không hợp lệ"))?;

    Ok(civil::date(year, month, 1))
}

fn days_in_month(year: i32, month: u8) -> i8 {
    let year = i16::try_from(year).unwrap_or(2000);
    let month = i8::try_from(month).unwrap_or(1);
    civil::date(year, month, 1)
        .plus(1.month())
        .yesterday()
        .expect("civil dates always have a yesterday")
        .day()
}

fn employee_code_sort_key(code: Option<&str>) -> (bool, u64) {
    match code {
        None => (true, 0),
        Some(code) => {
            let digits: String = code.chars().filter(|character| character.is_ascii_digit()).collect();

            (false, digits.parse().unwrap_or(0))
        }
    }
}
