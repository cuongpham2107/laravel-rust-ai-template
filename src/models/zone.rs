use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Area, Location, User};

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

pub struct ZonePolicy;

#[policy]
impl ZonePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Zone").await
    }

    pub async fn view(user: &User, _zone: &Zone) -> laravel::Result<bool> {
        user.has_permission("View:Zone").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Zone").await
    }

    pub async fn update(user: &User, _zone: &Zone) -> laravel::Result<bool> {
        user.has_permission("Update:Zone").await
    }

    pub async fn delete(user: &User, _zone: &Zone) -> laravel::Result<bool> {
        user.has_permission("Delete:Zone").await
    }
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
