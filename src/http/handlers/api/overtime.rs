use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::http::handlers::api::driver_profile;
use crate::http::resources::driver_api::overtime_json;
use crate::models::{OvertimeRegistration, OvertimeStatus, ShiftType, User};
use crate::support::pricing::vietnam_date;

#[laravel::query]
pub struct OvertimeQuery {
    month: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreOvertimeInput {
    shift_type: ShiftType,
    overtime_date: Date,
    #[validate(max_length(500))]
    notes: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<OvertimeQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let mut rows = OvertimeRegistration::query()
        .filter(OvertimeRegistration::driver_id.eq(driver.id))
        .order_by(OvertimeRegistration::overtime_date.desc())
        .order_by(OvertimeRegistration::created_at.desc())
        .get()
        .await?;

    if let Some(month) = query.month.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
        rows.retain(|row| row.overtime_date.to_string().starts_with(month));
    }

    let data: Vec<Value> = rows
        .iter()
        .map(|row| overtime_json(row, user.id))
        .collect();
    Ok(Json(json!({ "data": data })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreOvertimeInput>,
) -> laravel::Result<Response> {
    let driver = driver_profile(&user).await?;
    let today = vietnam_date(laravel::now().timestamp());
    if input.overtime_date < today {
        invalid!(overtime_date => "Ngày tăng cường phải từ hôm nay trở đi.");
    }

    let exists = OvertimeRegistration::query()
        .filter(OvertimeRegistration::driver_id.eq(driver.id))
        .filter(OvertimeRegistration::overtime_date.eq(input.overtime_date))
        .filter(OvertimeRegistration::shift_type.eq(input.shift_type))
        .exists()
        .await?;
    if exists {
        invalid!(overtime_date => "Bạn đã đăng ký lịch tăng cường cho ca này trong ngày rồi.");
    }

    let registration = create!(OvertimeRegistration {
        driver_id: driver.id,
        shift_type: input.shift_type,
        overtime_date: input.overtime_date,
        status: OvertimeStatus::Pending,
        notes: input.notes,
    })
    .await?;
    let value = overtime_json(&registration, user.id);

    Ok(Response::new(Json(json!({
        "data": value,
        "message": "Đăng ký tăng cường thành công, vui lòng chờ quản lý duyệt.",
    })))
    .with_status(201))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(registration_id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let registration = OvertimeRegistration::find(registration_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if registration.driver_id != driver.id {
        return Err(laravel::abort_with(
            403,
            "Bạn không có quyền thao tác trên bản ghi này.",
        ));
    }
    if registration.status != OvertimeStatus::Pending {
        return Err(laravel::abort_with(
            422,
            "Không thể huỷ đăng ký đã được xử lý (đã xác nhận hoặc từ chối).",
        ));
    }

    registration.delete().await?;

    Ok(Json(json!({
        "ok": true,
        "message": "Huỷ đăng ký tăng cường thành công.",
    })))
}
