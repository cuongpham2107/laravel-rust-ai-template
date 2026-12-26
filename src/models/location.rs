use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{User, Zone};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum LocationType {
    #[label("Điểm lấy hàng")]
    Pickup,
    #[label("Điểm trả hàng")]
    Delivery,
    #[label("Kho")]
    Warehouse,
    #[label("Khác")]
    Other,
    #[label("Xưởng / Trạm đăng kiểm")]
    Bdsc,
}

/// Hình dạng phạm vi quanh địa điểm, dùng để nhận biết xe đã đến nơi.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum GeofenceType {
    #[label("Hình tròn")]
    Circle,
    #[label("Hình vuông")]
    Square,
    #[label("Hình chữ nhật")]
    Rectangle,
}

/// Địa điểm lấy hoặc trả hàng, kho, xưởng. Mọi địa điểm đều có vùng, trừ xưởng và trạm đăng kiểm
/// (`Bdsc`) vì không tính cước.
#[model]
pub struct Location {
    pub id: u64,
    pub zone_id: Option<u64>,
    pub code: Option<String>,
    pub name: String,
    pub address: Option<String>,
    pub statement_address: Option<String>,
    pub old_address: Option<String>,
    #[default]
    pub loc_type: LocationType,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
    #[default]
    pub geofence_type: GeofenceType,
    pub geofence_radius_m: Option<i32>,
    pub geofence_square_side_m: Option<i32>,
    pub geofence_width_m: Option<i32>,
    pub geofence_height_m: Option<i32>,
    pub geofence_south: Option<Decimal>,
    pub geofence_west: Option<Decimal>,
    pub geofence_north: Option<Decimal>,
    pub geofence_east: Option<Decimal>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
}

pub struct LocationPolicy;

#[policy]
impl LocationPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Location").await
    }

    pub async fn view(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("View:Location").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Location").await
    }

    pub async fn update(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("Update:Location").await
    }

    pub async fn delete(user: &User, _location: &Location) -> laravel::Result<bool> {
        user.has_permission("Delete:Location").await
    }
}

#[factory(Location)]
pub struct LocationFactory;

impl LocationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Location> {
        create!(Location {
            zone: Zone::factory(),
            code: fake.unique().alphanumeric(8),
            name: fake.company(),
            address: fake.street_address(),
        })
    }

    pub fn workshop(self) -> Self {
        self.state(|location, _| location.loc_type(LocationType::Bdsc).zone_id(None::<u64>))
    }
}
