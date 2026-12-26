use std::collections::HashMap;

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::resources::driver_api::location_json;
use crate::models::{Area, Location, User, Zone};

#[laravel::query]
pub struct LocationQuery {
    search: Option<String>,
    area_id: Option<u64>,
    zone_id: Option<u64>,
    limit: Option<u64>,
    per_page: Option<u64>,
    page: Option<u64>,
}

pub async fn index(
    _user: Authenticated<User>,
    Query(query): Query<LocationQuery>,
) -> laravel::Result<Json<Value>> {
    let search = query.search.unwrap_or_default().trim().to_lowercase();
    let zones: HashMap<u64, Zone> = Zone::query()
        .get()
        .await?
        .into_iter()
        .map(|zone| (zone.id, zone))
        .collect();
    let areas: HashMap<u64, Area> = Area::query()
        .get()
        .await?
        .into_iter()
        .map(|area| (area.id, area))
        .collect();

    let mut locations: Vec<Location> = Location::query()
        .filter(Location::is_active.eq(true))
        .order_by(Location::name.asc())
        .order_by(Location::id.asc())
        .get()
        .await?;

    if let Some(area_id) = query.area_id {
        locations.retain(|location| {
            location
                .zone_id
                .and_then(|zone_id| zones.get(&zone_id))
                .is_some_and(|zone| zone.area_id == area_id)
        });
    }
    if let Some(zone_id) = query.zone_id {
        locations.retain(|location| location.zone_id == Some(zone_id));
    }
    if !search.is_empty() {
        locations.retain(|location| {
            location.name.to_lowercase().contains(&search)
                || location
                    .code
                    .as_deref()
                    .is_some_and(|code| code.to_lowercase().contains(&search))
                || location
                    .address
                    .as_deref()
                    .is_some_and(|address| address.to_lowercase().contains(&search))
        });
    }

    let per_page = query
        .limit
        .or(query.per_page)
        .unwrap_or(15)
        .clamp(1, 100);
    let page = query.page.unwrap_or(1).max(1);
    let total = locations.len() as u64;
    let last_page = total.div_ceil(per_page).max(1);
    let offset = (page - 1).saturating_mul(per_page) as usize;
    let slice_end = (offset + per_page as usize).min(locations.len());
    let page_items: Vec<Location> = if offset >= locations.len() {
        Vec::new()
    } else {
        locations[offset..slice_end].to_vec()
    };

    let data: Vec<Value> = page_items
        .iter()
        .map(|location| {
            let zone = location.zone_id.and_then(|id| zones.get(&id));
            let area = zone.and_then(|zone| areas.get(&zone.area_id));
            location_json(location, zone, area)
        })
        .collect();

    Ok(Json(json!({
        "data": data,
        "current_page": page,
        "last_page": last_page,
        "per_page": per_page,
        "total": total,
        "meta": {
            "current_page": page,
            "last_page": last_page,
            "per_page": per_page,
            "total": total,
        },
    })))
}
