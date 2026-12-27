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

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

fn report_page_kind(path: &str) -> Option<&'static str> {
    match path {
        "/admin/vehicle-km-report" | "/admin/vehicle-km-reports" => Some("vehicle-km"),
        "/admin/vehicle-km-cycle-report" | "/admin/vehicle-km-cycle-reports" => Some("km-cycle"),
        "/admin/driver-monthly-km-report" | "/admin/driver-monthly-km-reports" => Some("driver-monthly"),
        "/admin/driver-duty-report" | "/admin/driver-duty-reports" => Some("driver-duty"),
        "/admin/trip-timeline" => Some("trip-timeline"),
        _ => None,
    }
}

/// Chuyển các query string quen thuộc (`year`, `month`, `plate`, `search`, `page`, `sort`,
/// `per_page`, `tab`) sang trạng thái bảng `table[...]` của Halogen PageTable.
#[middleware]
pub async fn rewrite_report_query(request: Request, next: Next) -> Response {
    if request.method().as_str() != "GET" {
        return next.run(request).await;
    }
    let path = request.uri().path().to_owned();
    let Some(kind) = report_page_kind(&path) else {
        return next.run(request).await;
    };
    let query = request.uri().query().unwrap_or_default().to_owned();
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let key = key.into_owned();
        let value = value.into_owned();
        if key.starts_with("table[") {
            pairs.push((key, value));
            continue;
        }
        let mapped = match key.as_str() {
            "year" | "month" | "day" => Some(format!("table[filter][{key}]")),
            "sort" => Some("table[sort]".to_owned()),
            "page" => Some("table[page]".to_owned()),
            "per_page" => Some("table[per_page]".to_owned()),
            "search" | "driver" | "trip" | "plate" => Some("table[search]".to_owned()),
            "tab" if kind == "vehicle-km" => Some("table[filter][mode]".to_owned()),
            _ => None,
        };
        if let Some(mapped) = mapped {
            pairs.push((mapped, value));
        } else if !matches!(key.as_str(), "tab") {
            pairs.push((key, value));
        }
    }
    if pairs.is_empty() {
        return next.run(request).await;
    }
    let new_query = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs.iter().map(|(key, value)| (key.as_str(), value.as_str())))
        .finish();
    let new_path_and_query = if new_query.is_empty() {
        path
    } else {
        format!("{path}?{new_query}")
    };
    let mut http_request = request.into_http();
    if let Ok(uri) = new_path_and_query.parse::<axum::http::Uri>() {
        *http_request.uri_mut() = uri.clone();
        if let Some(original) = http_request.extensions_mut().get_mut::<axum::extract::OriginalUri>() {
            original.0 = uri;
        }
    }
    next.run(Request::from_http(http_request)).await
}
