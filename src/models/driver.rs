use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Document, DriverShift, Trip, User, Vehicle};

/// Lái xe trực ngày chẵn hay ngày lẻ. Mỗi xe có tối đa một người cho mỗi loại.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum WorkShift {
    #[label("Ca chẵn")]
    Even,
    #[label("Ca lẻ")]
    Odd,
}

/// Hồ sơ lái xe của công ty và xe được giao. Lái xe thuê ngoài không có ở đây, chỉ ghi tên trên chuyến.
#[model]
pub struct Driver {
    pub id: u64,
    pub user_id: u64,
    pub date_of_birth: Option<Date>,
    pub address: Option<String>,
    pub avatar: Option<String>,
    pub station: Option<String>,
    pub vehicle_id: Option<u64>,
    pub work_shift: Option<WorkShift>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub vehicle: BelongsTo<Option<Vehicle>>,
    #[has_many]
    pub documents: HasMany<Document>,
    #[has_many]
    pub shifts: HasMany<DriverShift>,
    #[has_many]
    pub trips: HasMany<Trip>,
}

pub struct DriverPolicy;

#[policy]
impl DriverPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Driver").await
    }

    pub async fn view(user: &User, _driver: &Driver) -> laravel::Result<bool> {
        user.has_permission("View:Driver").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Driver").await
    }

    pub async fn update(user: &User, _driver: &Driver) -> laravel::Result<bool> {
        user.has_permission("Update:Driver").await
    }

    pub async fn delete(user: &User, _driver: &Driver) -> laravel::Result<bool> {
        user.has_permission("Delete:Driver").await
    }
}

#[factory(Driver)]
pub struct DriverFactory;

impl DriverFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Driver> {
        create!(Driver { user: User::factory() })
    }
}
