use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Nhật ký thao tác nghiệp vụ và ngữ cảnh khi xóa bản ghi; ghi tường minh từ các hàm xử lý.
#[model]
pub struct ActivityLog {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub subject_type: String,
    pub subject_id: u64,
    pub event: String,
    pub description: String,
    #[default]
    pub properties: serde_json::Value,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "actor_id")]
    pub actor: BelongsTo<Option<User>>,
}

#[factory(ActivityLog)]
pub struct ActivityLogFactory;

impl ActivityLogFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ActivityLog> {
        create!(ActivityLog {
            actor: User::factory(),
            subject_type: "order",
            subject_id: fake.number(1..=10_000),
            event: "updated",
            description: fake.sentence(),
            properties: serde_json::json!({}),
        })
    }
}
