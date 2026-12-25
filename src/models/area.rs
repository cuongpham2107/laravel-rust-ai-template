use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrderType, Zone};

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
