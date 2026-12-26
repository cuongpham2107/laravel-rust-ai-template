use std::collections::HashSet;

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{CheckpointType, ShiftType, TripKind};

pub(crate) const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const MIN_HALF_SHIFT_MINUTES: u32 = 360;

/// Trần tăng km cho các mốc tại điểm lấy/trả và bàn giao (mục D5 của `tms-ca-moc-dao-lai`).
pub const DELTA_SHORT_KM: i64 = 100;
/// Trần tăng km cho các chặng di chuyển, trả xe giữa ca, kết thúc/hủy chuyến.
pub const DELTA_LONG_KM: i64 = 600;

/// Một chuyến, với đủ thông tin để tính km.
pub struct TripRun {
    pub kind: TripKind,
    pub delivery_stops: usize,
    pub marks: Vec<Mark>,
    pub crew: Crew,
}

/// Một mốc đã xảy ra. `at` là giờ kế toán đã sửa, nếu có.
pub struct Mark {
    pub kind: CheckpointType,
    pub at: Timestamp,
    pub km: Option<Decimal>,
}

/// Phân loại xe công ty hay xe thuê ngoài.
pub enum Crew {
    HiredVehicle,
    CompanyVehicle {
        first: ShiftDriver,
        handovers: Vec<Handover>,
    },
}

/// Một lái xe trong một ca. Chuyến cũ có thể không gắn với ca nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftDriver {
    pub driver_id: u64,
    pub shift_id: Option<u64>,
}

/// Một lần bàn giao. `to` để trống khi chưa có người nhận.
pub struct Handover {
    pub at: Timestamp,
    pub km: Option<Decimal>,
    pub to: Option<ShiftDriver>,
}

/// Một chặng lái, khớp với các cột của `TripLeg`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub driver: Option<ShiftDriver>,
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
    pub loaded_km: Decimal,
}

/// Km có hàng và không hàng.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Km {
    pub loaded: Decimal,
    pub empty: Decimal,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum KmError {
    #[error("Chuyến thiếu km lúc bắt đầu.")]
    MissingStartKm,
    #[error("Lần bàn giao thiếu km.")]
    MissingHandoverKm,
    #[error("Chuyến đã kết thúc hoặc bị hủy nhưng thiếu km kết thúc.")]
    MissingEndKm,
    #[error("Km bị ngược: từ {from} xuống {to}.")]
    KmWentBackwards { from: Decimal, to: Decimal },
    #[error("Xe chạy thêm từ km {from} đến {to} khi chưa có người nhận chuyến.")]
    NoReceiver { from: Decimal, to: Decimal },
}

/// Một khoảng thời gian chờ đóng hàng hoặc hạ hàng tại kho.
pub struct WaitWindow {
    pub from: Timestamp,
    pub to: Timestamp,
}

/// Khoảng thời gian một chặng đang được cầm lái trong một ca.
pub struct LegSpan {
    pub shift_id: u64,
    pub started_at: Timestamp,
    pub ended_at: Timestamp,
}

/// Một chuyến có liên quan đến ca. `delivered_in_shifts` là ca đã bấm hoàn thành từng điểm trả.
pub struct ShiftTrip {
    pub trip_id: u64,
    pub legs: Vec<Leg>,
    pub leg_spans: Vec<LegSpan>,
    pub wait_windows: Vec<WaitWindow>,
    pub delivered_in_shifts: Vec<u64>,
}

/// Thông tin thời gian của ca cần tính giờ làm và công.
pub struct ShiftWindow {
    pub shift_id: u64,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub as_of: Timestamp,
}

/// Giờ làm và công tính theo giờ Việt Nam (`Asia/Ho_Chi_Minh`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftWork {
    pub work_date: Date,
    pub day_minutes: u32,
    pub night_minutes: u32,
    pub credit: Option<ShiftType>,
}

/// Số đồng hồ lúc nhận và lúc trả xe trong ca.
pub struct VehicleUse {
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
}

/// Km chạy ngoài mọi chuyến của ca.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutsideKm {
    Unknown,
    Known(Decimal),
    LegsExceedOdometer(Decimal),
}

/// KPI của một ca.
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftKpi {
    pub in_trips: Km,
    pub outside: OutsideKm,
    pub trips: usize,
    pub delivered_stops: usize,
    pub work: ShiftWork,
    pub waiting_minutes: u32,
    pub km_reports: usize,
}

