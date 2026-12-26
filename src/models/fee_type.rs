use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{FeeRate, User};

/// Danh mục loại phí khác: nâng hạ, bốc xếp, vé cao tốc… Đơn giá nằm ở `FeeRate`.
#[model]
pub struct FeeType {
    pub id: u64,
    pub code: String,
    pub name: String,
    #[default]
    pub sort_order: i16,
    #[default]
    pub is_active: bool,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub rates: HasMany<FeeRate>,
}

pub struct FeeTypePolicy;

#[policy]
impl FeeTypePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:FeeType").await
    }

    pub async fn view(user: &User, _fee_type: &FeeType) -> laravel::Result<bool> {
        user.has_permission("View:FeeType").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:FeeType").await
    }

    pub async fn update(user: &User, _fee_type: &FeeType) -> laravel::Result<bool> {
        user.has_permission("Update:FeeType").await
    }

    pub async fn delete(user: &User, _fee_type: &FeeType) -> laravel::Result<bool> {
        user.has_permission("Delete:FeeType").await
    }
}

#[factory(FeeType)]
pub struct FeeTypeFactory;

impl FeeTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<FeeType> {
        create!(FeeType {
            code: fake.unique().alphanumeric(8),
            name: "Bốc xếp",
        })
    }
}
