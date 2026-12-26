use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};

use crate::config::tms::TmsConfig;

/// Bảo vệ API công khai bằng `X-Api-Key` (hoặc Bearer), so sánh khóa trong thời gian hằng số.
#[middleware]
pub async fn validate_public_api_key(
    config: Section<TmsConfig>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(expected) = config
        .public_api_key
        .as_deref()
        .filter(|key| !key.trim().is_empty())
    else {
        return Err(laravel::abort_with(401, "Unauthorized."));
    };

    let provided = request.header("x-api-key").or_else(|| request.bearer_token());
    let Some(provided) = provided else {
        return Err(laravel::abort_with(401, "Unauthorized."));
    };

    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        return Err(laravel::abort_with(401, "Unauthorized."));
    }

    Ok(next.run(request).await)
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
