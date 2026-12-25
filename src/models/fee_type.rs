use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::FeeRate;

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
