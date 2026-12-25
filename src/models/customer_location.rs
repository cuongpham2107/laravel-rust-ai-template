use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Customer, Location, LocationType};

/// Địa điểm quen của một khách, để tự điền khi tạo đơn.
#[model(table = "customer_location")]
pub struct CustomerLocation {
    pub id: u64,
    pub customer_id: u64,
    pub location_id: u64,
    pub loc_type: Option<LocationType>,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to]
    pub location: BelongsTo<Location>,
}

#[factory(CustomerLocation)]
pub struct CustomerLocationFactory;

impl CustomerLocationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<CustomerLocation> {
        create!(CustomerLocation {
            customer: Customer::factory(),
            location: Location::factory(),
        })
    }
}
