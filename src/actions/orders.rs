use std::collections::{HashMap, HashSet};

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::actions::trips;
use crate::models::{
    CargoType, Driver, Location, Order, OrderType, RouteStop, StopKind, Trip, TripKind, TripStatus, User, Vehicle,
    VehicleAvailability, VehicleOwnership,
};
use crate::services::activity_log::{self, ActivityEntry};
use crate::services::notifications::{self, NewNotification};

/// Một điểm người dùng nhập; phải có ít nhất một trong hai (`location_id` hoặc `address`).
pub struct NewStop {
    pub location_id: Option<u64>,
    pub address: Option<String>,
}

/// Thông tin một đơn mới, điểm lấy và điểm trả theo đúng thứ tự đi.
pub struct NewOrder {
    pub order_type: OrderType,
    pub area_id: u64,
    pub customer_id: u64,
    pub planned_loading_at: Timestamp,
    pub cargo_name: Option<String>,
    pub cargo_type: CargoType,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub is_return_load: bool,
    pub rate_type: Option<String>,
    pub pallet_count: Option<i32>,
    pub notes: Option<String>,
    pub pickups: Vec<NewStop>,
    pub deliveries: Vec<NewStop>,
}

/// Xe, lái xe, và thông tin bổ sung nếu đơn còn thiếu.
pub struct Assignment {
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub chargeable_weight: Option<Decimal>,
    pub pickup: Option<NewStop>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum DispatchError {
    #[error("Đơn đã bị hủy.")]
    #[status(409)]
    OrderCancelled,

    #[error("Đơn đã được gán xe.")]
    #[status(409)]
    AlreadyAssigned,

    #[error("Đơn chưa được gán xe.")]
    #[status(409)]
    NotAssigned,

    #[error("Đơn đã gửi lệnh.")]
    #[status(409)]
    AlreadySent,

    #[error("Chuyến đã bắt đầu.")]
    #[status(409)]
    AlreadyStarted,

    #[error("Đơn phải có ít nhất một điểm lấy.")]
    #[status(422)]
    MissingPickup,

    #[error("Mỗi điểm phải có địa điểm hoặc địa chỉ.")]
    #[status(422)]
    StopWithoutPlace,

    #[error("Đơn hàng ngoài phải có trọng tải tính cước.")]
    #[status(422)]
    MissingChargeableWeight,

    #[error("Trọng tải tính cước không hợp lệ.")]
    #[status(422)]
    InvalidChargeableWeight,

    #[error("Xe không sẵn sàng hoặc không còn hoạt động.")]
    #[status(422)]
    VehicleUnavailable,

    #[error("Xe công ty phải chọn lái xe.")]
    #[status(422)]
    DriverRequired,

    #[error("Tài khoản lái xe đã bị khóa.")]
    #[status(422)]
    DriverInactive,

    #[error("Mã tham chiếu không hợp lệ.")]
    #[status(422)]
    InvalidReference,

    #[error("Trường nhập vượt quá 255 ký tự.")]
    #[status(422)]
    FieldTooLong,

    #[error("Tổng trọng lượng không hợp lệ.")]
    #[status(422)]
    InvalidTotalWeight,

    #[error("Chuyến đã hoàn thành hoặc đã hủy, không thể sửa đơn.")]
    #[status(409)]
    TripClosed,

    #[error("Số lượng đơn cần tạo phải từ 1 đến 50.")]
    #[status(422)]
    InvalidBulkCount,

    #[error("Đơn hàng chưa đủ điểm lấy và điểm giao để tạo quay đầu.")]
    #[status(422)]
    CannotCreateReturn,
}

/// Đầu vào tạo nhanh nhiều đơn hàng cùng tuyến trong một giao dịch nguyên tử.
pub struct CreateBulkOrders {
    pub count: u8,
    pub base: NewOrder,
}

/// Báo cáo kết quả xử lý hàng loạt trên nhiều bản ghi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkActionReport {
    pub succeeded: Vec<u64>,
    pub failed: Vec<(u64, String)>,
}

/// Lưu đơn nháp cùng lộ trình.
pub async fn create(order: NewOrder, creator: &User) -> laravel::Result<Order> {
    validate_new_order(&order)?;

    db::transaction(async |_| {
        let locations = load_stop_locations([&order.pickups, &order.deliveries]).await?;
        insert_order(&order, creator, &locations).await
    })
    .await
}

