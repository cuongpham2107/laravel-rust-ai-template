use std::fmt;

use laravel::db::{self, col};
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};

use crate::actions::charges::{self, ChargeError};
use crate::models::{Trip, TripCharge, TripKind, TripSettlement};

const BATCH_SIZE: u64 = 200;

/// Phạm vi tính lại khi bảng giá của khách thay đổi: giá cước hoặc phí chờ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecalculateScope {
    Freight,
    Waiting,
}

impl fmt::Display for RecalculateScope {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Freight => "freight",
            Self::Waiting => "waiting",
        };
        formatter.write_str(label)
    }
}

/// Job nền tự động tính cước cho chuyến vừa giao xong.
#[derive(Queueable)]
pub struct CalculateTripCharge {
    pub trip_id: u64,
}

#[job]
impl CalculateTripCharge {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(trip) = Trip::find(self.trip_id).await? else {
            return Ok(());
        };
        if trip.kind != TripKind::Cargo {
            return Ok(());
        }

        let is_manual = TripCharge::query()
            .filter(TripCharge::trip_id.eq(self.trip_id) & TripCharge::manually_updated_at.is_not_null())
            .exists()
            .await?;
        if is_manual {
            return Ok(());
        }

        ignore_non_recalculable(charges::calculate(self.trip_id).await)
    }
}

/// Job nền tính lại theo lô 200 chuyến chưa chốt, chưa sửa tay của một khách.
#[derive(Queueable)]
pub struct RecalculateCustomerCharges {
    pub customer_id: u64,
    pub scope: RecalculateScope,
}

#[job(unique_for = 10.minutes())]
impl RecalculateCustomerCharges {
    fn unique_id(&self) -> String {
        format!("customer-charges-{}-{}", self.customer_id, self.scope)
    }

    pub async fn handle(self) -> laravel::Result<()> {
        let mut last_id = 0_u64;
        loop {
            let batch = TripCharge::query()
                .filter(
                    TripCharge::customer_id.eq(self.customer_id)
                        & TripCharge::manually_updated_at.is_null()
                        & !has_active_settlement()
                        & TripCharge::id.gt(last_id),
                )
                .order_by(TripCharge::id.asc())
                .limit(BATCH_SIZE)
                .get()
                .await?;
            if batch.is_empty() {
                break;
            }
            last_id = batch.last().map_or(last_id, |charge| charge.id);

            for charge in batch {
                let result = match self.scope {
                    RecalculateScope::Freight => charges::calculate(charge.trip_id).await.map(|_| ()),
                    RecalculateScope::Waiting => charges::refresh_waiting(charge.trip_id).await.map(|_| ()),
                };
                ignore_non_recalculable(result)?;
            }
        }

        Ok(())
    }
}

/// Job nền duy nhất tính lại giờ chờ sau khi thay đổi định mức tuyến.
#[derive(Queueable)]
pub struct RecalculateWaitingAfterBenchmarkChange;

#[job(unique_for = 10.minutes())]
impl RecalculateWaitingAfterBenchmarkChange {
    fn unique_id(&self) -> &'static str {
        "route-travel-benchmarks"
    }

    pub async fn handle(self) -> laravel::Result<()> {
        let mut last_id = 0_u64;
        loop {
            let batch = TripCharge::query()
                .filter(
                    TripCharge::manually_updated_at.is_null() & !has_active_settlement() & TripCharge::id.gt(last_id),
                )
                .order_by(TripCharge::id.asc())
                .limit(BATCH_SIZE)
                .get()
                .await?;
            if batch.is_empty() {
                break;
            }
            last_id = batch.last().map_or(last_id, |charge| charge.id);

            for charge in batch {
                ignore_non_recalculable(charges::refresh_waiting(charge.trip_id).await)?;
            }
        }

        Ok(())
    }
}

fn has_active_settlement() -> db::Condition {
    db::exists(
        TripSettlement::query().filter(
            col("trip_settlements.trip_id").eq(col("trip_charges.trip_id")) & TripSettlement::voided_at.is_null(),
        ),
    )
}

fn ignore_non_recalculable<T>(result: laravel::Result<T>) -> laravel::Result<()> {
    match result {
        Ok(_) => Ok(()),
        Err(error)
            if matches!(
                error.downcast_ref::<ChargeError>(),
                Some(ChargeError::AlreadySettled | ChargeError::NotCargoTrip)
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}
