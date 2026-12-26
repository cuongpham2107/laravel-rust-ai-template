use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Driver, Trip, TripCheckpoint, User, Vehicle};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum KmReportStatus {
    Pending,
    Resolved,
    Rejected,
}

/// Lái xe báo số km trên hệ thống sai so với đồng hồ, chờ điều hành xử lý.
#[model]
pub struct TripKmReport {
    pub id: u64,
    pub trip_id: u64,
    pub checkpoint_id: Option<u64>,
    pub driver_id: u64,
    pub vehicle_id: Option<u64>,
    pub reported_km: Decimal,
    pub system_km: Option<Decimal>,
    pub photo_path: Option<String>,
    pub note: Option<String>,
    #[default]
    pub status: KmReportStatus,
    pub admin_note: Option<String>,
    pub resolved_by: Option<u64>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub trip: BelongsTo<Trip>,
    #[belongs_to]
    pub checkpoint: BelongsTo<Option<TripCheckpoint>>,
    #[belongs_to]
    pub driver: BelongsTo<Driver>,
    #[belongs_to]
    pub vehicle: BelongsTo<Option<Vehicle>>,
    #[belongs_to(foreign_key = "resolved_by")]
    pub resolver: BelongsTo<Option<User>>,
}

pub struct TripKmReportPolicy;

#[policy]
impl TripKmReportPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:TripKmReport").await
    }

    pub async fn view(user: &User, _report: &TripKmReport) -> laravel::Result<bool> {
        user.has_permission("View:TripKmReport").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:TripKmReport").await
    }

    pub async fn update(user: &User, _report: &TripKmReport) -> laravel::Result<bool> {
        user.has_permission("Update:TripKmReport").await
    }

    pub async fn delete(user: &User, _report: &TripKmReport) -> laravel::Result<bool> {
        user.has_permission("Delete:TripKmReport").await
    }
}

#[factory(TripKmReport)]
pub struct TripKmReportFactory;

impl TripKmReportFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TripKmReport> {
        create!(TripKmReport {
            trip: Trip::factory(),
            driver: Driver::factory(),
            reported_km: Decimal::from(1_020),
            system_km: Decimal::from(1_000),
        })
    }
}
