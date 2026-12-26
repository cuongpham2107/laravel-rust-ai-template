use laravel::numeric::Decimal;

const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Chuyển một cặp tọa độ `Decimal` sang `(lat, lng)` dạng `f64`, hoặc `None` nếu không đổi được.
#[must_use]
pub fn point(lat: &Decimal, lng: &Decimal) -> Option<(f64, f64)> {
    Some((lat.to_f64()?, lng.to_f64()?))
}

/// Khoảng cách đường chim bay giữa hai tọa độ (độ vĩ, độ kinh), tính bằng mét.
#[must_use]
pub fn haversine_m(from: (f64, f64), to: (f64, f64)) -> f64 {
    let (lat1, lng1) = from;
    let (lat2, lng2) = to;

    let d_lat = (lat2 - lat1).to_radians();
    let d_lng = (lng2 - lng1).to_radians();
    let a =
        (d_lat / 2.0).sin().powi(2) + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_M * c
}

/// Khoảng cách đường chim bay, tính bằng km.
#[must_use]
pub fn haversine_km(from: (f64, f64), to: (f64, f64)) -> f64 {
    haversine_m(from, to) / 1000.0
}
