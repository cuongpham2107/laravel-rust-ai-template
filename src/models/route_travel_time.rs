use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Location;

/// Thời gian chạy định mức giữa hai địa điểm. Phần đi lâu hơn định mức được tách khỏi giờ di chuyển
/// khi tính giờ chờ.
#[model]
pub struct RouteTravelTime {
    pub id: u64,
    pub from_location_id: u64,
    pub to_location_id: u64,
    pub standard_minutes: i16,
    #[default]
    pub is_active: bool,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub from_location: BelongsTo<Location>,
    #[belongs_to]
    pub to_location: BelongsTo<Location>,
}

#[factory(RouteTravelTime)]
pub struct RouteTravelTimeFactory;

impl RouteTravelTimeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RouteTravelTime> {
        create!(RouteTravelTime {
            from_location: Location::factory(),
            to_location: Location::factory(),
            standard_minutes: fake.number(10..=180),
        })
    }
}
