use app::models::{
    CheckpointType, Customer, Driver, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripLeg, TripStatus,
    Vehicle,
};
use app::testing::{on_own_database, race, rejected_by};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

#[laravel::test]
async fn an_order_has_one_trip(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    create!(Trip::factory() { order: &order }).await?;

    let constraint = rejected_by(create!(Trip::factory() { order: &order })).await;

    assert_eq!(constraint, "trips_order_id_unique");

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_assigning_one_order_at_once_make_one_trip(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let order = Order::factory().create().await?;
        race(
            async || create!(Trip::factory() { order: &order }).await,
            async || create!(Trip::factory() { order: &order }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "trips_order_id_unique");

    Ok(())
}

#[laravel::test]
async fn a_cargo_trip_needs_an_order(_app: Application) {
    let constraint = rejected_by(create!(Trip::factory() { kind: TripKind::Cargo, order_id: None })).await;

    assert_eq!(constraint, "trips_kind_order_check");
}

#[laravel::test]
async fn empty_and_maintenance_trips_have_no_order(_app: Application) -> laravel::Result<()> {
    for kind in [TripKind::Empty, TripKind::Maintenance] {
        let constraint = rejected_by(create!(Trip::factory() { kind: kind })).await;
        create!(Trip::factory() { kind: kind, order_id: None }).await?;

        assert_eq!(constraint, "trips_kind_order_check");
    }

    Ok(())
}

#[laravel::test]
async fn an_empty_run_is_never_delivering(_app: Application) -> laravel::Result<()> {
    let mut trip = Trip::factory().empty_run().started().create().await?;

    let constraint = rejected_by(update!(trip {
        status: TripStatus::Delivering
    }))
    .await;

    assert_eq!(constraint, "trips_kind_status_check");

    Ok(())
}

#[laravel::test]
async fn a_completed_cargo_trip_needs_a_delivery_time(_app: Application) -> laravel::Result<()> {
    let mut trip = create!(Trip::factory() { status: TripStatus::Delivering }).await?;

    let constraint = rejected_by(update!(trip {
        status: TripStatus::Completed
    }))
    .await;
    update!(trip {
        status: TripStatus::Completed,
        delivered_at: laravel::now()
    })
    .await?;

    assert_eq!(constraint, "trips_delivered_at_check");

    Ok(())
}

#[laravel::test]
async fn a_driver_runs_one_trip_at_a_time(_app: Application) -> laravel::Result<()> {
    for status in [TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered] {
        let driver = Driver::factory().create().await?;
        let delivered_at = (status == TripStatus::Delivered).then(laravel::now);
        create!(Trip::factory() {
            driver: &driver,
            status: status,
            delivered_at: delivered_at,
        })
        .await?;

        let constraint = rejected_by(create!(Trip::factory().started() { driver: &driver })).await;

        assert_eq!(constraint, "trips_one_running_driver_unique", "{status:?}");
    }

    Ok(())
}

#[laravel::test]
async fn a_vehicle_runs_one_trip_at_a_time(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    create!(Trip::factory().delivered() { vehicle: &vehicle }).await?;

    let constraint = rejected_by(create!(Trip::factory().started() { vehicle: &vehicle })).await;

    assert_eq!(constraint, "trips_one_running_vehicle_unique");

    Ok(())
}

#[laravel::test]
async fn a_driver_may_start_a_trip_while_another_waits_for_a_handover(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    create!(Trip::factory() { driver: &driver, status: TripStatus::Handover }).await?;

    let trip = create!(Trip::factory().started() { driver: &driver }).await?;

    assert_eq!(trip.status, TripStatus::Started);

    Ok(())
}

#[laravel::test]
async fn empty_and_maintenance_trips_do_not_overlap_another_running_trip(_app: Application) -> laravel::Result<()> {
    for kind in [TripKind::Empty, TripKind::Maintenance] {
        let driver = Driver::factory().create().await?;
        create!(Trip::factory().started() { driver: &driver }).await?;
        let driver_constraint =
            rejected_by(create!(Trip::factory().started() { kind: kind, order_id: None, driver: &driver })).await;

        let vehicle = Vehicle::factory().create().await?;
        create!(Trip::factory().started() { vehicle: &vehicle }).await?;
        let vehicle_constraint =
            rejected_by(create!(Trip::factory().started() { kind: kind, order_id: None, vehicle: &vehicle })).await;

        assert_eq!(driver_constraint, "trips_one_running_driver_unique", "{kind:?}");
        assert_eq!(vehicle_constraint, "trips_one_running_vehicle_unique", "{kind:?}");
    }

    Ok(())
}

#[laravel::test]
async fn an_order_takes_a_second_pickup(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1 }).await?;
    create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1 }).await?;

    create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 2 }).await?;

    let order = Order::query()
        .with((Order::stops, Order::trip))
        .find_or_fail(order.id)
        .await?;
    let pickups = order.stops.iter().filter(|stop| stop.kind == StopKind::Pickup).count();
    assert_eq!((pickups, order.stops.len()), (2, 3));
    assert_eq!(order.trip.as_ref().expect("the trip").updated_at, trip.updated_at);

    Ok(())
}