/// Chia một chuyến thành các chặng lái, theo thứ tự.
pub fn trip_legs(run: &TripRun) -> Result<Vec<Leg>, KmError> {
    let (first, handovers) = match &run.crew {
        Crew::HiredVehicle => {
            return Ok(vec![Leg {
                driver: None,
                start_km: None,
                end_km: None,
                loaded_km: Decimal::from(0),
            }]);
        }
        Crew::CompanyVehicle { first, handovers } => (*first, handovers),
    };

    if handovers.is_empty()
        && run
            .marks
            .iter()
            .all(|mark| mark.kind == CheckpointType::Cancelled && mark.km.is_none())
    {
        return Ok(Vec::new());
    }

    let start_km = run
        .marks
        .iter()
        .find(|mark| mark.kind == CheckpointType::Started)
        .and_then(|mark| mark.km.clone())
        .filter(|km| km > &Decimal::from(0))
        .ok_or(KmError::MissingStartKm)?;

    for mark in &run.marks {
        if matches!(mark.kind, CheckpointType::End | CheckpointType::Cancelled) && mark.km.is_none() {
            return Err(KmError::MissingEndKm);
        }
    }

    let mut sorted_handovers = Vec::with_capacity(handovers.len());
    for handover in handovers {
        let km = handover.km.clone().ok_or(KmError::MissingHandoverKm)?;
        sorted_handovers.push((handover.at, km, handover.to));
    }
    sorted_handovers.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.is_none().cmp(&b.2.is_none()))
    });

    let mut timeline: Vec<(Timestamp, Decimal)> = run
        .marks
        .iter()
        .filter(|mark| !matches!(mark.kind, CheckpointType::End | CheckpointType::Cancelled))
        .filter_map(|mark| mark.km.clone().map(|km| (mark.at, km)))
        .collect();
    for (at, km, _) in &sorted_handovers {
        timeline.push((*at, km.clone()));
    }
    timeline.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut previous_km: Option<&Decimal> = None;
    for (_, km) in &timeline {
        if km < &start_km {
            return Err(KmError::KmWentBackwards {
                from: start_km,
                to: km.clone(),
            });
        }
        if let Some(prev) = previous_km
            && km < prev
        {
            return Err(KmError::KmWentBackwards {
                from: prev.clone(),
                to: km.clone(),
            });
        }
        previous_km = Some(km);
    }

    let mut trip_end_km = start_km.clone();
    for mark in &run.marks {
        if let Some(km) = &mark.km
            && km > &trip_end_km
        {
            trip_end_km = km.clone();
        }
    }
    for (_, km, _) in &sorted_handovers {
        if km > &trip_end_km {
            trip_end_km = km.clone();
        }
    }

    let loaded_range = compute_loaded_range(run, &start_km, &trip_end_km);

    let mut legs = Vec::new();
    let mut current_driver = first;
    let mut current_start = start_km;

    let handover_count = sorted_handovers.len();
    for (index, (_, handover_km, receiver)) in sorted_handovers.into_iter().enumerate() {
        let Some(next_driver) = receiver else {
            let has_later_handover = index + 1 < handover_count;
            if trip_end_km > handover_km || has_later_handover {
                return Err(KmError::NoReceiver {
                    from: handover_km,
                    to: trip_end_km,
                });
            }
            legs.push(build_leg(
                Some(current_driver),
                current_start,
                handover_km,
                loaded_range.as_ref(),
            ));
            return Ok(legs);
        };

        if next_driver != current_driver {
            legs.push(build_leg(
                Some(current_driver),
                current_start,
                handover_km.clone(),
                loaded_range.as_ref(),
            ));
            current_driver = next_driver;
            current_start = handover_km;
        }
    }

    legs.push(build_leg(
        Some(current_driver),
        current_start,
        trip_end_km,
        loaded_range.as_ref(),
    ));

    Ok(legs)
}

fn compute_loaded_range(run: &TripRun, start_km: &Decimal, trip_end_km: &Decimal) -> Option<(Decimal, Decimal)> {
    if run.kind != TripKind::Cargo {
        return None;
    }

    let first_pickup = run
        .marks
        .iter()
        .filter(|mark| mark.kind == CheckpointType::ArrivedPickup)
        .filter_map(|mark| mark.km.clone())
        .min();
    let completed_kms: Vec<Decimal> = run
        .marks
        .iter()
        .filter(|mark| mark.kind == CheckpointType::Completed)
        .filter_map(|mark| mark.km.clone())
        .collect();

    if first_pickup.is_none() && completed_kms.is_empty() {
        return None;
    }

    let loaded_start = first_pickup.unwrap_or_else(|| start_km.clone());
    let loaded_end = if run.delivery_stops > 0 && completed_kms.len() >= run.delivery_stops {
        completed_kms.into_iter().max().unwrap_or_else(|| trip_end_km.clone())
    } else {
        trip_end_km.clone()
    };

    (loaded_end >= loaded_start).then_some((loaded_start, loaded_end))
}

