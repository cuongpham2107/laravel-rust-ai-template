use laravel::db;
use laravel::errors::Status;
use laravel::model::{ModelNotFound, update};

use crate::jobs::notifications::SendFcmNotification;
use crate::models::{Notification, User};

/// Dữ liệu tạo mới một thông báo nội bộ kèm khóa chống trùng trước khi đẩy FCM.
pub struct NewNotification {
    pub user_id: u64,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub data: serde_json::Value,
    pub dedupe_key: String,
}

/// Lỗi nghiệp vụ khi thao tác với thông báo người dùng.
#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum NotificationError {
    #[error("Bạn không có quyền đánh dấu đã đọc thông báo này.")]
    #[status(403)]
    Forbidden,
}

/// Lưu thông báo theo `dedupe_key` (`ON CONFLICT DO NOTHING`) và xếp job đẩy FCM sau khi commit.
pub async fn notify(input: NewNotification) -> laravel::Result<()> {
    let user_id = i64::try_from(input.user_id).map_err(|_| ModelNotFound {
        model: "User",
        key: Some(input.user_id.to_string()),
    })?;
    if input.dedupe_key.trim().is_empty() {
        return Err(laravel::Error::msg("dedupe_key must not be blank"));
    }

    let now = laravel::now().timestamp();
    let inserted_id = db::query!(
        "INSERT INTO notifications (user_id, kind, title, body, data, dedupe_key, created_at)
         VALUES ({user_id}, {input.kind}, {input.title}, {input.body}, {input.data}, {input.dedupe_key}, {now})
         ON CONFLICT (dedupe_key) DO NOTHING
         RETURNING id"
    )
    .insert_returning_id()
    .await?;

    if let Some(id) = inserted_id {
        let notification_id = u64::try_from(id)?;
        SendFcmNotification { notification_id }.dispatch().await?;
    }

    Ok(())
}

/// Đánh dấu thông báo đã đọc sau khi kiểm tra đúng chủ sở hữu `actor.id == notification.user_id`.
pub async fn mark_read(notification_id: u64, actor: &User) -> laravel::Result<()> {
    if i64::try_from(notification_id).is_err() {
        return Err(ModelNotFound {
            model: "Notification",
            key: Some(notification_id.to_string()),
        }
        .into());
    }

    let mut notification = Notification::find_or_fail(notification_id).await?;
    if notification.user_id != actor.id {
        return Err(NotificationError::Forbidden.into());
    }

    if notification.read_at.is_none() {
        update!(notification {
            read_at: laravel::now(),
        })
        .await?;
    }

    Ok(())
}
