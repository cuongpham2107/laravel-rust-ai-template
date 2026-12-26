use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::actions::checkpoints;
use crate::actions::handovers::{self, HandOver};
use crate::models::{
    Driver, DriverShift, HandoverReason, Order, ShiftType, ShiftVehicle, Trip, TripLeg, TripStatus, User, Vehicle,
};
use crate::support::km::{DELTA_LONG_KM, vietnam_timestamp, vietnam_work_date};

const MIN_DEADLINE_LEAD_HOURS: i64 = 4;

/// Dữ liệu mở ca mới; không truyền `vehicle_id` thì lấy xe mặc định của lái xe.
pub struct OpenShift {
    pub driver_id: u64,
    pub shift_type: ShiftType,
    pub vehicle_id: Option<u64>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
}

/// Thống kê một lần chạy tự kết thúc ca.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AutoEndSummary {
    pub checked: usize,
    pub ended: usize,
    pub skipped_unfinished: usize,
    pub failed: usize,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum ShiftError {
    #[error("Đang có ca mở từ {started_at}.")]
    #[status(409)]
    AlreadyOpen { started_at: Timestamp },

    #[error("Không tìm thấy ca.")]
    #[status(404)]
    NoShiftFound,

    #[error("Bạn không phải chủ ca này.")]
    #[status(403)]
    NotShiftOwner,

    #[error("Lái xe {driver_name} đang chạy đơn {order_code} bằng xe {vehicle_plate}.")]
    #[status(409)]
    HasUnfinishedTrip {
        vehicle_plate: String,
        order_code: String,
        driver_name: String,
    },

    #[error("Ca đang giữ một xe khác.")]
    #[status(409)]
    AlreadyHoldingVehicle,

    #[error("Ca chưa nhận xe nào.")]
    #[status(409)]
    NoActiveVehicle,

    #[error("Thiếu số km cuối.")]
    #[status(422)]
    MissingEndKm,

    #[error("Km {entered} nhỏ hơn đồng hồ xe {odometer}.")]
    #[status(422)]
    KmBelowOdometer { entered: Decimal, odometer: Decimal },

    #[error("Km {entered} vượt quá mức tối đa {max_allowed}.")]
    #[status(422)]
    KmExceedsLimit { entered: Decimal, max_allowed: Decimal },
}

/// Mở ca mới cho lái xe và tự nhận xe với số đồng hồ gần nhất nếu có xe.
pub async fn open(input: OpenShift) -> laravel::Result<DriverShift> {
    let driver_id = input.driver_id;
    let started_at = laravel::now().timestamp();

    let outcome = db::transaction_with_attempts(3, async |_| {
        let vehicle_id = match input.vehicle_id {
            Some(vehicle_id) => Some(vehicle_id),
            None => Driver::find_or_fail(driver_id).await?.vehicle_id,
        };

        let shift = create!(DriverShift {
            driver_id: driver_id,
            shift_type: input.shift_type,
            started_at: started_at,
            start_lat: input.lat,
            start_lng: input.lng,
        })
        .await?;

        if let Some(vehicle_id) = vehicle_id {
            let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
            create!(ShiftVehicle {
                shift_id: shift.id,
                vehicle_id: vehicle_id,
                start_km: vehicle.odometer_km,
                started_at: started_at,
            })
            .await?;
        }

        Ok(shift)
    })
    .await;

    match outcome {
        Ok(shift) => Ok(shift),
        Err(error) if is_constraint(&error, "driver_shifts_one_open_unique") => {
            let existing = open_shift_of(driver_id).await?.ok_or(ShiftError::NoShiftFound)?;
            Err(ShiftError::AlreadyOpen {
                started_at: existing.started_at,
            }
            .into())
        }
        Err(error) => Err(error),
    }
}

/// Mở nhiều ca một lượt, mỗi ca theo đúng quy tắc của [`open`].
pub async fn bulk_open(inputs: Vec<OpenShift>) -> laravel::Result<Vec<DriverShift>> {
    let mut shifts = Vec::with_capacity(inputs.len());
    for input in inputs {
        shifts.push(open(input).await?);
    }

    Ok(shifts)
}

