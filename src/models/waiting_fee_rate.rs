use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Location, WaitingFeeTier, Zone};

/// Phí chờ áp dụng khi lấy hàng, khi trả hàng, hay cả hai.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WaitingStops {
    Pickup,
    Delivery,
    Both,
}

/// Kiểu chờ. Hàng lạnh có giá riêng khi nổ máy và khi không nổ máy; `Normal` là không phân biệt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WaitingMode {
    Normal,
    EngineOn,
    EngineOff,
}

/// Phí giờ chờ theo khách và nơi chờ. Khách để trống là áp dụng cho mọi khách tại nơi đó. Đơn giá nằm ở
/// `WaitingFeeTier`.
#[model]
pub struct WaitingFeeRate {
    pub id: u64,
    pub customer_id: Option<u64>,
    pub surcharge_type: Option<String>,
    #[default]
    pub stop_kind: WaitingStops,
    #[default]
    pub waiting_mode: WaitingMode,
    pub location_id: Option<u64>,
    pub zone_id: Option<u64>,
    #[default]
    pub block_minutes: i32,
    #[default]
    pub grace_minutes: i32,
    pub effective_from: Option<Date>,
    pub effective_to: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
    #[belongs_to]
    pub location: BelongsTo<Option<Location>>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
    #[has_many]
    pub tiers: HasMany<WaitingFeeTier>,
}

#[factory(WaitingFeeRate)]
pub struct WaitingFeeRateFactory;

impl WaitingFeeRateFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WaitingFeeRate> {
        create!(WaitingFeeRate {
            customer: Customer::factory(),
        })
    }
}
