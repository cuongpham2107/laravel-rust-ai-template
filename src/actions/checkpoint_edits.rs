use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::actions::checkpoints;
use crate::actions::km_reports;
use crate::models::{
    CheckpointType, KmReportStatus, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripKmReport, TripStatus,
    User, Vehicle,
};
use crate::support::km::KmError;

/// Một mốc cần sửa giờ kế toán hoặc số km; trường `None` giữ nguyên giá trị cũ.
#[derive(Clone)]
pub struct CheckpointEdit {
    pub checkpoint_id: u64,
    pub adjusted_at: Option<Timestamp>,
    pub km_reading: Option<Decimal>,
}

impl CheckpointEdit {
    #[must_use]
    pub fn new(checkpoint_id: u64) -> Self {
        Self {
            checkpoint_id,
            adjusted_at: None,
            km_reading: None,
        }
    }

    #[must_use]
    pub fn adjusted_at(mut self, adjusted_at: Timestamp) -> Self {
        self.adjusted_at = Some(adjusted_at);
        self
    }

    #[must_use]
    pub fn km_reading(mut self, km_reading: Decimal) -> Self {
        self.km_reading = Some(km_reading);
        self
    }
}

pub type CheckpointUpdate = CheckpointEdit;

/// Danh sách sửa và xóa mốc lịch sử của một chuyến do điều hành gửi lên.
#[derive(Clone, Default)]
pub struct CheckpointEdits {
    pub edits: Vec<CheckpointEdit>,
    pub deletes: Vec<u64>,
}

impl CheckpointEdits {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn edit(mut self, edit: CheckpointEdit) -> Self {
        self.edits.push(edit);
        self
    }

    #[must_use]
    pub fn delete(mut self, checkpoint_id: u64) -> Self {
        self.deletes.push(checkpoint_id);
        self
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum CheckpointEditError {
    #[error("Mốc không thuộc chuyến này.")]
    #[status(422)]
    CheckpointNotInTrip,

    #[error("Một mốc không thể vừa sửa vừa xóa.")]
    #[status(422)]
    ConflictingEdit,

    #[error("Số km không được âm.")]
    #[status(422)]
    NegativeKm,

    #[error("Thời gian mốc bị ngược so với mốc trước.")]
    #[status(422)]
    TimeWentBackwards,

    #[error("Số km các mốc bị ngược từ {from} xuống {to}.")]
    #[status(422)]
    KmOrderViolation { from: Decimal, to: Decimal },

    #[error("{message}")]
    #[status(422)]
    InvalidChain { message: String },
}

/// Điều hành sửa giờ/km hoặc xóa mốc lịch sử, kiểm tra chuỗi mốc/km hợp lệ rồi tính lại bước
/// chuyến và chặng lái.
pub async fn apply_checkpoint_edits(trip_id: u64, edits: CheckpointEdits, editor: &User) -> laravel::Result<Trip> {
    apply_edits(trip_id, edits, editor).await
}

pub async fn apply_edits(trip_id: u64, edits: CheckpointEdits, editor: &User) -> laravel::Result<Trip> {
    let outcome = db::transaction_with_attempts(3, async |_| {
        apply_edits_in_transaction(trip_id, edits.clone(), editor).await
    })
    .await;
    crate::actions::charges::map_settled_error(outcome)
}

/// Sửa mốc cho màn hình Bảng kê cước: khóa chuyến và từ chối `409` nếu chuyến đã chốt cước.
pub async fn apply_billing_edits(trip_id: u64, edits: CheckpointEdits, editor: &User) -> laravel::Result<Trip> {
    let outcome = db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        crate::actions::charges::ensure_not_settled(trip.id).await?;
        apply_edits_in_transaction(trip_id, edits.clone(), editor).await
    })
    .await;
    crate::actions::charges::map_settled_error(outcome)
}