/// Trả xe đang giữ giữa ca ở `end_km` sau khi kiểm tra không còn chuyến chưa xong và km trong giới
/// hạn `+600 km`.
pub async fn leave_vehicle(shift_id: u64, driver_id: u64, end_km: Decimal) -> laravel::Result<ShiftVehicle> {
    db::transaction_with_attempts(3, async |_| {
        let shift = DriverShift::query().lock_for_update().find_or_fail(shift_id).await?;
        if shift.driver_id != driver_id {
            return Err(ShiftError::NotShiftOwner.into());
        }

        if let Some(conflict) = unfinished_trip_conflict(shift.id).await? {
            return Err(conflict.into());
        }

        let mut vehicle_row = ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .filter(ShiftVehicle::ended_at.is_null())
            .lock_for_update()
            .first()
            .await?
            .ok_or(ShiftError::NoActiveVehicle)?;
        let mut vehicle = Vehicle::query()
            .lock_for_update()
            .find_or_fail(vehicle_row.vehicle_id)
            .await?;

        let odometer = current_odometer(&vehicle, &vehicle_row);
        check_km_within(&end_km, &odometer, DELTA_LONG_KM)?;

        update!(vehicle_row {
            end_km: end_km.clone(),
            ended_at: laravel::now(),
        })
        .await?;
        if end_km > odometer {
            update!(vehicle { odometer_km: end_km }).await?;
        }

        Ok(vehicle_row)
    })
    .await
}

/// Nhận xe mới giữa ca với `start_km` tự lấy từ đồng hồ xe; từ chối nếu ca vẫn đang giữ xe khác.
pub async fn take_vehicle(shift_id: u64, driver_id: u64, vehicle_id: u64) -> laravel::Result<ShiftVehicle> {
    db::transaction_with_attempts(3, async |_| {
        let shift = DriverShift::query().lock_for_update().find_or_fail(shift_id).await?;
        if shift.driver_id != driver_id {
            return Err(ShiftError::NotShiftOwner.into());
        }

        let already_holding = ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .filter(ShiftVehicle::ended_at.is_null())
            .exists()
            .await?;
        if already_holding {
            return Err(ShiftError::AlreadyHoldingVehicle.into());
        }

        let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
        create!(ShiftVehicle {
            shift_id: shift.id,
            vehicle_id: vehicle_id,
            start_km: vehicle.odometer_km,
            started_at: laravel::now(),
        })
        .await
    })
    .await
}

/// Lái xe tự kết thúc ca đang mở (trả lại ca vừa đóng nếu bấm lặp); từ chối nếu còn chuyến chưa
/// hoàn thành hoặc thiếu km cuối khi đã chạy chuyến.
pub async fn end(
    driver_id: u64,
    end_km: Option<Decimal>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
) -> laravel::Result<DriverShift> {
    db::transaction_with_attempts(3, async |_| {
        let Some(mut shift) = DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver_id))
            .order_by(DriverShift::id.desc())
            .lock_for_update()
            .first()
            .await?
        else {
            return Err(ShiftError::NoShiftFound.into());
        };

        if shift.ended_at.is_some() {
            return Ok(shift);
        }

        if let Some(conflict) = unfinished_trip_conflict(shift.id).await? {
            return Err(conflict.into());
        }

        close_open_vehicle(shift.id, end_km, false).await?;

        update!(shift {
            ended_at: laravel::now(),
            end_lat: lat,
            end_lng: lng,
        })
        .await?;

        Ok(shift)
    })
    .await
}

/// Điều hành kết thúc ca hộ: tự bàn giao các chuyến đang chạy, hoàn thành các chuyến đã giao xong,
/// rồi đóng xe và đóng ca trong một giao dịch.
pub async fn end_on_behalf(shift_id: u64, end_km: Decimal, dispatcher: &User) -> laravel::Result<DriverShift> {
    Box::pin(end_on_behalf_in_transaction(shift_id, end_km, dispatcher)).await
}