/// Tạo nguyên tử `count` (1..=50) đơn hàng liên tiếp cùng thông tin tuyến đường.
pub async fn create_bulk(input: CreateBulkOrders, actor: &User) -> laravel::Result<Vec<Order>> {
    if input.count == 0 || input.count > 50 {
        return Err(DispatchError::InvalidBulkCount.into());
    }
    validate_new_order(&input.base)?;

    db::transaction(async |_| {
        let locations = load_stop_locations([&input.base.pickups, &input.base.deliveries]).await?;
        let mut created = Vec::with_capacity(usize::from(input.count));
        for _ in 0..input.count {
            created.push(insert_order(&input.base, actor, &locations).await?);
        }
        Ok(created)
    })
    .await
}

/// Tạo đơn hàng quay đầu đảo ngược điểm lấy/điểm giao từ một đơn hàng hiện có.
pub async fn create_return_from(source_order_id: u64, actor: &User) -> laravel::Result<Order> {
    validate_order_id(source_order_id)?;

    db::transaction(async |_| {
        let source = Order::query()
            .lock_for_update()
            .with(Order::stops)
            .find_or_fail(source_order_id)
            .await?;
        if source.cancelled_at.is_some() {
            return Err(DispatchError::OrderCancelled.into());
        }

        let has_pickup = source.stops.iter().any(|stop| stop.kind == StopKind::Pickup);
        let has_delivery = source.stops.iter().any(|stop| stop.kind == StopKind::Delivery);
        if !has_pickup || !has_delivery {
            return Err(DispatchError::CannotCreateReturn.into());
        }

        let created = create!(Order {
            order_type: source.order_type,
            area_id: source.area_id,
            customer_id: source.customer_id,
            cargo_name: Some(format!("Quay đầu: {}", source.cargo_name.clone().unwrap_or_default())),
            cargo_type: source.cargo_type,
            total_packages: source.total_packages,
            total_weight: source.total_weight.clone(),
            chargeable_weight: source.chargeable_weight.clone(),
            planned_loading_at: source.planned_loading_at,
            is_return_load: true,
            rate_type: source.rate_type.clone(),
            bill_number: source.bill_number.clone(),
            pallet_count: source.pallet_count,
            notes: Some(format!("Chuyến quay đầu từ {}", source.order_code)),
            created_by: actor.id,
        })
        .await?;

        let mut deliveries = source
            .stops
            .iter()
            .filter(|stop| stop.kind == StopKind::Delivery)
            .collect::<Vec<_>>();
        deliveries.sort_by_key(|stop| (stop.sequence, stop.id));
        for (index, stop) in deliveries.iter().enumerate() {
            create!(RouteStop {
                order_id: created.id,
                kind: StopKind::Pickup,
                sequence: i16::try_from(index + 1).unwrap_or(i16::MAX),
                location_id: stop.location_id,
                address: stop.address.clone(),
            })
            .await?;
        }

        let mut pickups = source
            .stops
            .iter()
            .filter(|stop| stop.kind == StopKind::Pickup)
            .collect::<Vec<_>>();
        pickups.sort_by_key(|stop| (stop.sequence, stop.id));
        for (index, stop) in pickups.iter().enumerate() {
            create!(RouteStop {
                order_id: created.id,
                kind: StopKind::Delivery,
                sequence: i16::try_from(index + 1).unwrap_or(i16::MAX),
                location_id: stop.location_id,
                address: stop.address.clone(),
            })
            .await?;
        }

        Order::query()
            .with((Order::trip, Order::stops))
            .find_or_fail(created.id)
            .await
    })
    .await
}

/// Gửi lệnh cho từng đơn trong danh sách và trả về tổng kết thành công kèm lỗi từng đơn.
pub async fn bulk_send(order_ids: &[u64], actor: &User) -> laravel::Result<BulkActionReport> {
    let _ = actor;
    let mut report = BulkActionReport {
        succeeded: Vec::new(),
        failed: Vec::new(),
    };
    for &order_id in order_ids {
        match send(order_id).await {
            Ok(_) => report.succeeded.push(order_id),
            Err(error) => report.failed.push((order_id, error.to_string())),
        }
    }
    Ok(report)
}

