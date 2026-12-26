use laravel::config::Section;
use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::tms::TmsConfig;

#[laravel::input]
#[validate(anyone)]
pub struct RouteInput {
    origin_lat: f64,
    origin_lng: f64,
    destination_lat: f64,
    destination_lng: f64,
    #[serde(default)]
    waypoints: Vec<serde_json::Value>,
}

pub async fn route(
    config: Section<TmsConfig>,
    Valid(input): Valid<RouteInput>,
) -> laravel::Result<Response> {
    let mut coords = vec![format!("{},{}", input.origin_lng, input.origin_lat)];
    for waypoint in &input.waypoints {
        let lat = waypoint.get("lat").and_then(Value::as_f64).unwrap_or(0.0);
        let lng = waypoint.get("lng").and_then(Value::as_f64).unwrap_or(0.0);
        coords.push(format!("{lng},{lat}"));
    }
    coords.push(format!("{},{}", input.destination_lng, input.destination_lat));
    let url = format!("{}{}", config.osrm_url, coords.join(";"));

    let response = match client::get(url)
        .query([
            ("overview", "full"),
            ("geometries", "geojson"),
            ("steps", "true"),
            ("alternatives", "false"),
        ])
        .await
    {
        Ok(response) => response,
        Err(error) => {
            return Ok(json_response(
                502,
                json!({
                    "success": false,
                    "message": "Lỗi kết nối đến dịch vụ định tuyến.",
                    "error": error.to_string(),
                }),
            ));
        }
    };

    if !response.successful() {
        return Ok(json_response(
            502,
            json!({
                "success": false,
                "message": "Không thể tìm tuyến đường. Vui lòng thử lại.",
                "error": format!("OSRM returned status {}", response.status().as_u16()),
            }),
        ));
    }

    let payload: Value = match response.json() {
        Ok(payload) => payload,
        Err(error) => {
            return Ok(json_response(
                500,
                json!({
                    "success": false,
                    "message": "Không thể tìm tuyến đường. Vui lòng thử lại.",
                    "error": error.to_string(),
                }),
            ));
        }
    };
    let code = payload.get("code").and_then(Value::as_str).unwrap_or("No route");
    let routes = payload.get("routes").and_then(Value::as_array);
    let Some(route) = routes.and_then(|routes| routes.first()) else {
        return Ok(json_response(
            404,
            json!({
                "success": false,
                "message": "Không tìm thấy tuyến đường giữa 2 điểm này.",
                "error": code,
            }),
        ));
    };
    if code != "Ok" {
        return Ok(json_response(
            404,
            json!({
                "success": false,
                "message": "Không tìm thấy tuyến đường giữa 2 điểm này.",
                "error": code,
            }),
        ));
    }

    let distance = route.get("distance").and_then(Value::as_f64).unwrap_or(0.0).round();
    let duration = route.get("duration").and_then(Value::as_f64).unwrap_or(0.0).round();
    Ok(json_response(
        200,
        json!({
            "success": true,
            "data": {
                "distance": distance,
                "duration": duration,
                "geometry": route.get("geometry").cloned().unwrap_or(Value::Null),
                "legs": route.get("legs").cloned().unwrap_or_else(|| json!([])),
            },
        }),
    ))
}

fn json_response(status: u16, body: Value) -> Response {
    Response::new(Json(body)).with_status(status)
}