async fn end_on_behalf_in_transaction(
    shift_id: u64,
    end_km: Decimal,
    dispatcher: &User,
) -> laravel::Result<DriverShift> {
    let _ = dispatcher;

    db::transaction_with_attempts(3, async |_| {
        let mut shift = DriverShift::query().lock_for_update().find_or_fail(shift_id).await?;
        if shift.ended_at.is_some() {
            return Ok(shift);
        }

        let open_legs = TripLeg::query()
            .filter(TripLeg::shift_id.eq(shift.id))
            .filter(TripLeg::ended_at.is_null())
            .get()
            .await?;
        for leg in open_legs {
            let trip = Trip::find_or_fail(leg.trip_id).await?;
            match trip.status {
                TripStatus::Started | TripStatus::Delivering => {
                    Box::pin(handovers::hand_over(HandOver {
                        trip_id: trip.id,
                        km: end_km.clone(),
                        reason: HandoverReason::ShiftHandover,
                        note: None,
                        receiver_id: None,
                        occurred_at: None,
                        photo_paths: Vec::new(),
                    }))
                    .await?;
                }
                TripStatus::Delivered => {
                    Box::pin(checkpoints::complete(
                        trip.id,
                        shift.driver_id,
                        end_km.clone(),
                        None,
                        Vec::new(),
                    ))
                    .await?;
                }
                _ => {}
            }
        }

        close_open_vehicle(shift.id, Some(end_km), false).await?;
        update!(shift {
            ended_at: laravel::now()
        })
        .await?;

        Ok(shift)
    })
    .await
}

/// Tính hạn tự kết thúc ca theo giờ Việt Nam (20:00 cho `MorningHalf`, 08:00 hôm sau cho `Full` và
/// `NightHalf`, kèm quy tắc lùi 24 giờ / 12 giờ).
#[must_use]
pub fn deadline_for(shift_type: ShiftType, started_at: Timestamp) -> Timestamp {
    let work_date = vietnam_work_date(started_at);

    match shift_type {
        ShiftType::MorningHalf => {
            let deadline = vietnam_timestamp(work_date, 20);
            if started_at > deadline {
                add_hours(deadline, 12)
            } else {
                deadline
            }
        }
        ShiftType::Full | ShiftType::NightHalf => {
            let next_day = tomorrow(work_date);
            let deadline = vietnam_timestamp(next_day, 8);
            if hours_between(started_at, deadline) < MIN_DEADLINE_LEAD_HOURS {
                add_hours(deadline, 24)
            } else {
                deadline
            }
        }
    }
}

/// Hàm được scheduler gọi mỗi 30 phút để tự kết thúc mọi ca đã đến hạn và không còn chuyến chưa
/// xong.
pub async fn auto_end_due() -> laravel::Result<AutoEndSummary> {
    let now = laravel::now().timestamp();
    let open_shift_ids: Vec<u64> = DriverShift::query()
        .filter(DriverShift::ended_at.is_null())
        .pluck(DriverShift::id)
        .await?;

    let mut summary = AutoEndSummary::default();
    for shift_id in open_shift_ids {
        summary.checked += 1;
        match auto_end_one(shift_id, now).await {
            Ok(AutoEndOutcome::Ended) => summary.ended += 1,
            Ok(AutoEndOutcome::SkippedUnfinished) => summary.skipped_unfinished += 1,
            Ok(AutoEndOutcome::NotDue) => {}
            Err(error) => {
                summary.failed += 1;
                tracing::error!(shift_id, %error, "auto-ending driver shift failed");
            }
        }
    }

    Ok(summary)
}

enum AutoEndOutcome {
    Ended,
    NotDue,
    SkippedUnfinished,
}

