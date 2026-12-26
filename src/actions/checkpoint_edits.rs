use laravel::db;
use laravel::errors::Status;
use laravel::model::{ModelNotFound, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::actions::trips;
use crate::models::{
    KmReportStatus, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripKmReport, TripStatus, User,
};

/// Một bản sửa mốc lịch sử: đổi giờ hiệu lực và/hoặc số km đọc.
pub struct CheckpointEdit {
    pub checkpoint_id: u64,
    pub adjusted_at: Option<Timestamp>,
    pub km_reading: Option<Decimal>,
}

/// Danh sách mốc cần sửa và xóa trong một lần lưu.
pub struct CheckpointEdits {
    pub updates: Vec<CheckpointEdit>,
    pub deletes: Vec<u64>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum CheckpointEditError {
    #[error("Không tìm thấy mốc hành trình.")]
    #[status(404)]
    CheckpointNotFound,

    #[error("Không thể xóa mốc của chuyến đã hoàn thành hoặc đã hủy.")]
    #[status(409)]
    TripClosed,

    #[error("Thứ tự thời gian của các mốc bị ngược.")]
    #[status(422)]
    TimeOrderViolation,

    #[error("Số km các mốc bị ngược từ {from} xuống {to}.")]
    #[status(422)]
    KmOrderViolation { from: Decimal, to: Decimal },

    #[error("Không thể lùi bước chuyến từ {from:?} sang {to:?}.")]
    #[status(409)]
    StatusTransition { from: TripStatus, to: TripStatus },
}

/// Điều hành sửa giờ hiệu lực/km hoặc xóa mốc lịch sử, kiểm tra chuỗi mốc và tính lại bước chuyến,
/// chặng lái, đóng báo sai km đang chờ.
pub async fn apply_checkpoint_edits(
    trip_id: u64,
    edits: CheckpointEdits,
    editor: &User,
) -> laravel::Result<Trip> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    db::transaction_with_attempts(3, async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let closed = matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled);
        if closed && !edits.deletes.is_empty() {
            return Err(CheckpointEditError::TripClosed.into());
        }

        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .lock_for_update()
            .get()
            .await?;
        let ids = checkpoints.iter().map(|checkpoint| checkpoint.id).collect::<Vec<_>>();

        for edit in &edits.updates {
            if !ids.contains(&edit.checkpoint_id) {
                return Err(CheckpointEditError::CheckpointNotFound.into());
            }
        }
        for checkpoint_id in &edits.deletes {
            if !ids.contains(checkpoint_id) {
                return Err(CheckpointEditError::CheckpointNotFound.into());
            }
        }

        for edit in &edits.updates {
            let mut checkpoint = TripCheckpoint::query()
                .lock_for_update()
                .find_or_fail(edit.checkpoint_id)
                .await?;
            let adjusted_at = edit.adjusted_at.or(checkpoint.adjusted_at);
            let km_reading = edit
                .km_reading
                .clone()
                .or_else(|| checkpoint.km_reading.clone());
            update!(checkpoint {
                adjusted_at: adjusted_at,
                km_reading: km_reading,
            })
            .await?;
        }
        for checkpoint_id in &edits.deletes {
            let checkpoint = TripCheckpoint::find_or_fail(*checkpoint_id).await?;
            checkpoint.delete().await?;
        }

        let mut remaining = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .get()
            .await?;
        remaining.sort_by_key(|checkpoint| {
            (
                checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at),
                checkpoint.id,
            )
        });
        validate_time_order(&remaining)?;
        validate_km_order(&remaining)?;

        if !closed {
            let target = if remaining.is_empty() {
                TripStatus::Pending
            } else {
                let pickup_stops = stop_count(&trip, StopKind::Pickup).await?;
                let delivery_stops = stop_count(&trip, StopKind::Delivery).await?;
                trips::derive_status(trip.kind, pickup_stops, delivery_stops, &remaining)
            };
            if target != trip.status {
                if !trip.status.can_become(target, trip.kind) {
                    return Err(CheckpointEditError::StatusTransition {
                        from: trip.status,
                        to: target,
                    }
                    .into());
                }
                trip = Box::pin(trips::change_status(trip.id, target, laravel::now().timestamp())).await?;
            }
        }

        Box::pin(trips::sync_legs(trip.id)).await?;

        let pending_reports = TripKmReport::query()
            .filter(TripKmReport::trip_id.eq(trip.id))
            .filter(TripKmReport::status.eq(KmReportStatus::Pending))
            .get()
            .await?;
        for mut report in pending_reports {
            update!(report {
                status: KmReportStatus::Resolved,
                admin_note: Some("Điều chỉnh mốc trực tiếp".to_owned()),
                resolved_by: Some(editor.id),
                resolved_at: laravel::now().timestamp(),
            })
            .await?;
        }

        Ok(trip)
    })
    .await
}

fn validate_time_order(checkpoints: &[TripCheckpoint]) -> laravel::Result<()> {
    let mut previous: Option<Timestamp> = None;
    for checkpoint in checkpoints {
        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
        if let Some(previous) = previous
            && at < previous
        {
            return Err(CheckpointEditError::TimeOrderViolation.into());
        }
        previous = Some(at);
    }

    Ok(())
}

fn validate_km_order(checkpoints: &[TripCheckpoint]) -> laravel::Result<()> {
    let mut previous: Option<&Decimal> = None;
    for checkpoint in checkpoints {
        if let Some(km) = &checkpoint.km_reading {
            if let Some(prev) = previous
                && km < prev
            {
                return Err(CheckpointEditError::KmOrderViolation {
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

async fn stop_count(trip: &Trip, kind: StopKind) -> laravel::Result<usize> {
    let Some(order_id) = trip.order_id else {
        return Ok(0);
    };
    let _ = Order::find(order_id).await?;
    let count = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id))
        .filter(RouteStop::kind.eq(kind))
        .count()
        .await?;
    Ok(usize::try_from(count).unwrap_or(0))
}
