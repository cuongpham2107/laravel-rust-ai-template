use app::actions::orders::{
    Assignment, DispatchError, NewOrder, NewStop, assign, cancel, create as create_order, recall, send,
};
use app::actions::trips::{TripStatusError, change_status};
use app::models::{
    Area, CargoType, Customer, Driver, Location, Order, OrderStatus, OrderType, RouteStop, StopKind, Trip,
    TripCheckpoint, TripStatus, User, Vehicle, VehicleAvailability, VehicleOwnership,
};
use app::testing::{on_own_database, overlap};
use laravel::db;
use laravel::model::{create, update};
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
        planned_loading_at: at("2026-12-25T08:00:00+07:00"),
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

#[laravel::test]
async fn order_without_trip_is_draft_or_cancelled(_app: Application) -> laravel::Result<()> {
    let draft = Order::factory().create().await?;
    let cancelled = create!(Order::factory() {
        cancelled_at: laravel::now(),
    })
    .await?;

    let draft = Order::query().with(Order::trip).find_or_fail(draft.id).await?;
    let cancelled = Order::query().with(Order::trip).find_or_fail(cancelled.id).await?;

    assert_eq!(draft.status(), OrderStatus::Draft);
    assert_eq!(cancelled.status(), OrderStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn order_status_follows_each_trip_step(_app: Application) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let cases = [
        (TripStatus::Pending, None, None, OrderStatus::Assigned),
        (TripStatus::Pending, Some(now), None, OrderStatus::Sent),
        (TripStatus::Started, Some(now), None, OrderStatus::Sent),
        (TripStatus::Delivering, Some(now), None, OrderStatus::InTransit),
        (TripStatus::Handover, Some(now), None, OrderStatus::Handover),
        (TripStatus::Delivered, Some(now), Some(now), OrderStatus::Completed),
        (TripStatus::Completed, Some(now), Some(now), OrderStatus::Completed),
    ];

    for (trip_status, sent_at, delivered_at, expected) in cases {
        let order = Order::factory().create().await?;
        create!(Trip::factory() {
            order: &order,
            status: trip_status,
            sent_at: sent_at,
            delivered_at: delivered_at,
        })
        .await?;

        let order = Order::query().with(Order::trip).find_or_fail(order.id).await?;
        assert_eq!(order.status(), expected, "{trip_status:?}");
    }

    Ok(())
}

#[laravel::test]
async fn cancelled_trip_before_and_after_delivery_shows_cancelled_or_completed(
    _app: Application,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let cancelled_early_order = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &cancelled_early_order,
        status: TripStatus::Cancelled,
        cancelled_at: now,
    })
    .await?;

    let cancelled_after_delivery_order = Order::factory().create().await?;
    create!(Trip::factory() {
        order: &cancelled_after_delivery_order,
        status: TripStatus::Cancelled,
        delivered_at: now,
        cancelled_at: now,
    })
    .await?;

    let early = Order::query()
        .with(Order::trip)
        .find_or_fail(cancelled_early_order.id)
        .await?;
    let after = Order::query()
        .with(Order::trip)
        .find_or_fail(cancelled_after_delivery_order.id)
        .await?;

    assert_eq!(early.status(), OrderStatus::Cancelled);
    assert_eq!(after.status(), OrderStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn creating_order_with_two_pickups_and_two_deliveries_numbers_each_kind_from_one(
    _app: Application,
) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = create!(Location::factory() { name: "NCTS" }).await?;
    let alsc = create!(Location::factory() { name: "ALSC" }).await?;
    let clc = create!(Location::factory() { name: "CLC" }).await?;
    let sdv = create!(Location::factory() { name: "SDV" }).await?;

    let input = base_new_order(
        &area,
        &customer,
        vec![location_stop(&ncts), location_stop(&alsc)],
        vec![location_stop(&clc), location_stop(&sdv)],
    );
    let order = create_order(input, &creator).await?;

    let loaded = Order::query()
        .with((Order::trip, Order::stops))
        .find_or_fail(order.id)
        .await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);
    assert!(loaded.trip.is_none());
    assert_eq!(loaded.created_by, creator.id);

    let mut pickups: Vec<&RouteStop> = loaded.stops.iter().filter(|s| s.kind == StopKind::Pickup).collect();
    pickups.sort_by_key(|s| s.sequence);
    assert_eq!(pickups.len(), 2);
    assert_eq!((pickups[0].sequence, pickups[0].location_id), (1, Some(ncts.id)));
    assert_eq!((pickups[1].sequence, pickups[1].location_id), (2, Some(alsc.id)));

    let mut deliveries: Vec<&RouteStop> = loaded.stops.iter().filter(|s| s.kind == StopKind::Delivery).collect();
    deliveries.sort_by_key(|s| s.sequence);
    assert_eq!(deliveries.len(), 2);
    assert_eq!((deliveries[0].sequence, deliveries[0].location_id), (1, Some(clc.id)));
    assert_eq!((deliveries[1].sequence, deliveries[1].location_id), (2, Some(sdv.id)));

    Ok(())
}