async fn auto_end_one(shift_id: u64, now: Timestamp) -> laravel::Result<AutoEndOutcome> {
    db::transaction_with_attempts(3, async |_| {
        let mut shift = DriverShift::query().lock_for_update().find_or_fail(shift_id).await?;
        if shift.ended_at.is_some() {
            return Ok(AutoEndOutcome::NotDue);
        }

        let deadline = deadline_for(shift.shift_type, shift.started_at);
        if now < deadline {
            return Ok(AutoEndOutcome::NotDue);
        }

        if unfinished_trip_conflict(shift.id).await?.is_some() {
            return Ok(AutoEndOutcome::SkippedUnfinished);
        }

        let last_activity = last_activity_at(shift.id).await?;
        let ended_at = last_activity.filter(|at| *at > deadline).unwrap_or(deadline);

        close_open_vehicle(shift.id, None, true).await?;
        update!(shift { ended_at: ended_at }).await?;

        Ok(AutoEndOutcome::Ended)
    })
    .await
}

/// Trả xe đang mở của ca. Có `end_km` thì kiểm tra và dùng số đó; không có thì tự kết thúc ca
/// (`auto = true`) lấy km cuối cùng ca này đã ghi cho xe (không đổi đồng hồ xe), còn lái xe tự kết
/// thúc ca (`auto = false`) mà đã chạy chuyến thì bắt buộc phải có `end_km`.
async fn close_open_vehicle(shift_id: u64, end_km: Option<Decimal>, auto: bool) -> laravel::Result<()> {
    let Some(mut vehicle_row) = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift_id))
        .filter(ShiftVehicle::ended_at.is_null())
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(());
    };

    if let Some(end_km) = end_km {
        let mut vehicle = Vehicle::query()
            .lock_for_update()
            .find_or_fail(vehicle_row.vehicle_id)
            .await?;
        let odometer = current_odometer(&vehicle, &vehicle_row);
        check_km_within(&end_km, &odometer, DELTA_LONG_KM)?;
        update!(vehicle_row {
            end_km: end_km.clone(),
            ended_at: laravel::now(),
        })
        .await?;
        if end_km > odometer {
            update!(vehicle { odometer_km: end_km }).await?;
        }
        return Ok(());
    }

    let has_run_a_trip = TripLeg::query().filter(TripLeg::shift_id.eq(shift_id)).exists().await?;
    if has_run_a_trip && !auto {
        return Err(ShiftError::MissingEndKm.into());
    }

    let return_km = if has_run_a_trip {
        let logged = last_logged_km(shift_id, vehicle_row.vehicle_id).await?;
        logged.or_else(|| vehicle_row.start_km.clone())
    } else {
        vehicle_row.start_km.clone()
    };
    update!(vehicle_row {
        end_km: return_km,
        ended_at: laravel::now(),
    })
    .await?;

    Ok(())
}

/// Km lớn nhất mà ca này đã ghi nhận cho `vehicle_id`, từ các chặng chuyến của ca.
async fn last_logged_km(shift_id: u64, vehicle_id: u64) -> laravel::Result<Option<Decimal>> {
    let legs = TripLeg::query()
        .filter(TripLeg::shift_id.eq(shift_id))
        .with(TripLeg::trip)
        .get()
        .await?;

    Ok(legs
        .into_iter()
        .filter(|leg| leg.trip.vehicle_id == vehicle_id)
        .filter_map(|leg| leg.end_km)
        .max())
}

fn current_odometer(vehicle: &Vehicle, vehicle_row: &ShiftVehicle) -> Decimal {
    vehicle
        .odometer_km
        .clone()
        .unwrap_or_else(|| vehicle_row.start_km.clone().unwrap_or_default())
}

fn check_km_within(entered: &Decimal, baseline: &Decimal, delta_km: i64) -> laravel::Result<()> {
    if entered < baseline {
        return Err(ShiftError::KmBelowOdometer {
            entered: entered.clone(),
            odometer: baseline.clone(),
        }
        .into());
    }

    let max_allowed = baseline + Decimal::from(delta_km);
    if entered > &max_allowed {
        return Err(ShiftError::KmExceedsLimit {
            entered: entered.clone(),
            max_allowed,
        }
        .into());
    }

    Ok(())
}

