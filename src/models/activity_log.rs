use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{User, User as PanelUser};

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

/// Chỉ vai trò có quyền xem nhật ký hoạt động mới được mở danh sách; mọi thao tác ghi đều bị chặn.
pub struct ActivityLogPolicy;

#[policy]
impl ActivityLogPolicy {
    pub async fn view_any(user: &PanelUser) -> laravel::Result<bool> {
        user.has_permission("View:ActivityLog").await
    }

    pub async fn view(user: &PanelUser, _log: &ActivityLog) -> laravel::Result<bool> {
        user.has_permission("View:ActivityLog").await
    }

    pub async fn create(_user: &PanelUser) -> laravel::Result<bool> {
        Ok(false)
    }

    pub async fn update(_user: &PanelUser, _log: &ActivityLog) -> laravel::Result<bool> {
        Ok(false)
    }

    pub async fn delete(_user: &PanelUser, _log: &ActivityLog) -> laravel::Result<bool> {
        Ok(false)
    }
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
