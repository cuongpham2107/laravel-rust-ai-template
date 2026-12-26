use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Document, Driver, Trip, User, VehicleKmCycle, VehicleMaintenanceJob, VehicleOwner, VehiclePosition,
};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum VehicleType {
    #[label("Xe thường")]
    Normal,
    #[label("Xe lạnh")]
    Cold,
    #[label("Chống rung")]
    AntiVibration,
    #[label("Container")]
    Container,
    #[label("Xe sàn")]
    Flatbed,
    #[label("Cánh dơi")]
    BatWing,
    #[label("An ninh hàng không")]
    AviationSecurity,
    #[label("Khác")]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum VehicleOwnership {
    #[label("Xe công ty")]
    Company,
    #[label("Xe thuê")]
    Rent,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum VehicleAvailability {
    #[label("Sẵn sàng")]
    Available,
    #[label("Nghỉ")]
    Off,
    #[label("Bảo dưỡng")]
    Maintenance,
}

/// Xe của công ty hoặc xe thuê. Vị trí hiện tại nằm ở `VehiclePosition`, giấy tờ ở `Document`.
#[model]
pub struct Vehicle {
    pub id: u64,
    pub plate_number: String,
    pub registration_number: Option<String>,
    #[default]
    pub vehicle_type: VehicleType,
    pub owner_id: u64,
    #[default]
    pub ownership: VehicleOwnership,
    #[default]
    pub availability: VehicleAvailability,
    pub make: Option<String>,
    pub model_year: Option<i16>,
    pub load_capacity: Option<Decimal>,
    pub door_count: Option<i16>,
    pub cargo_volume: Option<Decimal>,
    pub odometer_km: Option<Decimal>,
    #[default]
    pub km_limit: i32,
    pub external_driver_name: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<VehicleOwner>,
    #[has_many]
    pub drivers: HasMany<Driver>,
    #[has_many]
    pub documents: HasMany<Document>,
    #[has_one]
    pub position: HasOne<Option<VehiclePosition>>,
    #[has_many]
    pub km_cycles: HasMany<VehicleKmCycle>,
    #[has_many]
    pub maintenance_jobs: HasMany<VehicleMaintenanceJob>,
    #[has_many]
    pub trips: HasMany<Trip>,
}

impl Vehicle {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

pub struct VehiclePolicy;

#[policy]
impl VehiclePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Vehicle").await
    }

    pub async fn view(user: &User, _vehicle: &Vehicle) -> laravel::Result<bool> {
        user.has_permission("View:Vehicle").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Vehicle").await
    }

    pub async fn update(user: &User, _vehicle: &Vehicle) -> laravel::Result<bool> {
        user.has_permission("Update:Vehicle").await
    }

    pub async fn delete(user: &User, _vehicle: &Vehicle) -> laravel::Result<bool> {
        user.has_permission("Delete:Vehicle").await
    }
}

#[factory(Vehicle)]
pub struct VehicleFactory;

impl VehicleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Vehicle> {
        create!(Vehicle {
            plate_number: format!("29C-{}", fake.unique().number(10_000..=99_999)),
            owner: VehicleOwner::factory(),
        })
    }
}