async fn open_shift_of(driver_id: u64) -> laravel::Result<Option<DriverShift>> {
    DriverShift::query()
        .filter(DriverShift::driver_id.eq(driver_id))
        .filter(DriverShift::ended_at.is_null())
        .first()
        .await
}

async fn last_activity_at(shift_id: u64) -> laravel::Result<Option<Timestamp>> {
    let legs = TripLeg::query().filter(TripLeg::shift_id.eq(shift_id)).get().await?;

    Ok(legs.into_iter().filter_map(|leg| leg.ended_at).max())
}

/// `Some(lỗi)` khi ca còn một chặng đang mở (chuyến chưa xong hoặc đã giao nhưng chưa kết thúc).
async fn unfinished_trip_conflict(shift_id: u64) -> laravel::Result<Option<ShiftError>> {
    let Some(open_leg) = TripLeg::query()
        .filter(TripLeg::shift_id.eq(shift_id))
        .filter(TripLeg::ended_at.is_null())
        .first()
        .await?
    else {
        return Ok(None);
    };

    let trip = Trip::query().with(Trip::vehicle).find_or_fail(open_leg.trip_id).await?;
    let order_code = match trip.order_id {
        Some(order_id) => Order::find_or_fail(order_id).await?.order_code,
        None => trip.trip_code.clone(),
    };
    let driver_id = open_leg
        .driver_id
        .ok_or_else(|| laravel::Error::msg("an open leg of a shift is missing a driver"))?;
    let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;

    Ok(Some(ShiftError::HasUnfinishedTrip {
        vehicle_plate: trip.vehicle.plate_number.clone(),
        order_code,
        driver_name: driver.user.name.clone(),
    }))
}

fn tomorrow(date: Date) -> Date {
    date.tomorrow().unwrap_or(Date::MAX)
}

fn add_hours(timestamp: Timestamp, hours: i64) -> Timestamp {
    timestamp.checked_add(hours.hours()).unwrap_or(Timestamp::MAX)
}

fn hours_between(from: Timestamp, to: Timestamp) -> i64 {
    (i128::from(to.as_second()) - i128::from(from.as_second())).div_euclid(3_600) as i64
}

fn is_constraint(error: &laravel::Error, expected: &str) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some(expected)
}

/// Dùng khi bắt đầu hoặc nhận chuyến: nếu ca chưa giữ đúng xe của chuyến, trả xe cũ (nếu có) ở số km
/// cuối ca này đã ghi cho xe đó rồi mở dòng `shift_vehicles` mới cho xe của chuyến.
pub(crate) async fn auto_take_vehicle(shift_id: u64, vehicle_id: u64) -> laravel::Result<()> {
    let held = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift_id))
        .filter(ShiftVehicle::ended_at.is_null())
        .lock_for_update()
        .first()
        .await?;

    if let Some(held) = &held
        && held.vehicle_id == vehicle_id
    {
        return Ok(());
    }

    if let Some(mut old) = held {
        let old_vehicle_has_other_trip = TripLeg::query()
            .filter(TripLeg::shift_id.eq(shift_id))
            .filter(TripLeg::ended_at.is_null())
            .with(TripLeg::trip)
            .get()
            .await?
            .into_iter()
            .any(|leg| leg.trip.vehicle_id == old.vehicle_id);
        if old_vehicle_has_other_trip {
            if let Some(conflict) = unfinished_trip_conflict(shift_id).await? {
                return Err(conflict.into());
            }
            return Err(ShiftError::HasUnfinishedTrip {
                vehicle_plate: Vehicle::find_or_fail(old.vehicle_id).await?.plate_number,
                order_code: String::new(),
                driver_name: String::new(),
            }
            .into());
        }

        let return_km = last_logged_km(shift_id, old.vehicle_id)
            .await?
            .or_else(|| old.start_km.clone());
        update!(old {
            end_km: return_km,
            ended_at: laravel::now(),
        })
        .await?;
    }

    let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
    create!(ShiftVehicle {
        shift_id: shift_id,
        vehicle_id: vehicle_id,
        start_km: vehicle.odometer_km,
        started_at: laravel::now(),
    })
    .await?;

    Ok(())
}
