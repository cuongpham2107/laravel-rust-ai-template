use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Vehicle;

/// Nơi gửi vị trí: thiết bị EUP trên xe hoặc điện thoại của lái xe.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PositionSource {
    Eup,
    Phone,
}

/// Vị trí mới nhất của xe, mỗi xe một dòng. Tách khỏi `Vehicle` vì được ghi đè liên tục.
#[model]
pub struct VehiclePosition {
    pub id: u64,
    pub vehicle_id: u64,
    pub lat: Decimal,
    pub lng: Decimal,
    pub speed: Option<Decimal>,
    pub direction: Option<i16>,
    pub address: Option<String>,
    pub car_status: Option<i16>,
    pub idle_engine_since: Option<Timestamp>,
    pub recorded_at: Timestamp,
    pub source: PositionSource,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

#[factory(VehiclePosition)]
pub struct VehiclePositionFactory;

impl VehiclePositionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VehiclePosition> {
        create!(VehiclePosition {
            vehicle: Vehicle::factory(),
            lat: fake.decimal(20..=21, 7),
            lng: fake.decimal(105..=106, 7),
            recorded_at: laravel::now(),
            source: PositionSource::Eup,
        })
    }
}