/// Định dạng chuỗi thông tin xe, lái xe và hành trình để điều phối copy nhanh.
pub async fn format_transport_info(order_id: u64) -> laravel::Result<String> {
    validate_order_id(order_id)?;
    let order = Order::query().with(Order::trip).find_or_fail(order_id).await?;
    let Some(trip_id) = order.trip.as_ref().map(|trip| trip.id) else {
        return Err(DispatchError::NotAssigned.into());
    };
    trips::format_transport_info(trip_id).await
}

async fn insert_order(order: &NewOrder, creator: &User, locations: &HashMap<u64, Location>) -> laravel::Result<Order> {
    let created = create!(Order {
        order_type: order.order_type,
        area_id: order.area_id,
        customer_id: order.customer_id,
        planned_loading_at: order.planned_loading_at,
        cargo_name: order.cargo_name.clone(),
        cargo_type: order.cargo_type,
        total_packages: order.total_packages,
        total_weight: order.total_weight.clone(),
        chargeable_weight: order.chargeable_weight.clone(),
        is_return_load: order.is_return_load,
        rate_type: order.rate_type.clone(),
        pallet_count: order.pallet_count,
        notes: order.notes.clone(),
        created_by: creator.id,
    })
    .await?;

    save_stops(created.id, StopKind::Pickup, &order.pickups, locations).await?;
    save_stops(created.id, StopKind::Delivery, &order.deliveries, locations).await?;

    Order::query()
        .with((Order::trip, Order::stops))
        .find_or_fail(created.id)
        .await
}

/// Tạo chuyến chờ chạy, chưa gửi lệnh.
pub async fn assign(order_id: u64, assignment: Assignment, dispatcher: &User) -> laravel::Result<Trip> {
    validate_order_id(order_id)?;
    validate_reference_id(assignment.vehicle_id)?;
    if let Some(driver_id) = assignment.driver_id {
        validate_reference_id(driver_id)?;
    }

    db::transaction(async |_| {
        let mut order = Order::query().lock_for_update().find_or_fail(order_id).await?;

        if order.cancelled_at.is_some() {
            return Err(DispatchError::OrderCancelled.into());
        }
        if order.trip().exists().await? {
            return Err(DispatchError::AlreadyAssigned.into());
        }

        let vehicle = Vehicle::find_or_fail(assignment.vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() || vehicle.availability != VehicleAvailability::Available
        {
            return Err(DispatchError::VehicleUnavailable.into());
        }

        let external_driver_name = match assignment.driver_id {
            Some(driver_id) => {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(DispatchError::DriverInactive.into());
                }
                None
            }
            None => {
                if vehicle.ownership == VehicleOwnership::Company {
                    return Err(DispatchError::DriverRequired.into());
                }
                vehicle.external_driver_name.clone()
            }
        };

        let has_pickup = order
            .stops()
            .filter(RouteStop::kind.eq(StopKind::Pickup))
            .exists()
            .await?;
        if !has_pickup {
            let Some(pickup) = assignment.pickup.as_ref() else {
                return Err(DispatchError::MissingPickup.into());
            };
            if pickup.location_id.is_none() && non_blank(pickup.address.as_deref()).is_none() {
                return Err(DispatchError::StopWithoutPlace.into());
            }

            let address = match pickup.location_id {
                Some(location_id) => {
                    validate_reference_id(location_id)?;
                    let location = Location::find_or_fail(location_id).await?;
                    non_blank(pickup.address.as_deref()).or(location.address)
                }
                None => non_blank(pickup.address.as_deref()),
            };

            create!(RouteStop {
                order_id: order.id,
                kind: StopKind::Pickup,
                sequence: 1_i16,
                location_id: pickup.location_id,
                address: address,
            })
            .await?;
        }

        if order.order_type == OrderType::External && order.chargeable_weight.is_none() {
            let Some(weight) = assignment.chargeable_weight else {
                return Err(DispatchError::MissingChargeableWeight.into());
            };
            if !is_valid_chargeable_weight(&weight) {
                return Err(DispatchError::InvalidChargeableWeight.into());
            }
            update!(order {
                chargeable_weight: weight,
            })
            .await?;
        }

        let created = create!(Trip {
            kind: TripKind::Cargo,
            status: TripStatus::Pending,
            order_id: order.id,
            vehicle_id: vehicle.id,
            driver_id: assignment.driver_id,
            external_driver_name: external_driver_name,
            planned_at: order.planned_loading_at,
            created_by: dispatcher.id,
        })
        .await;

        match created {
            Ok(trip) => {
                Box::pin(activity_log::record(ActivityEntry {
                    actor_id: Some(dispatcher.id),
                    subject_type: "order".to_owned(),
                    subject_id: order.id,
                    event: "assigned".to_owned(),
                    description: format!("Gán xe cho đơn {}", order.order_code),
                    properties: serde_json::json!({
                        "order_code": order.order_code,
                        "trip_id": trip.id,
                        "vehicle_id": vehicle.id,
                        "driver_id": assignment.driver_id,
                    }),
                }))
                .await?;

                Ok(trip)
            }
            Err(error) if is_order_trip_conflict(&error) => Err(DispatchError::AlreadyAssigned.into()),
            Err(error) => Err(error),
        }
    })
    .await
}

