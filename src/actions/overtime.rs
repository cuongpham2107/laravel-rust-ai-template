use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, create, update};
use laravel::time::civil::Date;

use crate::models::{Driver, OvertimeRegistration, OvertimeStatus, ShiftType, User};

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum OvertimeError {
    #[error("Bạn không thể tự duyệt đơn tăng ca của mình.")]
    #[status(403)]
    Forbidden,

    #[error("Lái xe đã đăng ký ca này trong ngày.")]
    #[status(409)]
    AlreadyRegistered,

    #[error("Đơn tăng ca đã được xử lý.")]
    #[status(409)]
    AlreadyReviewed,
}

/// Lái xe đăng ký tăng ca cho chính mình.
pub async fn register(
    driver_id: u64,
    shift_type: ShiftType,
    date: Date,
    notes: Option<String>,
) -> laravel::Result<OvertimeRegistration> {
    let outcome = create!(OvertimeRegistration {
        driver_id: driver_id,
        shift_type: shift_type,
        overtime_date: date,
        notes: notes,
    })
    .await;

    match outcome {
        Ok(registration) => Ok(registration),
        Err(error) if is_constraint(&error, "overtime_registrations_once_unique") => {
            Err(OvertimeError::AlreadyRegistered.into())
        }
        Err(error) => Err(error),
    }
}

/// Điều hành duyệt hoặc từ chối một đơn tăng ca đang chờ; mỗi đơn chỉ xử lý một lần.
pub async fn review(
    registration_id: u64,
    approve: bool,
    reviewer: &User,
) -> laravel::Result<OvertimeRegistration> {
    if i64::try_from(registration_id).is_err() {
        return Err(ModelNotFound {
            model: "OvertimeRegistration",
            key: Some(registration_id.to_string()),
        }
        .into());
    }

    db::transaction(async |_| {
        let mut registration = OvertimeRegistration::query()
            .lock_for_update()
            .find_or_fail(registration_id)
            .await?;

        let reviewing_own = Driver::query()
            .filter(Driver::id.eq(registration.driver_id))
            .filter(Driver::user_id.eq(reviewer.id))
            .exists()
            .await?;
        if reviewing_own {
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
            confirmed_by: Some(reviewer.id),
        })
        .await?;

        Ok(registration)
    })
    .await
}

fn is_constraint(error: &laravel::Error, expected: &str) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some(expected)
}
