use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::public_tracking;

#[laravel::query]
pub struct PublicVehicleQuery {
    q: Option<String>,
    search: Option<String>,
    limit: Option<usize>,
    tobot: Option<String>,
}

pub async fn search(Query(query): Query<PublicVehicleQuery>) -> laravel::Result<Json<Value>> {
    let raw_search = query.search.or(query.q).unwrap_or_default().trim().to_owned();
    let tobot = if query
        .tobot
        .as_deref()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("x1"))
    {
        "x1"
    } else {
        "x5"
    };
    let limit = query.limit.unwrap_or(10).clamp(1, 10);
    let cards = public_tracking::lookup_vehicles(&raw_search, limit).await?;

    Ok(Json(json!({
        "query": raw_search,
        "tobot": tobot,
        "count": cards.len(),
        "data": cards,
    })))
}
