use app::actions::trips;
use app::jobs::charges::{
    CalculateTripCharge, RecalculateCustomerCharges, RecalculateScope, RecalculateWaitingAfterBenchmarkChange,
};
use app::models::{
    Area, CargoType, CheckpointType, Customer, FreightRate, FreightRateTier, Location, Order, RouteStop,
    RouteTravelTime, StopKind, Trip, TripCharge, TripCheckpoint, TripSettlement, TripStatus, Vehicle, VehicleType,
    WaitingFeeRate, WaitingFeeTier, Zone,
};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn tons(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

async fn setup_trip_with_waiting_checkpoints(
    customer: &Customer,
    area: &Area,
    origin_zone: &Zone,
    dest_zone: &Zone,
    pickup_loc: &Location,
    delivery_loc: &Location,
) -> laravel::Result<Trip> {
    let _ = (origin_zone, dest_zone);
    let vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Normal,
        load_capacity: tons("10"),
    })
    .await?;
    let order = create!(Order::factory() {
        area: area,
        customer: customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: pickup_loc,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: delivery_loc,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-06-15T12:00:00+07:00"),
    })
    .await?;

    // Pickup 08:00 -> 08:30 (30'), travel 08:30 -> 10:00 (90'), unloading 10:00 -> 10:50 (50')
    for (stop, cp_type, time) in [
        (&pickup_stop, CheckpointType::ArrivedPickup, "2026-06-15T08:00:00+07:00"),
        (&pickup_stop, CheckpointType::LeftPickup, "2026-06-15T08:30:00+07:00"),
        (
            &delivery_stop,
            CheckpointType::ArrivedDelivery,
            "2026-06-15T10:00:00+07:00",
        ),
        (&delivery_stop, CheckpointType::Completed, "2026-06-15T10:50:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: cp_type,
            occurred_at: at(time),
        })
        .await?;
    }

    Ok(trip)
}

#[laravel::test]
async fn calculate_trip_charge_job_prices_open_trip_and_skips_manual_or_settled(
    app: Application,
) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;

    let rate = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin_zone,
        destination_zone: &dest_zone,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("10"),
        price: vnd(1_500_000),
    })
    .await?;

    let open =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    app.job(CalculateTripCharge { trip_id: open.id })
        .await
        .assert_succeeded();

    let open_charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(open.id))
        .first_or_fail()
        .await?;
    assert_eq!(open_charge.total, vnd(1_500_000));

    // Manually edited trip is skipped
    let manual =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    create!(TripCharge::factory() {
        trip: &manual,
        customer: &customer,
        adjusted_price: vnd(999_000),
        subtotal: vnd(999_000),
        total: vnd(999_000),
        manually_updated_at: laravel::now(),
    })
    .await?;
    app.job(CalculateTripCharge { trip_id: manual.id })
        .await
        .assert_succeeded();
    let manual_charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(manual.id))
        .first_or_fail()
        .await?;
    assert_eq!(manual_charge.total, vnd(999_000));

    // Settled trip is skipped
    let settled =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    create!(TripCharge::factory() {
        trip: &settled,
        customer: &customer,
        adjusted_price: vnd(888_000),
        subtotal: vnd(888_000),
        total: vnd(888_000),
    })
    .await?;
    create!(TripSettlement::factory() {
        trip: &settled,
        customer: &customer,
        adjusted_price: vnd(888_000),
        subtotal: vnd(888_000),
        vat_percent: tons("0"),
        vat_amount: vnd(0),
        total: vnd(888_000),
    })
    .await?;
    app.job(CalculateTripCharge { trip_id: settled.id })
        .await
        .assert_succeeded();
    let settled_charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(settled.id))
        .first_or_fail()
        .await?;
    assert_eq!(settled_charge.total, vnd(888_000));

    Ok(())
}

