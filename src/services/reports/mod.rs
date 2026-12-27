pub mod driver_km;
pub mod km_audit;
pub mod vehicle_km;

pub use driver_km::{
    DriverKmRow, DriverTripPage, DriverTripSummary, STATEMENT_PAGE_SIZES, driver_monthly_km,
    driver_monthly_km_filtered, driver_monthly_trips, driver_monthly_trips_filtered, driver_monthly_trips_page,
};
pub use km_audit::{KmAuditFinding, KmEntrySource, audit_trip_km};
pub use vehicle_km::{VehicleKmRow, vehicle_km_summary};

use laravel::time::Timestamp;
use laravel::time::civil::Date;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Mốc `[from, to)` theo giờ Việt Nam cho một khoảng ngày bao gồm cả `to`.
pub(crate) fn vn_date_bounds(from: Date, to: Date) -> (Timestamp, Timestamp) {
    let from_ts = vn_midnight(from);
    let to_ts = vn_midnight(to.tomorrow().expect("civil dates always have a tomorrow"));

    (from_ts, to_ts)
}

fn vn_midnight(date: Date) -> Timestamp {
    date.at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}
