use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;

use crate::config::tms::TmsConfig;
use crate::models::TripCheckpoint;
use crate::support::geo;

/// Mức độ khớp giữa quãng đường đường bộ OSRM và hiệu số đồng hồ km giữa hai mốc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsmSegmentStatus {
    Valid,
    Warning,
    Danger,
    NoGps,
    Unknown,
    NoData,
}

#[derive(Deserialize)]
struct OsrmRouteResponse {
    routes: Vec<OsrmRoute>,
}

#[derive(Deserialize)]
struct OsrmRoute {
    distance: f64,
}

/// Tra khoảng cách đường bộ qua OSRM (cache 30 phút), tự dự phòng bằng Haversine nếu OSRM lỗi.
pub async fn road_distance_km(from: (f64, f64), to: (f64, f64)) -> f64 {
    let key = cache_key(from, to);

    if let Ok(Some(cached)) = cache::get::<f64>(&key).await {
        return cached;
    }

    match fetch_road_distance_km(from, to).await {
        Ok(km) => {
            let _ = cache::put(&key, km, 30.minutes()).await;
            km
        }
        Err(_) => geo::haversine_km(from, to),
    }
}

/// Đối soát toàn bộ các chặng liên tiếp giữa các mốc của một chuyến.
pub async fn validate_trip_segments(trip_id: u64) -> laravel::Result<Vec<OsmSegmentStatus>> {
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .filter(TripCheckpoint::km_reading.is_not_null())
        .oldest(TripCheckpoint::occurred_at)
        .get()
        .await?;

    let mut statuses = Vec::with_capacity(checkpoints.len().saturating_sub(1));
    for pair in checkpoints.windows(2) {
        statuses.push(segment_status(&pair[0], &pair[1]).await);
    }

    Ok(statuses)
}

async fn segment_status(a: &TripCheckpoint, b: &TripCheckpoint) -> OsmSegmentStatus {
    let (Some(a_km), Some(b_km)) = (&a.km_reading, &b.km_reading) else {
        return OsmSegmentStatus::NoData;
    };
    let Some(from) = a
        .gps_lat
        .as_ref()
        .zip(a.gps_lng.as_ref())
        .and_then(|(lat, lng)| geo::point(lat, lng))
    else {
        return OsmSegmentStatus::NoGps;
    };
    let Some(to) = b
        .gps_lat
        .as_ref()
        .zip(b.gps_lng.as_ref())
        .and_then(|(lat, lng)| geo::point(lat, lng))
    else {
        return OsmSegmentStatus::NoGps;
    };

    let road_km = road_distance_km(from, to).await;
    let odometer_km = (b_km - a_km).to_f64().unwrap_or(0.0);

    classify_segment(road_km, odometer_km)
}

fn classify_segment(road_km: f64, odometer_km: f64) -> OsmSegmentStatus {
    if road_km <= 0.0 {
        return if odometer_km.abs() <= 0.5 {
            OsmSegmentStatus::Valid
        } else {
            OsmSegmentStatus::Danger
        };
    }

    let diff_ratio = (odometer_km - road_km).abs() / road_km;
    // ponytail: no authoritative tolerance was specified; these ratios are a starting guess, tune
    // with real trip data once available.
    if diff_ratio <= 0.20 {
        OsmSegmentStatus::Valid
    } else if diff_ratio <= 0.50 {
        OsmSegmentStatus::Warning
    } else {
        OsmSegmentStatus::Danger
    }
}

async fn fetch_road_distance_km(from: (f64, f64), to: (f64, f64)) -> laravel::Result<f64> {
    let config = laravel::config();
    let tms = config.section::<TmsConfig>();
    let path = format!("/route/v1/driving/{},{};{},{}", from.1, from.0, to.1, to.0);

    let response: OsrmRouteResponse = client::base_url(&tms.osrm_base_url)
        .timeout(10.seconds())
        .get(path)
        .query([("overview", "false")])
        .ensure_successful()
        .await?
        .json()?;

    let route = response
        .routes
        .first()
        .ok_or_else(|| laravel::Error::msg("osrm trả về không có tuyến đường"))?;

    Ok(route.distance / 1000.0)
}

fn cache_key(from: (f64, f64), to: (f64, f64)) -> String {
    format!("osrm:route:{:.5},{:.5}:{:.5},{:.5}", from.0, from.1, to.0, to.1)
}
