use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::shifts::{self, OpenShift};
use crate::config::tms::TmsConfig;
use crate::http::handlers::api::auth::app_version_json;
use crate::http::handlers::api::{driver_profile, driver_profile_optional};
use crate::http::resources::driver_api::{decimal_f64, shift_json, shift_vehicle_json};
use crate::models::{DriverShift, ShiftType, ShiftVehicle, TripCheckpoint, User};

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
    vehicle_id: Option<u64>,
    new_vehicle_id: Option<u64>,
    end_km: Option<laravel::numeric::Decimal>,
    km_reading: Option<laravel::numeric::Decimal>,
    handover_km: Option<laravel::numeric::Decimal>,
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
    let driver = driver_profile_optional(&user).await?;
    let shift = match driver.as_ref() {
        Some(driver) => {
            DriverShift::query()
                .filter(DriverShift::driver_id.eq(driver.id))
                .filter(DriverShift::started_at.le(laravel::now().timestamp()))
                .filter(DriverShift::ended_at.is_null())
                .order_by(DriverShift::started_at.desc())
                .order_by(DriverShift::id.desc())
                .first()
                .await?
        }
        None => None,
    };
    let shift_value = match shift.as_ref() {
        Some(shift) => Some(shift_json(shift).await?),
        None => None,
    };
    let last_km = match driver.as_ref() {
        Some(driver) => TripCheckpoint::query()
            .filter(TripCheckpoint::driver_id.eq(driver.id))
            .filter(TripCheckpoint::km_reading.is_not_null())
            .order_by(TripCheckpoint::occurred_at.desc())
            .order_by(TripCheckpoint::id.desc())
            .first()
            .await?
            .and_then(|checkpoint| checkpoint.km_reading)
            .map(|km| decimal_f64(&km)),
        None => None,
    };

    Ok(Json(json!({
        "active_shift": shift_value,
        "shift": shift_value,
        "last_km": last_km,
        "min_app_version": config.min_app_version(),
        "app_version": app_version_json(&config),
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
    let vehicle_id = input
        .vehicle_id
        .or(input.new_vehicle_id)
        .ok_or_else(|| laravel::abort_with(422, "Thiếu mã xe mới."))?;

    let holding = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .filter(ShiftVehicle::ended_at.is_null())
        .exists()
        .await?;
    if holding {
        let handover_km = input
            .end_km
            .or(input.km_reading)
            .or(input.handover_km)
            .ok_or_else(|| laravel::abort_with(422, "Thiếu số km bàn giao."))?;
        shifts::leave_vehicle(shift.id, driver.id, handover_km).await?;
    }
    let row = shifts::take_vehicle(shift.id, driver.id, vehicle_id).await?;
    let shift_value = shift_json(&shift).await?;

    Ok(Json(json!({
        "data": shift_vehicle_json(&row),
        "shift_vehicle": shift_vehicle_json(&row),
        "shift": shift_value,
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

    Ok(shift_vehicle_response(&row))
}

pub async fn end_vehicle_for_shift(
    Authenticated(user): Authenticated<User>,
    Params(shift_id): Params<u64>,
    Valid(input): Valid<EndVehicleInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let shift = DriverShift::find(shift_id).await?.ok_or_else(|| laravel::abort(404))?;
    if shift.driver_id != driver.id {
        return Err(laravel::abort_with(403, "Ca này không thuộc về bạn."));
    }

    let row = if shift.ended_at.is_some() {
        ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.eq(shift.id))
            .order_by(ShiftVehicle::id.desc())
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?
    } else {
        let end_km = input
            .end_km
            .or(input.km_reading)
            .ok_or_else(|| laravel::abort_with(422, "Thiếu số km cuối."))?;
        shifts::leave_vehicle(shift.id, driver.id, end_km).await?
    };

    Ok(shift_vehicle_response(&row))
}

fn shift_vehicle_response(row: &ShiftVehicle) -> Json<Value> {
    Json(json!({
        "data": shift_vehicle_json(row),
        "shift_vehicle": shift_vehicle_json(row),
    }))
}

async fn open_shift(driver_id: u64) -> laravel::Result<DriverShift> {
    DriverShift::query()
        .filter(DriverShift::driver_id.eq(driver_id))
        .filter(DriverShift::ended_at.is_null())
        .order_by(DriverShift::started_at.desc())
        .order_by(DriverShift::id.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Không tìm thấy ca làm việc đang hoạt động"))
}
