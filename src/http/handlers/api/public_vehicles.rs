use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::public_tracking;

#[laravel::query]
pub struct PublicVehicleQuery {
    q: Option<String>,
    limit: Option<usize>,
}

pub async fn search(Query(query): Query<PublicVehicleQuery>) -> laravel::Result<Json<Value>> {
    let cards = public_tracking::lookup_vehicles(
        query.q.as_deref().unwrap_or_default(),
        query.limit.unwrap_or(10),
    )
    .await?;

    Ok(Json(json!({ "data": cards })))
}
