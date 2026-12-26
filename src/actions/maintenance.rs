use laravel::db;
use laravel::errors::Status;
use laravel::model::{ModelNotFound, create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{
    Driver, Location, MaintenanceJobType, MaintenancePriority, MaintenanceStatus, MaintenanceType, RouteStop, StopKind,
    Trip, TripKind, TripStatus, User, Vehicle, VehicleAvailability, VehicleMaintenanceJob,
};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Đầu vào tạo phiếu bảo dưỡng kèm chuyến bảo dưỡng.
pub struct NewMaintenanceJob {
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub job_type: MaintenanceJobType,
    pub priority: Option<MaintenancePriority>,
    pub title: String,
    pub description: Option<String>,
    pub planned_date: Date,
    pub planned_at: Option<Timestamp>,
    pub remind_before_days: Option<i16>,
    pub estimated_cost: Option<Decimal>,
    pub garage: Option<String>,
    pub technician: Option<String>,
    pub notes: Option<String>,
    pub destination_location_id: Option<u64>,
    pub destination_address: Option<String>,
}

/// Đầu vào cập nhật kế hoạch chuyến bảo dưỡng khi chuyến còn ở trạng thái `pending`.
pub struct UpdateMaintenancePlan {
    pub planned_date: Option<Date>,
    pub planned_at: Option<Timestamp>,
    pub garage: Option<String>,
    pub driver_id: Option<u64>,
    pub destination_location_id: Option<u64>,
    pub destination_address: Option<String>,
}

/// Các trường điều phối được sửa trên chuyến BDSC chưa bắt đầu.
pub struct UpdateBdscPlan {
    pub vehicle_id: Option<u64>,
    pub driver_id: Option<u64>,
    pub maintenance_types: Option<Vec<MaintenanceType>>,
    pub planned_date: Option<Date>,
    pub planned_at: Option<Timestamp>,
    pub note: Option<String>,
    pub garage: Option<String>,
    pub title: Option<String>,
    pub start_location_id: Option<u64>,
    pub start_address: Option<String>,
    pub destination_location_id: Option<u64>,
    pub destination_address: Option<String>,
}

/// Thông tin kết thúc phiếu bảo dưỡng do điều hành nhập sau khi hoàn tất.
#[derive(Clone)]
pub struct CompleteMaintenanceJob {
    pub actual_cost: Option<Decimal>,
    pub km_at_service: Option<Decimal>,
    pub next_service_date: Option<Date>,
    pub notes: Option<String>,
}

/// Thông tin hoàn thành phiếu bảo dưỡng đầy đủ theo modal hoàn thành.
#[derive(Clone)]
pub struct CompleteMaintenanceJobDetails {
    pub actual_cost: Option<Decimal>,
    pub km_at_service: Option<Decimal>,
    pub next_service_date: Option<Date>,
    pub notes: Option<String>,
    pub garage: Option<String>,
    pub technician: Option<String>,
    pub completed_at: Option<Timestamp>,
}

/// Lỗi nghiệp vụ trong quy trình phiếu và chuyến bảo dưỡng.
#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum MaintenanceError {
    #[error("Tiêu đề phiếu bảo dưỡng không được để trống và tối đa 255 ký tự.")]
    #[status(422)]
    InvalidTitle,

    #[error("Chuyến bảo dưỡng đã bắt đầu, không thể sửa kế hoạch.")]
    #[status(409)]
    TripAlreadyStarted,

    #[error("Phiếu bảo dưỡng đã được hoàn thành hoặc đã hủy.")]
    #[status(409)]
    AlreadyClosed,
}