#[laravel::test]
async fn stops_of_one_kind_have_their_own_sequence(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup, sequence: 1 }).await?;

    let constraint = rejected_by(create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
    }))
    .await;

    assert_eq!(constraint, "route_stops_order_id_kind_sequence_unique");

    Ok(())
}

#[laravel::test]
async fn two_stops_swap_places_in_one_write(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let first = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 1 }).await?;
    let second = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery, sequence: 2 }).await?;

    db::query!("UPDATE route_stops SET sequence = 3 - sequence WHERE order_id = {order.id} AND kind = 'delivery'")
        .update()
        .await?;

    assert_eq!(RouteStop::find_or_fail(first.id).await?.sequence, 2);
    assert_eq!(RouteStop::find_or_fail(second.id).await?.sequence, 1);

    Ok(())
}

#[laravel::test]
async fn a_pickup_belongs_to_an_order_not_a_trip(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;

    let constraint = rejected_by(create!(RouteStop::factory() {
        kind: StopKind::Pickup,
        order_id: None,
        trip: &trip,
    }))
    .await;

    assert_eq!(constraint, "route_stops_kind_owner_check");

    Ok(())
}

#[laravel::test]
async fn a_stop_has_only_one_owner(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;

    let constraint = rejected_by(create!(RouteStop::factory() { kind: StopKind::Delivery, trip: &trip })).await;

    assert_eq!(constraint, "route_stops_owner_check");

    Ok(())
}

#[laravel::test]
async fn an_empty_run_has_a_start_and_an_end(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().empty_run().create().await?;
    for kind in [StopKind::Start, StopKind::End] {
        create!(RouteStop::factory() { kind: kind, order_id: None, trip: &trip }).await?;
    }

    let trip = Trip::query().with(Trip::stops).find_or_fail(trip.id).await?;

    assert_eq!(trip.stops.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_trip_code_uses_the_vietnamese_date(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-01T01:00:00+07:00"));

    let trip = Trip::factory().create().await?;

    let number = trip
        .trip_code
        .strip_prefix("CD-2026-12-01-")
        .expect("the Vietnamese date");
    assert!(number.parse::<u64>().is_ok(), "{}", trip.trip_code);

    Ok(())
}

#[laravel::test]
async fn orders_get_their_own_codes(_app: Application) -> laravel::Result<()> {
    let first = Order::factory().create().await?;
    let second = Order::factory().create().await?;

    for order in [&first, &second] {
        let number = order.order_code.strip_prefix("ASG-").expect("the prefix");
        assert!(number.parse::<u64>().is_ok(), "{}", order.order_code);
    }
    assert_ne!(first.order_code, second.order_code);

    Ok(())
}

#[laravel::test]
async fn a_given_trip_code_is_kept(_app: Application) -> laravel::Result<()> {
    let trip = create!(Trip::factory() { trip_code: "CD-2026-11-05-812" }).await?;

    assert_eq!(trip.trip_code, "CD-2026-11-05-812");

    Ok(())
}

#[laravel::test]
async fn order_and_trip_codes_are_unique_and_not_blank(_app: Application) -> laravel::Result<()> {
    create!(Order::factory() { order_code: "ASG-999001" }).await?;
    let dup_order = rejected_by(create!(Order::factory() { order_code: "ASG-999001" })).await;
    let blank_order = rejected_by(create!(Order::factory() { order_code: "   " })).await;

    create!(Trip::factory() { trip_code: "CD-2026-12-01-999001" }).await?;
    let dup_trip = rejected_by(create!(Trip::factory() { trip_code: "CD-2026-12-01-999001" })).await;
    let blank_trip = rejected_by(create!(Trip::factory() { trip_code: "" })).await;

    assert_eq!(dup_order, "orders_order_code_unique");
    assert_eq!(blank_order, "orders_order_code_not_blank_check");
    assert_eq!(dup_trip, "trips_trip_code_unique");
    assert_eq!(blank_trip, "trips_trip_code_not_blank_check");

    Ok(())
}

#[laravel::test]
async fn an_unstarted_trip_can_be_deleted_and_its_order_stays(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let order_id = trip.order_id.expect("a cargo trip has an order");

    trip.delete().await?;

    assert!(Order::find(order_id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn an_order_with_a_trip_and_a_customer_with_an_order_stay(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() { customer: &customer }).await?;
    create!(Trip::factory() { order: &order }).await?;

    assert_eq!(rejected_by(order.delete()).await, "trips_order_id_foreign");
    assert_eq!(rejected_by(customer.delete()).await, "orders_customer_id_foreign");

    Ok(())
}

#[laravel::test]
async fn arriving_at_a_stop_is_recorded_once(_app: Application) -> laravel::Result<()> {
    let stop = RouteStop::factory().create().await?;
    let trip = create!(Trip::factory() { order_id: stop.order_id }).await?;
    let first = create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
    })
    .await?;

    let constraint = rejected_by(create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
    }))
    .await;

    assert_eq!(constraint, "trip_checkpoints_once_per_stop_unique");
    assert_eq!(
        TripCheckpoint::find_or_fail(first.id).await?.occurred_at,
        first.occurred_at
    );

    Ok(())
}

