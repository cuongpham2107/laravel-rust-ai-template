use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Area, Customer, RouteStop, Trip, User};

/// `Hhhk` là đơn hàng hóa hàng không, `External` là đơn hàng ngoài.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
pub enum OrderType {
    #[serde(rename = "HHHK")]
    Hhhk,
    #[serde(rename = "external")]
    External,
}

/// `Gcr` là hàng thường, `Dgr` là hàng nguy hiểm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum CargoType {
    Gcr,
    Dgr,
}

/// Đơn hàng: khách nào, chở gì. Mỗi đơn có tối đa một chuyến; đơn đang ở bước nào thì xem trạng thái
/// của `Trip`.
#[model]
pub struct Order {
    pub id: u64,
    #[default]
    pub order_code: String,
    #[column("type")]
    #[default]
    pub order_type: OrderType,
    pub area_id: u64,
    pub customer_id: u64,
    pub cargo_name: Option<String>,
    #[default]
    pub cargo_type: CargoType,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub planned_loading_at: Option<Timestamp>,
    #[default]
    pub is_return_load: bool,
    pub rate_type: Option<String>,
    pub bill_number: Option<String>,
    pub pallet_count: Option<i32>,
    pub notes: Option<String>,
    pub created_by: u64,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub area: BelongsTo<Area>,
    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[has_one]
    pub trip: HasOne<Option<Trip>>,
    #[has_many]
    pub stops: HasMany<RouteStop>,
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            area: Area::factory(),
            customer: Customer::factory(),
            cargo_name: fake.word(),
            creator: User::factory(),
        })
    }
}