/// Ghi giờ gửi lệnh vào chuyến chờ chạy.
pub async fn send(order_id: u64) -> laravel::Result<Trip> {
    validate_order_id(order_id)?;

    db::transaction(async |_| {
        let order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        let mut trip = lock_pending_trip(&order).await?.ok_or(DispatchError::NotAssigned)?;

        if trip.sent_at.is_some() {
            return Err(DispatchError::AlreadySent.into());
        }

        update!(trip {
            sent_at: laravel::now().timestamp(),
        })
        .await?;

        if let Some(driver_id) = trip.driver_id {
            let driver = Driver::find_or_fail(driver_id).await?;
            Box::pin(notifications::notify(NewNotification {
                user_id: driver.user_id,
                kind: "trip_sent".to_owned(),
                title: "Lệnh chuyến mới".to_owned(),
                body: format!("Bạn được gửi lệnh đơn {}", order.order_code),
                data: serde_json::json!({
                    "order_id": order.id,
                    "order_code": order.order_code,
                    "trip_id": trip.id,
                }),
                dedupe_key: format!("trip_sent:{}:{}", trip.id, driver.user_id),
            }))
            .await?;
        }

        Ok(trip)
    })
    .await
}

/// Xóa chuyến chờ chạy để đơn về Nháp.
pub async fn recall(order_id: u64) -> laravel::Result<()> {
    validate_order_id(order_id)?;

    db::transaction(async |_| {
        let order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        let trip = lock_pending_trip(&order).await?.ok_or(DispatchError::NotAssigned)?;
        let driver_user_id = match (trip.sent_at.is_some(), trip.driver_id) {
            (true, Some(driver_id)) => Some(Driver::find_or_fail(driver_id).await?.user_id),
            _ => None,
        };
        let trip_id = trip.id;

        trip.delete().await?;

        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "order".to_owned(),
            subject_id: order.id,
            event: "recalled".to_owned(),
            description: format!("Thu hồi điều phối đơn {}", order.order_code),
            properties: serde_json::json!({
                "order_code": order.order_code,
                "deletion_context": {
                    "action": "recall_trip",
                    "parent_type": "order",
                    "parent_id": order.id,
                    "trip_id": trip_id,
                },
            }),
        }))
        .await?;

        if let Some(user_id) = driver_user_id {
            Box::pin(notifications::notify(NewNotification {
                user_id,
                kind: "trip_recalled".to_owned(),
                title: "Thu hồi lệnh chuyến".to_owned(),
                body: format!("Lệnh chuyến đơn {} đã được thu hồi", order.order_code),
                data: serde_json::json!({
                    "order_id": order.id,
                    "order_code": order.order_code,
                    "trip_id": trip_id,
                }),
                dedupe_key: format!("trip_recalled:{trip_id}:{user_id}"),
            }))
            .await?;
        }

        Ok(())
    })
    .await
}