/// Tạo đồng thời một `VehicleMaintenanceJob` (`pending`) và một `Trip` loại `Maintenance` (`pending`)
/// gắn với phiếu đó trong cùng một giao dịch.
pub async fn create_job_with_trip(input: NewMaintenanceJob, creator: &User) -> laravel::Result<Trip> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 255 {
        return Err(MaintenanceError::InvalidTitle.into());
    }
    let title = title.to_owned();

    validate_id(input.vehicle_id, "Vehicle")?;
    if let Some(driver_id) = input.driver_id {
        validate_id(driver_id, "Driver")?;
    }
    if let Some(location_id) = input.destination_location_id {
        validate_id(location_id, "Location")?;
    }

    db::transaction(async |_| {
        let vehicle = Vehicle::find_or_fail(input.vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() {
            return Err(laravel::Error::msg("vehicle is inactive or deleted"));
        }

        if let Some(driver_id) = input.driver_id {
            ensure_active_driver(driver_id).await?;
        }

        let job = create!(VehicleMaintenanceJob {
            vehicle_id: vehicle.id,
            job_type: input.job_type,
            priority: input.priority.unwrap_or(MaintenancePriority::Medium),
            title: title,
            description: input.description,
            planned_date: input.planned_date,
            remind_before_days: input.remind_before_days.unwrap_or(3),
            estimated_cost: input.estimated_cost,
            garage: non_blank(input.garage.as_deref()),
            technician: non_blank(input.technician.as_deref()),
            notes: input.notes.clone(),
            status: MaintenanceStatus::Pending,
            created_by: creator.id,
        })
        .await?;

        let planned_at = match input.planned_at {
            Some(at) => at,
            None => planned_timestamp_for_date(input.planned_date)?,
        };
        let maintenance_type = map_job_type_to_trip_type(input.job_type);

        let trip = create!(Trip {
            kind: TripKind::Maintenance,
            status: TripStatus::Pending,
            vehicle_id: vehicle.id,
            driver_id: input.driver_id,
            planned_at: planned_at,
            note: input.notes,
            maintenance_types: vec![maintenance_type],
            maintenance_job_id: job.id,
            created_by: creator.id,
        })
        .await?;

        if input.destination_location_id.is_some() || non_blank(input.destination_address.as_deref()).is_some() {
            let address =
                resolve_stop_address(input.destination_location_id, input.destination_address.as_deref()).await?;

            create!(RouteStop {
                trip_id: trip.id,
                kind: StopKind::End,
                sequence: 1_i16,
                location_id: input.destination_location_id,
                address: address,
            })
            .await?;
        }

        Ok(trip)
    })
    .await
}

/// Cập nhật kế hoạch chuyến bảo dưỡng khi chuyến vẫn ở trạng thái `pending`; từ chối nếu đã chạy.
pub async fn update_planned_trip(trip_id: u64, input: UpdateMaintenancePlan) -> laravel::Result<Trip> {
    validate_id(trip_id, "Trip")?;
    if let Some(driver_id) = input.driver_id {
        validate_id(driver_id, "Driver")?;
    }
    if let Some(location_id) = input.destination_location_id {
        validate_id(location_id, "Location")?;
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.kind != TripKind::Maintenance {
            return Err(laravel::Error::msg("trip is not a maintenance trip"));
        }
        if trip.status != TripStatus::Pending {
            return Err(MaintenanceError::TripAlreadyStarted.into());
        }

        let job_id = trip
            .maintenance_job_id
            .ok_or_else(|| laravel::Error::msg("maintenance trip is missing maintenance_job_id"))?;
        let mut job = VehicleMaintenanceJob::query()
            .lock_for_update()
            .find_or_fail(job_id)
            .await?;

        if let Some(driver_id) = input.driver_id {
            ensure_active_driver(driver_id).await?;
        }

        let next_planned_date = input.planned_date.unwrap_or(job.planned_date);
        let next_garage = match input.garage {
            Some(garage) => non_blank(Some(&garage)),
            None => job.garage.clone(),
        };
        update!(job {
            planned_date: next_planned_date,
            garage: next_garage,
        })
        .await?;

        let next_planned_at = match input.planned_at {
            Some(at) => Some(at),
            None => match input.planned_date {
                Some(date) => Some(planned_timestamp_for_date(date)?),
                None => trip.planned_at,
            },
        };
        let next_driver_id = input.driver_id.or(trip.driver_id);

        update!(trip {
            driver_id: next_driver_id,
            planned_at: next_planned_at,
        })
        .await?;

        if input.destination_location_id.is_some() || non_blank(input.destination_address.as_deref()).is_some() {
            let address =
                resolve_stop_address(input.destination_location_id, input.destination_address.as_deref()).await?;

            if let Some(mut stop) = RouteStop::query()
                .filter(RouteStop::trip_id.eq(trip.id) & RouteStop::kind.eq(StopKind::End))
                .first()
                .await?
            {
                update!(stop {
                    location_id: input.destination_location_id,
                    address: address,
                })
                .await?;
            } else {
                create!(RouteStop {
                    trip_id: trip.id,
                    kind: StopKind::End,
                    sequence: 1_i16,
                    location_id: input.destination_location_id,
                    address: address,
                })
                .await?;
            }
        }

        Ok(trip)
    })
    .await
}

