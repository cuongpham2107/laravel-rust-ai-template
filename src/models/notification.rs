use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Thông báo gửi cho lái xe hoặc điều hành khi có sự kiện vận hành; mỗi cặp sự kiện và người
/// nhận được chống trùng qua `dedupe_key` và đẩy FCM qua job nền.
#[model]
pub struct Notification {
    pub id: u64,
    pub user_id: u64,
    pub kind: String,
    pub title: String,
    pub body: String,
    #[default]
    pub data: serde_json::Value,
    pub dedupe_key: String,
    pub fcm_sent_at: Option<Timestamp>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Notification)]
pub struct NotificationFactory;

impl NotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Notification> {
        create!(Notification {
            user: User::factory(),
            kind: "trip_sent",
            title: fake.sentence(),
            body: fake.sentence(),
            data: serde_json::json!({}),
            dedupe_key: format!("notif_{}", fake.uuid()),
        })
    }
}
