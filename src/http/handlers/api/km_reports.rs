use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::km_reports::{self, NewKmReport};
use crate::http::handlers::api::{delete_paths, driver_profile, store_photos};
use crate::http::resources::driver_api::decimal_f64;
use crate::models::{TripKmReport, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ReportKmInput {
    trip_id: Option<u64>,
    checkpoint_id: Option<u64>,
    #[validate(min_value(0))]
    reported_km: Decimal,
    #[validate(max_length(500))]
    note: Option<String>,
    photo_path: Option<String>,
    #[serde(default)]
    photo: Vec<laravel::http::UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SinglePhotoReportKmInput {
    trip_id: Option<u64>,
    checkpoint_id: Option<u64>,
    #[validate(min_value(0))]
    reported_km: Decimal,
    #[validate(max_length(500))]
    note: Option<String>,
    photo_path: Option<String>,
    photo: Option<laravel::http::UploadedFile>,
}

impl From<SinglePhotoReportKmInput> for ReportKmInput {
    fn from(input: SinglePhotoReportKmInput) -> Self {
        Self {
            trip_id: input.trip_id,
            checkpoint_id: input.checkpoint_id,
            reported_km: input.reported_km,
            note: input.note,
            photo_path: input.photo_path,
            photo: input.photo.into_iter().collect(),
        }
    }
}

async fn parse_report(request: &Request) -> laravel::Result<ReportKmInput> {
    match request.validate::<ReportKmInput>().await {
        Ok(input) => Ok(input),
        Err(error) => match request.validate::<SinglePhotoReportKmInput>().await {
            Ok(input) => Ok(ReportKmInput::from(input)),
            Err(_) => Err(error.into()),
        },
    }
}

pub async fn store_for_trip(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
    request: Request,
) -> laravel::Result<Response> {
    let input = parse_report(&request).await?;
    store_report(user, Some(trip_id), input).await
}

pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let input = parse_report(&request).await?;
    store_report(user, None, input).await
}

async fn store_report(user: User, trip_id: Option<u64>, input: ReportKmInput) -> laravel::Result<Response> {
    let driver = driver_profile(&user).await?;
    let trip_id = trip_id
        .or(input.trip_id)
        .ok_or_else(|| laravel::abort_with(422, "Thiếu mã chuyến."))?;

    let stored_photos = store_photos(&input.photo, "km-reports").await?;
    let photo_path = stored_photos.first().cloned().or(input.photo_path);
    let report = match km_reports::report(NewKmReport {
        trip_id,
        driver_id: driver.id,
        checkpoint_id: input.checkpoint_id,
        reported_km: input.reported_km,
        note: input.note,
        photo_path,
    })
    .await
    {
        Ok(report) => report,
        Err(error) => {
            delete_paths(&stored_photos).await;
            return Err(error);
        }
    };

    Ok(Response::new(Json(json!({
        "data": report_json(&report, user.id),
        "message": "Đã gửi báo cáo sai km, vui lòng chờ điều hành xử lý.",
    })))
    .with_status(201))
}

fn report_json(report: &TripKmReport, driver_user_id: u64) -> Value {
    json!({
        "id": report.id,
        "trip_id": report.trip_id,
        "checkpoint_id": report.checkpoint_id,
        "driver_id": driver_user_id,
        "driver_profile_id": report.driver_id,
        "vehicle_id": report.vehicle_id,
        "reported_km": report.reported_km,
        "system_km": report.system_km,
        "photo_path": report.photo_path,
        "note": report.note,
        "status": report.status,
        "admin_note": report.admin_note,
        "resolved_by": report.resolved_by,
        "resolved_at": report.resolved_at.map(|at| at.to_string()),
        "created_at": report.created_at.to_string(),
        "reported_km_value": decimal_f64(&report.reported_km),
    })
}