/// Cộng km của các chặng.
#[must_use]
pub fn total_km<'a>(legs: impl IntoIterator<Item = &'a Leg>) -> Km {
    let mut loaded = Decimal::from(0);
    let mut empty = Decimal::from(0);

    for leg in legs {
        let leg_km = leg.km();
        loaded += leg_km.loaded;
        empty += leg_km.empty;
    }

    Km { loaded, empty }
}

impl Leg {
    /// Km của chặng; bằng 0 khi chặng để trống km.
    #[must_use]
    pub fn km(&self) -> Km {
        let (Some(start), Some(end)) = (&self.start_km, &self.end_km) else {
            return Km::default();
        };

        let total = end - start;
        let loaded = self.loaded_km.clone();
        let empty = total - &loaded;

        Km { loaded, empty }
    }
}

impl Km {
    /// Có hàng cộng không hàng.
    #[must_use]
    pub fn total(&self) -> Decimal {
        &self.loaded + &self.empty
    }
}

fn build_leg(
    driver: Option<ShiftDriver>,
    start_km: Decimal,
    end_km: Decimal,
    loaded_range: Option<&(Decimal, Decimal)>,
) -> Leg {
    let loaded_km = match loaded_range {
        Some((loaded_start, loaded_end)) => {
            let overlap_start = if &start_km > loaded_start {
                start_km.clone()
            } else {
                loaded_start.clone()
            };
            let overlap_end = if &end_km < loaded_end {
                end_km.clone()
            } else {
                loaded_end.clone()
            };
            if overlap_end > overlap_start {
                overlap_end - overlap_start
            } else {
                Decimal::from(0)
            }
        }
        None => Decimal::from(0),
    };

    Leg {
        driver,
        start_km: Some(start_km),
        end_km: Some(end_km),
        loaded_km,
    }
}

impl ShiftWork {
    /// Phân loại giờ làm và công của ca theo khung 08:00–20:00 và 20:00–08:00 giờ Việt Nam.
    #[must_use]
    pub fn classify(window: &ShiftWindow) -> Self {
        let work_date = vietnam_work_date(window.started_at);

        let day_start = vietnam_timestamp(work_date, 8);
        let day_end = vietnam_timestamp(work_date, 20);
        let night_end = work_date
            .tomorrow()
            .map(|next_day| vietnam_timestamp(next_day, 8))
            .unwrap_or(Timestamp::MAX);

        let effective_end = match window.ended_at {
            Some(ended_at) => ended_at,
            None => window.as_of.min(night_end),
        };

        let day_minutes = overlap_minutes(window.started_at, effective_end, day_start, day_end);
        let night_minutes = overlap_minutes(window.started_at, effective_end, day_end, night_end);

        let day_ok = day_minutes >= MIN_HALF_SHIFT_MINUTES;
        let night_ok = night_minutes >= MIN_HALF_SHIFT_MINUTES;

        let credit = if day_ok && night_ok {
            Some(ShiftType::Full)
        } else if day_ok {
            Some(ShiftType::MorningHalf)
        } else if night_ok {
            Some(ShiftType::NightHalf)
        } else if window.ended_at.is_none() {
            if day_minutes >= night_minutes {
                Some(ShiftType::MorningHalf)
            } else {
                Some(ShiftType::NightHalf)
            }
        } else {
            None
        };

        Self {
            work_date,
            day_minutes,
            night_minutes,
            credit,
        }
    }

    /// Giá trị công: 1,0 cho `Full`, 0,5 cho `MorningHalf`/`NightHalf`, 0 nếu thiếu giờ.
    #[must_use]
    pub fn credit_value(&self) -> Decimal {
        match self.credit {
            Some(ShiftType::Full) => Decimal::from(1),
            Some(ShiftType::MorningHalf | ShiftType::NightHalf) => "0.5".parse().expect("valid decimal"),
            None => Decimal::from(0),
        }
    }
}

