use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{FeeRate, Location, Zone};

/// Nơi áp dụng một `FeeRate`: một địa điểm hoặc một vùng.
#[model]
pub struct FeeRatePlace {
    pub id: u64,
    pub fee_rate_id: u64,
    pub location_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub fee_rate: BelongsTo<FeeRate>,
    #[belongs_to]
    pub location: BelongsTo<Option<Location>>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
}

#[factory(FeeRatePlace)]
pub struct FeeRatePlaceFactory;

impl FeeRatePlaceFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FeeRatePlace> {
        create!(FeeRatePlace {
            fee_rate: FeeRate::factory(),
            zone: Zone::factory(),
        })
    }
}
