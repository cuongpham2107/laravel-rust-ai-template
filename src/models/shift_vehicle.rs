use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{DriverShift, Vehicle};

/// Một lần lái xe dùng một xe trong ca. So km ở đây với các `TripLeg` để biết km chạy ngoài chuyến.
#[model]
pub struct ShiftVehicle {
    pub id: u64,
    pub shift_id: u64,
    pub vehicle_id: u64,
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub shift: BelongsTo<DriverShift>,
    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

#[factory(ShiftVehicle)]
pub struct ShiftVehicleFactory;

impl ShiftVehicleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ShiftVehicle> {
        create!(ShiftVehicle {
            shift: DriverShift::factory(),
            vehicle: Vehicle::factory(),
            start_km: Decimal::from(1_000),
            started_at: laravel::now(),
        })
    }
}
