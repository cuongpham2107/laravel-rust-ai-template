use std::collections::HashSet;
use std::io::{Cursor, Write};

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, Relation, create, update};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan};

use crate::actions::maintenance;
use crate::jobs::charges::CalculateTripCharge;
use crate::models::{
    CheckpointType, Driver, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripLeg, TripPhoto, TripStatus,
    User, Vehicle, VehicleAvailability, VehicleOwnership,
};
use crate::services::notifications::{self, NewNotification};
use crate::support::km::{self, Crew, Handover, Mark, ShiftDriver, TripRun};

/// Lỗi khi gán lại tài xế hoặc xe cho chuyến.
#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum ReassignError {
    #[error("Tài xế mới không tồn tại hoặc đã bị khóa.")]
    #[status(422)]
    DriverUnavailable,

    #[error("Chuyến đã được gán cho tài xế khác.")]
    #[status(409)]
    DriverChanged,

    #[error("Chuyến đã kết thúc, không thể đổi tài xế hoặc xe.")]
    #[status(409)]
    TripClosed,

    #[error("Xe không sẵn sàng hoặc không còn hoạt động.")]
    #[status(422)]
    VehicleUnavailable,

    #[error("Xe công ty phải chọn lái xe.")]
    #[status(422)]
    DriverRequired,
}

/// Đầu vào gán lại lái xe trên chuyến, kèm tùy chọn tạo chuyến không hàng quay đầu cho xe cũ.
pub struct ReassignDriverInput {
    pub trip_id: u64,
    pub new_driver_id: u64,
    pub handover_km: Option<laravel::numeric::Decimal>,
    pub reason: String,
    pub create_return_trip: bool,
    pub return_vehicle_id: Option<u64>,
    pub start_location_id: Option<u64>,
    pub end_location_id: Option<u64>,
}

/// Đầu vào đảo lái chuyến đang chạy kèm mốc km bàn giao.
pub struct DriverSwapInput {
    pub trip_id: u64,
    pub from_driver_id: Option<u64>,
    pub to_driver_id: u64,
    pub handover_km: Decimal,
    pub reason: String,
    pub note: Option<String>,
}

/// Đổi lái xe phụ trách chuyến (có khóa chuyến) và tùy chọn tạo đồng thời chuyến rỗng quay đầu.
pub async fn reassign_driver(input: ReassignDriverInput, actor: &User) -> laravel::Result<Trip> {
    reassign_driver_inner(input, None, actor).await
}

/// Đảo lái chuyến đang chạy, từ chối với `409` nếu chuyến đã đổi tài xế so với lúc mở modal.
pub async fn driver_swap(input: DriverSwapInput, actor: &User) -> laravel::Result<Trip> {
    reassign_driver_inner(
        ReassignDriverInput {
            trip_id: input.trip_id,
            new_driver_id: input.to_driver_id,
            handover_km: Some(input.handover_km),
            reason: input.reason,
            create_return_trip: false,
            return_vehicle_id: None,
            start_location_id: None,
            end_location_id: None,
        },
        input.from_driver_id,
        actor,
    )
    .await
}

