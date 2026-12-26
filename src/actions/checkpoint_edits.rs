use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::errors::Status;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::actions::checkpoints;
use crate::actions::km_reports;
use crate::models::{KmReportStatus, Trip, TripCheckpoint, TripKmReport, User, Vehicle};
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
