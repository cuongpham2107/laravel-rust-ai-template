use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::WaitingFeeRate;

/// Đơn giá mỗi khối giờ chờ và số phút miễn phí theo số tấn hoặc khoảng tấn. Để trống cả hai là áp dụng
/// cho mọi số tấn.
#[model]
pub struct WaitingFeeTier {
    pub id: u64,
    pub waiting_fee_rate_id: u64,
    pub tonnage: Option<Decimal>,
    pub from_ton: Option<Decimal>,
    pub to_ton: Option<Decimal>,
    pub fee: Decimal,
    #[default]
    pub free_minutes: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub waiting_fee_rate: BelongsTo<WaitingFeeRate>,
}

#[factory(WaitingFeeTier)]
pub struct WaitingFeeTierFactory;

impl WaitingFeeTierFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WaitingFeeTier> {
        create!(WaitingFeeTier {
            waiting_fee_rate: WaitingFeeRate::factory(),
            tonnage: Decimal::from(10),
            fee: Decimal::from(100_000),
            free_minutes: 60,
        })
    }
}