async fn reassign_driver_inner(
    input: ReassignDriverInput,
    expected_driver_id: Option<u64>,
    actor: &User,
) -> laravel::Result<Trip> {
    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;
        if matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled) {
            return Err(ReassignError::TripClosed.into());
        }
        if expected_driver_id.is_some() && trip.driver_id != expected_driver_id {
            return Err(ReassignError::DriverChanged.into());
        }

        let new_driver = Driver::query()
            .with(Driver::user)
            .find_or_fail(input.new_driver_id)
            .await?;
        if !new_driver.user.is_active {
            return Err(ReassignError::DriverUnavailable.into());
        }
        if trip.driver_id == Some(new_driver.id) {
            return Err(ReassignError::DriverChanged.into());
        }

        let previous_driver_id = trip.driver_id;
        if let Some(handover_km) = input.handover_km.clone() {
            create!(TripCheckpoint {
                trip_id: trip.id,
                checkpoint_type: CheckpointType::DriverSwap,
                occurred_at: laravel::now().timestamp(),
                km_reading: Some(handover_km),
                driver_id: previous_driver_id,
                vehicle_id: Some(trip.vehicle_id),
            })
            .await?;
        }

        update!(trip {
            driver_id: Some(new_driver.id),
        })
        .await?;

        if input.create_return_trip {
            let return_vehicle_id = input.return_vehicle_id.unwrap_or(trip.vehicle_id);
            let return_vehicle = Vehicle::find_or_fail(return_vehicle_id).await?;
            if !return_vehicle.is_active
                || return_vehicle.deleted_at.is_some()
                || return_vehicle.availability != VehicleAvailability::Available
            {
                return Err(ReassignError::VehicleUnavailable.into());
            }
            let return_trip = create!(Trip {
                kind: TripKind::Empty,
                status: TripStatus::Pending,
                vehicle_id: return_vehicle.id,
                driver_id: previous_driver_id,
                external_driver_name: return_vehicle.external_driver_name.clone(),
                note: Some(format!("Chuyến không hàng quay đầu: {}", input.reason)),
                created_by: Some(actor.id),
            })
            .await?;

            if let Some(location_id) = input.start_location_id {
                create!(RouteStop {
                    trip_id: return_trip.id,
                    kind: StopKind::Start,
                    sequence: 1_i16,
                    location_id: Some(location_id),
                })
                .await?;
            }
            if let Some(location_id) = input.end_location_id {
                create!(RouteStop {
                    trip_id: return_trip.id,
                    kind: StopKind::End,
                    sequence: 1_i16,
                    location_id: Some(location_id),
                })
                .await?;
            }
        }

        Ok(trip)
    })
    .await
}

/// Đổi cả xe và lái xe cho chuyến chưa kết thúc khi phương tiện mới đang rảnh.
pub async fn reassign_transport(
    trip_id: u64,
    vehicle_id: u64,
    driver_id: Option<u64>,
    _actor: &User,
) -> laravel::Result<Trip> {
    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled) {
            return Err(ReassignError::TripClosed.into());
        }

        let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() || vehicle.availability != VehicleAvailability::Available
        {
            return Err(ReassignError::VehicleUnavailable.into());
        }

        let external_driver_name = match driver_id {
            Some(driver_id) => {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(ReassignError::DriverUnavailable.into());
                }
                None
            }
            None => {
                if vehicle.ownership == VehicleOwnership::Company {
                    return Err(ReassignError::DriverRequired.into());
                }
                vehicle.external_driver_name.clone()
            }
        };

        update!(trip {
            vehicle_id: vehicle.id,
            driver_id,
            external_driver_name,
        })
        .await?;

        Ok(trip)
    })
    .await
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum TripStatusError {
    #[error("Không thể chuyển chuyến từ trạng thái {from:?} sang {to:?}.")]
    #[status(409)]
    NotAllowed { from: TripStatus, to: TripStatus },

    #[error("Lái xe hoặc xe đang chạy chuyến khác.")]
    #[status(409)]
    AlreadyRunning,
}

/// Hàm duy nhất ghi `trips.status` sau khi chuyến đã tạo.
pub async fn change_status(trip_id: u64, to: TripStatus, at: Timestamp) -> laravel::Result<Trip> {
    Box::pin(change_status_inner(trip_id, to, at)).await
}