async fn apply_edits_in_transaction(trip_id: u64, edits: CheckpointEdits, editor: &User) -> laravel::Result<Trip> {
    let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
    let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(trip.vehicle_id).await?;

    let mut checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .lock_for_update()
        .get()
        .await?;
    let original_checkpoints = checkpoints.clone();
    let mut index_by_id: HashMap<u64, usize> = checkpoints
        .iter()
        .enumerate()
        .map(|(index, checkpoint)| (checkpoint.id, index))
        .collect();
    let deleted_ids: HashSet<u64> = edits.deletes.iter().copied().collect();
    for checkpoint_id in &deleted_ids {
        if !index_by_id.contains_key(checkpoint_id) {
            return Err(CheckpointEditError::CheckpointNotInTrip.into());
        }
    }

    for edit in &edits.edits {
        if deleted_ids.contains(&edit.checkpoint_id) {
            return Err(CheckpointEditError::ConflictingEdit.into());
        }
        let Some(index) = index_by_id.get(&edit.checkpoint_id).copied() else {
            return Err(CheckpointEditError::CheckpointNotInTrip.into());
        };
        let checkpoint = &mut checkpoints[index];
        if let Some(adjusted_at) = edit.adjusted_at {
            checkpoint.adjusted_at = Some(adjusted_at);
        }
        if let Some(km_reading) = edit.km_reading.clone() {
            if km_reading < Decimal::from(0) {
                return Err(CheckpointEditError::NegativeKm.into());
            }
            checkpoint.km_reading = Some(km_reading);
        }
    }

    let removed = if deleted_ids.is_empty() {
        Vec::new()
    } else {
        let mut removed = Vec::new();
        checkpoints.retain(|checkpoint| {
            if deleted_ids.contains(&checkpoint.id) {
                removed.push(checkpoint.clone());
                false
            } else {
                true
            }
        });
        removed
    };
    index_by_id.clear();

    validate_time_order(&checkpoints)?;
    validate_checkpoint_sequence(trip.kind, &checkpoints, laravel::now().timestamp())?;

    let mut reports = TripKmReport::query()
        .filter(TripKmReport::trip_id.eq(trip.id))
        .lock_for_update()
        .get()
        .await?;
    for report in &mut reports {
        let references_deleted = report
            .checkpoint_id
            .is_some_and(|checkpoint_id| deleted_ids.contains(&checkpoint_id));
        let is_pending = report.status == KmReportStatus::Pending;
        if !references_deleted && !is_pending {
            continue;
        }

        let mut save = report.update();
        if references_deleted {
            save = save.checkpoint_id(None::<u64>);
        }
        if is_pending {
            save = save
                .status(KmReportStatus::Resolved)
                .admin_note(Some("Đã sửa mốc qua màn hình điều hành".to_owned()))
                .resolved_by(editor.id)
                .resolved_at(laravel::now());
        }
        save.await?;
    }

    for checkpoint in &removed {
        checkpoint.clone().delete().await?;
    }
    for updated in &checkpoints {
        let Some(mut original) = original_checkpoints
            .iter()
            .find(|checkpoint| checkpoint.id == updated.id)
            .cloned()
        else {
            continue;
        };
        let adjusted_at = updated.adjusted_at;
        let km_reading = updated.km_reading.clone();
        update!(original {
            adjusted_at: adjusted_at,
            km_reading: km_reading,
        })
        .await?;
    }

    if let Err(error) = checkpoints::recompute_trip(&trip).await {
        if let Some(km_error) = error.downcast_ref::<KmError>() {
            return Err(map_km_error(km_error).into());
        }
        return Err(error);
    }

    if km_reports::is_latest_vehicle_trip(&trip).await?
        && let Some(max_km) = checkpoints
            .iter()
            .filter_map(|checkpoint| checkpoint.km_reading.clone())
            .max()
    {
        update!(vehicle { odometer_km: max_km }).await?;
    }

    Trip::find_or_fail(trip.id).await
}

/// Thêm một mốc hành trình từ màn hình quản trị, kiểm tra trình tự/điều kiện tiên quyết rồi tính
/// lại bước chuyến.
pub struct NewTripCheckpoint {
    pub checkpoint_type: CheckpointType,
    pub occurred_at: Option<Timestamp>,
    pub stop_id: Option<u64>,
}

