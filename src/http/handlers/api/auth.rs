use laravel::config::Section;
use laravel::db;
use laravel::hash;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions;
use crate::config::tms::TmsConfig;
use crate::http::handlers::api::driver_profile_optional;
use crate::models::{DriverShift, User};

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    login: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    employee_code: Option<String>,
    #[validate(required)]
    password: String,
    #[validate(max_length(1000))]
    fcm_token: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct FcmTokenInput {
    #[validate(required, max_length(1000))]
    fcm_token: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePasswordInput {
    #[validate(required)]
    current_password: String,
    new_password: Option<String>,
    password: Option<String>,
    new_password_confirmation: Option<String>,
    password_confirmation: Option<String>,
}

pub(crate) fn app_version_json(config: &TmsConfig) -> Value {
    json!({
        "latest_version": config.latest_version,
        "min_version": config.min_version,
        "release_notes": config.release_notes,
        "store_urls": {
            "ios": config.ios_store_url,
            "android": config.android_store_url,
        },
        "min_app_version": config.min_app_version(),
    })
}

pub async fn version(config: Section<TmsConfig>) -> Json<Value> {
    Json(json!({
        "latest_version": config.latest_version,
        "min_version": config.min_version,
        "release_notes": config.release_notes,
        "store_urls": {
            "ios": config.ios_store_url,
            "android": config.android_store_url,
        },
        "min_app_version": config.min_app_version(),
        "app_version": app_version_json(&config),
    }))
}

pub async fn login(config: Section<TmsConfig>, Valid(input): Valid<LoginInput>) -> laravel::Result<Json<Value>> {
    let identifier = input
        .login
        .as_deref()
        .or(input.email.as_deref())
        .or(input.phone.as_deref())
        .or(input.employee_code.as_deref())
        .unwrap_or_default()
        .trim()
        .to_owned();
    if identifier.is_empty() {
        return Err(laravel::abort_with(
            422,
            "Vui lòng nhập mã nhân viên, email hoặc số điện thoại",
        ));
    }

    let mut matched = None;
    for candidate in actions::auth::resolve_login_candidates(&identifier).await? {
        if hash::check(&input.password, &candidate.password).await {
            matched = Some(candidate);
            break;
        }
    }
    let Some(mut user) = matched else {
        return Err(laravel::abort_with(401, "Thông tin đăng nhập không hợp lệ"));
    };

    if !user.has_role("driver").await? {
        return Err(laravel::abort_with(403, "Tài khoản này không có quyền tài xế"));
    }
    if !user.is_active {
        return Err(laravel::abort_with(
            403,
            "Tài khoản của bạn đã ngừng hoạt động. Vui lòng liên hệ điều hành.",
        ));
    }

    let driver = driver_profile_optional(&user).await?;
    let shift = match driver.as_ref() {
        Some(driver) => {
            DriverShift::query()
                .filter(DriverShift::driver_id.eq(driver.id))
                .filter(DriverShift::started_at.le(laravel::now().timestamp()))
                .filter(DriverShift::ended_at.is_null())
                .order_by(DriverShift::started_at.desc())
                .order_by(DriverShift::id.desc())
                .first()
                .await?
        }
        None => None,
    };
    let shift_value = match shift.as_ref() {
        Some(shift) => Some(crate::http::resources::driver_api::shift_json(shift).await?),
        None => None,
    };

    let user_id = i64::try_from(user.id)?;
    db::query!("DELETE FROM personal_access_tokens WHERE user_id = {user_id}")
        .statement()
        .await?;
    let token = actions::auth::issue_api_token(&user, "mobile").await?;

    if let Some(fcm_token) = input.fcm_token.as_deref().filter(|value| !value.is_empty()) {
        db::query!(
            "UPDATE users
             SET fcm_token = NULL, fcm_token_updated_at = NULL
             WHERE fcm_token = {fcm_token} AND id <> {user_id}"
        )
        .statement()
        .await?;
        update!(user {
            fcm_token: Some(fcm_token.to_owned()),
            fcm_token_updated_at: laravel::now(),
        })
        .await?;
    }

    let user_value = crate::http::resources::driver_api::user_json(&user, driver.as_ref()).await?;

    Ok(Json(json!({
        "user": user_value,
        "token": token,
        "shift": shift_value,
        "min_app_version": config.min_app_version(),
        "app_version": app_version_json(&config),
    })))
}

pub async fn logout(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let mut user = user;
    if let Some(token) = request.bearer_token() {
        actions::auth::revoke_api_token(token, &user).await?;
    }
    update!(user {
        fcm_token: None::<String>,
        fcm_token_updated_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    Ok(Json(json!({
        "ok": true,
        "message": "Đã đăng xuất thành công",
    })))
}

pub async fn change_password(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ChangePasswordInput>,
) -> laravel::Result<Json<Value>> {
    let new_password = input.new_password.or(input.password).unwrap_or_default();
    let confirmation = input.new_password_confirmation.or(input.password_confirmation);

    if new_password.chars().count() < 6 {
        invalid!(new_password => "Mật khẩu mới phải có ít nhất 6 ký tự");
    }
    if confirmation.is_some_and(|value| value != new_password) {
        invalid!(new_password_confirmation => "Xác nhận mật khẩu mới không khớp");
    }
    if !hash::check(&input.current_password, &user.password).await {
        invalid!(current_password => "Mật khẩu hiện tại không chính xác");
    }

    let hashed = hash::make(&new_password).await?;
    let mut user = user;
    update!(user { password: hashed }).await?;

    Ok(Json(json!({
        "ok": true,
        "message": "Đổi mật khẩu thành công",
    })))
}

pub async fn request_delete_account(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let user_id = i64::try_from(user.id)?;
    db::query!(
        "UPDATE users
         SET fcm_token = NULL, fcm_token_updated_at = NULL, updated_at = now()
         WHERE id = {user_id}"
    )
    .statement()
    .await?;
    db::query!("DELETE FROM personal_access_tokens WHERE user_id = {user_id}")
        .statement()
        .await?;
    tracing::info!("Lái xe ID {} ({}) đã gửi yêu cầu xóa tài khoản.", user.id, user.name);

    Ok(Response::new(Json(json!({
        "ok": true,
        "message": "Yêu cầu xóa tài khoản đã được ghi nhận. Phiên làm việc của bạn đã được đăng xuất khỏi hệ thống.",
    })))
    .with_status(202))
}

pub async fn fcm_token(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<FcmTokenInput>,
) -> laravel::Result<Json<Value>> {
    let mut user = user;
    update!(user {
        fcm_token: Some(input.fcm_token),
        fcm_token_updated_at: laravel::now(),
    })
    .await?;

    Ok(Json(json!({
        "ok": true,
        "success": true,
        "message": "Cập nhật FCM token thành công.",
    })))
}
