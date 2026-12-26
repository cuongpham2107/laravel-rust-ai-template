use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, ShiftType, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OvertimeStatus {
    Pending,
    Confirmed,
    Rejected,
}

/// Lái xe đăng ký đi tăng cường, chờ điều hành xác nhận.
#[model]
pub struct OvertimeRegistration {
    pub id: u64,
    pub driver_id: u64,
    pub shift_type: ShiftType,
    pub overtime_date: Date,
    #[default]
    pub status: OvertimeStatus,
    pub confirmed_at: Option<Timestamp>,
    pub confirmed_by: Option<u64>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub driver: BelongsTo<Driver>,
    #[belongs_to(foreign_key = "confirmed_by")]
    pub confirmer: BelongsTo<Option<User>>,
}

pub struct OvertimeRegistrationPolicy;

#[policy]
impl OvertimeRegistrationPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:OvertimeRegistration").await
    }

    pub async fn view(user: &User, _registration: &OvertimeRegistration) -> laravel::Result<bool> {
        user.has_permission("View:OvertimeRegistration").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:OvertimeRegistration").await
    }

    pub async fn update(user: &User, _registration: &OvertimeRegistration) -> laravel::Result<bool> {
        user.has_permission("Update:OvertimeRegistration").await
    }

    pub async fn delete(user: &User, _registration: &OvertimeRegistration) -> laravel::Result<bool> {
        user.has_permission("Delete:OvertimeRegistration").await
    }
}

#[factory(OvertimeRegistration)]
pub struct OvertimeRegistrationFactory;

impl OvertimeRegistrationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<OvertimeRegistration> {
        create!(OvertimeRegistration {
            driver: Driver::factory(),
            shift_type: ShiftType::Full,
            overtime_date: fake.future_date(30.days()),
        })
    }
}