pub async fn add_checkpoint(trip_id: u64, input: NewTripCheckpoint, editor: &User) -> laravel::Result<Trip> {
    let _ = editor;
    Box::pin(add_checkpoint_impl(trip_id, input)).await
}

async fn add_checkpoint_impl(trip_id: u64, input: NewTripCheckpoint) -> laravel::Result<Trip> {
    let now = laravel::now().timestamp();
    let checkpoint_type = input.checkpoint_type;
    let stop_id = input.stop_id;
    let occurred_at = input.occurred_at.unwrap_or(now);
    let (trip, checkpoints) = Box::pin(db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if !is_checkpoint_allowed(trip.kind, checkpoint_type) {
            return Err(CheckpointEditError::InvalidChain {
                message: "Loại mốc này không hợp lệ cho chuyến rỗng hoặc bảo dưỡng.".to_owned(),
            }
            .into());
        }
        let needs_stop = matches!(
            checkpoint_type,
            CheckpointType::ArrivedPickup
                | CheckpointType::LeftPickup
                | CheckpointType::ArrivedDelivery
                | CheckpointType::Completed
        );
        match (needs_stop, stop_id) {
            (true, None) => {
                return Err(CheckpointEditError::InvalidChain {
                    message: "Loại mốc này cần chọn điểm dừng.".to_owned(),
                }
                .into());
            }
            (false, Some(_)) => {
                return Err(CheckpointEditError::InvalidChain {
                    message: "Loại mốc này không được gắn điểm dừng.".to_owned(),
                }
                .into());
            }
            _ => {}
        }
        if let Some(stop_id) = stop_id {
            let Some(order_id) = trip.order_id else {
                return Err(CheckpointEditError::InvalidChain {
                    message: "Chuyến này không có đơn để gắn điểm dừng.".to_owned(),
                }
                .into());
            };
            let stop = crate::models::RouteStop::find_or_fail(stop_id).await?;
            let expected = if matches!(
                checkpoint_type,
                CheckpointType::ArrivedPickup | CheckpointType::LeftPickup
            ) {
                crate::models::StopKind::Pickup
            } else {
                crate::models::StopKind::Delivery
            };
            if stop.order_id != Some(order_id) || stop.kind != expected {
                return Err(CheckpointEditError::InvalidChain {
                    message: "Điểm dừng không thuộc đơn của chuyến hoặc sai loại.".to_owned(),
                }
                .into());
            }
        }
        if checkpoint_type != CheckpointType::DriverSwap {
            let mut duplicate_query = TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.eq(trip.id))
                .filter(TripCheckpoint::checkpoint_type.eq(checkpoint_type));
            duplicate_query = match stop_id {
                Some(stop_id) => duplicate_query.filter(TripCheckpoint::stop_id.eq(stop_id)),
                None => duplicate_query.filter(TripCheckpoint::stop_id.is_null()),
            };
            if duplicate_query.exists().await? {
                return Err(CheckpointEditError::InvalidChain {
                    message: format!(
                        "Mốc \"{}\" đã tồn tại trên chuyến/điểm này.",
                        checkpoint_type_label(checkpoint_type)
                    ),
                }
                .into());
            }
        }
        create!(TripCheckpoint {
            trip_id: trip.id,
            stop_id,
            checkpoint_type,
            occurred_at,
            vehicle_id: Some(trip.vehicle_id),
        })
        .await?;
        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .lock_for_update()
            .get()
            .await?;
        validate_time_order(&checkpoints)?;
        validate_checkpoint_sequence(trip.kind, &checkpoints, now)?;
        Ok::<_, laravel::Error>((trip, checkpoints))
    }))
    .await?;
    Box::pin(recompute_trip_after_add(&trip, &checkpoints, now)).await?;
    let updated = Trip::find_or_fail(trip.id).await?;
    if checkpoint_type == CheckpointType::End && trip.kind != TripKind::Cargo && updated.status == TripStatus::Started {
        Box::pin(crate::actions::trips::change_status(
            trip.id,
            TripStatus::Completed,
            occurred_at,
        ))
        .await?;
    } else if checkpoint_type == CheckpointType::Cancelled && updated.status != TripStatus::Cancelled {
        Box::pin(crate::actions::trips::change_status(
            trip.id,
            TripStatus::Cancelled,
            occurred_at,
        ))
        .await?;
    }
    Trip::find_or_fail(trip.id).await
}