#[laravel::test]
async fn recalculate_customer_charges_respects_scope_and_skips_manual_or_settled(
    app: Application,
) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let other_customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;

    let rate = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin_zone,
        destination_zone: &dest_zone,
    })
    .await?;
    let mut tier = create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("10"),
        price: vnd(1_000_000),
    })
    .await?;

    let open =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    let manual =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    let settled =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    let other = setup_trip_with_waiting_checkpoints(
        &other_customer,
        &area,
        &origin_zone,
        &dest_zone,
        &pickup_loc,
        &delivery_loc,
    )
    .await?;

    for trip in [&open, &manual, &settled] {
        app.job(CalculateTripCharge { trip_id: trip.id })
            .await
            .assert_succeeded();
    }
    create!(TripCharge::factory() {
        trip: &other,
        customer: &other_customer,
        adjusted_price: vnd(500_000),
        subtotal: vnd(500_000),
        total: vnd(500_000),
    })
    .await?;

    let mut manual_charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(manual.id))
        .first_or_fail()
        .await?;
    update!(manual_charge {
        manually_updated_at: laravel::now()
    })
    .await?;

    create!(TripSettlement::factory() {
        trip: &settled,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        vat_percent: tons("0"),
        vat_amount: vnd(0),
        total: vnd(1_000_000),
    })
    .await?;

    // Update freight price and run Freight scope
    update!(tier { price: vnd(1_350_000) }).await?;

    app.job(RecalculateCustomerCharges {
        customer_id: customer.id,
        scope: RecalculateScope::Freight,
    })
    .await
    .assert_succeeded();

    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(open.id))
            .first_or_fail()
            .await?
            .total,
        vnd(1_350_000)
    );
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(manual.id))
            .first_or_fail()
            .await?
            .total,
        vnd(1_000_000)
    );
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(settled.id))
            .first_or_fail()
            .await?
            .total,
        vnd(1_000_000)
    );
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(other.id))
            .first_or_fail()
            .await?
            .total,
        vnd(500_000)
    );

    // Add waiting rate and run Waiting scope
    let wait_rate = create!(WaitingFeeRate::factory() {
        customer: &customer,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &wait_rate,
        tonnage: tons("10"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    app.job(RecalculateCustomerCharges {
        customer_id: customer.id,
        scope: RecalculateScope::Waiting,
    })
    .await
    .assert_succeeded();

    let open_after_wait = TripCharge::query()
        .filter(TripCharge::trip_id.eq(open.id))
        .first_or_fail()
        .await?;
    assert_eq!(open_after_wait.waiting_fee, vnd(100_000));
    assert_eq!(open_after_wait.total, vnd(1_450_000));

    Ok(())
}

#[laravel::test]
async fn benchmark_change_job_updates_only_unsettled_non_manual_trips(app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;

    let wait_rate = create!(WaitingFeeRate::factory() {
        customer: &customer,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &wait_rate,
        tonnage: tons("10"),
        fee: vnd(100_000),
        free_minutes: 60,
    })
    .await?;

    let open =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    let manual =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;
    let settled =
        setup_trip_with_waiting_checkpoints(&customer, &area, &origin_zone, &dest_zone, &pickup_loc, &delivery_loc)
            .await?;

    for trip in [&open, &manual, &settled] {
        app.job(CalculateTripCharge { trip_id: trip.id })
            .await
            .assert_succeeded();
    }

    let mut manual_charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(manual.id))
        .first_or_fail()
        .await?;
    update!(manual_charge {
        manually_updated_at: laravel::now()
    })
    .await?;

    create!(TripSettlement::factory() {
        trip: &settled,
        customer: &customer,
        adjusted_price: None::<Decimal>,
        waiting_fee: vnd(0),
        other_fees_total: vnd(0),
        subtotal: vnd(0),
        vat_percent: tons("0"),
        vat_amount: vnd(0),
        total: vnd(0),
    })
    .await?;

    // Add 60-min benchmark so 90' travel yields 30' queue -> 50' + 30' = 80' -> 20' billable -> 100.000 đ
    create!(RouteTravelTime::factory() {
        from_location: &pickup_loc,
        to_location: &delivery_loc,
        standard_minutes: 60_i16,
    })
    .await?;

    app.job(RecalculateWaitingAfterBenchmarkChange).await.assert_succeeded();

    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(open.id))
            .first_or_fail()
            .await?
            .waiting_fee,
        vnd(100_000)
    );
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(manual.id))
            .first_or_fail()
            .await?
            .waiting_fee,
        vnd(0)
    );
    assert_eq!(
        TripCharge::query()
            .filter(TripCharge::trip_id.eq(settled.id))
            .first_or_fail()
            .await?
            .waiting_fee,
        vnd(0)
    );

    Ok(())
}

#[laravel::test]
async fn delivering_a_cargo_trip_dispatches_calculate_trip_charge_once(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    let vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Normal,
        load_capacity: tons("10"),
    })
    .await?;
    let trip = create!(Trip::factory() {
        vehicle: &vehicle,
        status: TripStatus::Delivering,
    })
    .await?;

    trips::change_status(trip.id, TripStatus::Delivered, at("2026-06-15T10:00:00+07:00")).await?;

    queue.assert_pushed_times::<CalculateTripCharge>(1);

    Ok(())
}

#[laravel::test]
async fn batch_recalculate_jobs_deduplicate_via_unique_id(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    for _ in 0..100 {
        RecalculateWaitingAfterBenchmarkChange.dispatch().await?;
    }
    queue.assert_pushed_times::<RecalculateWaitingAfterBenchmarkChange>(1);

    for _ in 0..5 {
        RecalculateCustomerCharges {
            customer_id: 42,
            scope: RecalculateScope::Freight,
        }
        .dispatch()
        .await?;
    }
    RecalculateCustomerCharges {
        customer_id: 42,
        scope: RecalculateScope::Waiting,
    }
    .dispatch()
    .await?;
    RecalculateCustomerCharges {
        customer_id: 99,
        scope: RecalculateScope::Freight,
    }
    .dispatch()
    .await?;

    queue.assert_pushed_times::<RecalculateCustomerCharges>(3);

    Ok(())
}
