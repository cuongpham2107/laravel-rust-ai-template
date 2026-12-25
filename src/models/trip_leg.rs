use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, DriverShift, Trip};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HandoverReason {
    ShiftHandover,
    CargoNotUnloaded,
    Other,
}

/// Đoạn đường do một lái xe chạy trong một chuyến; đảo lái thì mở đoạn mới. Đây là nguồn duy nhất để
/// tính km của chuyến, của ca và KPI.
#[model]
pub struct TripLeg {
    pub id: u64,
    pub trip_id: u64,
    pub sequence: i16,
    pub driver_id: Option<u64>,
    pub shift_id: Option<u64>,
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
    #[default]
    pub loaded_km: Decimal,
    #[default]
    pub total_km: Decimal,
    #[default]
    pub empty_km: Decimal,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
    pub handover_reason: Option<HandoverReason>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip: BelongsTo<Trip>,
    #[belongs_to]
    pub driver: BelongsTo<Option<Driver>>,
    #[belongs_to]
    pub shift: BelongsTo<Option<DriverShift>>,
}

#[factory(TripLeg)]
pub struct TripLegFactory;

impl TripLegFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripLeg> {
        create!(TripLeg {
            trip: Trip::factory(),
            sequence: 1,
            driver: Driver::factory(),
            start_km: Decimal::from(1_000),
            started_at: laravel::now(),
        })
    }
}
