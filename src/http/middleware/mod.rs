mod api_token;
mod handle_inertia_requests;
mod public_api_key;
mod tracking_signature;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use api_token::{authenticate_api_token, ensure_driver_role};
pub use handle_inertia_requests::HandleInertiaRequests;
pub use public_api_key::validate_public_api_key;
pub use tracking_signature::validate_tracking_signature;

/// Chặn trang theo dõi công khai khi chữ ký URL sai hoặc hết hạn, bỏ qua tham số `zarsrc` của Zalo.
#[middleware]
pub async fn validate_tracking_signature(request: Request, next: Next) -> laravel::Result<Response> {
    request
        .validate_signature(&["zarsrc".to_owned()])
        .map_err(|invalid| laravel::Error::new(403, invalid))?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