/// Sửa chuyến BDSC chưa bắt đầu: đổi xe/lái/lịch/loại bảo dưỡng và điểm đầu-cuối.
pub async fn update_bdsc_plan(trip_id: u64, input: UpdateBdscPlan) -> laravel::Result<Trip> {
    validate_id(trip_id, "Trip")?;
    if let Some(vehicle_id) = input.vehicle_id {
        validate_id(vehicle_id, "Vehicle")?;
    }
    if let Some(driver_id) = input.driver_id {
        validate_id(driver_id, "Driver")?;
    }
    if let Some(location_id) = input.start_location_id {
        validate_id(location_id, "Location")?;
    }
    if let Some(location_id) = input.destination_location_id {
        validate_id(location_id, "Location")?;
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.kind != TripKind::Maintenance {
            return Err(laravel::Error::msg("trip is not a maintenance trip"));
        }
        if trip.status != TripStatus::Pending {
            return Err(MaintenanceError::TripAlreadyStarted.into());
        }

        let next_vehicle_id = input.vehicle_id.unwrap_or(trip.vehicle_id);
        if let Some(vehicle_id) = input.vehicle_id {
            let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
            if !vehicle.is_active || vehicle.deleted_at.is_some() {
                return Err(laravel::Error::msg("vehicle is inactive or deleted"));
            }
        }
        if let Some(driver_id) = input.driver_id {
            ensure_active_driver(driver_id).await?;
        }

        let next_types = match &input.maintenance_types {
            Some(types) if !types.is_empty() => types.clone(),
            _ => trip
                .maintenance_types
                .as_ref()
                .map(|json| json.0.clone())
                .unwrap_or_default(),
        };
        let next_note = match &input.note {
            Some(note) => non_blank(Some(note)),
            None => trip.note.clone(),
        };
        let next_planned_at = match input.planned_at {
            Some(timestamp) => Some(timestamp),
            None => match input.planned_date {
                Some(date) => Some(date.at(8, 0, 0, 0).in_tz(VIETNAM_TZ)?.timestamp()),
                None => trip.planned_at,
            },
        };

        update!(trip {
            vehicle_id: next_vehicle_id,
            driver_id: input.driver_id.or(trip.driver_id),
            maintenance_types: next_types,
            planned_at: next_planned_at,
            note: next_note,
        })
        .await?;

        if let Some(job_id) = trip.maintenance_job_id {
            let mut job = VehicleMaintenanceJob::query()
                .lock_for_update()
                .find_or_fail(job_id)
                .await?;
            let next_garage = match &input.garage {
                Some(garage) => non_blank(Some(garage)),
                None => job.garage.clone(),
            };
            let next_title = match &input.title {
                Some(title) => non_blank(Some(title)).unwrap_or_else(|| job.title.clone()),
                None => job.title.clone(),
            };
            let next_notes = match &input.note {
                Some(note) => non_blank(Some(note)),
                None => job.notes.clone(),
            };
            update!(job {
                vehicle_id: next_vehicle_id,
                planned_date: input.planned_date.unwrap_or(job.planned_date),
                garage: next_garage,
                title: next_title,
                notes: next_notes,
            })
            .await?;
        }

        if input.start_location_id.is_some() || non_blank(input.start_address.as_deref()).is_some() {
            upsert_trip_stop(
                trip_id,
                StopKind::Start,
                input.start_location_id,
                input.start_address.as_deref(),
            )
            .await?;
        }
        if input.destination_location_id.is_some() || non_blank(input.destination_address.as_deref()).is_some() {
            upsert_trip_stop(
                trip_id,
                StopKind::End,
                input.destination_location_id,
                input.destination_address.as_deref(),
            )
            .await?;
        }

        Trip::find_or_fail(trip_id).await
    })
    .await
}

/// Đồng bộ trạng thái phiếu bảo dưỡng và trạng thái xe theo bước hiện tại của chuyến bảo dưỡng.
pub async fn sync_from_trip_status(trip: &Trip) -> laravel::Result<()> {
    if trip.kind != TripKind::Maintenance {
        return Ok(());
    }

    let Some(job_id) = trip.maintenance_job_id else {
        return Ok(());
    };

    db::transaction(async |_| {
        let mut job = VehicleMaintenanceJob::query()
            .lock_for_update()
            .find_or_fail(job_id)
            .await?;
        let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(job.vehicle_id).await?;

        match trip.status {
            TripStatus::Started => {
                if job.status == MaintenanceStatus::Pending {
                    update!(job {
                        status: MaintenanceStatus::InProgress,
                    })
                    .await?;
                }
                if vehicle.availability != VehicleAvailability::Maintenance {
                    update!(vehicle {
                        availability: VehicleAvailability::Maintenance,
                    })
                    .await?;
                }
            }
            TripStatus::Pending => {
                if job.status == MaintenanceStatus::InProgress {
                    update!(job {
                        status: MaintenanceStatus::Pending,
                    })
                    .await?;
                }
                if vehicle.availability == VehicleAvailability::Maintenance {
                    update!(vehicle {
                        availability: VehicleAvailability::Available,
                    })
                    .await?;
                }
            }
            TripStatus::Cancelled => {
                if matches!(job.status, MaintenanceStatus::Pending | MaintenanceStatus::InProgress) {
                    update!(job {
                        status: MaintenanceStatus::Cancelled,
                    })
                    .await?;
                    if vehicle.availability == VehicleAvailability::Maintenance {
                        update!(vehicle {
                            availability: VehicleAvailability::Available,
                        })
                        .await?;
                    }
                }
            }
            TripStatus::Delivering | TripStatus::Delivered | TripStatus::Handover | TripStatus::Completed => {}
        }

        Ok(())
    })
    .await
}