async fn change_status_inner(trip_id: u64, to: TripStatus, at: Timestamp) -> laravel::Result<Trip> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let from = trip.status;
        let needs_sent_at = trip.sent_at.is_none();
        let was_first_delivery = trip.delivered_at.is_none();

        if !from.can_become(to, trip.kind) {
            return Err(TripStatusError::NotAllowed { from, to }.into());
        }

        let mut save = trip.update().status(to);
        match to {
            TripStatus::Started if from == TripStatus::Pending => {
                save = save.started_at(at);
                if needs_sent_at {
                    save = save.sent_at(at);
                }
            }
            TripStatus::Delivering if from == TripStatus::Delivered => {
                save = save.delivered_at(None::<Timestamp>);
            }
            TripStatus::Delivered => {
                save = save.delivered_at(at);
            }
            TripStatus::Completed => {
                save = save.completed_at(at);
            }
            TripStatus::Cancelled => {
                save = save.cancelled_at(at);
            }
            TripStatus::Pending => {
                save = save.started_at(None::<Timestamp>);
            }
            TripStatus::Started | TripStatus::Delivering | TripStatus::Handover => {}
        }

        if let Err(error) = save.await {
            if is_running_conflict(&error) {
                return Err(TripStatusError::AlreadyRunning.into());
            }
            return Err(error);
        }

        if trip.kind == TripKind::Maintenance && trip.maintenance_job_id.is_some() {
            Box::pin(maintenance::sync_from_trip_status(&trip)).await?;
        }

        if to == TripStatus::Delivered && was_first_delivery && trip.kind == TripKind::Cargo {
            CalculateTripCharge { trip_id }.dispatch().await?;
        }

        if matches!(to, TripStatus::Delivered | TripStatus::Handover) {
            Box::pin(notify_trip_status_change(&trip, to, at)).await?;
        }

        Ok(trip)
    })
    .await
}

/// Các trường điều phối có thể sửa trực tiếp trên chuyến ở bảng Kiểm soát.
pub struct DispatchTripFields {
    pub note: Option<String>,
    pub planned_at: Option<Timestamp>,
    pub driver_id: Option<u64>,
    pub vehicle_id: Option<u64>,
    pub external_driver_name: Option<String>,
}

/// Sửa thông tin chuyến và mốc kế hoạch, từ chối `409` nếu xung đột chuyến đang chạy.
pub async fn update_dispatch_trip(trip_id: u64, fields: DispatchTripFields) -> laravel::Result<Trip> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let next_driver_id = fields.driver_id.or(trip.driver_id);
        if let Some(driver_id) = fields.driver_id {
            let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
            if !driver.user.is_active {
                return Err(laravel::abort_with(422, "Tài khoản lái xe đã bị khóa."));
            }
        }
        let next_vehicle_id = fields.vehicle_id.unwrap_or(trip.vehicle_id);
        if let Some(vehicle_id) = fields.vehicle_id {
            let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
            if !vehicle.is_active || vehicle.deleted_at.is_some() {
                return Err(laravel::abort_with(422, "Xe không còn hoạt động."));
            }
        }

        update!(trip {
            note: fields.note.or(trip.note.clone()),
            planned_at: fields.planned_at.or(trip.planned_at),
            driver_id: next_driver_id,
            vehicle_id: next_vehicle_id,
            external_driver_name: fields.external_driver_name.or(trip.external_driver_name.clone()),
        })
        .await
        .map_err(|error| {
            if is_running_conflict(&error) {
                TripStatusError::AlreadyRunning.into()
            } else {
                error
            }
        })?;

        Trip::find_or_fail(trip_id).await
    })
    .await
}

async fn notify_trip_status_change(trip: &Trip, to: TripStatus, at: Timestamp) -> laravel::Result<()> {
    let driver_user_id = match trip.driver_id {
        Some(driver_id) => Driver::find(driver_id).await?.map(|driver| driver.user_id),
        None => None,
    };

    let mut recipients = HashSet::new();
    if let Some(user_id) = driver_user_id {
        recipients.insert(user_id);
    }
    if let Some(dispatcher_id) = trip.created_by {
        recipients.insert(dispatcher_id);
    }
    if recipients.is_empty() {
        return Ok(());
    }

    let order_code = match trip.order_id {
        Some(order_id) => Order::find(order_id).await?.map(|order| order.order_code),
        None => None,
    };
    let reference = order_code.as_deref().unwrap_or(&trip.trip_code);

    let (kind, title, body, dedupe_prefix) = match to {
        TripStatus::Delivered => (
            "trip_delivered",
            "Chuyến đã giao xong",
            format!("Chuyến {reference} đã giao hàng xong"),
            format!("trip_delivered:{}", trip.id),
        ),
        TripStatus::Handover => (
            "trip_handover",
            "Yêu cầu bàn giao chuyến",
            format!("Chuyến {reference} đang chờ bàn giao lái xe"),
            format!("trip_handover:{}:{}", trip.id, at.as_second()),
        ),
        _ => return Ok(()),
    };

    for user_id in recipients {
        notifications::notify(NewNotification {
            user_id,
            kind: kind.to_owned(),
            title: title.to_owned(),
            body: body.clone(),
            data: serde_json::json!({
                "trip_id": trip.id,
                "trip_code": trip.trip_code,
                "order_id": trip.order_id,
                "order_code": order_code,
                "status": to,
            }),
            dedupe_key: format!("{dedupe_prefix}:{user_id}"),
        })
        .await?;
    }

    Ok(())
}

