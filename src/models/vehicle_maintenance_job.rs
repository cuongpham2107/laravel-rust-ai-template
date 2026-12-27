use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasOne, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Trip, User, Vehicle};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceJobType {
    #[label("Bảo dưỡng định kỳ")]
    PeriodicMaintenance,
    #[label("Sửa chữa")]
    Repair,
    #[label("Kiểm tra")]
    Inspection,
    #[label("Đăng kiểm")]
    Registration,
    #[label("Bảo hiểm")]
    Insurance,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum MaintenancePriority {
    #[label("Khẩn cấp")]
    Urgent,
    #[label("Cao")]
    High,
    #[label("Trung bình")]
    Medium,
    #[label("Thấp")]
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

/// Việc bảo dưỡng, sửa chữa hoặc đăng kiểm của một xe. Quá hạn hay chưa thì tính từ `planned_date`,
/// không lưu.
#[model]
pub struct VehicleMaintenanceJob {
    pub id: u64,
    pub vehicle_id: u64,
    pub job_type: MaintenanceJobType,
    #[default]
    pub priority: MaintenancePriority,
    pub title: String,
    pub description: Option<String>,
    pub planned_date: Date,
    #[default]
    pub remind_before_days: i16,
    pub estimated_cost: Option<Decimal>,
    pub actual_cost: Option<Decimal>,
    pub garage: Option<String>,
    pub technician: Option<String>,
    pub km_at_service: Option<Decimal>,
    pub next_service_date: Option<Date>,
    pub notes: Option<String>,
    #[default]
    pub status: MaintenanceStatus,
    pub completed_at: Option<Timestamp>,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[has_one(foreign_key = "maintenance_job_id")]
    pub trip: HasOne<Option<Trip>>,
}

impl VehicleMaintenanceJob {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

pub struct VehicleMaintenanceJobPolicy;

#[policy]
impl VehicleMaintenanceJobPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:VehicleMaintenanceJob").await
    }

    pub async fn view(user: &User, _job: &VehicleMaintenanceJob) -> laravel::Result<bool> {
        user.has_permission("View:VehicleMaintenanceJob").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:VehicleMaintenanceJob").await
    }

    pub async fn update(user: &User, _job: &VehicleMaintenanceJob) -> laravel::Result<bool> {
        user.has_permission("Update:VehicleMaintenanceJob").await
    }

    pub async fn delete(user: &User, _job: &VehicleMaintenanceJob) -> laravel::Result<bool> {
        user.has_permission("Delete:VehicleMaintenanceJob").await
    }
}

#[factory(VehicleMaintenanceJob)]
pub struct VehicleMaintenanceJobFactory;

impl VehicleMaintenanceJobFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VehicleMaintenanceJob> {
        create!(VehicleMaintenanceJob {
            vehicle: Vehicle::factory(),
            job_type: MaintenanceJobType::PeriodicMaintenance,
            title: fake.sentence(),
            planned_date: fake.future_date(30.days()),
            creator: User::factory(),
        })
    }
}
