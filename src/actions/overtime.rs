use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, create, update};
use laravel::time::civil::Date;

use crate::models::{OvertimeRegistration, OvertimeStatus, ShiftType, User};

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum OvertimeError {
    #[error("Lái xe đã đăng ký tăng ca cho ngày và loại ca này.")]
    #[status(409)]
    AlreadyRegistered,

    #[error("Đơn tăng ca đã được xử lý.")]
    #[status(409)]
    AlreadyReviewed,

    #[error("Không có quyền duyệt đơn tăng ca này.")]
    #[status(403)]
    Forbidden,
}

/// Đăng ký tăng ca cho lái xe.
pub async fn register(
    driver_id: u64,
    shift_type: ShiftType,
    date: Date,
    notes: Option<String>,
) -> laravel::Result<OvertimeRegistration> {
    if i64::try_from(driver_id).is_err() {
        return Err(ModelNotFound {
            model: "Driver",
            key: Some(driver_id.to_string()),
        }
        .into());
    }

    let created = create!(OvertimeRegistration {
        driver_id: driver_id,
        shift_type: shift_type,
        overtime_date: date,
        notes: notes,
    })
    .await;

    match created {
        Ok(registration) => Ok(registration),
        Err(error) if is_duplicate_registration(&error) => Err(OvertimeError::AlreadyRegistered.into()),
        Err(error) => Err(error),
    }
}

/// Duyệt hoặc từ chối đơn tăng ca đang chờ; lái xe không được tự duyệt đơn của mình.
pub async fn review(registration_id: u64, approve: bool, reviewer: &User) -> laravel::Result<OvertimeRegistration> {
    db::transaction(async |_| {
        let mut registration = OvertimeRegistration::query()
            .lock_for_update()
            .with(OvertimeRegistration::driver)
            .find_or_fail(registration_id)
            .await?;

        if registration.driver.user_id == reviewer.id {
            return Err(OvertimeError::Forbidden.into());
        }
        if registration.status != OvertimeStatus::Pending {
            return Err(OvertimeError::AlreadyReviewed.into());
        }

        let status = if approve {
            OvertimeStatus::Confirmed
        } else {
            OvertimeStatus::Rejected
        };
        update!(registration {
            status: status,
            confirmed_at: laravel::now().timestamp(),
            confirmed_by: reviewer.id,
        })
        .await?;

        Ok(registration)
    })
    .await
}

fn is_duplicate_registration(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some("overtime_registrations_once_unique")
}
