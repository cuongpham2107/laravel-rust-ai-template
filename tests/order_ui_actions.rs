use app::actions::orders::{
    Assignment, DispatchError, NewOrder, NewStop, assign, cancel, create as create_order, delete_draft, reassign,
    replicate, update,
};
use app::models::{
    Area, CargoType, Customer, Driver, Location, Order, OrderStatus, OrderType, StopKind, Trip, TripStatus, User,
    Vehicle,
};
use app::testing::{on_own_database, overlap};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn assert_dispatch_error(error: &laravel::Error, expected: DispatchError) {
    let actual = error
        .downcast_ref::<DispatchError>()
        .unwrap_or_else(|| panic!("expected DispatchError, got: {error:?}"));
    assert_eq!(*actual, expected);
}

fn base_new_order(area: &Area, customer: &Customer, pickups: Vec<NewStop>, deliveries: Vec<NewStop>) -> NewOrder {
    NewOrder {
        order_type: OrderType::Hhhk,
        area_id: area.id,
        customer_id: customer.id,
        planned_loading_at: at("2026-12-01T08:00:00+07:00"),
        cargo_name: Some("Hàng mẫu".to_owned()),
        cargo_type: CargoType::Gcr,
        total_packages: Some(10),
        total_weight: Some(dec("1200.50")),
        chargeable_weight: None,
        is_return_load: false,
        rate_type: None,
        pallet_count: None,
        notes: None,
        pickups,
        deliveries,
    }
}

fn location_stop(location: &Location) -> NewStop {
    NewStop {
        location_id: Some(location.id),
        address: None,
    }
}

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;
    create!(Driver::factory() { user: &user }).await
}

async fn create_draft_order(creator: &User) -> laravel::Result<Order> {
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = create!(Location::factory() { name: "NCTS" }).await?;

    create_order(
        base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]),
        creator,
    )
    .await
}

#[laravel::test]
async fn update_changes_order_fields_and_route_without_touching_a_closed_trip(
    _app: Application,
) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = create!(Location::factory() { name: "NCTS" }).await?;
    let delivery = create!(Location::factory() { name: "ALSC" }).await?;
    let order = create_order(
        base_new_order(
            &area,
            &customer,
            vec![location_stop(&pickup)],
            vec![location_stop(&delivery)],
        ),
        &creator,
    )
    .await?;

    let planned_loading_at = at("2026-12-02T09:30:00+07:00");
    let updated = update(
        order.id,
        NewOrder {
            order_type: OrderType::External,
            area_id: area.id,
            customer_id: customer.id,
            planned_loading_at,
            cargo_name: Some("Hàng đã sửa".to_owned()),
            cargo_type: CargoType::Dgr,
            total_packages: Some(25),
            total_weight: Some(dec("2500")),
            chargeable_weight: Some(dec("10")),
            is_return_load: true,
            rate_type: Some("Theo chuyến".to_owned()),
            pallet_count: Some(4),
            notes: Some("Đã cập nhật".to_owned()),
            pickups: vec![location_stop(&delivery)],
            deliveries: vec![location_stop(&pickup)],
        },
    )
    .await?;

    assert_eq!(updated.cargo_name.as_deref(), Some("Hàng đã sửa"));
    assert_eq!(updated.cargo_type, CargoType::Dgr);
    assert_eq!(updated.total_packages, Some(25));
    assert_eq!(updated.total_weight, Some(dec("2500")));
    assert_eq!(updated.chargeable_weight, Some(dec("10")));
    assert!(updated.is_return_load);
    assert_eq!(updated.notes.as_deref(), Some("Đã cập nhật"));
    assert_eq!(updated.planned_loading_at, Some(planned_loading_at));
    let pickups = updated
        .stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .collect::<Vec<_>>();
    let deliveries = updated
        .stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .collect::<Vec<_>>();
    assert_eq!(pickups.len(), 1);
    assert_eq!(pickups[0].location_id, Some(delivery.id));
    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].location_id, Some(pickup.id));

    let closed = create_draft_order(&creator).await?;
    create!(Trip::factory() {
        order: &closed,
        status: TripStatus::Completed,
        delivered_at: laravel::now(),
    })
    .await?;
    let error = update(
        closed.id,
        base_new_order(&area, &customer, vec![location_stop(&pickup)], vec![]),
    )
    .await
    .expect_err("updating an order whose trip completed must fail");
    assert_dispatch_error(&error, DispatchError::TripClosed);

    Ok(())
}

