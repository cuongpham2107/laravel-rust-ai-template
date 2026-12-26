use laravel::config::Section;
use laravel::http::client::{self, Response};
use laravel::model::update;
use laravel::queue::{Queueable, job};
use serde_json::{Map, Value, json};

use crate::config::services::Fcm;
use crate::models::{Notification, User};

const DEFAULT_FCM_ENDPOINT: &str = "https://fcm.googleapis.com/v1/projects/tms/messages:send";

/// Job nền đẩy thông báo qua FCM; an toàn khi thử lại nhờ kiểm tra `fcm_sent_at` và gắn `collapse_key`.
#[derive(Queueable)]
pub struct SendFcmNotification {
    pub notification_id: u64,
}

#[job(tries = 3, backoff = [10.seconds(), 60.seconds()])]
impl SendFcmNotification {
    pub async fn handle(self, fcm: Section<Fcm>) -> laravel::Result<()> {
        let Some(mut notification) = Notification::find(self.notification_id).await? else {
            return Ok(());
        };
        if notification.fcm_sent_at.is_some() {
            return Ok(());
        }

        let Some(mut user) = User::find(notification.user_id).await? else {
            return Ok(());
        };
        let Some(token) = user.fcm_token.clone().filter(|value| !value.trim().is_empty()) else {
            return Ok(());
        };

        let collapse_id = notification.id.to_string();
        let endpoint = fcm.endpoint.as_deref().unwrap_or(DEFAULT_FCM_ENDPOINT);
        let payload = json!({
            "message": {
                "token": token,
                "notification": {
                    "title": notification.title,
                    "body": notification.body,
                },
                "data": build_fcm_data(&notification),
                "android": {
                    "collapse_key": collapse_id,
                    "notification": {
                        "tag": collapse_id,
                    },
                },
                "apns": {
                    "headers": {
                        "apns-collapse-id": collapse_id,
                    },
                },
            }
        });

        let mut request = client::post(endpoint);
        if let Some(server_token) = fcm.server_token.as_deref().filter(|value| !value.trim().is_empty()) {
            request = request.token(server_token);
        }

        let response = request.json(payload).await?;
        if response.successful() {
            update!(notification {
                fcm_sent_at: laravel::now(),
            })
            .await?;
            return Ok(());
        }

        if is_unregistered_response(&response) {
            update!(user {
                fcm_token: None::<String>,
                fcm_token_updated_at: laravel::now(),
            })
            .await?;
            return Ok(());
        }

        Err(laravel::Error::msg(format!(
            "fcm request failed with status {}",
            response.status()
        )))
    }
}

fn build_fcm_data(notification: &Notification) -> Value {
    let mut map = Map::new();
    map.insert("notification_id".to_owned(), Value::String(notification.id.to_string()));
    map.insert("kind".to_owned(), Value::String(notification.kind.clone()));

    if let Value::Object(extra) = &notification.data {
        for (key, value) in extra {
            let text = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            map.insert(key.clone(), Value::String(text));
        }
    }

    Value::Object(map)
}

fn is_unregistered_response(response: &Response) -> bool {
    if let Ok(body) = response.json::<Value>() {
        if let Some(details) = body["error"]["details"].as_array()
            && details
                .iter()
                .any(|detail| detail["errorCode"].as_str() == Some("UNREGISTERED"))
        {
            return true;
        }
        if body["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("UNREGISTERED"))
        {
            return true;
        }
    }

    response.text().contains("UNREGISTERED")
}