async fn recompute_trip_after_add(trip: &Trip, checkpoints: &[TripCheckpoint], at: Timestamp) -> laravel::Result<()> {
    let pickup_stops = stop_count_for_trip(trip, StopKind::Pickup).await?;
    let delivery_stops = stop_count_for_trip(trip, StopKind::Delivery).await?;
    let target = crate::actions::trips::derive_status(trip.kind, pickup_stops, delivery_stops, checkpoints);
    if target != trip.status {
        Box::pin(crate::actions::trips::change_status(trip.id, target, at)).await?;
    }
    Box::pin(crate::actions::trips::sync_legs(trip.id)).await?;
    Ok(())
}

async fn stop_count_for_trip(trip: &Trip, kind: StopKind) -> laravel::Result<usize> {
    let Some(order_id) = trip.order_id else {
        return Ok(0);
    };
    let count = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id))
        .filter(RouteStop::kind.eq(kind))
        .count()
        .await?;
    Ok(usize::try_from(count).unwrap_or(0))
}

pub fn is_checkpoint_allowed(trip_kind: TripKind, checkpoint_type: CheckpointType) -> bool {
    if trip_kind == TripKind::Cargo {
        return true;
    }
    matches!(
        checkpoint_type,
        CheckpointType::Started | CheckpointType::End | CheckpointType::DriverSwap | CheckpointType::Cancelled
    )
}

