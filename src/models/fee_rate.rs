use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, FeeRatePlace, FeeType, Location, User, Zone};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum FeeCalcMethod {
    #[label("Nhập tay")]
    Manual,
    #[label("Cố định")]
    Fixed,
    #[label("Theo pallet")]
    PerPallet,
    #[label("Theo kiện")]
    PerPackage,
    #[label("Theo điểm rẽ")]
    PerExtraDrop,
    #[label("% cước cơ bản")]
    PercentOfBase,
}

/// Phí áp dụng khi nơi khai báo là điểm lấy, điểm trả, hay một trong hai.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum LocationMatchMode {
    #[label("Lấy hoặc trả")]
    Any,
    #[label("Điểm lấy")]
    Pickup,
    #[label("Điểm trả")]
    Delivery,
}

/// Đơn giá một loại phí, dùng chung hoặc riêng cho một khách. `auto_apply` là tự cộng vào cước khi khớp
/// điều kiện.
#[model]
pub struct FeeRate {
    pub id: u64,
    pub fee_type_id: u64,
    pub customer_id: Option<u64>,
    pub label: Option<String>,
    #[default]
    pub calc_method: FeeCalcMethod,
    pub amount: Option<Decimal>,
    #[default]
    pub auto_apply: bool,
    pub pickup_location_id: Option<u64>,
    pub destination_zone_id: Option<u64>,
    #[default]
    pub location_match_mode: LocationMatchMode,
    #[default]
    pub sort_order: i16,
    #[default]
    pub is_active: bool,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub fee_type: BelongsTo<FeeType>,
    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
    #[belongs_to]
    pub pickup_location: BelongsTo<Option<Location>>,
    #[belongs_to]
    pub destination_zone: BelongsTo<Option<Zone>>,
    #[has_many]
    pub places: HasMany<FeeRatePlace>,
}

pub struct FeeRatePolicy;

#[policy]
impl FeeRatePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:FeeRate").await
    }

    pub async fn view(user: &User, _rate: &FeeRate) -> laravel::Result<bool> {
        user.has_permission("View:FeeRate").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:FeeRate").await
    }

    pub async fn update(user: &User, _rate: &FeeRate) -> laravel::Result<bool> {
        user.has_permission("Update:FeeRate").await
    }

    pub async fn delete(user: &User, _rate: &FeeRate) -> laravel::Result<bool> {
        user.has_permission("Delete:FeeRate").await
    }
}

#[factory(FeeRate)]
pub struct FeeRateFactory;

impl FeeRateFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FeeRate> {
        create!(FeeRate {
            fee_type: FeeType::factory(),
            calc_method: FeeCalcMethod::Fixed,
            amount: Decimal::from(200_000),
        })
    }
}