#[laravel::test]
async fn a_trip_starts_once(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let stop = create!(RouteStop::factory() { order_id: trip.order_id }).await?;
    create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::Started }).await?;

    let duplicate = rejected_by(create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
    }))
    .await;
    let started_with_stop = rejected_by(create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &stop,
        checkpoint_type: CheckpointType::Started,
    }))
    .await;
    let arrival_without_stop = rejected_by(create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::ArrivedPickup,
    }))
    .await;

    assert_eq!(duplicate, "trip_checkpoints_once_per_stop_unique");
    assert_eq!(started_with_stop, "trip_checkpoints_stop_id_check");
    assert_eq!(arrival_without_stop, "trip_checkpoints_stop_id_check");

    Ok(())
}

#[laravel::test]
async fn each_pickup_has_its_own_arrival(_app: Application) -> laravel::Result<()> {
    let order = Order::factory().create().await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    for sequence in [1, 2] {
        let stop = create!(RouteStop::factory() { order: &order, sequence: sequence }).await?;
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: &stop,
            checkpoint_type: CheckpointType::ArrivedPickup,
        })
        .await?;
    }

    let trip = Trip::query().with(Trip::checkpoints).find_or_fail(trip.id).await?;

    assert_eq!(trip.checkpoints.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_trip_may_change_drivers_twice(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    for _ in 0..2 {
        create!(TripCheckpoint::factory() { trip: &trip, checkpoint_type: CheckpointType::DriverSwap }).await?;
    }

    let trip = Trip::query().with(Trip::checkpoints).find_or_fail(trip.id).await?;

    assert_eq!(trip.checkpoints.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_checkpoint_needs_a_trip(_app: Application) {
    let message = rejected_by(
        db::query!("INSERT INTO trip_checkpoints (checkpoint_type, occurred_at) VALUES ('started', now())").insert(),
    )
    .await;

    assert!(message.contains("\"trip_id\""), "{message}");
}

#[laravel::test]
async fn a_trip_that_ran_stays(_app: Application) -> laravel::Result<()> {
    let started = Trip::factory().create().await?;
    create!(TripCheckpoint::factory() { trip: &started }).await?;
    let driven = Trip::factory().create().await?;
    create!(TripLeg::factory() { trip: &driven }).await?;

    assert_eq!(rejected_by(started.delete()).await, "trip_checkpoints_trip_id_foreign");
    assert_eq!(rejected_by(driven.delete()).await, "trip_legs_trip_id_foreign");

    Ok(())
}

#[laravel::test]
async fn a_visited_stop_stays(_app: Application) -> laravel::Result<()> {
    let stop = RouteStop::factory().create().await?;
    create!(TripCheckpoint::factory() { stop: &stop, checkpoint_type: CheckpointType::ArrivedPickup }).await?;

    let constraint = rejected_by(stop.delete()).await;

    assert_eq!(constraint, "trip_checkpoints_stop_id_foreign");

    Ok(())
}
