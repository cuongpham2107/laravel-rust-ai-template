use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrderType, User, Zone};

/// Khu vực (NBA, TN, BN…), chỉ để phân loại chuyến khi tạo đơn và thống kê.
/// Không dùng để tính giá: giá tính theo `Zone`.
#[model]
pub struct Area {
    pub id: u64,
    pub code: String,
    pub name: String,
    #[column("type")]
    pub order_type: Option<OrderType>,
    pub color: Option<String>,
    #[default]
    pub sort_order: i16,
    #[default]
    pub is_active: bool,
    #[default]
    pub excess_travel_as_loading: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub zones: HasMany<Zone>,
}

pub struct AreaPolicy;

#[policy]
impl AreaPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Area").await
    }

    pub async fn view(user: &User, _area: &Area) -> laravel::Result<bool> {
        user.has_permission("View:Area").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Area").await
    }

    pub async fn update(user: &User, _area: &Area) -> laravel::Result<bool> {
        user.has_permission("Update:Area").await
    }

    pub async fn delete(user: &User, _area: &Area) -> laravel::Result<bool> {
        user.has_permission("Delete:Area").await
    }
}

#[factory(Area)]
pub struct AreaFactory;

impl AreaFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Area> {
        create!(Area {
            code: fake.unique().alphanumeric(8),
            name: fake.city(),
        })
    }
}
