use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Vehicle;

/// Đơn vị sở hữu xe. `tracks_km_over` cho biết xe của đơn vị này có tính phí vượt km không.
#[model]
pub struct VehicleOwner {
    pub id: u64,
    pub name: String,
    #[default]
    pub tracks_km_over: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "owner_id")]
    pub vehicles: HasMany<Vehicle>,
}

#[factory(VehicleOwner)]
pub struct VehicleOwnerFactory;

impl VehicleOwnerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VehicleOwner> {
        create!(VehicleOwner {
            name: fake.unique().company(),
        })
    }
}
