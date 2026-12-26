use app::actions::{orders, settlements};
use app::models::{
    Area, Customer, Driver, Location, Order, RouteStop, StopKind, Trip, TripCharge, TripCheckpoint, TripSettlement,
    User, Vehicle, VehicleMaintenanceJob,
};
use app::services::activity_log::{
    ActivityEntry, RequestContext, format_field_label, record, search_by_order_or_plate, with_actor,
    with_request_context,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn records_void_settlement_and_deletion_context_with_request_metadata(_app: Application) -> laravel::Result<()> {
    let accountant_a = User::factory().create().await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let settlement = create!(TripSettlement::factory() {
        trip: &trip,
        customer_id: order.customer_id,
    })
    .await?;

    with_request_context(
        RequestContext {
            ip_address: Some("203.0.113.10".to_owned()),
            user_agent: Some("Mozilla/5.0 (Macintosh; Intel Mac OS X) Chrome/131.0".to_owned()),
        },
        async {
            record(ActivityEntry {
                actor_id: Some(accountant_a.id),
                subject_type: "trip_settlement".to_owned(),
                subject_id: settlement.id,
                event: "voided".to_owned(),
                description: format!("Hủy bản chốt đơn {}", order.order_code),
                properties: json!({
                    "order_code": order.order_code,
                    "attributes": {
                        "void_reason": "Sai phí nâng hạ",
                    },
                }),
            })
            .await?;

            record(ActivityEntry {
                actor_id: Some(accountant_a.id),
                subject_type: "trip_checkpoint".to_owned(),
                subject_id: 777,
                event: "deleted".to_owned(),
                description: "Xóa mốc giao hàng".to_owned(),
                properties: json!({
                    "deletion_context": {
                        "action": "delete_checkpoint",
                        "parent_type": "trip",
                        "parent_id": trip.id,
                    }
                }),
            })
            .await
        },
    )
    .await?;

    let records = search_by_order_or_plate("ASG-100", 20).await?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].actor_id, Some(accountant_a.id));
    assert_eq!(records[0].event, "voided");
    assert_eq!(records[0].properties["attributes"]["void_reason"], "Sai phí nâng hạ");
    assert_eq!(records[0].ip_address.as_deref(), Some("203.0.113.10"));
    assert!(records[0].user_agent.is_some());

    let deleted_log = app::models::ActivityLog::query()
        .filter(
            app::models::ActivityLog::subject_type.eq("trip_checkpoint")
                & app::models::ActivityLog::subject_id.eq(777_u64),
        )
        .first_or_fail()
        .await?;
    assert_eq!(deleted_log.event, "deleted");
    assert_eq!(
        deleted_log.properties["deletion_context"]["action"],
        "delete_checkpoint"
    );
    assert_eq!(deleted_log.properties["deletion_context"]["parent_id"], trip.id);

    Ok(())
}

#[laravel::test]
fn formats_technical_column_names_to_vietnamese_labels() {
    assert_eq!(format_field_label("waiting_minutes"), "Phút chờ tính tiền");
    assert_eq!(format_field_label("waiting_fee"), "Phí giờ chờ");
    assert_eq!(format_field_label("base_price"), "Giá cước gốc");
    assert_eq!(format_field_label("adjusted_price"), "Giá sau điều chỉnh");
    assert_eq!(format_field_label("void_reason"), "Lý do hủy bản chốt");
    assert_eq!(format_field_label("plate_number"), "Biển số xe");
    assert_eq!(format_field_label("actual_cost"), "Chi phí thực tế");
}

