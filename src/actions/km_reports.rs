use std::collections::HashMap;

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::actions::trips;
use crate::models::{KmReportStatus, Trip, TripCheckpoint, TripKmReport, TripLeg, TripStatus, User, Vehicle};

/// Dữ liệu lái xe gửi báo sai số km.
pub struct NewKmReport {
    pub trip_id: u64,
    pub driver_id: u64,
    pub checkpoint_id: Option<u64>,
    pub reported_km: Decimal,
    pub note: Option<String>,
    pub photo_path: Option<String>,
}

/// Một mốc cần sửa lại số km khi điều hành xử lý báo cáo.
pub struct CheckpointCorrection {
    pub checkpoint_id: u64,
    pub new_km: Decimal,
}

/// Danh sách sửa km cho chuyến hiện tại (hoặc km đầu cho chuyến chờ chạy chưa có mốc) và tùy chọn
/// sửa mốc cuối chuyến liền trước của xe.
pub struct ResolveKmReport {
    pub corrections: Vec<CheckpointCorrection>,
    pub pending_start_km: Option<Decimal>,
    pub previous_trip_correction: Option<CheckpointCorrection>,
    pub admin_note: Option<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum KmReportError {
    #[error("Bạn không phải lái xe của chuyến này.")]
    #[status(403)]
    NotTripParticipant,

    #[error("Chuyến đã có báo sai km đang chờ xử lý.")]
    #[status(409)]
    AlreadyPending,

    #[error("Báo cáo đã được {handled_by} xử lý.")]
    #[status(409)]
    AlreadyHandled { handled_by: String },

    #[error("Số km báo cáo trùng với số hệ thống đang ghi nhận ({system_km} km).")]
    #[status(422)]
    SameAsSystemKm { system_km: Decimal },

    #[error("Số km không được âm.")]
    #[status(422)]
    NegativeKm,

    #[error("Ghi chú tối đa 500 ký tự.")]
    #[status(422)]
    NoteTooLong,

    #[error("Vui lòng nhập lý do từ chối.")]
    #[status(422)]
    MissingRejectReason,

    #[error("Số km các mốc bị ngược từ {from} xuống {to}.")]
    #[status(422)]
    KmOrderViolation { from: Decimal, to: Decimal },

    #[error("Không được phép sửa mốc cuối chuyến liền trước.")]
    #[status(422)]
    PreviousTripCorrectionNotAllowed,
}

/// Lái xe hiện tại hoặc người đã từng bàn giao chuyến gửi báo sai km, đưa chuyến sang trạng thái
/// tạm dừng.
pub async fn report(input: NewKmReport) -> laravel::Result<TripKmReport> {
    if input.reported_km < Decimal::from(0) {
        return Err(KmReportError::NegativeKm.into());
    }
    if input.note.as_ref().is_some_and(|note| note.chars().count() > 500) {
        return Err(KmReportError::NoteTooLong.into());
    }

    let outcome = db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;
        if !is_trip_participant(&trip, input.driver_id).await? {
            return Err(KmReportError::NotTripParticipant.into());
        }

        let already_pending = TripKmReport::query()
            .filter(TripKmReport::trip_id.eq(trip.id))
            .filter(TripKmReport::status.eq(KmReportStatus::Pending))
            .exists()
            .await?;
        if already_pending {
            return Err(KmReportError::AlreadyPending.into());
        }

        let system_km = resolve_system_km(&trip, input.checkpoint_id).await?;
        if let Some(system_km) = &system_km
            && *system_km == input.reported_km
        {
            return Err(KmReportError::SameAsSystemKm {
                system_km: system_km.clone(),
            }
            .into());
        }

        create!(TripKmReport {
            trip_id: trip.id,
            checkpoint_id: input.checkpoint_id,
            driver_id: input.driver_id,
            vehicle_id: trip.vehicle_id,
            reported_km: input.reported_km.clone(),
            system_km: system_km,
            photo_path: input.photo_path.clone(),
            note: input.note.clone(),
            status: KmReportStatus::Pending,
        })
        .await
    })
    .await;

    match outcome {
        Ok(report) => Ok(report),
        Err(error) if is_constraint(&error, "trip_km_reports_one_pending_unique") => {
            Err(KmReportError::AlreadyPending.into())
        }
        Err(error) => Err(error),
    }
}

/// Điều hành sửa km các mốc, kiểm tra không chạy ngược, tính lại chặng (và chuyến trước nếu có),
/// cập nhật đồng hồ xe nếu là chuyến mới nhất và mở lại chuyến.
pub async fn resolve(report_id: u64, input: ResolveKmReport, dispatcher: &User) -> laravel::Result<TripKmReport> {
    Box::pin(resolve_in_transaction(report_id, input, dispatcher)).await
}

