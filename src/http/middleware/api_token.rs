use laravel::auth::{Auth, Authenticate};
use laravel::http::{Next, Request, Response, middleware};

use crate::http::guards::ApiTokenGuard;
use crate::models::User;

/// Xác thực token Bearer bằng bảng `personal_access_tokens` (SHA-256) trước khi vào handler API lái xe.
#[middleware]
pub async fn authenticate_api_token(request: Request, next: Next) -> laravel::Result<Response> {
    Authenticate::via::<ApiTokenGuard>().handle(request, next).await
}

/// Chỉ cho phép tài khoản đang hoạt động và mang vai trò `driver` gọi API lái xe.
#[middleware]
pub async fn ensure_driver_role(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort_with(401, "Unauthenticated."));
    };

    if !user.is_active || !user.has_role("driver").await? {
        return Err(laravel::abort_with(403, "Forbidden. Driver role required."));
    }

    Ok(next.run(request).await)
}