/// Sửa thông tin đơn và lộ trình khi chuyến chưa hoàn thành hoặc chưa hủy.
pub async fn update(order_id: u64, input: NewOrder) -> laravel::Result<Order> {
    validate_order_id(order_id)?;
    validate_new_order(&input)?;

    db::transaction(async |_| {
        let mut order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        if order.cancelled_at.is_some() {
            return Err(DispatchError::OrderCancelled.into());
        }
        if let Some(trip) = Trip::query()
            .lock_for_update()
            .filter(Trip::order_id.eq(order.id))
            .first()
            .await?
            && matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled)
        {
            return Err(DispatchError::TripClosed.into());
        }

        let locations = load_stop_locations([&input.pickups, &input.deliveries]).await?;

        update!(order {
            order_type: input.order_type,
            area_id: input.area_id,
            customer_id: input.customer_id,
            planned_loading_at: input.planned_loading_at,
            cargo_name: input.cargo_name,
            cargo_type: input.cargo_type,
            total_packages: input.total_packages,
            total_weight: input.total_weight,
            chargeable_weight: input.chargeable_weight,
            is_return_load: input.is_return_load,
            rate_type: input.rate_type,
            pallet_count: input.pallet_count,
            notes: input.notes,
        })
        .await?;

        replace_stops(order.id, StopKind::Pickup, &input.pickups, &locations).await?;
        replace_stops(order.id, StopKind::Delivery, &input.deliveries, &locations).await?;

        Order::query()
            .with((Order::trip, Order::stops))
            .find_or_fail(order.id)
            .await
    })
    .await
}

/// Xóa đơn nháp chưa có chuyến và chưa hủy.
pub async fn delete_draft(order_id: u64) -> laravel::Result<()> {
    validate_order_id(order_id)?;

    db::transaction(async |_| {
        let order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        let has_trip = Trip::query().filter(Trip::order_id.eq(order.id)).exists().await?;
        if has_trip || order.cancelled_at.is_some() {
            return Err(DispatchError::AlreadyAssigned.into());
        }

        order.delete().await
    })
    .await
}

/// Sao chép đơn thành đơn nháp mới, không mang theo mã cũ, chuyến hay giờ hủy.
pub async fn replicate(order_id: u64, creator: &User) -> laravel::Result<Order> {
    validate_order_id(order_id)?;

    db::transaction(async |_| {
        let source = Order::query().with(Order::stops).find_or_fail(order_id).await?;

        let created = create!(Order {
            order_type: source.order_type,
            area_id: source.area_id,
            customer_id: source.customer_id,
            cargo_name: source.cargo_name.clone(),
            cargo_type: source.cargo_type,
            total_packages: source.total_packages,
            total_weight: source.total_weight.clone(),
            chargeable_weight: source.chargeable_weight.clone(),
            planned_loading_at: source.planned_loading_at,
            is_return_load: source.is_return_load,
            rate_type: source.rate_type.clone(),
            bill_number: source.bill_number.clone(),
            pallet_count: source.pallet_count,
            notes: source.notes.clone(),
            created_by: creator.id,
        })
        .await?;

        let mut stops = source.stops.iter().collect::<Vec<_>>();
        stops.sort_by_key(|stop| (stop_kind_order(stop.kind), stop.sequence, stop.id));
        for stop in stops {
            create!(RouteStop {
                order_id: created.id,
                kind: stop.kind,
                sequence: stop.sequence,
                location_id: stop.location_id,
                address: stop.address.clone(),
                is_driver_added: stop.is_driver_added,
            })
            .await?;
        }

        Order::query()
            .with((Order::trip, Order::stops))
            .find_or_fail(created.id)
            .await
    })
    .await
}

/// Đổi xe/lái xe trên chuyến đang chờ chạy, giữ nguyên `trip_code`.
pub async fn reassign(order_id: u64, assignment: Assignment) -> laravel::Result<Trip> {
    validate_order_id(order_id)?;
    validate_reference_id(assignment.vehicle_id)?;
    if let Some(driver_id) = assignment.driver_id {
        validate_reference_id(driver_id)?;
    }

    db::transaction(async |_| {
        let order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        let Some(mut trip) = lock_pending_trip(&order).await? else {
            return Err(DispatchError::NotAssigned.into());
        };

        let vehicle = Vehicle::find_or_fail(assignment.vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() || vehicle.availability != VehicleAvailability::Available
        {
            return Err(DispatchError::VehicleUnavailable.into());
        }

        let external_driver_name = match assignment.driver_id {
            Some(driver_id) => {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(DispatchError::DriverInactive.into());
                }
                None
            }
            None => {
                if vehicle.ownership == VehicleOwnership::Company {
                    return Err(DispatchError::DriverRequired.into());
                }
                vehicle.external_driver_name.clone()
            }
        };

        update!(trip {
            vehicle_id: vehicle.id,
            driver_id: assignment.driver_id,
            external_driver_name,
        })
        .await?;

        Ok(trip)
    })
    .await
}

