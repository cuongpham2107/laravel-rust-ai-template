use laravel::db;
use laravel::hash;
use laravel::model::{create, update};
use laravel::str;
use laravel::validation::InvalidInput;

use crate::models::{PersonalAccessToken, User};

async fn ensure_can_manage_account(actor: &User) -> laravel::Result<()> {
    if actor.has_role("super_admin").await? {
        return Ok(());
    }
    let allowed = actor.has_permission("Manage:StaffAccounts").await?
        || actor.has_permission("Update:User").await?
        || actor.has_permission("Update:Driver").await?;
    if !allowed {
        return Err(laravel::abort_with(403, "Bạn không có quyền quản lý tài khoản này."));
    }
    Ok(())
}

/// Đặt lại mật khẩu và thu hồi toàn bộ API token hiện có của tài khoản nhân viên/lái xe.
pub async fn reset_user_password(user_id: u64, new_password: &str, actor: &User) -> laravel::Result<()> {
    ensure_can_manage_account(actor).await?;
    if new_password.trim().is_empty() {
        return Err(InvalidInput::new()
            .with("new_password", "Vui lòng nhập mật khẩu mới.")
            .into());
    }
    let password = hash::make(new_password).await?;

    db::transaction(async |_| {
        let mut user = User::query().lock_for_update().find_or_fail(user_id).await?;
        update!(user { password: password }).await?;
        PersonalAccessToken::query()
            .filter(PersonalAccessToken::user_id.eq(user_id))
            .delete()
            .await?;
        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(())
}

/// Khóa hoặc mở khóa tài khoản; khi khóa thì thu hồi ngay mọi phiên API token đang hoạt động.
pub async fn set_user_active(user_id: u64, is_active: bool, actor: &User) -> laravel::Result<User> {
    ensure_can_manage_account(actor).await?;

    let user = db::transaction(async |_| {
        let mut user = User::query().lock_for_update().find_or_fail(user_id).await?;
        update!(user { is_active: is_active }).await?;
        if !is_active {
            PersonalAccessToken::query()
                .filter(PersonalAccessToken::user_id.eq(user_id))
                .delete()
                .await?;
            update!(user {
                fcm_token: None::<String>,
            })
            .await?;
        }
        Ok::<_, laravel::Error>(user)
    })
    .await?;

    User::clear_rbac_cache();

    Ok(user)
}

#[derive(Debug, Clone)]
pub struct LoginCredentials {
    pub identifier: String,
    pub password: String,
}

/// Chuẩn hóa số điện thoại Việt Nam (`+84...` hoặc `84...` thành `0...`).
#[must_use]
pub fn normalize_phone(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == '+')
        .collect();

    if let Some(rest) = cleaned.strip_prefix("+84") {
        format!("0{rest}")
    } else if let Some(rest) = cleaned.strip_prefix("84")
        && cleaned.len() >= 10
    {
        format!("0{rest}")
    } else {
        cleaned
    }
}

/// Tìm tài khoản đang hoạt động (`is_active = true`) theo email, số điện thoại (`84...` → `0...`)
/// hoặc mã nhân viên không phân biệt hoa/thường.
pub async fn resolve_active_user(identifier: &str) -> laravel::Result<Option<User>> {
    Ok(resolve_user(identifier).await?.filter(|user| user.is_active))
}

/// Tìm tài khoản theo email, số điện thoại hoặc mã nhân viên, ưu tiên tài khoản có vai trò `driver`.
pub async fn resolve_login_candidates(identifier: &str) -> laravel::Result<Vec<User>> {
    let trimmed = identifier.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let phone = normalize_phone(trimmed);
    let found: Vec<(i64,)> = db::query!(
        "SELECT id
         FROM users
         WHERE lower(email) = lower({trimmed})
            OR phone = {phone}
            OR (employee_code IS NOT NULL AND lower(employee_code) = lower({trimmed}))
         ORDER BY is_active DESC, id ASC"
    )
    .select_as()
    .await?;

    let mut candidates = Vec::with_capacity(found.len());
    for (id,) in found {
        if let Some(user) = User::find(u64::try_from(id)?).await? {
            let is_driver = user.has_role("driver").await?;
            candidates.push((is_driver, user));
        }
    }
    candidates.sort_by_key(|(is_driver, _)| !*is_driver);

    Ok(candidates.into_iter().map(|(_, user)| user).collect())
}

/// Tìm tài khoản (kể cả đang khóa) theo email, số điện thoại hoặc mã nhân viên; dùng cho đăng nhập
/// để phân biệt sai thông tin (401) với tài khoản bị khóa/không phải lái xe (403).
pub async fn resolve_user(identifier: &str) -> laravel::Result<Option<User>> {
    let trimmed = identifier.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let phone = normalize_phone(trimmed);
    let found: Vec<(i64,)> = db::query!(
        "SELECT id
         FROM users
         WHERE lower(email) = lower({trimmed})
            OR phone = {phone}
            OR (employee_code IS NOT NULL AND lower(employee_code) = lower({trimmed}))
         ORDER BY is_active DESC, id ASC
         LIMIT 1"
    )
    .select_as()
    .await?;

    let Some((id,)) = found.into_iter().next() else {
        return Ok(None);
    };

    User::find(u64::try_from(id)?).await
}

/// Cấp token API cá nhân cho `user`; trả về bản rõ một lần duy nhất và chỉ lưu mã băm SHA-256.
pub async fn issue_api_token(user: &User, name: &str) -> laravel::Result<String> {
    let raw_token = str::random(64);
    let token_hash = PersonalAccessToken::hash_token(&raw_token);

    create!(PersonalAccessToken {
        user_id: user.id,
        name,
        token_hash,
    })
    .await?;

    Ok(raw_token)
}

/// Xác thực token Bearer theo mã băm SHA-256 và kiểm tra hạn/trạng thái kích hoạt.
pub async fn authenticate_api_token(raw_token: &str) -> laravel::Result<Option<User>> {
    let token_hash = PersonalAccessToken::hash_token(raw_token);
    let Some(mut token) = PersonalAccessToken::query()
        .filter(PersonalAccessToken::token_hash.eq(&token_hash))
        .first()
        .await?
    else {
        return Ok(None);
    };

    if token.expires_at.is_some_and(|expires| expires <= laravel::now().into()) {
        return Ok(None);
    }

    let Some(user) = User::find(token.user_id).await? else {
        return Ok(None);
    };

    if !user.is_active {
        return Ok(None);
    }

    update!(token {
        last_used_at: laravel::now(),
    })
    .await?;

    Ok(Some(user))
}

/// Thu hồi token API; từ chối nếu token không thuộc về `actor`.
pub async fn revoke_api_token(raw_token: &str, actor: &User) -> laravel::Result<()> {
    let token_hash = PersonalAccessToken::hash_token(raw_token);
    let Some(token) = PersonalAccessToken::query()
        .filter(PersonalAccessToken::token_hash.eq(&token_hash))
        .first()
        .await?
    else {
        return Err(laravel::abort(404));
    };

    if token.user_id != actor.id {
        return Err(laravel::abort_with(403, "Bạn không có quyền thu hồi token này."));
    }

    token.delete().await
}