async fn resolve_in_transaction(
    report_id: u64,
    input: ResolveKmReport,
    dispatcher: &User,
) -> laravel::Result<TripKmReport> {
    for correction in &input.corrections {
        if correction.new_km < Decimal::from(0) {
            return Err(KmReportError::NegativeKm.into());
        }
    }
    if let Some(pending_start_km) = &input.pending_start_km
        && *pending_start_km < Decimal::from(0)
    {
        return Err(KmReportError::NegativeKm.into());
    }
    if let Some(previous_correction) = &input.previous_trip_correction
        && previous_correction.new_km < Decimal::from(0)
    {
        return Err(KmReportError::NegativeKm.into());
    }

    Box::pin(db::transaction_with_attempts(3, async |_| {
        let preview = TripKmReport::find_or_fail(report_id).await?;
        let previous_checkpoint_preview = match &input.previous_trip_correction {
            Some(correction) => Some(TripCheckpoint::find_or_fail(correction.checkpoint_id).await?),
            None => None,
        };

        let mut trip_ids = vec![preview.trip_id];
        if let Some(previous_checkpoint) = &previous_checkpoint_preview
            && !trip_ids.contains(&previous_checkpoint.trip_id)
        {
            trip_ids.push(previous_checkpoint.trip_id);
        }
        trip_ids.sort_unstable();
        for trip_id in trip_ids {
            Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        }

        let mut report = TripKmReport::query().lock_for_update().find_or_fail(report_id).await?;
        if report.status != KmReportStatus::Pending {
            let handled_by = match report.resolved_by {
                Some(user_id) => User::find_or_fail(user_id).await?.name,
                None => "người khác".to_owned(),
            };
            return Err(KmReportError::AlreadyHandled { handled_by }.into());
        }

        let trip = Trip::find_or_fail(report.trip_id).await?;
        let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(trip.vehicle_id).await?;

        let mut checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .lock_for_update()
            .get()
            .await?;

        let correction_map: HashMap<u64, Decimal> = input
            .corrections
            .iter()
            .map(|correction| (correction.checkpoint_id, correction.new_km.clone()))
            .collect();
        for checkpoint_id in correction_map.keys() {
            if !checkpoints.iter().any(|checkpoint| checkpoint.id == *checkpoint_id) {
                return Err(laravel::Error::msg("checkpoint does not belong to reported trip"));
            }
        }

        for checkpoint in &mut checkpoints {
            if let Some(new_km) = correction_map.get(&checkpoint.id) {
                update!(checkpoint {
                    km_reading: new_km.clone(),
                })
                .await?;
            }
        }
        check_km_order(&checkpoints)?;

        if let Some(previous_correction) = &input.previous_trip_correction {
            apply_previous_trip_correction(&trip, &report, &checkpoints, previous_correction).await?;
        }

        Box::pin(trips::sync_legs(trip.id)).await?;

        if is_latest_vehicle_trip(&trip).await? {
            let max_checkpoint_km = checkpoints
                .iter()
                .filter_map(|checkpoint| checkpoint.km_reading.clone())
                .max();
            let next_odometer = max_checkpoint_km.or_else(|| input.pending_start_km.clone());
            if let Some(next_odometer) = next_odometer {
                update!(vehicle {
                    odometer_km: next_odometer,
                })
                .await?;
            }
        }

        update!(report {
            status: KmReportStatus::Resolved,
            admin_note: input.admin_note,
            resolved_by: dispatcher.id,
            resolved_at: laravel::now(),
        })
        .await?;

        Ok(report)
    }))
    .await
}

/// Điều hành từ chối báo sai km kèm lý do bắt buộc và mở lại chuyến mà không đổi km.
pub async fn reject(report_id: u64, admin_note: String, dispatcher: &User) -> laravel::Result<TripKmReport> {
    let trimmed_note = admin_note.trim();
    if trimmed_note.is_empty() {
        return Err(KmReportError::MissingRejectReason.into());
    }
    let note = trimmed_note.to_owned();

    Box::pin(db::transaction_with_attempts(3, async |_| {
        let preview = TripKmReport::find_or_fail(report_id).await?;
        Trip::query().lock_for_update().find_or_fail(preview.trip_id).await?;

        let mut report = TripKmReport::query().lock_for_update().find_or_fail(report_id).await?;
        if report.status != KmReportStatus::Pending {
            let handled_by = match report.resolved_by {
                Some(user_id) => User::find_or_fail(user_id).await?.name,
                None => "người khác".to_owned(),
            };
            return Err(KmReportError::AlreadyHandled { handled_by }.into());
        }

        update!(report {
            status: KmReportStatus::Rejected,
            admin_note: note,
            resolved_by: dispatcher.id,
            resolved_at: laravel::now(),
        })
        .await?;

        Ok(report)
    }))
    .await
}

async fn is_trip_participant(trip: &Trip, driver_id: u64) -> laravel::Result<bool> {
    if trip.driver_id == Some(driver_id) {
        return Ok(true);
    }

    let in_legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .filter(TripLeg::driver_id.eq(driver_id))
        .exists()
        .await?;
    if in_legs {
        return Ok(true);
    }

    TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .filter(TripCheckpoint::driver_id.eq(driver_id))
        .exists()
        .await
}

