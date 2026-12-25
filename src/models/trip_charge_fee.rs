use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{FeeRate, FeeType, RouteStop, TripCharge};

/// Một khoản phí khác của chuyến, tự cộng hoặc nhập tay, có thể gắn với một điểm cụ thể.
#[model]
pub struct TripChargeFee {
    pub id: u64,
    pub trip_charge_id: u64,
    pub fee_type_id: u64,
    pub fee_rate_id: Option<u64>,
    pub stop_id: Option<u64>,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
    pub note: Option<String>,
    #[default]
    pub is_auto: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip_charge: BelongsTo<TripCharge>,
    #[belongs_to]
    pub fee_type: BelongsTo<FeeType>,
    #[belongs_to]
    pub fee_rate: BelongsTo<Option<FeeRate>>,
    #[belongs_to]
    pub stop: BelongsTo<Option<RouteStop>>,
}

#[factory(TripChargeFee)]
pub struct TripChargeFeeFactory;

impl TripChargeFeeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripChargeFee> {
        create!(TripChargeFee {
            trip_charge: TripCharge::factory(),
            fee_type: FeeType::factory(),
            amount: Decimal::from(200_000),
        })
    }
}
