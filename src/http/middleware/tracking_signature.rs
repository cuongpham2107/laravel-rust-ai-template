use laravel::http::{Next, Request, Response, middleware};

use crate::support::tracking_url::{verify_export_signature, verify_tracking_signature};

#[laravel::query]
struct TrackingSignatureQuery {
    expires: Option<i64>,
    signature: Option<String>,
    user_id: Option<u64>,
    user: Option<u64>,
}

/// Xác thực link theo dõi công khai hoặc link tải file có chữ ký; bỏ qua tham số Zalo/Facebook.
#[middleware]
pub async fn validate_tracking_signature(request: Request, next: Next) -> laravel::Result<Response> {
    let query = request
        .query::<TrackingSignatureQuery>()
        .await
        .map_err(|_| laravel::abort(403))?;
    let Some(expires) = query.expires else {
        return Err(laravel::abort(403));
    };
    let Some(signature) = query.signature.as_deref() else {
        return Err(laravel::abort(403));
    };

    let path = request.path();
    let now = laravel::now().timestamp();
    let valid = match query.user_id.or(query.user) {
        Some(user_id) => verify_export_signature(path, expires, user_id, signature, now),
        None => verify_tracking_signature(path, expires, signature, now),
    };
    if !valid {
        return Err(laravel::abort(403));
    }

    Ok(next.run(request).await)
}
