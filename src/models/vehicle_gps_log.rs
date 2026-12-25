use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Vehicle;

/// Lịch sử vị trí của xe do thiết bị GPS gửi về, chỉ thêm và xóa bớt bản cũ.
#[model]
pub struct VehicleGpsLog {
    pub id: u64,
    pub vehicle_id: u64,
    pub lat: Decimal,
    pub lng: Decimal,
    pub speed: Option<Decimal>,
    pub direction: Option<i16>,
    pub car_status: Option<i16>,
    pub address: Option<String>,
    pub recorded_at: Timestamp,
    pub created_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

#[factory(VehicleGpsLog)]
pub struct VehicleGpsLogFactory;

impl VehicleGpsLogFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VehicleGpsLog> {
        create!(VehicleGpsLog {
            vehicle: Vehicle::factory(),
            lat: fake.decimal(20..=21, 7),
            lng: fake.decimal(105..=106, 7),
            recorded_at: laravel::now(),
        })
    }
}