/// Hoàn thành phiếu bảo dưỡng, ghi chi phí thực tế / km / ngày hẹn kế tiếp và đưa xe về sẵn sàng.
pub async fn complete_job(job_id: u64, input: CompleteMaintenanceJob) -> laravel::Result<VehicleMaintenanceJob> {
    complete_job_detailed(
        job_id,
        CompleteMaintenanceJobDetails {
            actual_cost: input.actual_cost,
            km_at_service: input.km_at_service,
            next_service_date: input.next_service_date,
            notes: input.notes,
            garage: None,
            technician: None,
            completed_at: None,
        },
    )
    .await
}

/// Hoàn thành phiếu bảo dưỡng với đủ 6 thông số thực tế trong modal hoàn thành.
pub async fn complete_job_detailed(
    job_id: u64,
    input: CompleteMaintenanceJobDetails,
) -> laravel::Result<VehicleMaintenanceJob> {
    validate_id(job_id, "VehicleMaintenanceJob")?;

    db::transaction_with_attempts(3, async move |_| {
        let mut job = VehicleMaintenanceJob::query()
            .lock_for_update()
            .find_or_fail(job_id)
            .await?;
        let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(job.vehicle_id).await?;

        if job.deleted_at.is_some() || !matches!(job.status, MaintenanceStatus::Pending | MaintenanceStatus::InProgress)
        {
            return Err(MaintenanceError::AlreadyClosed.into());
        }

        let next_notes = if input.notes.is_some() {
            input.notes.clone()
        } else {
            job.notes.clone()
        };
        let next_garage = input
            .garage
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| job.garage.clone());
        let next_technician = input
            .technician
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| job.technician.clone());

        update!(job {
            actual_cost: input.actual_cost.clone(),
            km_at_service: input.km_at_service.clone(),
            next_service_date: input.next_service_date,
            notes: next_notes,
            garage: next_garage,
            technician: next_technician,
            status: MaintenanceStatus::Completed,
            completed_at: input.completed_at.unwrap_or_else(|| laravel::now().timestamp()),
        })
        .await?;

        update!(vehicle {
            availability: VehicleAvailability::Available,
        })
        .await?;

        Ok(job)
    })
    .await
}

async fn upsert_trip_stop(
    trip_id: u64,
    kind: StopKind,
    location_id: Option<u64>,
    address: Option<&str>,
) -> laravel::Result<()> {
    let address = resolve_stop_address(location_id, address).await?;
    if let Some(mut stop) = RouteStop::query()
        .filter(RouteStop::trip_id.eq(trip_id) & RouteStop::kind.eq(kind))
        .first()
        .await?
    {
        update!(stop {
            location_id: location_id,
            address: address,
        })
        .await?;
    } else {
        create!(RouteStop {
            trip_id: trip_id,
            kind: kind,
            sequence: 1_i16,
            location_id: location_id,
            address: address,
        })
        .await?;
    }
    Ok(())
}

async fn ensure_active_driver(driver_id: u64) -> laravel::Result<()> {
    let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
    if !driver.user.is_active {
        return Err(laravel::Error::msg("driver user account is inactive"));
    }

    Ok(())
}

async fn resolve_stop_address(
    location_id: Option<u64>,
    explicit_address: Option<&str>,
) -> laravel::Result<Option<String>> {
    if let Some(address) = non_blank(explicit_address) {
        return Ok(Some(address));
    }

    match location_id {
        Some(id) => {
            let location = Location::find_or_fail(id).await?;
            Ok(location.address)
        }
        None => Ok(None),
    }
}

fn planned_timestamp_for_date(date: Date) -> laravel::Result<Timestamp> {
    Ok(date.at(8, 0, 0, 0).in_tz(VIETNAM_TZ)?.timestamp())
}

fn map_job_type_to_trip_type(job_type: MaintenanceJobType) -> MaintenanceType {
    match job_type {
        MaintenanceJobType::PeriodicMaintenance | MaintenanceJobType::Registration | MaintenanceJobType::Insurance => {
            MaintenanceType::Maintenance
        }
        MaintenanceJobType::Repair => MaintenanceType::Repair,
        MaintenanceJobType::Inspection => MaintenanceType::Inspection,
    }
}

fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}

fn validate_id(id: u64, model: &'static str) -> laravel::Result<()> {
    if i64::try_from(id).is_err() {
        return Err(ModelNotFound {
            model,
            key: Some(id.to_string()),
        }
        .into());
    }

    Ok(())
}
