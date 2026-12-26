use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

/// Token xác thực Bearer cho ứng dụng di động; chỉ lưu mã băm SHA-256 trong database.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PersonalAccessToken {
    /// Băm token bản rõ bằng SHA-256 dạng hex chữ thường.
    #[must_use]
    pub fn hash_token(raw_token: &str) -> String {
        hex::encode(Sha256::digest(raw_token.as_bytes()))
    }
}

#[factory(PersonalAccessToken)]
pub struct PersonalAccessTokenFactory;

impl PersonalAccessTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PersonalAccessToken> {
        create!(PersonalAccessToken {
            user: User::factory(),
            name: "mobile",
            token_hash: PersonalAccessToken::hash_token(&format!("tok_{}", fake.uuid())),
        })
    }
}