#[laravel::test]
async fn searches_activity_logs_by_normalized_plate_and_order_code(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-123.45",
    })
    .await?;
    let other_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-999.99",
    })
    .await?;

    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        order_code: "ASG-100",
        area: &area,
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let other_order = create!(Order::factory() {
        order_code: "ASG-1000",
        area: &area,
        customer: &customer,
        creator: &actor,
    })
    .await?;

    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
    })
    .await?;
    let other_trip = create!(Trip::factory() {
        order: &other_order,
        vehicle: &other_vehicle,
    })
    .await?;

    let checkpoint = create!(TripCheckpoint::factory() {
        trip: &trip,
        vehicle: &vehicle,
    })
    .await?;
    let maintenance_job = create!(VehicleMaintenanceJob::factory() {
        vehicle: &vehicle,
        creator: &actor,
    })
    .await?;
    let other_job = create!(VehicleMaintenanceJob::factory() {
        vehicle: &other_vehicle,
        creator: &actor,
    })
    .await?;

    record(ActivityEntry {
        actor_id: Some(actor.id),
        subject_type: "trip_checkpoint".to_owned(),
        subject_id: checkpoint.id,
        event: "updated".to_owned(),
        description: "Sửa mốc thời gian".to_owned(),
        properties: json!({ "attributes": { "adjusted_at": "2026-12-26T09:00:00+07:00" } }),
    })
    .await?;
    record(ActivityEntry {
        actor_id: Some(actor.id),
        subject_type: "vehicle_maintenance_job".to_owned(),
        subject_id: maintenance_job.id,
        event: "created".to_owned(),
        description: "Tạo phiếu bảo dưỡng".to_owned(),
        properties: json!({}),
    })
    .await?;
    record(ActivityEntry {
        actor_id: Some(actor.id),
        subject_type: "order".to_owned(),
        subject_id: order.id,
        event: "updated".to_owned(),
        description: "Cập nhật đơn hàng".to_owned(),
        properties: json!({}),
    })
    .await?;
    record(ActivityEntry {
        actor_id: Some(actor.id),
        subject_type: "vehicle_maintenance_job".to_owned(),
        subject_id: other_job.id,
        event: "created".to_owned(),
        description: "Tạo phiếu bảo dưỡng xe khác".to_owned(),
        properties: json!({}),
    })
    .await?;
    record(ActivityEntry {
        actor_id: Some(actor.id),
        subject_type: "trip".to_owned(),
        subject_id: other_trip.id,
        event: "created".to_owned(),
        description: "Tạo chuyến đơn khác".to_owned(),
        properties: json!({}),
    })
    .await?;

    let by_plate = search_by_order_or_plate("29c12345", 20).await?;
    let plate_subjects: Vec<(&str, u64)> = by_plate
        .iter()
        .map(|item| (item.subject_type.as_str(), item.subject_id))
        .collect();
    assert!(plate_subjects.contains(&("trip_checkpoint", checkpoint.id)));
    assert!(plate_subjects.contains(&("vehicle_maintenance_job", maintenance_job.id)));
    assert!(!plate_subjects.contains(&("vehicle_maintenance_job", other_job.id)));
    assert!(!plate_subjects.contains(&("trip", other_trip.id)));

    let by_order = search_by_order_or_plate("ASG-100", 20).await?;
    let order_subjects: Vec<(&str, u64)> = by_order
        .iter()
        .map(|item| (item.subject_type.as_str(), item.subject_id))
        .collect();
    assert!(order_subjects.contains(&("order", order.id)));
    assert!(order_subjects.contains(&("trip_checkpoint", checkpoint.id)));
    assert!(!order_subjects.contains(&("trip", other_trip.id)));

    Ok(())
}

#[laravel::test]
async fn voiding_a_settlement_records_activity_log_searchable_by_order_code(_app: Application) -> laravel::Result<()> {
    let accountant_a = User::factory().create().await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer_id: order.customer_id,
        adjusted_price: Decimal::from(1_000_000),
        subtotal: Decimal::from(1_000_000),
        total: Decimal::from(1_000_000),
    })
    .await?;
    let settlement = settlements::settle(trip.id, &accountant_a).await?;

    settlements::void(settlement.id, "Sai phí nâng hạ".to_owned(), &accountant_a).await?;

    let records = search_by_order_or_plate("ASG-100", 10).await?;
    assert!(
        records
            .iter()
            .any(|item| item.event == "settled" && item.actor_id == Some(accountant_a.id))
    );
    assert!(records.iter().any(|item| {
        item.event == "voided"
            && item.actor_id == Some(accountant_a.id)
            && item.properties["attributes"]["void_reason"] == "Sai phí nâng hạ"
    }));

    Ok(())
}

#[laravel::test]
async fn assigning_and_recalling_order_records_activity_with_actor(_app: Application) -> laravel::Result<()> {
    let dispatcher = create!(User::factory() { is_active: true }).await?;
    let driver_user = create!(User::factory() { is_active: true }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-543.21" }).await?;
    let location = Location::factory().create().await?;
    let order = create!(Order::factory() { order_code: "ASG-200" }).await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &location,
    })
    .await?;

    orders::assign(
        order.id,
        orders::Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    with_actor(dispatcher.id, orders::recall(order.id)).await?;

    let records = search_by_order_or_plate("ASG-200", 10).await?;
    assert!(
        records
            .iter()
            .any(|item| item.event == "assigned" && item.actor_id == Some(dispatcher.id))
    );
    assert!(records.iter().any(|item| {
        item.event == "recalled"
            && item.actor_id == Some(dispatcher.id)
            && item.properties["deletion_context"]["action"] == "recall_trip"
    }));

    Ok(())
}