#[laravel::test]
async fn creating_order_without_deliveries_saves_draft(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    let input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    let order = create_order(input, &creator).await?;

    let loaded = Order::query()
        .with((Order::trip, Order::stops))
        .find_or_fail(order.id)
        .await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);
    assert_eq!(loaded.stops.len(), 1);
    assert_eq!(loaded.stops[0].kind, StopKind::Pickup);

    Ok(())
}

#[laravel::test]
async fn creating_order_with_an_empty_stop_saves_nothing(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    let input = base_new_order(
        &area,
        &customer,
        vec![location_stop(&ncts)],
        vec![NewStop {
            location_id: None,
            address: None,
        }],
    );
    let error = create_order(input, &creator)
        .await
        .expect_err("stop without location or address must fail");

    assert_dispatch_error(&error, DispatchError::StopWithoutPlace);
    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(RouteStop::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn creating_order_without_pickup_is_rejected(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let clc = Location::factory().create().await?;

    let input = base_new_order(&area, &customer, vec![], vec![location_stop(&clc)]);
    let error = create_order(input, &creator)
        .await
        .expect_err("order without pickup must fail");

    assert_dispatch_error(&error, DispatchError::MissingPickup);
    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn creating_order_with_address_only_pickup_succeeds(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;

    let input = base_new_order(
        &area,
        &customer,
        vec![NewStop {
            location_id: None,
            address: Some("34 Lê Lợi".to_owned()),
        }],
        vec![],
    );
    let order = create_order(input, &creator).await?;

    let stops = order.stops().get().await?;
    assert_eq!(stops.len(), 1);
    assert!(stops[0].location_id.is_none());
    assert_eq!(stops[0].address.as_deref(), Some("34 Lê Lợi"));

    Ok(())
}

#[laravel::test]
async fn stop_keeps_location_address_snapshot_after_location_changes(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let mut ncts = create!(Location::factory() {
        name: "NCTS",
        address: "Nội Bài",
    })
    .await?;

    let input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    let order = create_order(input, &creator).await?;

    update!(ncts { address: "Sóc Sơn" }).await?;

    let stops = order.stops().get().await?;
    assert_eq!(stops[0].address.as_deref(), Some("Nội Bài"));

    Ok(())
}

#[laravel::test]
async fn stop_keeps_explicit_address_when_location_also_provided(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;
    let clc = create!(Location::factory() {
        name: "CLC",
        address: "Địa chỉ mặc định",
    })
    .await?;

    let input = base_new_order(
        &area,
        &customer,
        vec![location_stop(&ncts)],
        vec![NewStop {
            location_id: Some(clc.id),
            address: Some("Cổng số 3".to_owned()),
        }],
    );
    let order = create_order(input, &creator).await?;

    let delivery = order
        .stops()
        .filter(RouteStop::kind.eq(StopKind::Delivery))
        .first_or_fail()
        .await?;
    assert_eq!(delivery.location_id, Some(clc.id));
    assert_eq!(delivery.address.as_deref(), Some("Cổng số 3"));

    Ok(())
}

#[laravel::test]
async fn external_order_accepts_valid_chargeable_weights_and_return_flag(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    for weight in ["1.25", "1.5", "2.5", "3.5", "5", "7", "8", "10", "14"] {
        let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
        input.order_type = OrderType::External;
        input.chargeable_weight = Some(dec(weight));
        input.is_return_load = true;

        let order = create_order(input, &creator).await?;

        assert_eq!(order.order_type, OrderType::External);
        assert_eq!(order.chargeable_weight, Some(dec(weight)));
        assert!(order.is_return_load);
    }

    Ok(())
}

#[laravel::test]
async fn external_order_without_chargeable_weight_is_rejected(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    input.order_type = OrderType::External;
    input.chargeable_weight = None;

    let error = create_order(input, &creator)
        .await
        .expect_err("external order without chargeable weight must fail");

    assert_dispatch_error(&error, DispatchError::MissingChargeableWeight);
    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn external_order_with_unlisted_chargeable_weight_is_rejected(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    input.order_type = OrderType::External;
    input.chargeable_weight = Some(dec("9.194"));

    let error = create_order(input, &creator)
        .await
        .expect_err("unlisted chargeable weight must fail");

    assert_dispatch_error(&error, DispatchError::InvalidChargeableWeight);
    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn hhhk_order_allows_empty_chargeable_weight(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    input.order_type = OrderType::Hhhk;
    input.chargeable_weight = None;
    input.is_return_load = true;

    let order = create_order(input, &creator).await?;

    assert_eq!(order.order_type, OrderType::Hhhk);
    assert!(order.chargeable_weight.is_none());
    assert!(order.is_return_load);

    Ok(())
}

#[laravel::test]
async fn external_order_without_deliveries_can_be_created_and_assigned(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    input.order_type = OrderType::External;
    input.chargeable_weight = Some(dec("3.5"));

    let order = create_order(input, &dispatcher).await?;
    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(trip.order_id, Some(order.id));
    assert_eq!(
        order
            .stops()
            .filter(RouteStop::kind.eq(StopKind::Delivery))
            .count()
            .await?,
        0
    );

    Ok(())
}

async fn create_active_driver() -> laravel::Result<Driver> {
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
async fn assigning_draft_order_creates_pending_trip_without_checkpoints_or_changing_vehicle(
    _app: Application,
) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = create_active_driver().await?;

    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(trip.status, TripStatus::Pending);
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver.id));
    assert_eq!(trip.created_by, Some(dispatcher.id));
    assert!(trip.sent_at.is_none());
    assert_eq!(
        TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .count()
            .await?,
        0
    );

    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Assigned);
    assert_eq!(
        Vehicle::find_or_fail(vehicle.id).await?.availability,
        VehicleAvailability::Available
    );

    Ok(())
}

#[laravel::test]
async fn assigning_already_assigned_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let first_vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let second_vehicle = create!(Vehicle::factory() { plate_number: "29C-67890" }).await?;
    let driver = create_active_driver().await?;

    assign(
        order.id,
        Assignment {
            vehicle_id: first_vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: second_vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("assigning already assigned order must fail");

    assert_dispatch_error(&error, DispatchError::AlreadyAssigned);
    let trip = order.trip().first_or_fail().await?;
    assert_eq!(trip.vehicle_id, first_vehicle.id);

    Ok(())
}

#[laravel::test]
async fn assigning_cancelled_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let mut order = create_draft_order(&dispatcher).await?;
    update!(order {
        cancelled_at: laravel::now().timestamp(),
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("assigning cancelled order must fail");

    assert_dispatch_error(&error, DispatchError::OrderCancelled);
    assert!(order.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_assigning_same_order_at_once_allow_only_first(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let first_vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
        let second_vehicle = create!(Vehicle::factory() { plate_number: "29C-67890" }).await?;
        let driver = create_active_driver().await?;

        let outcome = overlap(
            async || {
                assign(
                    order.id,
                    Assignment {
                        vehicle_id: first_vehicle.id,
                        driver_id: Some(driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                    &dispatcher,
                )
                .await
            },
            async || {
                assign(
                    order.id,
                    Assignment {
                        vehicle_id: second_vehicle.id,
                        driver_id: Some(driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                    &dispatcher,
                )
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("second concurrent assign must fail");
        assert_dispatch_error(&error, DispatchError::AlreadyAssigned);
        let trip = order.trip().first_or_fail().await?;
        assert_eq!(trip.vehicle_id, first_vehicle.id);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn assigning_while_order_is_cancelled_at_once_rejects_assign(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;

        let outcome = overlap(
            async || cancel(order.id, None).await,
            async || {
                assign(
                    order.id,
                    Assignment {
                        vehicle_id: vehicle.id,
                        driver_id: Some(driver.id),
                        chargeable_weight: None,
                        pickup: None,
                    },
                    &dispatcher,
                )
                .await
            },
        )
        .await?;

        let error = outcome.expect_err("assign after concurrent cancel must fail");
        assert_dispatch_error(&error, DispatchError::OrderCancelled);
        assert!(order.trip().first().await?.is_none());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn creating_and_assigning_in_one_transaction_rolls_back_order_when_assign_fails(
    _app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;
    let company_vehicle = create!(Vehicle::factory() {
        ownership: VehicleOwnership::Company,
    })
    .await?;

    let error = db::transaction(async |_| {
        let order = create_order(
            base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]),
            &user,
        )
        .await?;
        assign(
            order.id,
            Assignment {
                vehicle_id: company_vehicle.id,
                driver_id: None,
                chargeable_weight: None,
                pickup: None,
            },
            &user,
        )
        .await
    })
    .await
    .expect_err("transaction must roll back when assign fails");

    assert_dispatch_error(&error, DispatchError::DriverRequired);
    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(Trip::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn assigning_unavailable_vehicle_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let driver = create_active_driver().await?;

    let maintenance = create!(Vehicle::factory() {
        availability: VehicleAvailability::Maintenance,
    })
    .await?;
    let off = create!(Vehicle::factory() {
        availability: VehicleAvailability::Off,
    })
    .await?;
    let inactive = create!(Vehicle::factory() {
        is_active: false,
    })
    .await?;
    let deleted = create!(Vehicle::factory() {
        deleted_at: laravel::now().timestamp(),
    })
    .await?;

    for vehicle in [maintenance, off, inactive, deleted] {
        let error = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await
        .expect_err("unavailable vehicle must be rejected");

        assert_dispatch_error(&error, DispatchError::VehicleUnavailable);
    }

    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn assigning_driver_with_inactive_account_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let inactive_user = create!(User::factory() { is_active: false }).await?;
    let driver = create!(Driver::factory() { user: &inactive_user }).await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("inactive driver must be rejected");

    assert_dispatch_error(&error, DispatchError::DriverInactive);
    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn assigning_vehicle_currently_running_another_trip_succeeds(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = create_active_driver().await?;
    let running_trip = create!(Trip::factory() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Delivering,
        started_at: laravel::now().timestamp(),
    })
    .await?;

    let order = create_draft_order(&dispatcher).await?;
    let queued_trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(queued_trip.status, TripStatus::Pending);
    assert_eq!(queued_trip.vehicle_id, vehicle.id);
    assert_eq!(
        Trip::find_or_fail(running_trip.id).await?.status,
        TripStatus::Delivering
    );

    Ok(())
}

#[laravel::test]
async fn assigning_company_vehicle_without_driver_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let company_vehicle = create!(Vehicle::factory() {
        ownership: VehicleOwnership::Company,
    })
    .await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: company_vehicle.id,
            driver_id: None,
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("company vehicle requires a driver");

    assert_dispatch_error(&error, DispatchError::DriverRequired);
    assert!(order.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn hired_vehicle_without_driver_snapshots_external_driver_name(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let mut rent_vehicle = create!(Vehicle::factory() {
        plate_number: "15H-08970",
        ownership: VehicleOwnership::Rent,
        external_driver_name: "Nguyễn Văn Cũ",
    })
    .await?;

    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: rent_vehicle.id,
            driver_id: None,
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    update!(rent_vehicle {
        external_driver_name: "Trần Văn Mới",
    })
    .await?;

    let saved = Trip::find_or_fail(trip.id).await?;
    assert!(saved.driver_id.is_none());
    assert_eq!(saved.external_driver_name.as_deref(), Some("Nguyễn Văn Cũ"));

    Ok(())
}

#[laravel::test]
async fn hired_vehicle_with_company_driver_clears_external_driver_name(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let rent_vehicle = create!(Vehicle::factory() {
        plate_number: "15H-08970",
        ownership: VehicleOwnership::Rent,
        external_driver_name: "Nguyễn Văn Thuê",
    })
    .await?;
    let driver = create_active_driver().await?;

    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: rent_vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(trip.driver_id, Some(driver.id));
    assert!(trip.external_driver_name.is_none());

    Ok(())
}

#[laravel::test]
async fn assigning_can_supply_missing_chargeable_weight_on_external_order(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create!(Order::factory() {
        order_type: OrderType::External,
        chargeable_weight: None,
    })
    .await?;
    let ncts = Location::factory().create().await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &ncts,
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: Some(dec("3.5")),
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    let saved_order = Order::find_or_fail(order.id).await?;
    assert_eq!(saved_order.chargeable_weight, Some(dec("3.5")));
    assert_eq!(trip.order_id, Some(order.id));

    Ok(())
}

#[laravel::test]
async fn assigning_external_order_without_chargeable_weight_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create!(Order::factory() {
        order_type: OrderType::External,
        chargeable_weight: None,
    })
    .await?;
    let ncts = Location::factory().create().await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &ncts,
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("external order missing chargeable weight must fail on assign");

    assert_dispatch_error(&error, DispatchError::MissingChargeableWeight);
    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn assigning_external_order_with_invalid_chargeable_weight_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create!(Order::factory() {
        order_type: OrderType::External,
        chargeable_weight: None,
    })
    .await?;
    let ncts = Location::factory().create().await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &ncts,
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: Some(dec("9.194")),
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("invalid chargeable weight on assign must fail");

    assert_dispatch_error(&error, DispatchError::InvalidChargeableWeight);
    let saved = Order::find_or_fail(order.id).await?;
    assert!(saved.chargeable_weight.is_none());
    assert!(saved.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn assigning_can_supply_missing_pickup_stop(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let ncts = create!(Location::factory() {
        name: "NCTS",
        address: "Nội Bài",
    })
    .await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: Some(location_stop(&ncts)),
        },
        &dispatcher,
    )
    .await?;

    assert_eq!(trip.order_id, Some(order.id));
    let pickup = order
        .stops()
        .filter(RouteStop::kind.eq(StopKind::Pickup))
        .first_or_fail()
        .await?;
    assert_eq!(pickup.sequence, 1);
    assert_eq!(pickup.location_id, Some(ncts.id));
    assert_eq!(pickup.address.as_deref(), Some("Nội Bài"));

    Ok(())
}

#[laravel::test]
async fn assigning_order_without_pickup_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("order without pickup must fail on assign");

    assert_dispatch_error(&error, DispatchError::MissingPickup);
    assert!(order.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn sending_assigned_order_records_sent_at_and_marks_order_sent(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    let sent_time = at("2026-12-25T07:15:00+07:00");
    app.travel_to(sent_time);
    let trip = send(order.id).await?;

    assert_eq!(trip.sent_at, Some(sent_time));
    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn sending_draft_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;

    let error = send(order.id).await.expect_err("sending draft order must fail");

    assert_dispatch_error(&error, DispatchError::NotAssigned);

    Ok(())
}

#[laravel::test]
async fn sending_order_twice_is_rejected_and_keeps_first_sent_at(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    let first_sent = at("2026-12-25T07:15:00+07:00");
    app.travel_to(first_sent);
    send(order.id).await?;

    app.travel_to(at("2026-12-25T07:30:00+07:00"));
    let error = send(order.id).await.expect_err("sending twice must fail");

    assert_dispatch_error(&error, DispatchError::AlreadySent);
    assert_eq!(order.trip().first_or_fail().await?.sent_at, Some(first_sent));

    Ok(())
}

#[laravel::test]
async fn sending_started_or_cancelled_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let started_order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    let trip = assign(
        started_order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await?;

    let started_error = send(started_order.id)
        .await
        .expect_err("sending started order must fail");
    assert_dispatch_error(&started_error, DispatchError::AlreadyStarted);

    let mut cancelled_order = create_draft_order(&dispatcher).await?;
    update!(cancelled_order {
        cancelled_at: at("2026-12-25T07:00:00+07:00"),
    })
    .await?;
    let cancelled_error = send(cancelled_order.id)
        .await
        .expect_err("sending cancelled order must fail");
    assert_dispatch_error(&cancelled_error, DispatchError::OrderCancelled);

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_sending_same_order_at_once_allow_only_first(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;

        let outcome = overlap(async || send(order.id).await, async || send(order.id).await).await?;

        let error = outcome.expect_err("second concurrent send must fail");
        assert_dispatch_error(&error, DispatchError::AlreadySent);
        assert!(order.trip().first_or_fail().await?.sent_at.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn sending_and_recalling_at_once_rejects_send_after_recall(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;

        let outcome = overlap(async || recall(order.id).await, async || send(order.id).await).await?;

        let error = outcome.expect_err("send after recall must fail");
        assert_dispatch_error(&error, DispatchError::NotAssigned);
        let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
        assert_eq!(loaded.status(), OrderStatus::Draft);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn recalling_sent_order_deletes_trip_keeps_stops_and_allows_reassigning(
    _app: Application,
) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;
    let clc = Location::factory().create().await?;
    let sdv = Location::factory().create().await?;

    let order = create_order(
        base_new_order(
            &area,
            &customer,
            vec![location_stop(&ncts)],
            vec![location_stop(&clc), location_stop(&sdv)],
        ),
        &dispatcher,
    )
    .await?;

    let first_vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let second_vehicle = create!(Vehicle::factory() { plate_number: "29C-67890" }).await?;
    let driver = create_active_driver().await?;

    let first_trip = assign(
        order.id,
        Assignment {
            vehicle_id: first_vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    send(order.id).await?;

    recall(order.id).await?;

    assert!(Trip::find(first_trip.id).await?.is_none());
    let after_recall = Order::query()
        .with((Order::trip, Order::stops))
        .find_or_fail(order.id)
        .await?;
    assert_eq!(after_recall.status(), OrderStatus::Draft);
    assert_eq!(after_recall.stops.len(), 3);
    assert_eq!(
        Vehicle::find_or_fail(first_vehicle.id).await?.availability,
        VehicleAvailability::Available
    );

    let second_trip = assign(
        order.id,
        Assignment {
            vehicle_id: second_vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    assert_eq!(second_trip.vehicle_id, second_vehicle.id);
    assert_eq!(Trip::query().filter(Trip::order_id.eq(order.id)).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn recalling_assigned_unsent_order_returns_order_to_draft(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;

    recall(order.id).await?;

    assert!(Trip::find(trip.id).await?.is_none());
    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn recalling_started_or_cancelled_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await?;

    let started_error = recall(order.id).await.expect_err("recalling started trip must fail");
    assert_dispatch_error(&started_error, DispatchError::AlreadyStarted);
    assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Started);

    let mut cancelled_order = create_draft_order(&dispatcher).await?;
    update!(cancelled_order {
        cancelled_at: at("2026-12-25T07:00:00+07:00"),
    })
    .await?;
    let cancelled_error = recall(cancelled_order.id)
        .await
        .expect_err("recalling cancelled order must fail");
    assert_dispatch_error(&cancelled_error, DispatchError::OrderCancelled);

    Ok(())
}

#[laravel::test]
async fn recalling_and_starting_at_once_with_recall_first_leaves_order_draft(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        let trip = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(
            async || recall(order.id).await,
            async || change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("starting recalled trip must fail");
        assert_eq!(error.status(), StatusCode::NOT_FOUND);
        let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
        assert_eq!(loaded.status(), OrderStatus::Draft);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn recalling_and_starting_at_once_with_start_first_keeps_trip_started(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        let trip = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await,
            async || recall(order.id).await,
        )
        .await?;

        let error = outcome.expect_err("recalling started trip must fail");
        assert_dispatch_error(&error, DispatchError::AlreadyStarted);
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Started);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_dispatchers_recalling_same_order_at_once_allow_only_first(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(async || recall(order.id).await, async || recall(order.id).await).await?;

        let error = outcome.expect_err("second concurrent recall must fail");
        assert_dispatch_error(&error, DispatchError::NotAssigned);
        let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
        assert_eq!(loaded.status(), OrderStatus::Draft);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cancelling_draft_order_records_time_and_reason(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let cancelled_at = at("2026-12-25T09:00:00+07:00");
    app.travel_to(cancelled_at);

    cancel(order.id, Some("Khách hủy".to_owned())).await?;

    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Cancelled);
    assert_eq!(loaded.cancelled_at, Some(cancelled_at));
    assert_eq!(loaded.cancel_reason.as_deref(), Some("Khách hủy"));
    assert!(loaded.trip.is_none());

    Ok(())
}

#[laravel::test]
async fn cancelling_sent_order_cancels_trip_keeping_vehicle_and_driver(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = create_active_driver().await?;
    let trip = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    send(order.id).await?;

    let cancelled_at = at("2026-12-25T09:00:00+07:00");
    app.travel_to(cancelled_at);
    cancel(order.id, Some("Khách hủy".to_owned())).await?;

    let saved_trip = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved_trip.status, TripStatus::Cancelled);
    assert_eq!(saved_trip.cancelled_at, Some(cancelled_at));
    assert_eq!(saved_trip.cancel_reason.as_deref(), Some("Khách hủy"));
    assert_eq!(saved_trip.vehicle_id, vehicle.id);
    assert_eq!(saved_trip.driver_id, Some(driver.id));

    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Cancelled);
    assert!(loaded.cancelled_at.is_none());
    assert!(loaded.trip.is_some());

    Ok(())
}

#[laravel::test]
async fn cancelling_draft_order_without_reason_still_records_cancelled_at(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let cancelled_at = at("2026-12-25T09:00:00+07:00");
    app.travel_to(cancelled_at);

    cancel(order.id, None).await?;

    let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(loaded.status(), OrderStatus::Cancelled);
    assert_eq!(loaded.cancelled_at, Some(cancelled_at));
    assert!(loaded.cancel_reason.is_none());

    Ok(())
}

#[laravel::test]
async fn cancelling_already_cancelled_order_is_rejected_and_keeps_first_time(app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let draft = create_draft_order(&dispatcher).await?;
    let first_time = at("2026-12-25T09:00:00+07:00");
    app.travel_to(first_time);
    cancel(draft.id, Some("Lần đầu".to_owned())).await?;

    app.travel_to(at("2026-12-25T09:30:00+07:00"));
    let draft_error = cancel(draft.id, Some("Lần hai".to_owned()))
        .await
        .expect_err("cancelling cancelled draft must fail");
    assert_dispatch_error(&draft_error, DispatchError::OrderCancelled);
    assert_eq!(Order::find_or_fail(draft.id).await?.cancelled_at, Some(first_time));

    let assigned = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;
    let trip = assign(
        assigned.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    app.travel_to(first_time);
    cancel(assigned.id, Some("Lần đầu".to_owned())).await?;

    app.travel_to(at("2026-12-25T09:30:00+07:00"));
    let trip_error = cancel(assigned.id, Some("Lần hai".to_owned()))
        .await
        .expect_err("cancelling cancelled trip order must fail");
    assert_dispatch_error(&trip_error, DispatchError::OrderCancelled);
    assert_eq!(Trip::find_or_fail(trip.id).await?.cancelled_at, Some(first_time));

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_cancelling_same_order_at_once_keep_only_first_reason(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        let trip = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(
            async || cancel(order.id, Some("Lý do 1".to_owned())).await,
            async || cancel(order.id, Some("Lý do 2".to_owned())).await,
        )
        .await?;

        let error = outcome.expect_err("second concurrent cancel must fail");
        assert_dispatch_error(&error, DispatchError::OrderCancelled);
        let saved_trip = Trip::find_or_fail(trip.id).await?;
        assert_eq!(saved_trip.status, TripStatus::Cancelled);
        assert_eq!(saved_trip.cancel_reason.as_deref(), Some("Lý do 1"));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cancelling_and_starting_at_once_with_cancel_first_rejects_start(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        let trip = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(
            async || cancel(order.id, Some("Khách hủy".to_owned())).await,
            async || change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("start after cancel must fail");
        let status_error = error
            .downcast_ref::<TripStatusError>()
            .unwrap_or_else(|| panic!("expected TripStatusError, got: {error:?}"));
        assert_eq!(
            *status_error,
            TripStatusError::NotAllowed {
                from: TripStatus::Cancelled,
                to: TripStatus::Started,
            }
        );
        let loaded = Order::query().with(Order::trip).find_or_fail(order.id).await?;
        assert_eq!(loaded.status(), OrderStatus::Cancelled);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cancelling_and_starting_at_once_with_start_first_rejects_cancel(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let dispatcher = User::factory().create().await?;
        let order = create_draft_order(&dispatcher).await?;
        let vehicle = Vehicle::factory().create().await?;
        let driver = create_active_driver().await?;
        let trip = assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &dispatcher,
        )
        .await?;
        send(order.id).await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await,
            async || cancel(order.id, Some("Khách hủy".to_owned())).await,
        )
        .await?;

        let error = outcome.expect_err("cancel after start must fail");
        assert_dispatch_error(&error, DispatchError::AlreadyStarted);
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Started);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn cancelling_in_transit_or_completed_order_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;

    let in_transit_order = create_draft_order(&dispatcher).await?;
    let first_vehicle = Vehicle::factory().create().await?;
    let first_driver = create_active_driver().await?;
    let first_trip = assign(
        in_transit_order.id,
        Assignment {
            vehicle_id: first_vehicle.id,
            driver_id: Some(first_driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    change_status(first_trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await?;
    change_status(first_trip.id, TripStatus::Delivering, at("2026-12-25T08:30:00+07:00")).await?;

    let transit_error = cancel(in_transit_order.id, Some("Hủy muộn".to_owned()))
        .await
        .expect_err("cancelling in-transit order must fail");
    assert_dispatch_error(&transit_error, DispatchError::AlreadyStarted);
    let loaded_transit = Order::query()
        .with(Order::trip)
        .find_or_fail(in_transit_order.id)
        .await?;
    assert_eq!(loaded_transit.status(), OrderStatus::InTransit);

    let completed_order = create_draft_order(&dispatcher).await?;
    let second_vehicle = Vehicle::factory().create().await?;
    let second_driver = create_active_driver().await?;
    let second_trip = assign(
        completed_order.id,
        Assignment {
            vehicle_id: second_vehicle.id,
            driver_id: Some(second_driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await?;
    change_status(second_trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await?;
    change_status(second_trip.id, TripStatus::Delivering, at("2026-12-25T08:30:00+07:00")).await?;
    change_status(second_trip.id, TripStatus::Delivered, at("2026-12-25T10:00:00+07:00")).await?;
    change_status(second_trip.id, TripStatus::Completed, at("2026-12-25T11:00:00+07:00")).await?;

    let completed_error = cancel(completed_order.id, Some("Hủy muộn".to_owned()))
        .await
        .expect_err("cancelling completed order must fail");
    assert_dispatch_error(&completed_error, DispatchError::AlreadyStarted);
    let loaded_completed = Order::query()
        .with(Order::trip)
        .find_or_fail(completed_order.id)
        .await?;
    assert_eq!(loaded_completed.status(), OrderStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn assigning_sending_recalling_and_cancelling_order_with_id_above_i64_max_are_not_found(
    _app: Application,
) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let assign_error = assign(
        u64::MAX,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("order id above i64::MAX must fail on assign");
    assert_eq!(assign_error.status(), StatusCode::NOT_FOUND);

    assert_eq!(
        send(u64::MAX).await.expect_err("send must fail").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        recall(u64::MAX).await.expect_err("recall must fail").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        cancel(u64::MAX, None).await.expect_err("cancel must fail").status(),
        StatusCode::NOT_FOUND
    );

    Ok(())
}

#[laravel::test]
async fn creating_order_with_reference_ids_above_i64_max_is_rejected(_app: Application) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup_with_address = || {
        vec![NewStop {
            location_id: None,
            address: Some("34 Lê Lợi".to_owned()),
        }]
    };

    let mut area_id_input = base_new_order(&area, &customer, pickup_with_address(), vec![]);
    area_id_input.area_id = u64::MAX;
    let area_error = create_order(area_id_input, &creator)
        .await
        .expect_err("area_id above i64::MAX must fail");
    assert_dispatch_error(&area_error, DispatchError::InvalidReference);

    let mut customer_id_input = base_new_order(&area, &customer, pickup_with_address(), vec![]);
    customer_id_input.customer_id = u64::MAX;
    let customer_error = create_order(customer_id_input, &creator)
        .await
        .expect_err("customer_id above i64::MAX must fail");
    assert_dispatch_error(&customer_error, DispatchError::InvalidReference);

    let location_input = base_new_order(
        &area,
        &customer,
        vec![NewStop {
            location_id: Some(u64::MAX),
            address: None,
        }],
        vec![],
    );
    let location_error = create_order(location_input, &creator)
        .await
        .expect_err("pickup location_id above i64::MAX must fail");
    assert_dispatch_error(&location_error, DispatchError::InvalidReference);

    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn assigning_with_vehicle_or_driver_id_above_i64_max_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = create_draft_order(&dispatcher).await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let vehicle_error = assign(
        order.id,
        Assignment {
            vehicle_id: u64::MAX,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("vehicle id above i64::MAX must fail");
    assert_dispatch_error(&vehicle_error, DispatchError::InvalidReference);

    let driver_error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(u64::MAX),
            chargeable_weight: None,
            pickup: None,
        },
        &dispatcher,
    )
    .await
    .expect_err("driver id above i64::MAX must fail");
    assert_dispatch_error(&driver_error, DispatchError::InvalidReference);

    assert!(order.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn assigning_with_pickup_location_id_above_i64_max_is_rejected(_app: Application) -> laravel::Result<()> {
    let dispatcher = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let driver = create_active_driver().await?;

    let error = assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: Some(NewStop {
                location_id: Some(u64::MAX),
                address: None,
            }),
        },
        &dispatcher,
    )
    .await
    .expect_err("pickup location id above i64::MAX must fail");

    assert_dispatch_error(&error, DispatchError::InvalidReference);
    assert!(order.trip().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn creating_order_with_cargo_name_or_rate_type_over_255_chars_is_rejected(
    _app: Application,
) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;
    let long_text = "a".repeat(256);

    let mut cargo_name_input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    cargo_name_input.cargo_name = Some(long_text.clone());
    let cargo_name_error = create_order(cargo_name_input, &creator)
        .await
        .expect_err("cargo_name over 255 chars must fail");
    assert_dispatch_error(&cargo_name_error, DispatchError::FieldTooLong);

    let mut rate_type_input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
    rate_type_input.rate_type = Some(long_text);
    let rate_type_error = create_order(rate_type_input, &creator)
        .await
        .expect_err("rate_type over 255 chars must fail");
    assert_dispatch_error(&rate_type_error, DispatchError::FieldTooLong);

    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn creating_order_with_non_positive_or_overflowing_total_weight_is_rejected(
    _app: Application,
) -> laravel::Result<()> {
    let creator = User::factory().create().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let ncts = Location::factory().create().await?;

    for invalid_weight in ["0", "-5", "100000000"] {
        let mut input = base_new_order(&area, &customer, vec![location_stop(&ncts)], vec![]);
        input.total_weight = Some(dec(invalid_weight));

        let error = create_order(input, &creator)
            .await
            .expect_err("invalid total weight must fail");
        assert_dispatch_error(&error, DispatchError::InvalidTotalWeight);
    }

    assert_eq!(Order::query().count().await?, 0);

    Ok(())
}