#[laravel::test]
async fn delete_draft_removes_only_orders_without_a_trip(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let draft = create_draft_order(&creator).await?;
    delete_draft(draft.id).await?;
    assert!(Order::find(draft.id).await?.is_none());

    let assigned = create_draft_order(&creator).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = active_driver().await?;
    assign(
        assigned.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &creator,
    )
    .await?;

    let error = delete_draft(assigned.id)
        .await
        .expect_err("deleting an assigned order must fail");
    assert_dispatch_error(&error, DispatchError::AlreadyAssigned);
    assert!(Order::find(assigned.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn replicate_creates_a_new_draft_copy_without_the_old_code_or_trip(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let copier = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = create!(Location::factory() { name: "NCTS" }).await?;
    let delivery = create!(Location::factory() { name: "ALSC" }).await?;
    let source = create_order(
        base_new_order(
            &area,
            &customer,
            vec![location_stop(&pickup)],
            vec![location_stop(&delivery)],
        ),
        &creator,
    )
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = active_driver().await?;
    assign(
        source.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &creator,
    )
    .await?;

    let copy = replicate(source.id, &copier).await?;

    assert_ne!(copy.id, source.id);
    assert_ne!(copy.order_code, source.order_code);
    assert_eq!(copy.created_by, copier.id);
    assert_eq!(copy.status(), OrderStatus::Draft);
    assert!(copy.trip.is_none());
    assert!(copy.cancelled_at.is_none());
    assert_eq!(copy.customer_id, source.customer_id);
    assert_eq!(copy.cargo_name, source.cargo_name);
    assert_eq!(copy.stops.len(), 2);
    assert!(copy.stops.iter().any(|stop| stop.kind == StopKind::Pickup));
    assert!(copy.stops.iter().any(|stop| stop.kind == StopKind::Delivery));
    assert!(Trip::query().filter(Trip::order_id.eq(source.id)).exists().await?);

    Ok(())
}

#[laravel::test]
async fn reassign_updates_vehicle_and_driver_but_keeps_trip_code(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let first_vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let first_driver = active_driver().await?;
    let original = assign(
        order.id,
        Assignment {
            vehicle_id: first_vehicle.id,
            driver_id: Some(first_driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    let second_vehicle = create!(Vehicle::factory() { plate_number: "29C-67890" }).await?;
    let second_driver = active_driver().await?;

    let updated = reassign(
        order.id,
        Assignment {
            vehicle_id: second_vehicle.id,
            driver_id: Some(second_driver.id),
            chargeable_weight: None,
            pickup: None,
        },
    )
    .await?;

    assert_eq!(updated.id, original.id);
    assert_eq!(updated.trip_code, original.trip_code);
    assert_eq!(updated.vehicle_id, second_vehicle.id);
    assert_eq!(updated.driver_id, Some(second_driver.id));
    let reloaded = Trip::find_or_fail(original.id).await?;
    assert_eq!(reloaded.trip_code, original.trip_code);
    assert_eq!(reloaded.vehicle_id, second_vehicle.id);
    assert_eq!(reloaded.driver_id, Some(second_driver.id));

    Ok(())
}

#[laravel::test]
async fn concurrent_cancel_wins_before_reassign_so_reassign_is_rejected(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let first_vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
        let first_driver = active_driver().await?;
        let original = assign(
            order.id,
            Assignment {
                vehicle_id: first_vehicle.id,
                driver_id: Some(first_driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        let second_vehicle = create!(Vehicle::factory() { plate_number: "29C-67890" }).await?;
        let second_driver = active_driver().await?;

        let outcome = overlap(
            async || cancel(order.id, Some("Khách hủy".to_owned())).await,
            async || {
                reassign(
                    order.id,
                    Assignment {
                        vehicle_id: second_vehicle.id,
                        driver_id: Some(second_driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                )
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("reassign after cancel must fail");
        assert_dispatch_error(&error, DispatchError::OrderCancelled);
        let trip = Trip::find_or_fail(original.id).await?;
        assert_eq!(trip.status, TripStatus::Cancelled);
        assert_eq!(trip.vehicle_id, first_vehicle.id);
        assert_eq!(trip.driver_id, Some(first_driver.id));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn apply_status_filter_matches_order_status_for_all_seven_states(_app: Application) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    Order::factory().create().await?;

    let assigned = Order::factory().create().await?;
    create!(Trip::factory() { order: &assigned }).await?;

    let sent_pending = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &sent_pending,
        sent_at: Some(now),
    })
    .await?;

    let sent_started = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &sent_started,
        status: TripStatus::Started,
        started_at: Some(now),
    })
    .await?;

    let in_transit = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &in_transit,
        status: TripStatus::Delivering,
        started_at: Some(now),
    })
    .await?;

    let handover = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &handover,
        status: TripStatus::Handover,
        started_at: Some(now),
    })
    .await?;

    let delivered = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &delivered,
        status: TripStatus::Delivered,
        delivered_at: Some(now),
    })
    .await?;

    let cancelled_after_delivery = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &cancelled_after_delivery,
        status: TripStatus::Cancelled,
        delivered_at: Some(now),
        cancelled_at: Some(now),
    })
    .await?;

    let cancelled_trip = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &cancelled_trip,
        status: TripStatus::Cancelled,
        cancelled_at: Some(now),
    })
    .await?;

    let cancelled_draft = create!(Order::factory() {
        cancelled_at: Some(now),
    })
    .await?;

    let all = Order::query().with(Order::trip).get().await?;
    for status in [
        OrderStatus::Draft,
        OrderStatus::Assigned,
        OrderStatus::Sent,
        OrderStatus::InTransit,
        OrderStatus::Handover,
        OrderStatus::Completed,
        OrderStatus::Cancelled,
    ] {
        let mut expected = all
            .iter()
            .filter(|order| order.status() == status)
            .map(|order| order.id)
            .collect::<Vec<_>>();
        expected.sort_unstable();
        assert!(!expected.is_empty(), "missing sample for {status:?}");

        let mut actual = Order::apply_status_filter(Order::query(), status)
            .get()
            .await?
            .into_iter()
            .map(|order| order.id)
            .collect::<Vec<_>>();
        actual.sort_unstable();
        assert_eq!(
            actual, expected,
            "SQL filter disagrees with Order::status() for {status:?}"
        );
    }

    let completed_ids = Order::apply_status_filter(Order::query(), OrderStatus::Completed)
        .get()
        .await?
        .into_iter()
        .map(|order| order.id)
        .collect::<Vec<_>>();
    assert!(completed_ids.contains(&cancelled_after_delivery.id));
    let cancelled_ids = Order::apply_status_filter(Order::query(), OrderStatus::Cancelled)
        .get()
        .await?
        .into_iter()
        .map(|order| order.id)
        .collect::<Vec<_>>();
    assert!(!cancelled_ids.contains(&cancelled_after_delivery.id));
    assert!(cancelled_ids.contains(&cancelled_trip.id));
    assert!(cancelled_ids.contains(&cancelled_draft.id));

    Ok(())
}
