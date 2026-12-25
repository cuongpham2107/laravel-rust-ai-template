use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Vehicle;

/// Km xe chạy trong một kỳ, từ 12:00 ngày 23 đến 12:00 ngày 23 tháng sau, và phí vượt định mức.
/// Định mức, đơn giá và chủ xe được chép vào đây để kỳ cũ không đổi khi thông tin xe đổi.
#[model]
pub struct VehicleKmCycle {
    pub id: u64,
    pub vehicle_id: u64,
    pub cycle_start: Timestamp,
    pub cycle_end: Option<Timestamp>,
    pub start_km: Decimal,
    pub end_km: Option<Decimal>,
    pub km_run: Option<Decimal>,
    pub tracks_km_over: bool,
    pub km_limit: i32,
    #[default]
    pub over_km: Decimal,
    #[default]
    pub over_fee_per_km: Decimal,
    #[default]
    pub over_fee: Decimal,
    pub vehicle_owner: Option<String>,
    pub start_km_confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
}

#[factory(VehicleKmCycle)]
pub struct VehicleKmCycleFactory;

impl VehicleKmCycleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<VehicleKmCycle> {
        create!(VehicleKmCycle {
            vehicle: Vehicle::factory(),
            cycle_start: laravel::now(),
            start_km: Decimal::from(1_000),
            tracks_km_over: false,
            km_limit: 3_000,
        })
    }

    pub fn closed(self) -> Self {
        self.state(|cycle, _| {
            cycle
                .cycle_end(laravel::now())
                .end_km(Decimal::from(4_000))
                .km_run(Decimal::from(3_000))
        })
    }
}
