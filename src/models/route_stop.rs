use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Location, Order, Trip, TripCheckpoint};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StopKind {
    Pickup,
    Delivery,
    Start,
    End,
}

/// Một điểm trên lộ trình. Điểm lấy và điểm trả thuộc đơn; điểm đầu và điểm cuối thuộc chuyến rỗng
/// hoặc chuyến bảo dưỡng.
#[model]
pub struct RouteStop {
    pub id: u64,
    pub order_id: Option<u64>,
    pub trip_id: Option<u64>,
    pub kind: StopKind,
    #[default]
    pub sequence: i16,
    pub location_id: Option<u64>,
    pub address: Option<String>,
    #[default]
    pub is_driver_added: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Option<Order>>,
    #[belongs_to]
    pub trip: BelongsTo<Option<Trip>>,
    #[belongs_to]
    pub location: BelongsTo<Option<Location>>,
    #[has_many(foreign_key = "stop_id")]
    pub checkpoints: HasMany<TripCheckpoint>,
}

#[factory(RouteStop)]
pub struct RouteStopFactory;

impl RouteStopFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RouteStop> {
        create!(RouteStop {
            order: Order::factory(),
            kind: StopKind::Pickup,
            location: Location::factory(),
            address: fake.street_address(),
        })
    }
}