/// Hủy đơn nháp, hoặc hủy chuyến chờ chạy qua `trips::change_status` rồi ghi lý do.
pub async fn cancel(order_id: u64, reason: Option<String>) -> laravel::Result<()> {
    validate_order_id(order_id)?;
    let reason = non_blank(reason.as_deref());

    db::transaction(async |_| {
        let mut order = Order::query().lock_for_update().find_or_fail(order_id).await?;
        let cancelled_at = laravel::now().timestamp();

        if let Some(trip) = lock_pending_trip(&order).await? {
            let driver_user_id = match (trip.sent_at.is_some(), trip.driver_id) {
                (true, Some(driver_id)) => Some(Driver::find_or_fail(driver_id).await?.user_id),
                _ => None,
            };
            let mut cancelled_trip =
                Box::pin(trips::change_status(trip.id, TripStatus::Cancelled, cancelled_at)).await?;
            if let Some(reason_value) = reason.clone() {
                update!(cancelled_trip {
                    cancel_reason: reason_value,
                })
                .await?;
            }
            if let Some(user_id) = driver_user_id {
                Box::pin(notifications::notify(NewNotification {
                    user_id,
                    kind: "trip_cancelled".to_owned(),
                    title: "Hủy chuyến".to_owned(),
                    body: format!("Chuyến của đơn {} đã bị hủy", order.order_code),
                    data: serde_json::json!({
                        "order_id": order.id,
                        "order_code": order.order_code,
                        "trip_id": cancelled_trip.id,
                    }),
                    dedupe_key: format!("trip_cancelled:{}:{user_id}", cancelled_trip.id),
                }))
                .await?;
            }
        } else {
            update!(order {
                cancelled_at: cancelled_at,
                cancel_reason: reason.clone(),
            })
            .await?;
        }

        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "order".to_owned(),
            subject_id: order.id,
            event: "cancelled".to_owned(),
            description: format!("Hủy đơn {}", order.order_code),
            properties: serde_json::json!({
                "order_code": order.order_code,
                "attributes": {
                    "cancel_reason": reason,
                },
            }),
        }))
        .await?;

        Ok(())
    })
    .await
}

