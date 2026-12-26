use laravel::time::{Timestamp, ZonedDateTime};
use sha2::{Digest, Sha256};

/// Đơn vị thời hạn của link có chữ ký; nhận cả `Timestamp` lẫn thời điểm `ZonedDateTime` của `laravel::now()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpiresAt(i64);

impl ExpiresAt {
    #[must_use]
    pub fn unix_seconds(self) -> i64 {
        self.0
    }
}

impl From<Timestamp> for ExpiresAt {
    fn from(value: Timestamp) -> Self {
        Self(value.as_second())
    }
}

impl From<ZonedDateTime> for ExpiresAt {
    fn from(value: ZonedDateTime) -> Self {
        Self(value.timestamp().as_second())
    }
}

impl From<i64> for ExpiresAt {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// Tạo đường dẫn theo dõi công khai có chữ ký HMAC-SHA256 chỉ trên `(path, expires)`.
#[must_use]
pub fn sign_tracking_url(path: &str, expires_at: impl Into<ExpiresAt>) -> String {
    let expires = expires_at.into().unix_seconds();
    let signature = sign(&tracking_message(path, expires));
    with_query(path, &format!("expires={expires}&signature={signature}"))
}

/// Xác thực chữ ký đường dẫn theo dõi công khai; bỏ qua mọi tham số query khác ngoài `expires`.
#[must_use]
pub fn verify_tracking_signature(
    path: &str,
    expires: i64,
    signature: &str,
    now: impl Into<ExpiresAt>,
) -> bool {
    if now.into().unix_seconds() > expires {
        return false;
    }

    signing_key().is_some_and(|key| verify_with_key(key, &tracking_message(path, expires), signature))
}

/// Tạo đường dẫn tải file xuất nền có chữ ký gắn với `user_id` và hạn 24 giờ.
#[must_use]
pub fn sign_export_url(export_id: &str, user_id: u64, expires_at: impl Into<ExpiresAt>) -> String {
    let expires = expires_at.into().unix_seconds();
    let path = export_path(export_id);
    let signature = sign(&export_message(&path, expires, user_id));
    with_query(
        &path,
        &format!("expires={expires}&user_id={user_id}&signature={signature}"),
    )
}

/// Xác thực chữ ký đường dẫn tải file xuất nền gắn với đúng người yêu cầu xuất.
#[must_use]
pub fn verify_export_signature(
    path: &str,
    expires: i64,
    user_id: u64,
    signature: &str,
    now: impl Into<ExpiresAt>,
) -> bool {
    if now.into().unix_seconds() > expires {
        return false;
    }

    signing_key().is_some_and(|key| verify_with_key(key, &export_message(path, expires, user_id), signature))
}

fn export_path(export_id: &str) -> String {
    format!("/exports/trip-excel/{export_id}")
}

fn tracking_message(path: &str, expires: i64) -> String {
    format!("{path}|{expires}")
}

fn export_message(path: &str, expires: i64, user_id: u64) -> String {
    format!("{path}|{expires}|{user_id}")
}

fn with_query(path: &str, query: &str) -> String {
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{path}{separator}{query}")
}

fn signing_key() -> Option<Vec<u8>> {
    laravel::config()
        .app
        .key
        .as_deref()
        .map(str::as_bytes)
        .filter(|key| !key.is_empty())
        .map(<[u8]>::to_vec)
}

fn sign(message: &str) -> String {
    let key = signing_key().unwrap_or_default();
    hmac_sha256(&key, message)
}

fn verify_with_key(key: Vec<u8>, message: &str, signature: &str) -> bool {
    let expected = hmac_sha256(&key, message);
    constant_time_eq(expected.as_bytes(), signature.as_bytes())
}

fn hmac_sha256(key: &[u8], message: &str) -> String {
    const BLOCK: usize = 64;

    let mut key_block = [0_u8; BLOCK];
    if key.len() > BLOCK {
        let hashed = Sha256::digest(key);
        key_block[..hashed.len()].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(BLOCK + message.len());
    inner.extend(key_block.iter().map(|byte| byte ^ 0x36));
    inner.extend_from_slice(message.as_bytes());
    let inner_hash = Sha256::digest(&inner);

    let mut outer = Vec::with_capacity(BLOCK + inner_hash.len());
    outer.extend(key_block.iter().map(|byte| byte ^ 0x5c));
    outer.extend_from_slice(&inner_hash);

    hex::encode(Sha256::digest(&outer))
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    left.iter()
        .zip(right)
        .fold(0_u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