/// Tính bước đích của chuyến từ loại chuyến, số điểm lấy, số điểm trả và toàn bộ mốc đã ghi.
#[must_use]
pub fn derive_status(
    kind: TripKind,
    pickup_stops: usize,
    delivery_stops: usize,
    marks: &[TripCheckpoint],
) -> TripStatus {
    if kind != TripKind::Cargo {
        return TripStatus::Started;
    }

    let completed_stops: HashSet<u64> = marks
        .iter()
        .filter(|mark| mark.checkpoint_type == CheckpointType::Completed)
        .filter_map(|mark| mark.stop_id)
        .collect();
    if delivery_stops > 0 && completed_stops.len() >= delivery_stops {
        return TripStatus::Delivered;
    }

    let left_pickup_stops: HashSet<u64> = marks
        .iter()
        .filter(|mark| mark.checkpoint_type == CheckpointType::LeftPickup)
        .filter_map(|mark| mark.stop_id)
        .collect();
    if pickup_stops > 0 && left_pickup_stops.len() >= pickup_stops {
        return TripStatus::Delivering;
    }

    TripStatus::Started
}

/// Tải mốc và các lần bàn giao của chuyến, gọi `support::km::trip_legs` và lưu lại `start_km`,
/// `end_km`, `loaded_km` cho từng chặng.
pub async fn sync_legs(trip_id: u64) -> laravel::Result<Vec<TripLeg>> {
    let trip = Trip::query().find_or_fail(trip_id).await?;
    let mut legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip_id))
        .order_by(TripLeg::sequence.asc())
        .lock_for_update()
        .get()
        .await?;
    if legs.is_empty() {
        return Ok(legs);
    }

    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;

    let delivery_stops = if trip.kind == TripKind::Cargo {
        let order_id = trip
            .order_id
            .ok_or_else(|| laravel::Error::msg("cargo trip is missing order_id"))?;
        usize::try_from(
            RouteStop::query()
                .filter(RouteStop::order_id.eq(order_id))
                .filter(RouteStop::kind.eq(StopKind::Delivery))
                .count()
                .await?,
        )
        .unwrap_or(0)
    } else {
        0
    };

    let marks: Vec<Mark> = checkpoints
        .iter()
        .map(|checkpoint| Mark {
            kind: checkpoint.checkpoint_type,
            at: checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at),
            km: checkpoint.km_reading.clone(),
        })
        .collect();

    let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
    let crew = if vehicle.ownership == VehicleOwnership::Rent {
        Crew::HiredVehicle
    } else {
        let first = shift_driver(&legs[0]).ok_or_else(|| laravel::Error::msg("the first leg is missing a driver"))?;
        let swaps: Vec<&TripCheckpoint> = checkpoints
            .iter()
            .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::DriverSwap)
            .collect();
        let handovers = swaps
            .iter()
            .enumerate()
            .map(|(index, swap)| Handover {
                at: swap.adjusted_at.unwrap_or(swap.occurred_at),
                km: swap.km_reading.clone(),
                to: legs.get(index + 1).and_then(shift_driver),
            })
            .collect();

        Crew::CompanyVehicle { first, handovers }
    };

    let computed_legs = km::trip_legs(&TripRun {
        kind: trip.kind,
        delivery_stops,
        marks,
        crew,
    })?;

    for (leg, computed) in legs.iter_mut().zip(computed_legs.iter()) {
        update!(leg {
            start_km: computed.start_km.clone(),
            end_km: computed.end_km.clone(),
            loaded_km: computed.loaded_km.clone(),
        })
        .await?;
    }

    Ok(legs)
}

