use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, ShiftVehicle, TripLeg, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum ShiftType {
    #[label("Cả ca")]
    Full,
    #[label("Nửa ca sáng")]
    MorningHalf,
    #[label("Nửa ca đêm")]
    NightHalf,
}

/// Một ca làm việc của lái xe. Km của ca là tổng các `TripLeg` trong ca, không lưu ở đây.
#[model]
pub struct DriverShift {
    pub id: u64,
    pub driver_id: u64,
    pub shift_type: ShiftType,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    #[default]
    pub work_date: Date,
    pub start_lat: Option<Decimal>,
    pub start_lng: Option<Decimal>,
    pub end_lat: Option<Decimal>,
    pub end_lng: Option<Decimal>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub driver: BelongsTo<Driver>,
    #[has_many(foreign_key = "shift_id")]
    pub vehicles: HasMany<ShiftVehicle>,
    #[has_many(foreign_key = "shift_id")]
    pub legs: HasMany<TripLeg>,
}

pub struct DriverShiftPolicy;

#[policy]
impl DriverShiftPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:DriverShift").await
    }

    pub async fn view(user: &User, _shift: &DriverShift) -> laravel::Result<bool> {
        user.has_permission("View:DriverShift").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:DriverShift").await
    }

    pub async fn update(user: &User, _shift: &DriverShift) -> laravel::Result<bool> {
        user.has_permission("Update:DriverShift").await
    }

    pub async fn delete(user: &User, _shift: &DriverShift) -> laravel::Result<bool> {
        user.has_permission("Delete:DriverShift").await
    }
}

#[factory(DriverShift)]
pub struct DriverShiftFactory;

impl DriverShiftFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<DriverShift> {
        create!(DriverShift {
            driver: Driver::factory(),
            shift_type: ShiftType::Full,
            started_at: laravel::now(),
        })
    }

    pub fn ended(self) -> Self {
        self.state(|shift, _| shift.ended_at(laravel::now()))
    }
}
