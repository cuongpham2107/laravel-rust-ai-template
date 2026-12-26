use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{CargoType, Customer, FreightRateTier, User, Zone};

/// Tính cước theo số tấn của xe, hoặc theo khoảng cân nặng của từng phiếu giao hàng.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum PricingMethod {
    #[label("Theo loại xe / tấn")]
    ByVehicle,
    #[label("Theo khoảng cân nặng")]
    ByWeightRange,
}

/// Bảng giá cước của một khách từ vùng này đến vùng kia trong một khoảng ngày. Giá nằm ở
/// `FreightRateTier`.
#[model]
pub struct FreightRate {
    pub id: u64,
    pub customer_id: u64,
    pub origin_zone_id: u64,
    pub destination_zone_id: u64,
    #[default]
    pub cargo_type: CargoType,
    #[default]
    pub rate_type: String,
    #[default]
    pub pricing_method: PricingMethod,
    pub effective_from: Option<Date>,
    pub effective_to: Option<Date>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to]
    pub origin_zone: BelongsTo<Zone>,
    #[belongs_to]
    pub destination_zone: BelongsTo<Zone>,
    #[has_many]
    pub tiers: HasMany<FreightRateTier>,
}

pub struct FreightRatePolicy;

#[policy]
impl FreightRatePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:FreightRate").await
    }

    pub async fn view(user: &User, _rate: &FreightRate) -> laravel::Result<bool> {
        user.has_permission("View:FreightRate").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:FreightRate").await
    }

    pub async fn update(user: &User, _rate: &FreightRate) -> laravel::Result<bool> {
        user.has_permission("Update:FreightRate").await
    }

    pub async fn delete(user: &User, _rate: &FreightRate) -> laravel::Result<bool> {
        user.has_permission("Delete:FreightRate").await
    }
}

#[factory(FreightRate)]
pub struct FreightRateFactory;

impl FreightRateFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FreightRate> {
        create!(FreightRate {
            customer: Customer::factory(),
            origin_zone: Zone::factory(),
            destination_zone: Zone::factory(),
        })
    }
}
