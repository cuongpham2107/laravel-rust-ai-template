use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{FreightRate, VehicleType};

/// Một dòng giá cước: số tấn cố định hoặc khoảng tấn, loại xe, giá. Loại xe để trống là áp dụng cho mọi
/// loại xe; dòng có đúng loại xe được ưu tiên.
#[model]
pub struct FreightRateTier {
    pub id: u64,
    pub freight_rate_id: u64,
    pub vehicle_type: Option<VehicleType>,
    pub tonnage: Option<Decimal>,
    pub from_ton: Option<Decimal>,
    pub to_ton: Option<Decimal>,
    pub price: Decimal,
    pub label: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub freight_rate: BelongsTo<FreightRate>,
}

#[factory(FreightRateTier)]
pub struct FreightRateTierFactory;

impl FreightRateTierFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FreightRateTier> {
        create!(FreightRateTier {
            freight_rate: FreightRate::factory(),
            tonnage: Decimal::from(10),
            price: Decimal::from(2_125_000),
        })
    }
}
