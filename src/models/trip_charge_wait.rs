use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{RouteStop, TripCharge, WaitingFeeRate, WaitingMode};

/// Giờ chờ tại một điểm lấy hoặc điểm trả, và kiểu chờ kế toán đã chọn cho điểm đó.
#[model]
pub struct TripChargeWait {
    pub id: u64,
    pub trip_charge_id: u64,
    pub stop_id: u64,
    pub waiting_mode: Option<WaitingMode>,
    #[default]
    pub service_minutes: i32,
    #[default]
    pub queue_minutes: i32,
    #[default]
    pub free_minutes: i32,
    #[default]
    pub billable_minutes: i32,
    pub unit_price: Option<Decimal>,
    pub waiting_fee_rate_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip_charge: BelongsTo<TripCharge>,
    #[belongs_to]
    pub stop: BelongsTo<RouteStop>,
    #[belongs_to]
    pub waiting_fee_rate: BelongsTo<Option<WaitingFeeRate>>,
}

#[factory(TripChargeWait)]
pub struct TripChargeWaitFactory;

impl TripChargeWaitFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripChargeWait> {
        create!(TripChargeWait {
            trip_charge: TripCharge::factory(),
            stop: RouteStop::factory(),
        })
    }
}
