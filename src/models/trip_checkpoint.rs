use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, DriverShift, RouteStop, Trip, TripPhoto, Vehicle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointType {
    Started,
    ArrivedPickup,
    LeftPickup,
    ArrivedDelivery,
    Completed,
    DriverSwap,
    End,
    Cancelled,
}

/// Kết quả so vị trí lúc bấm mốc với vị trí xe và với địa điểm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GeoCheckStatus {
    Valid,
    OutOfRange,
    Unverified,
    Skipped,
}

/// Mốc lái xe bấm khi chạy: bắt đầu, đến điểm lấy, trả xong… `adjusted_at` là giờ kế toán sửa lại,
/// `occurred_at` luôn giữ giờ gốc.
#[model]
pub struct TripCheckpoint {
    pub id: u64,
    pub trip_id: u64,
    pub stop_id: Option<u64>,
    pub checkpoint_type: CheckpointType,
    pub occurred_at: Timestamp,
    pub adjusted_at: Option<Timestamp>,
    pub km_reading: Option<Decimal>,
    pub gps_lat: Option<Decimal>,
    pub gps_lng: Option<Decimal>,
    pub gps_accuracy: Option<i32>,
    pub eup_lat: Option<Decimal>,
    pub eup_lng: Option<Decimal>,
    pub eup_recorded_at: Option<Timestamp>,
    pub eup_speed: Option<Decimal>,
    pub vehicle_distance_m: Option<i32>,
    pub vehicle_geo_status: Option<GeoCheckStatus>,
    pub location_distance_m: Option<i32>,
    pub location_geo_status: Option<GeoCheckStatus>,
    pub voice_note: Option<String>,
    pub driver_id: Option<u64>,
    pub shift_id: Option<u64>,
    pub vehicle_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip: BelongsTo<Trip>,
    #[belongs_to]
    pub stop: BelongsTo<Option<RouteStop>>,
    #[belongs_to]
    pub driver: BelongsTo<Option<Driver>>,
    #[belongs_to]
    pub shift: BelongsTo<Option<DriverShift>>,
    #[belongs_to]
    pub vehicle: BelongsTo<Option<Vehicle>>,
    #[has_many]
    pub photos: HasMany<TripPhoto>,
}

#[factory(TripCheckpoint)]
pub struct TripCheckpointFactory;

impl TripCheckpointFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripCheckpoint> {
        create!(TripCheckpoint {
            trip: Trip::factory(),
            checkpoint_type: CheckpointType::Started,
            occurred_at: laravel::now(),
        })
    }
}
