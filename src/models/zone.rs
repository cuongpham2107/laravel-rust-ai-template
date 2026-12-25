use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Area, Location};

/// Vùng tính giá: cước, phí chờ và phí khác tra theo vùng đi, vùng đến.
#[model]
pub struct Zone {
    pub id: u64,
    pub area_id: u64,
    pub code: String,
    pub name: String,
    pub notes: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub area: BelongsTo<Area>,
    #[has_many]
    pub locations: HasMany<Location>,
}

#[factory(Zone)]
pub struct ZoneFactory;

impl ZoneFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Zone> {
        create!(Zone {
            area: Area::factory(),
            code: fake.unique().alphanumeric(8),
            name: fake.unique().alphanumeric(12),
        })
    }
}
