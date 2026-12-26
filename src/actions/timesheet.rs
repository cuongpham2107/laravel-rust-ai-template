use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{self, Date};

use crate::models::{Driver, DriverShift, ShiftType, WorkShift};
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
}

struct DriverAccumulator {
    employee_code: Option<String>,
    driver_name: String,
    work_shift: Option<WorkShift>,
    days: BTreeMap<i8, Vec<ShiftType>>,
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
        .with(DriverShift::driver.with(Driver::user))
        .oldest(DriverShift::started_at)
        .get()
        .await?;

    let mut drivers: BTreeMap<u64, DriverAccumulator> = BTreeMap::new();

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
            as_of: laravel::now().timestamp(),
        });

        let accumulator = drivers.entry(shift.driver_id).or_insert_with(|| DriverAccumulator {
            employee_code: shift.driver.user.employee_code.clone(),
            driver_name: shift.driver.user.name.clone(),
            work_shift: shift.driver.work_shift,
            days: BTreeMap::new(),
        });

        let day_shifts = accumulator.days.entry(work.work_date.day()).or_default();
        if let Some(credit) = work.credit {
            day_shifts.push(credit);
        }
    }

    let mut rows: Vec<DriverTimesheetRow> = drivers
        .into_iter()
        .map(|(driver_id, accumulator)| driver_row(driver_id, accumulator, first_day))
        .collect();
    rows.sort_by_key(|row| employee_code_sort_key(row.employee_code.as_deref()));

    Ok(MonthlyTimesheet { year, month, rows })
}

fn driver_row(driver_id: u64, accumulator: DriverAccumulator, first_day: Date) -> DriverTimesheetRow {
    let mut days = BTreeMap::new();
    let mut total_credit = Decimal::from(0);

    for (day, shift_types) in accumulator.days {
        let entry = day_entry(&shift_types, accumulator.work_shift, first_day, day);
        total_credit += entry.credit_value.clone();
        days.insert(day, entry);
    }

    DriverTimesheetRow {
        driver_id,
        employee_code: accumulator.employee_code,
        driver_name: accumulator.driver_name,
        days,
        total_credit,
    }
}

fn day_entry(shift_types: &[ShiftType], registered_shift: Option<WorkShift>, first_day: Date, day: i8) -> DayEntry {
    let has_full = shift_types.contains(&ShiftType::Full);
    let has_morning = shift_types.contains(&ShiftType::MorningHalf);
    let has_night = shift_types.contains(&ShiftType::NightHalf);

    let (credit, credit_value, is_short) = if has_full || (has_morning && has_night) {
        (Some(ShiftType::Full), Decimal::from(1), false)
    } else if has_morning {
        (Some(ShiftType::MorningHalf), half_credit(), false)
    } else if has_night {
        (Some(ShiftType::NightHalf), half_credit(), false)
    } else {
        (None, Decimal::from(0), true)
    };

    let is_mismatch = registered_shift.is_some_and(|registered| registered != day_parity(first_day, day));

    DayEntry {
        credit,
        credit_value,
        is_short,
        is_mismatch,
    }
}

fn day_parity(first_day: Date, day: i8) -> WorkShift {
    let date = civil::date(first_day.year(), first_day.month(), day);
    let at_noon = date
        .at(12, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp();

    work_shift_for(at_noon)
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

fn employee_code_sort_key(code: Option<&str>) -> (bool, u64) {
    match code {
        None => (true, 0),
        Some(code) => {
            let digits: String = code.chars().filter(|character| character.is_ascii_digit()).collect();

            (false, digits.parse().unwrap_or(0))
        }
    }
}