pub fn validate_checkpoint_sequence(
    trip_kind: TripKind,
    checkpoints: &[TripCheckpoint],
    now: Timestamp,
) -> laravel::Result<()> {
    let effective_at = |checkpoint: &TripCheckpoint| checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);

    for checkpoint in checkpoints {
        if effective_at(checkpoint) > now {
            return Err(CheckpointEditError::InvalidChain {
                message: format!(
                    "Thời gian mốc \"{}\" không được lớn hơn thời gian hiện tại.",
                    checkpoint_type_label(checkpoint.checkpoint_type)
                ),
            }
            .into());
        }
    }

    let mut seen: HashSet<(CheckpointType, Option<u64>)> = HashSet::new();
    for checkpoint in checkpoints {
        if checkpoint.checkpoint_type == CheckpointType::DriverSwap {
            continue;
        }
        if !seen.insert((checkpoint.checkpoint_type, checkpoint.stop_id)) {
            return Err(CheckpointEditError::InvalidChain {
                message: format!(
                    "Bị trùng mốc \"{}\" trên cùng một chuyến/điểm.",
                    checkpoint_type_label(checkpoint.checkpoint_type)
                ),
            }
            .into());
        }
    }

    if let Some((started_index, started)) = checkpoints
        .iter()
        .enumerate()
        .find(|(_, checkpoint)| checkpoint.checkpoint_type == CheckpointType::Started)
    {
        let started_at = effective_at(started);
        for (index, checkpoint) in checkpoints.iter().enumerate() {
            if index != started_index && effective_at(checkpoint) < started_at {
                return Err(CheckpointEditError::InvalidChain {
                    message: format!(
                        "Mốc \"{}\" không được sớm hơn mốc \"Bắt đầu chuyến\".",
                        checkpoint_type_label(checkpoint.checkpoint_type)
                    ),
                }
                .into());
            }
        }
    }

    if let Some((end_index, end)) = checkpoints
        .iter()
        .enumerate()
        .find(|(_, checkpoint)| checkpoint.checkpoint_type == CheckpointType::End)
    {
        let end_at = effective_at(end);
        for (index, checkpoint) in checkpoints.iter().enumerate() {
            if index != end_index
                && checkpoint.checkpoint_type != CheckpointType::Cancelled
                && effective_at(checkpoint) > end_at
            {
                return Err(CheckpointEditError::InvalidChain {
                    message: format!(
                        "Mốc \"Kết thúc xe\" không được sớm hơn mốc \"{}\".",
                        checkpoint_type_label(checkpoint.checkpoint_type)
                    ),
                }
                .into());
            }
        }
    }

    let has_cancelled = checkpoints
        .iter()
        .any(|checkpoint| checkpoint.checkpoint_type == CheckpointType::Cancelled);
    if trip_kind != TripKind::Cargo || has_cancelled {
        return Ok(());
    }

    let arrived_pickups: Vec<&TripCheckpoint> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::ArrivedPickup)
        .collect();
    let left_pickups: Vec<&TripCheckpoint> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::LeftPickup)
        .collect();
    let arrived_deliveries: Vec<&TripCheckpoint> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::ArrivedDelivery)
        .collect();

    for checkpoint in checkpoints {
        match checkpoint.checkpoint_type {
            CheckpointType::LeftPickup => {
                let matching = arrived_pickups
                    .iter()
                    .copied()
                    .find(|arrived| checkpoint.stop_id.is_none() || arrived.stop_id == checkpoint.stop_id);
                let Some(arrived) = matching else {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Đang thiếu mốc \"Đến lấy hàng\" trước mốc \"Rời lấy hàng\".".to_owned(),
                    }
                    .into());
                };
                if effective_at(checkpoint) < effective_at(arrived) {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Mốc \"Rời lấy hàng\" không được sớm hơn mốc \"Đến lấy hàng\".".to_owned(),
                    }
                    .into());
                }
            }
            CheckpointType::ArrivedDelivery => {
                let Some(left_pickup) = left_pickups.iter().copied().max_by_key(|left| effective_at(left)) else {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Đang thiếu mốc \"Rời lấy hàng\" trước khi giao hàng.".to_owned(),
                    }
                    .into());
                };
                if effective_at(checkpoint) < effective_at(left_pickup) {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Mốc \"Đến giao hàng\" không được sớm hơn mốc \"Rời lấy hàng\".".to_owned(),
                    }
                    .into());
                }
            }
            CheckpointType::Completed => {
                let matching = arrived_deliveries
                    .iter()
                    .copied()
                    .find(|arrived| checkpoint.stop_id.is_none() || arrived.stop_id == checkpoint.stop_id);
                let Some(arrived) = matching else {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Đang thiếu mốc \"Đến giao hàng\" cùng điểm trước mốc \"Hoàn thành\".".to_owned(),
                    }
                    .into());
                };
                if effective_at(checkpoint) < effective_at(arrived) {
                    return Err(CheckpointEditError::InvalidChain {
                        message: "Mốc \"Hoàn thành\" không được sớm hơn mốc \"Đến giao hàng\".".to_owned(),
                    }
                    .into());
                }
            }
            _ => {}
        }
    }

    Ok(())
}

fn checkpoint_type_label(kind: CheckpointType) -> &'static str {
    match kind {
        CheckpointType::Started => "Bắt đầu",
        CheckpointType::ArrivedPickup => "Đến lấy hàng",
        CheckpointType::LeftPickup => "Rời lấy hàng",
        CheckpointType::ArrivedDelivery => "Đến giao hàng",
        CheckpointType::Completed => "Hoàn thành",
        CheckpointType::DriverSwap => "Đảo lái",
        CheckpointType::End => "Kết thúc",
        CheckpointType::Cancelled => "Hủy",
    }
}

fn validate_time_order(checkpoints: &[TripCheckpoint]) -> laravel::Result<()> {
    let mut previous: Option<Timestamp> = None;
    for checkpoint in checkpoints {
        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
        if let Some(previous) = previous
            && at < previous
        {
            return Err(CheckpointEditError::TimeWentBackwards.into());
        }
        previous = Some(at);
    }

    Ok(())
}

fn map_km_error(error: &KmError) -> CheckpointEditError {
    match error {
        KmError::KmWentBackwards { from, to } => CheckpointEditError::KmOrderViolation {
            from: from.clone(),
            to: to.clone(),
        },
        other => CheckpointEditError::InvalidChain {
            message: other.to_string(),
        },
    }
}