impl ShiftKpi {
    /// Tính KPI đầy đủ của ca `window.shift_id`; chặng của ca khác bị bỏ qua.
    #[must_use]
    pub fn new(window: &ShiftWindow, trips: &[ShiftTrip], vehicles: &[VehicleUse], km_reports: usize) -> Self {
        let shift_id = window.shift_id;
        let mut in_trips = Km::default();
        let mut counted_trips = HashSet::new();
        let mut delivered_stops = 0usize;
        let mut waiting_minutes = 0u32;
        let mut has_any_leg = false;

        for trip in trips {
            let mut trip_belongs_to_shift = false;
            for leg in &trip.legs {
                if leg.driver.is_some_and(|driver| driver.shift_id == Some(shift_id)) {
                    has_any_leg = true;
                    trip_belongs_to_shift = true;
                    let leg_km = leg.km();
                    in_trips.loaded += leg_km.loaded;
                    in_trips.empty += leg_km.empty;
                }
            }
            if trip_belongs_to_shift {
                counted_trips.insert(trip.trip_id);
            }

            delivered_stops += trip
                .delivered_in_shifts
                .iter()
                .filter(|&&delivered_shift| delivered_shift == shift_id)
                .count();

            for span in &trip.leg_spans {
                if span.shift_id != shift_id {
                    continue;
                }
                for wait in &trip.wait_windows {
                    waiting_minutes = waiting_minutes.saturating_add(overlap_minutes(
                        span.started_at,
                        span.ended_at,
                        wait.from,
                        wait.to,
                    ));
                }
            }
        }

        let outside = calculate_outside_km(vehicles, has_any_leg, &in_trips);

        Self {
            in_trips,
            outside,
            trips: counted_trips.len(),
            delivered_stops,
            work: ShiftWork::classify(window),
            waiting_minutes,
            km_reports,
        }
    }

    /// Km của cả ca, gồm km ngoài chuyến và tính km này là không hàng.
    #[must_use]
    pub fn km(&self) -> Km {
        let extra_empty = match &self.outside {
            OutsideKm::Known(km) => km.clone(),
            OutsideKm::Unknown | OutsideKm::LegsExceedOdometer(_) => Decimal::from(0),
        };

        Km {
            loaded: self.in_trips.loaded.clone(),
            empty: &self.in_trips.empty + &extra_empty,
        }
    }
}

fn calculate_outside_km(vehicles: &[VehicleUse], has_any_leg: bool, in_trips: &Km) -> OutsideKm {
    if vehicles.is_empty() {
        return if has_any_leg {
            OutsideKm::Unknown
        } else {
            OutsideKm::Known(Decimal::from(0))
        };
    }

    let mut odometer_total = Decimal::from(0);
    for vehicle in vehicles {
        let (Some(start), Some(end)) = (&vehicle.start_km, &vehicle.end_km) else {
            return OutsideKm::Unknown;
        };
        if end < start {
            return OutsideKm::Unknown;
        }
        odometer_total += end - start;
    }

    let legs_total = in_trips.total();
    if odometer_total >= legs_total {
        OutsideKm::Known(odometer_total - legs_total)
    } else {
        OutsideKm::LegsExceedOdometer(legs_total - odometer_total)
    }
}

pub(crate) fn vietnam_work_date(started_at: Timestamp) -> Date {
    if let Ok(started_vn) = started_at.in_tz(VIETNAM_TZ) {
        return match started_vn.checked_sub(6.hours()) {
            Ok(shifted) => shifted.date(),
            Err(_) => started_vn.date(),
        };
    }

    if let Ok(shifted) = started_at.checked_sub(6.hours())
        && let Ok(shifted_vn) = shifted.in_tz(VIETNAM_TZ)
    {
        return shifted_vn.date();
    }

    Date::MAX
}

pub(crate) fn vietnam_timestamp(date: Date, hour: i8) -> Timestamp {
    match date.at(hour, 0, 0, 0).in_tz(VIETNAM_TZ) {
        Ok(zoned) => zoned.timestamp(),
        Err(_) if date.year() < 0 => Timestamp::MIN,
        Err(_) => Timestamp::MAX,
    }
}

/// Số phút chồng lấn giữa hai khoảng thời gian `[a_start, a_end)` và `[b_start, b_end)`.
#[must_use]
pub fn overlap_minutes(a_start: Timestamp, a_end: Timestamp, b_start: Timestamp, b_end: Timestamp) -> u32 {
    let start = a_start.max(b_start);
    let end = a_end.min(b_end);
    if end <= start {
        return 0;
    }

    let minutes = (i128::from(end.as_second()) - i128::from(start.as_second())) / 60;
    u32::try_from(minutes).unwrap_or(u32::MAX)
}
