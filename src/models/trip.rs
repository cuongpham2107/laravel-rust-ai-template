use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Driver, Order, RouteStop, TripCharge, TripCheckpoint, TripKmReport, TripLeg, TripSettlement, User, Vehicle,
    VehicleMaintenanceJob,
};

/// Chuyến chở hàng của một đơn, chuyến chạy rỗng, hoặc chuyến đưa xe đi bảo dưỡng.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum TripKind {
    #[label("Chở hàng")]
    Cargo,
    #[label("Chạy rỗng")]
    Empty,
    #[label("BDSC")]
    Maintenance,
}

/// Trạng thái dùng chung cho cả chuyến và đơn của nó. `Handover` là đang chờ lái xe khác nhận bàn giao.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum TripStatus {
    #[label("Chờ chạy")]
    Pending,
    #[label("Đã bắt đầu")]
    Started,
    #[label("Đang giao")]
    Delivering,
    #[label("Đã giao")]
    Delivered,
    #[label("Chờ đổi lái")]
    Handover,
    #[label("Hoàn thành")]
    Completed,
    #[label("Đã hủy")]
    Cancelled,
}

impl TripStatus {
    pub fn can_become(self, next: Self, kind: TripKind) -> bool {
        let is_cargo = kind == TripKind::Cargo;

        match self {
            Self::Pending => matches!(next, Self::Started | Self::Cancelled),
            Self::Started => match next {
                Self::Delivering => is_cargo,
                Self::Completed => !is_cargo,
                Self::Handover | Self::Cancelled | Self::Pending => true,
                Self::Started | Self::Delivered => false,
            },
            Self::Delivering => {
                is_cargo && matches!(next, Self::Delivered | Self::Handover | Self::Cancelled | Self::Started)
            }
            Self::Delivered => is_cargo && matches!(next, Self::Completed | Self::Cancelled | Self::Delivering),
            Self::Handover => match next {
                Self::Delivering => is_cargo,
                Self::Started | Self::Cancelled => true,
                Self::Pending | Self::Delivered | Self::Handover | Self::Completed => false,
            },
            Self::Completed | Self::Cancelled => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceType {
    Maintenance,
    Repair,
    Inspection,
}

/// Một chuyến xe. Lộ trình nằm ở `RouteStop`, km nằm ở `TripLeg`, tiền nằm ở `TripCharge`.
#[model]
pub struct Trip {
    pub id: u64,
    #[default]
    pub trip_code: String,
    pub kind: TripKind,
    pub status: TripStatus,
    pub order_id: Option<u64>,
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub external_driver_name: Option<String>,
    pub planned_at: Option<Timestamp>,
    pub sent_at: Option<Timestamp>,
    pub started_at: Option<Timestamp>,
    pub delivered_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub note: Option<String>,
    pub maintenance_types: Option<Json<Vec<MaintenanceType>>>,
    pub maintenance_job_id: Option<u64>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Option<Order>>,
    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
    #[belongs_to]
    pub driver: BelongsTo<Option<Driver>>,
    #[belongs_to]
    pub maintenance_job: BelongsTo<Option<VehicleMaintenanceJob>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
    #[has_many]
    pub stops: HasMany<RouteStop>,
    #[has_many]
    pub legs: HasMany<TripLeg>,
    #[has_many]
    pub checkpoints: HasMany<TripCheckpoint>,
    #[has_many]
    pub km_reports: HasMany<TripKmReport>,
    #[has_one]
    pub charge: HasOne<Option<TripCharge>>,
    #[has_many]
    pub settlements: HasMany<TripSettlement>,
}

pub struct TripPolicy;

#[policy]
impl TripPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Trip").await
    }

    pub async fn view(user: &User, _trip: &Trip) -> laravel::Result<bool> {
        user.has_permission("View:Trip").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Trip").await
    }

    pub async fn update(user: &User, _trip: &Trip) -> laravel::Result<bool> {
        user.has_permission("Update:Trip").await
    }

    pub async fn delete(user: &User, _trip: &Trip) -> laravel::Result<bool> {
        user.has_permission("Delete:Trip").await
    }
}

#[factory(Trip)]
pub struct TripFactory;

impl TripFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Trip> {
        create!(Trip {
            kind: TripKind::Cargo,
            status: TripStatus::Pending,
            order: Order::factory(),
            vehicle: Vehicle::factory(),
        })
    }

    pub fn empty_run(self) -> Self {
        self.state(|trip, _| trip.kind(TripKind::Empty).order_id(None::<u64>))
    }

    pub fn started(self) -> Self {
        self.state(|trip, _| trip.status(TripStatus::Started).started_at(laravel::now()))
    }

    pub fn delivered(self) -> Self {
        self.started()
            .state(|trip, _| trip.status(TripStatus::Delivered).delivered_at(laravel::now()))
    }
}