async fn lock_pending_trip(order: &Order) -> laravel::Result<Option<Trip>> {
    if order.cancelled_at.is_some() {
        return Err(DispatchError::OrderCancelled.into());
    }

    let Some(trip) = Trip::query()
        .lock_for_update()
        .filter(Trip::order_id.eq(order.id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    match trip.status {
        TripStatus::Pending => Ok(Some(trip)),
        TripStatus::Cancelled => Err(DispatchError::OrderCancelled.into()),
        _ => Err(DispatchError::AlreadyStarted.into()),
    }
}

fn is_order_trip_conflict(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some("trips_order_id_unique")
}

fn validate_new_order(order: &NewOrder) -> laravel::Result<()> {
    if order.pickups.is_empty() {
        return Err(DispatchError::MissingPickup.into());
    }

    validate_reference_id(order.area_id)?;
    validate_reference_id(order.customer_id)?;
    validate_text_length(order.cargo_name.as_deref())?;
    validate_text_length(order.rate_type.as_deref())?;
    validate_total_weight(order.total_weight.as_ref())?;
    validate_chargeable_weight(order.order_type, order.chargeable_weight.as_ref())?;
    validate_stops(&order.pickups)?;
    validate_stops(&order.deliveries)
}

fn validate_order_id(order_id: u64) -> laravel::Result<()> {
    if i64::try_from(order_id).is_err() {
        return Err(ModelNotFound {
            model: "Order",
            key: Some(order_id.to_string()),
        }
        .into());
    }

    Ok(())
}

fn validate_reference_id(id: u64) -> laravel::Result<()> {
    if i64::try_from(id).is_err() {
        return Err(DispatchError::InvalidReference.into());
    }

    Ok(())
}

fn validate_text_length(text: Option<&str>) -> laravel::Result<()> {
    const MAX_LENGTH: usize = 255;

    if text.is_some_and(|value| value.chars().count() > MAX_LENGTH) {
        return Err(DispatchError::FieldTooLong.into());
    }

    Ok(())
}

fn validate_total_weight(weight: Option<&Decimal>) -> laravel::Result<()> {
    const MAX_TOTAL_WEIGHT: &str = "99999999.99";

    let Some(weight) = weight else {
        return Ok(());
    };
    let max = MAX_TOTAL_WEIGHT.parse::<Decimal>().expect("valid decimal");

    if *weight <= Decimal::default() || *weight > max {
        return Err(DispatchError::InvalidTotalWeight.into());
    }

    Ok(())
}

fn validate_chargeable_weight(order_type: OrderType, weight: Option<&Decimal>) -> laravel::Result<()> {
    match (order_type, weight) {
        (OrderType::External, None) => return Err(DispatchError::MissingChargeableWeight.into()),
        (_, Some(value)) if !is_valid_chargeable_weight(value) => {
            return Err(DispatchError::InvalidChargeableWeight.into());
        }
        _ => {}
    }

    Ok(())
}

fn is_valid_chargeable_weight(value: &Decimal) -> bool {
    const OPTIONS: [&str; 9] = ["1.25", "1.5", "2.5", "3.5", "5", "7", "8", "10", "14"];

    OPTIONS
        .iter()
        .any(|option| *value == option.parse::<Decimal>().expect("valid chargeable weight option"))
}

fn validate_stops(stops: &[NewStop]) -> laravel::Result<()> {
    for stop in stops {
        if stop.location_id.is_none() && non_blank(stop.address.as_deref()).is_none() {
            return Err(DispatchError::StopWithoutPlace.into());
        }
    }

    Ok(())
}

fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}

async fn load_stop_locations<'a>(
    groups: impl IntoIterator<Item = &'a Vec<NewStop>>,
) -> laravel::Result<HashMap<u64, Location>> {
    let ids: Vec<u64> = groups
        .into_iter()
        .flat_map(|stops| stops.iter())
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<u64>>()
        .into_iter()
        .collect();

    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    for id in &ids {
        validate_reference_id(*id)?;
    }

    let mut locations = HashMap::with_capacity(ids.len());
    for location in Location::find_many(&ids).await? {
        locations.insert(location.id, location);
    }

    for id in ids {
        if !locations.contains_key(&id) {
            Location::find_or_fail(id).await?;
        }
    }

    Ok(locations)
}

async fn save_stops(
    order_id: u64,
    kind: StopKind,
    stops: &[NewStop],
    locations: &HashMap<u64, Location>,
) -> laravel::Result<()> {
    for (index, stop) in stops.iter().enumerate() {
        let sequence = i16::try_from(index + 1).map_err(|_| laravel::Error::msg("too many route stops"))?;
        let address = resolve_stop_address(stop, locations);

        create!(RouteStop {
            order_id: order_id,
            kind: kind,
            sequence: sequence,
            location_id: stop.location_id,
            address: address,
        })
        .await?;
    }

    Ok(())
}

async fn replace_stops(
    order_id: u64,
    kind: StopKind,
    stops: &[NewStop],
    locations: &HashMap<u64, Location>,
) -> laravel::Result<()> {
    let existing = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id))
        .filter(RouteStop::kind.eq(kind))
        .order_by(RouteStop::sequence.asc())
        .get()
        .await?;

    for (index, stop) in stops.iter().enumerate() {
        let sequence = i16::try_from(index + 1).map_err(|_| laravel::Error::msg("too many route stops"))?;
        let address = resolve_stop_address(stop, locations);
        if let Some(existing_stop) = existing.get(index) {
            let mut existing_stop = existing_stop.clone();
            update!(existing_stop {
                location_id: stop.location_id,
                address,
            })
            .await?;
        } else {
            create!(RouteStop {
                order_id: order_id,
                kind: kind,
                sequence: sequence,
                location_id: stop.location_id,
                address: address,
            })
            .await?;
        }
    }

    for extra in existing.iter().skip(stops.len()) {
        extra.clone().delete().await?;
    }

    Ok(())
}

fn stop_kind_order(kind: StopKind) -> u8 {
    match kind {
        StopKind::Pickup => 0,
        StopKind::Delivery => 1,
        _ => 2,
    }
}

fn resolve_stop_address(stop: &NewStop, locations: &HashMap<u64, Location>) -> Option<String> {
    if let Some(address) = non_blank(stop.address.as_deref()) {
        return Some(address);
    }

    stop.location_id
        .and_then(|id| locations.get(&id))
        .and_then(|location| location.address.clone())
}
