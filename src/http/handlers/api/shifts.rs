use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::shifts::{self, OpenShift};
use crate::config::tms::TmsConfig;
use crate::http::handlers::api::driver_profile;
use crate::http::handlers::api::driver_profile_optional;
use crate::http::resources::driver_api::{shift_json, shift_vehicle_json};
use crate::models::{DriverShift, ShiftType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StartShiftInput {
    shift_type: ShiftType,
    vehicle_id: Option<u64>,
    start_gps_lat: Option<laravel::numeric::Decimal>,
    start_gps_lng: Option<laravel::numeric::Decimal>,
    lat: Option<laravel::numeric::Decimal>,
    lng: Option<laravel::numeric::Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EndShiftInput {
    end_km: Option<laravel::numeric::Decimal>,
    km_reading: Option<laravel::numeric::Decimal>,
    end_gps_lat: Option<laravel::numeric::Decimal>,
    end_gps_lng: Option<laravel::numeric::Decimal>,
    lat: Option<laravel::numeric::Decimal>,
    lng: Option<laravel::numeric::Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchVehicleInput {
    vehicle_id: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EndVehicleInput {
    end_km: Option<laravel::numeric::Decimal>,
    km_reading: Option<laravel::numeric::Decimal>,
}

pub async fn active(
    config: Section<TmsConfig>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Value>> {
    let shift = match driver_profile_optional(&user).await? {
        Some(driver) => DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver.id))
            .filter(DriverShift::started_at.le(laravel::now().timestamp()))
            .filter(DriverShift::ended_at.is_null())
            .order_by(DriverShift::started_at.desc())
            .order_by(DriverShift::id.desc())
            .first()
            .await?,
        None => None,
    };
    let shift_value = match shift.as_ref() {
        Some(shift) => Some(shift_json(shift).await?),
        None => None,
    };

    Ok(Json(json!({
        "active_shift": shift_value,
        "shift": shift_value,
        "min_app_version": config.min_app_version(),
    })))
}

pub async fn current(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = DriverShift::query()
        .filter(DriverShift::driver_id.eq(driver.id))
        .filter(DriverShift::started_at.le(laravel::now().timestamp()))
        .filter(DriverShift::ended_at.is_null())
        .order_by(DriverShift::started_at.desc())
        .order_by(DriverShift::id.desc())
        .first()
        .await?;

    let shift_value = match shift.as_ref() {
        Some(shift) => Some(shift_json(shift).await?),
        None => None,
    };

    Ok(Json(json!({ "shift": shift_value })))
}

pub async fn start(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StartShiftInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = shifts::open(OpenShift {
        driver_id: driver.id,
        shift_type: input.shift_type,
        vehicle_id: input.vehicle_id,
        lat: input.start_gps_lat.or(input.lat),
        lng: input.start_gps_lng.or(input.lng),
    })
    .await?;

    Ok(Json(json!({ "shift": shift_json(&shift).await? })))
}

pub async fn end(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<EndShiftInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = shifts::end(
        driver.id,
        input.end_km.or(input.km_reading),
        input.end_gps_lat.or(input.lat),
        input.end_gps_lng.or(input.lng),
    )
    .await?;

    Ok(Json(json!({ "shift": shift_json(&shift).await? })))
}

pub async fn switch_vehicle(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SwitchVehicleInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = open_shift(driver.id).await?;
    let row = shifts::take_vehicle(shift.id, driver.id, input.vehicle_id).await?;

    Ok(Json(json!({
        "data": shift_vehicle_json(&row),
        "shift_vehicle": shift_vehicle_json(&row),
    })))
}

pub async fn end_vehicle(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<EndVehicleInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = open_shift(driver.id).await?;
    let end_km = input
        .end_km
        .or(input.km_reading)
        .ok_or_else(|| laravel::abort_with(422, "Thiếu số km cuối."))?;
    let row = shifts::leave_vehicle(shift.id, driver.id, end_km).await?;

    Ok(Json(json!({
        "data": shift_vehicle_json(&row),
        "shift_vehicle": shift_vehicle_json(&row),
    })))
}

async fn open_shift(driver_id: u64) -> laravel::Result<DriverShift> {
    DriverShift::query()
        .filter(DriverShift::driver_id.eq(driver_id))
        .filter(DriverShift::ended_at.is_null())
        .order_by(DriverShift::started_at.desc())
        .order_by(DriverShift::id.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Không tìm thấy ca làm việc đang hoạt động").into())
}