async fn resolve_system_km(trip: &Trip, checkpoint_id: Option<u64>) -> laravel::Result<Option<Decimal>> {
    if let Some(checkpoint_id) = checkpoint_id {
        let checkpoint = TripCheckpoint::find_or_fail(checkpoint_id).await?;
        if checkpoint.trip_id != trip.id {
            return Err(laravel::Error::msg("checkpoint does not belong to trip"));
        }
        return Ok(checkpoint.km_reading);
    }

    let latest_km = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.desc())
        .order_by(TripCheckpoint::id.desc())
        .get()
        .await?
        .into_iter()
        .filter_map(|checkpoint| checkpoint.km_reading)
        .next();

    if latest_km.is_some() {
        return Ok(latest_km);
    }

    Ok(Vehicle::find_or_fail(trip.vehicle_id).await?.odometer_km)
}

async fn apply_previous_trip_correction(
    trip: &Trip,
    report: &TripKmReport,
    current_checkpoints: &[TripCheckpoint],
    correction: &CheckpointCorrection,
) -> laravel::Result<()> {
    let first_checkpoint_id = current_checkpoints.first().map(|checkpoint| checkpoint.id);
    if let Some(reported_checkpoint_id) = report.checkpoint_id
        && first_checkpoint_id != Some(reported_checkpoint_id)
    {
        return Err(KmReportError::PreviousTripCorrectionNotAllowed.into());
    }

    let Some(previous_trip) = previous_vehicle_trip(trip).await? else {
        return Err(KmReportError::PreviousTripCorrectionNotAllowed.into());
    };

    let mut previous_checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(previous_trip.id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .lock_for_update()
        .get()
        .await?;

    let Some(last_index) = previous_checkpoints.len().checked_sub(1) else {
        return Err(KmReportError::PreviousTripCorrectionNotAllowed.into());
    };
    if previous_checkpoints[last_index].id != correction.checkpoint_id {
        return Err(KmReportError::PreviousTripCorrectionNotAllowed.into());
    }

    update!(previous_checkpoints[last_index] {
        km_reading: correction.new_km.clone(),
    })
    .await?;
    check_km_order(&previous_checkpoints)?;

    if let Some(current_first_km) = current_checkpoints
        .iter()
        .find_map(|checkpoint| checkpoint.km_reading.as_ref())
        && &correction.new_km > current_first_km
    {
        return Err(KmReportError::KmOrderViolation {
            from: correction.new_km.clone(),
            to: current_first_km.clone(),
        }
        .into());
    }

    Box::pin(trips::sync_legs(previous_trip.id)).await?;

    Ok(())
}

async fn previous_vehicle_trip(trip: &Trip) -> laravel::Result<Option<Trip>> {
    let candidates = Trip::query()
        .filter(Trip::vehicle_id.eq(trip.vehicle_id))
        .filter(Trip::id.ne(trip.id))
        .filter(Trip::status.ne(TripStatus::Cancelled))
        .filter(Trip::started_at.is_not_null())
        .order_by(Trip::started_at.desc())
        .order_by(Trip::id.desc())
        .get()
        .await?;

    Ok(candidates.into_iter().find(|candidate| match trip.started_at {
        Some(started_at) => candidate.started_at.is_some_and(|candidate_at| {
            candidate_at < started_at || (candidate_at == started_at && candidate.id < trip.id)
        }),
        None => true,
    }))
}

pub(crate) async fn is_latest_vehicle_trip(trip: &Trip) -> laravel::Result<bool> {
    let candidates = Trip::query()
        .filter(Trip::vehicle_id.eq(trip.vehicle_id))
        .filter(Trip::id.ne(trip.id))
        .filter(Trip::status.ne(TripStatus::Cancelled))
        .filter(Trip::started_at.is_not_null())
        .get()
        .await?;

    let has_newer = candidates.into_iter().any(|candidate| match trip.started_at {
        Some(started_at) => candidate.started_at.is_some_and(|candidate_at| {
            candidate_at > started_at || (candidate_at == started_at && candidate.id > trip.id)
        }),
        None => {
            candidate.id > trip.id
                || matches!(
                    candidate.status,
                    TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered | TripStatus::Handover
                )
        }
    });

    Ok(!has_newer)
}

fn check_km_order(checkpoints: &[TripCheckpoint]) -> laravel::Result<()> {
    let mut previous: Option<&Decimal> = None;
    for checkpoint in checkpoints {
        if let Some(km) = &checkpoint.km_reading {
            if let Some(prev) = previous
                && km < prev
            {
                return Err(KmReportError::KmOrderViolation {
                    from: prev.clone(),
                    to: km.clone(),
                }
                .into());
            }
            previous = Some(km);
        }
    }

    Ok(())
}

fn is_constraint(error: &laravel::Error, expected: &str) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some(expected)
}