/// Signed public tracking URL valid for three days.
pub fn public_tracking_url(trip_id: u64) -> laravel::Result<String> {
    laravel::url::temporary_signed_route(crate::http::handlers::tracking::show, 72.hours(), trip_id)
}

/// Photos of a trip, ordered by checkpoint and photo id.
pub async fn trip_photos(trip_id: u64) -> laravel::Result<Vec<TripPhoto>> {
    let checkpoint_ids = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .pluck(TripCheckpoint::id)
        .await?;
    if checkpoint_ids.is_empty() {
        return Ok(Vec::new());
    }

    TripPhoto::query()
        .filter(TripPhoto::trip_checkpoint_id.is_in(checkpoint_ids))
        .order_by(TripPhoto::id.asc())
        .get()
        .await
}

/// Builds a zip archive containing every photo file of a trip.
pub async fn trip_photos_zip(trip_id: u64) -> laravel::Result<Vec<u8>> {
    let photos = trip_photos(trip_id).await?;
    if photos.is_empty() {
        return Err(laravel::abort(404));
    }

    let disk = laravel::storage::default_disk();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (index, photo) in photos.iter().enumerate() {
        let data = match &disk {
            Ok(disk) => disk
                .get(&photo.photo_path)
                .await
                .map(|bytes| bytes.to_vec())
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        };
        let name = photo
            .photo_path
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("photo");
        writer
            .start_file(format!("{}-{name}", index + 1), options)
            .map_err(|error| laravel::Error::msg(format!("cannot start zip entry: {error}")))?;
        writer
            .write_all(&data)
            .map_err(|error| laravel::Error::msg(format!("cannot write zip entry: {error}")))?;
    }
    let cursor = writer
        .finish()
        .map_err(|error| laravel::Error::msg(format!("cannot finish zip archive: {error}")))?;

    Ok(cursor.into_inner())
}

/// Định dạng chuỗi thông tin xe và lái xe của chuyến để điều phối copy nhanh.
pub async fn format_transport_info(trip_id: u64) -> laravel::Result<String> {
    let trip = Trip::query()
        .with((Trip::vehicle, Trip::driver.with(Driver::user)))
        .find_or_fail(trip_id)
        .await?;

    let plate = trip.vehicle.plate_number.clone();
    let load_capacity = trip
        .vehicle
        .load_capacity
        .as_ref()
        .map_or_else(|| "—".to_owned(), |date| date.to_string());
    let registration = trip
        .vehicle
        .registration_number
        .clone()
        .unwrap_or_else(|| "—".to_owned());

    let driver = match trip.driver.as_ref() {
        Some(driver) => {
            let name = driver.user.name.clone();
            let phone = driver.user.phone.clone().unwrap_or_else(|| "—".to_owned());
            let employee_code = driver.user.employee_code.clone().unwrap_or_else(|| "—".to_owned());
            let birth = driver
                .date_of_birth
                .map_or_else(|| "—".to_owned(), |date| date.to_string());
            let address = driver.address.clone().unwrap_or_else(|| "—".to_owned());
            format!(
                "Họ tên lái xe: {name}\nSĐT: {phone}\nMã nhân viên: {employee_code}\nSinh ngày: {birth}\nNơi thường trú: {address}"
            )
        }
        None => format!(
            "Họ tên lái xe: {}\nSĐT: —\nMã nhân viên: —\nSinh ngày: —\nNơi thường trú: —",
            trip.external_driver_name.clone().unwrap_or_else(|| "—".to_owned())
        ),
    };

    Ok(format!(
        "Biển số xe: {plate}\nTải trọng: {load_capacity} tấn\nSố đăng ký: {registration}\n{driver}"
    ))
}

fn shift_driver(leg: &TripLeg) -> Option<ShiftDriver> {
    leg.driver_id.map(|driver_id| ShiftDriver {
        driver_id,
        shift_id: leg.shift_id,
    })
}

fn is_running_conflict(error: &laravel::Error) -> bool {
    let Some(constraint) = error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
    else {
        return false;
    };

    matches!(
        constraint,
        "trips_one_running_driver_unique" | "trips_one_running_vehicle_unique"
    )
}
