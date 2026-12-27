use app::actions::charges::{ChargeError, calculate, refresh_waiting, set_waiting_mode};
use app::admin::resources::RouteTravelTimeResource;
use app::jobs::charges::RecalculateWaitingAfterBenchmarkChange;
use app::models::{
    Area, CargoType, CheckpointType, Customer, FeeCalcMethod, FeeRate, FeeRatePlace, FeeType, FreightRate,
    FreightRateTier, Location, LocationMatchMode, Order, OrderType, PricingMethod, RouteStop, RouteTravelTime,
    StopKind, Trip, TripCharge, TripChargeFee, TripChargeNote, TripChargeWait, TripCheckpoint, TripSettlement,
    TripStatus, User, Vehicle, VehicleType, WaitingFeeRate, WaitingFeeTier, WaitingMode, WaitingStops, Zone,
};
use app::testing::{on_own_database, overlap};
use halogen::ResourceHooks;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn tons(value: &str) -> Decimal {
    value.parse().expect("valid tons")
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn assert_charge_error(error: &laravel::Error, expected: ChargeError) {
    let actual = error
        .downcast_ref::<ChargeError>()
        .unwrap_or_else(|| panic!("expected ChargeError::{expected:?}, got: {error:?}"));
    assert_eq!(*actual, expected);
}

struct TripFixture {
    customer: Customer,
    area: Area,
    origin_zone: Zone,
    dest_zone: Zone,
    pickup_loc: Location,
    delivery_loc: Location,
    order: Order,
    trip: Trip,
    pickup_stop: RouteStop,
    delivery_stop: RouteStop,
}

async fn setup_cargo_trip(
    vehicle_type: VehicleType,
    load_capacity: &str,
    cargo_type: CargoType,
    planned_loading_at: Timestamp,
) -> laravel::Result<TripFixture> {
    let customer = Customer::factory().create().await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc = create!(Location::factory() { zone: &dest_zone }).await?;
    let vehicle = create!(Vehicle::factory() {
        vehicle_type: vehicle_type,
        load_capacity: tons(load_capacity),
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        cargo_type: cargo_type,
        planned_loading_at: planned_loading_at,
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_loc,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_loc,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: planned_loading_at,
    })
    .await?;

    Ok(TripFixture {
        customer,
        area,
        origin_zone,
        dest_zone,
        pickup_loc,
        delivery_loc,
        order,
        trip,
        pickup_stop,
        delivery_stop,
    })
}

#[laravel::test]
async fn dgr_order_falls_back_to_reverse_gcr_freight_rate(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Dgr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let rate = create!(FreightRate::factory() {
        customer: &f.customer,
        origin_zone: &f.dest_zone,
        destination_zone: &f.origin_zone,
        cargo_type: CargoType::Gcr,
        effective_from: date(2026, 1, 1),
        effective_to: date(2026, 12, 31),
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("10"),
        price: vnd(1_250_000),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;

    assert_eq!(charge.freight_rate_id, Some(rate.id));
    assert_eq!(charge.base_price, Some(vnd(1_250_000)));
    assert_eq!(charge.adjusted_price, Some(vnd(1_250_000)));
    assert_eq!(charge.total, vnd(1_250_000));

    Ok(())
}

#[laravel::test]
async fn freight_rate_switches_at_01_00_vietnam_time_on_first_day_of_month(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(VehicleType::Normal, "10", CargoType::Gcr, at("2026-06-30T18:00:00Z")).await?;

    let old_rate = create!(FreightRate::factory() {
        customer: &f.customer,
        origin_zone: &f.origin_zone,
        destination_zone: &f.dest_zone,
        effective_from: date(2026, 1, 1),
        effective_to: date(2026, 6, 30),
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &old_rate,
        tonnage: tons("10"),
        price: vnd(1_000_000),
    })
    .await?;

    let new_rate = create!(FreightRate::factory() {
        customer: &f.customer,
        origin_zone: &f.origin_zone,
        destination_zone: &f.dest_zone,
        effective_from: date(2026, 7, 1),
        effective_to: date(2026, 12, 31),
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &new_rate,
        tonnage: tons("10"),
        price: vnd(1_200_000),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;

    assert_eq!(charge.freight_rate_id, Some(new_rate.id));
    assert_eq!(charge.base_price, Some(vnd(1_200_000)));

    Ok(())
}

#[laravel::test]
async fn missing_freight_rate_leaves_base_price_empty_without_error(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let charge = calculate(f.trip.id).await?;

    assert_eq!(charge.freight_rate_id, None);
    assert_eq!(charge.base_price, None);
    assert_eq!(charge.adjusted_price, None);
    assert_eq!(charge.total, vnd(0));

    Ok(())
}

#[laravel::test]
async fn vehicle_specific_tier_takes_priority_over_generic_tier(_app: Application) -> laravel::Result<()> {
    let bat_wing = setup_cargo_trip(
        VehicleType::BatWing,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let rate = create!(FreightRate::factory() {
        customer: &bat_wing.customer,
        origin_zone: &bat_wing.origin_zone,
        destination_zone: &bat_wing.dest_zone,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("10"),
        vehicle_type: None::<VehicleType>,
        price: vnd(2_125_000),
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("10"),
        vehicle_type: VehicleType::BatWing,
        price: vnd(2_645_000),
    })
    .await?;

    let bat_wing_charge = calculate(bat_wing.trip.id).await?;
    assert_eq!(bat_wing_charge.base_price, Some(vnd(2_645_000)));

    let normal_vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Normal,
        load_capacity: tons("10"),
    })
    .await?;
    let normal_order = create!(Order::factory() {
        area: &bat_wing.area,
        customer: &bat_wing.customer,
        planned_loading_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;
    create!(RouteStop::factory() {
        order: &normal_order,
        kind: StopKind::Pickup,
        location: &bat_wing.pickup_loc,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &normal_order,
        kind: StopKind::Delivery,
        location: &bat_wing.delivery_loc,
    })
    .await?;
    let normal_trip = create!(Trip::factory() {
        order: &normal_order,
        vehicle: &normal_vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;

    let normal_charge = calculate(normal_trip.id).await?;
    assert_eq!(normal_charge.base_price, Some(vnd(2_125_000)));

    Ok(())
}

#[laravel::test]
async fn weight_range_rate_sums_delivery_notes_at_range_boundaries(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let rate = create!(FreightRate::factory() {
        customer: &f.customer,
        origin_zone: &f.origin_zone,
        destination_zone: &f.dest_zone,
        pricing_method: PricingMethod::ByWeightRange,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: None::<Decimal>,
        from_ton: tons("3"),
        to_ton: tons("4"),
        price: vnd(800_000),
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: None::<Decimal>,
        from_ton: tons("4"),
        to_ton: tons("7"),
        price: vnd(1_200_000),
    })
    .await?;

    let existing = create!(TripCharge::factory() {
        trip: &f.trip,
        customer: &f.customer,
    })
    .await?;
    create!(TripChargeNote::factory() {
        trip_charge: &existing,
        sequence: 1,
        chargeable_kg: tons("4000"),
    })
    .await?;
    create!(TripChargeNote::factory() {
        trip_charge: &existing,
        sequence: 2,
        chargeable_kg: tons("7000"),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    assert_eq!(charge.base_price, Some(vnd(2_400_000)));

    Ok(())
}

#[laravel::test]
async fn free_waiting_rate_in_nba_zone_exempts_pickup_while_charging_delivery(
    _app: Application,
) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let general = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        stop_kind: WaitingStops::Both,
        block_minutes: 60,
        grace_minutes: 29,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &general,
        tonnage: tons("10"),
        fee: vnd(100_000),
        free_minutes: 60,
    })
    .await?;

    let nba_free = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        zone: &f.origin_zone,
        stop_kind: WaitingStops::Pickup,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &nba_free,
        tonnage: None::<Decimal>,
        fee: vnd(0),
        free_minutes: 0,
    })
    .await?;

    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.pickup_stop,
        checkpoint_type: CheckpointType::LeftPickup,
        occurred_at: at("2026-06-15T10:30:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-15T11:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-15T13:10:00+07:00"),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    let charge = TripCharge::query()
        .with(TripCharge::waits)
        .find_or_fail(charge.id)
        .await?;

    assert_eq!(charge.waiting_fee, vnd(100_000));
    let pickup_wait = charge
        .waits
        .iter()
        .find(|w| w.stop_id == f.pickup_stop.id)
        .expect("pickup wait");
    assert_eq!(pickup_wait.waiting_fee_rate_id, Some(nba_free.id));
    assert_eq!(pickup_wait.unit_price, Some(vnd(0)));

    let delivery_wait = charge
        .waits
        .iter()
        .find(|w| w.stop_id == f.delivery_stop.id)
        .expect("delivery wait");
    assert_eq!(delivery_wait.billable_minutes, 70);
    assert_eq!(delivery_wait.unit_price, Some(vnd(100_000)));

    Ok(())
}

#[laravel::test]
async fn benchmark_travel_time_adds_queue_minutes_or_loading_for_excess_travel_area(
    _app: Application,
) -> laravel::Result<()> {
    let normal = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;
    create!(RouteTravelTime::factory() {
        from_location: &normal.pickup_loc,
        to_location: &normal.delivery_loc,
        standard_minutes: 60_i16,
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &normal.trip,
        stop: &normal.pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &normal.trip,
        stop: &normal.pickup_stop,
        checkpoint_type: CheckpointType::LeftPickup,
        occurred_at: at("2026-06-15T08:30:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &normal.trip,
        stop: &normal.delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-15T09:56:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &normal.trip,
        stop: &normal.delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-15T10:46:00+07:00"),
    })
    .await?;

    let charge = calculate(normal.trip.id).await?;
    let waits = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge.id))
        .get()
        .await?;
    let delivery_wait = waits
        .iter()
        .find(|w| w.stop_id == normal.delivery_stop.id)
        .expect("delivery wait");
    assert_eq!((delivery_wait.service_minutes, delivery_wait.queue_minutes), (50, 26));

    // Excess travel as loading on HHHK area with 1 delivery stop
    let mut asg_area = normal.area;
    update!(asg_area {
        excess_travel_as_loading: true
    })
    .await?;
    let mut order = normal.order;
    update!(order {
        order_type: OrderType::Hhhk
    })
    .await?;

    // Set travel to 90 minutes (08:30 -> 10:00)
    let mut arrived_delivery = TripCheckpoint::query()
        .filter(
            TripCheckpoint::trip_id.eq(normal.trip.id)
                & TripCheckpoint::checkpoint_type.eq(CheckpointType::ArrivedDelivery),
        )
        .first_or_fail()
        .await?;
    update!(arrived_delivery {
        occurred_at: at("2026-06-15T10:00:00+07:00")
    })
    .await?;

    let changed = refresh_waiting(normal.trip.id).await?;
    let _ = changed;
    let waits = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge.id))
        .get()
        .await?;
    let pickup_wait = waits
        .iter()
        .find(|w| w.stop_id == normal.pickup_stop.id)
        .expect("pickup wait");
    let delivery_wait = waits
        .iter()
        .find(|w| w.stop_id == normal.delivery_stop.id)
        .expect("delivery wait");
    assert_eq!((pickup_wait.service_minutes, pickup_wait.queue_minutes), (60, 0));
    assert_eq!(delivery_wait.queue_minutes, 0);

    Ok(())
}

#[laravel::test]
async fn engine_on_off_stops_stay_unselected_until_set_waiting_mode(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Cold,
        "1.25",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let engine_on = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        waiting_mode: WaitingMode::EngineOn,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_on,
        tonnage: tons("1.25"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    let engine_off = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        waiting_mode: WaitingMode::EngineOff,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_off,
        tonnage: tons("1.25"),
        fee: vnd(50_000),
        free_minutes: 60,
    })
    .await?;

    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-15T11:30:00+07:00"),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    assert_eq!(charge.waiting_fee, vnd(0));

    let delivery_wait = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge.id) & TripChargeWait::stop_id.eq(f.delivery_stop.id))
        .first_or_fail()
        .await?;
    assert_eq!(delivery_wait.waiting_mode, None);
    assert_eq!(delivery_wait.service_minutes, 90);

    let updated = set_waiting_mode(delivery_wait.id, WaitingMode::EngineOff).await?;
    assert_eq!(updated.waiting_fee, vnd(50_000));
    assert_eq!(updated.waiting_minutes, 30);

    // Recalculate keeps accountant's selected mode
    let recalculated = calculate(f.trip.id).await?;
    assert_eq!(recalculated.waiting_fee, vnd(50_000));

    Ok(())
}

#[laravel::test]
async fn chosen_waiting_mode_without_a_matching_rate_charges_nothing(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Cold,
        "1.25",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    // Only an engine-on rate exists; there is no engine-off rate to fall back to.
    let engine_on = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        waiting_mode: WaitingMode::EngineOn,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_on,
        tonnage: tons("1.25"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-15T11:30:00+07:00"),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    let delivery_wait = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge.id) & TripChargeWait::stop_id.eq(f.delivery_stop.id))
        .first_or_fail()
        .await?;

    // Accountant picks engine-off, but no engine-off rate matches this tonnage.
    let updated = set_waiting_mode(delivery_wait.id, WaitingMode::EngineOff).await?;
    assert_eq!(updated.waiting_fee, vnd(0));
    assert_eq!(updated.waiting_minutes, 0);

    let refreshed_wait = TripChargeWait::find_or_fail(delivery_wait.id).await?;
    assert_eq!(refreshed_wait.waiting_mode, Some(WaitingMode::EngineOff));
    assert_eq!(refreshed_wait.unit_price, None);
    assert_eq!(refreshed_wait.billable_minutes, 0);

    Ok(())
}

#[laravel::test]
async fn auto_zero_fee_overrides_generic_fee_and_manual_fees_are_preserved(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let loading = create!(FeeType::factory() { name: "Bốc xếp" }).await?;
    let highway = create!(FeeType::factory() { name: "Vé cao tốc" }).await?;

    create!(FeeRate::factory() {
        fee_type: &loading,
        customer_id: None::<u64>,
        calc_method: FeeCalcMethod::Fixed,
        amount: vnd(200_000),
        auto_apply: true,
        location_match_mode: LocationMatchMode::Any,
    })
    .await?;

    let nba_free = create!(FeeRate::factory() {
        fee_type: &loading,
        customer_id: None::<u64>,
        calc_method: FeeCalcMethod::Fixed,
        amount: vnd(0),
        auto_apply: true,
        location_match_mode: LocationMatchMode::Delivery,
    })
    .await?;
    create!(FeeRatePlace::factory() {
        fee_rate: &nba_free,
        zone: &f.dest_zone,
    })
    .await?;

    let existing = create!(TripCharge::factory() {
        trip: &f.trip,
        customer: &f.customer,
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &existing,
        fee_type: &highway,
        amount: vnd(90_000),
        is_auto: false,
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    let fees = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(charge.id))
        .get()
        .await?;

    assert_eq!(charge.other_fees_total, vnd(90_000));
    let loading_fee = fees
        .iter()
        .find(|fee| fee.fee_type_id == loading.id)
        .expect("loading auto fee row");
    assert_eq!(loading_fee.amount, vnd(0));
    assert!(loading_fee.is_auto);

    let manual_fee = fees
        .iter()
        .find(|fee| fee.fee_type_id == highway.id)
        .expect("manual highway fee");
    assert_eq!(manual_fee.amount, vnd(90_000));
    assert!(!manual_fee.is_auto);

    Ok(())
}

#[laravel::test]
async fn settled_trip_and_non_cargo_trip_are_rejected(_app: Application) -> laravel::Result<()> {
    let empty_trip = Trip::factory().empty_run().create().await?;
    let non_cargo_err = calculate(empty_trip.id).await.expect_err("empty run cannot be priced");
    assert_charge_error(&non_cargo_err, ChargeError::NotCargoTrip);

    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;
    let charge = create!(TripCharge::factory() {
        trip: &f.trip,
        customer: &f.customer,
        adjusted_price: vnd(1_834_000),
        subtotal: vnd(1_834_000),
        vat_percent: tons("8"),
        vat_amount: vnd(146_720),
        total: vnd(1_980_720),
    })
    .await?;
    create!(TripSettlement::factory() {
        trip: &f.trip,
        customer: &f.customer,
        total: vnd(1_980_720),
    })
    .await?;

    let settled_err = calculate(f.trip.id)
        .await
        .expect_err("settled trip must refuse recalculate");
    assert_charge_error(&settled_err, ChargeError::AlreadySettled);

    let refresh_err = refresh_waiting(f.trip.id)
        .await
        .expect_err("settled trip must refuse refresh_waiting");
    assert_charge_error(&refresh_err, ChargeError::AlreadySettled);

    let saved = TripCharge::find_or_fail(charge.id).await?;
    assert_eq!(saved.total, vnd(1_980_720));

    Ok(())
}

#[laravel::test]
async fn concurrent_recalculate_waits_for_settlement_and_is_rejected(_app: Application) -> laravel::Result<()> {
    let err = on_own_database(async || {
        let f = setup_cargo_trip(
            VehicleType::Normal,
            "10",
            CargoType::Gcr,
            at("2026-06-15T08:00:00+07:00"),
        )
        .await?;
        let _charge = calculate(f.trip.id).await?;

        overlap(
            async || create!(TripSettlement::factory() { trip: &f.trip, customer: &f.customer }).await,
            async || calculate(f.trip.id).await,
        )
        .await
    })
    .await?
    .expect_err("recalculate after concurrent settlement must fail");

    assert_charge_error(&err, ChargeError::AlreadySettled);

    Ok(())
}

#[laravel::test]
async fn multi_delivery_stops_chain_travel_benchmarks_and_compute_full_totals(
    _app: Application,
) -> laravel::Result<()> {
    let customer = create!(Customer::factory() {
        fuel_adjustment_percent: tons("3.5"),
    })
    .await?;
    let area = Area::factory().create().await?;
    let origin_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone_1 = create!(Zone::factory() { area: &area }).await?;
    let dest_zone_2 = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() { zone: &origin_zone }).await?;
    let delivery_loc_1 = create!(Location::factory() { zone: &dest_zone_1 }).await?;
    let delivery_loc_2 = create!(Location::factory() { zone: &dest_zone_2 }).await?;
    let vehicle = create!(Vehicle::factory() {
        vehicle_type: VehicleType::Normal,
        load_capacity: tons("10"),
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-06-15T08:00:00+07:00"),
    })
    .await?;
    let pickup = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_loc,
    })
    .await?;
    let delivery_1 = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_loc_1,
    })
    .await?;
    let delivery_2 = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 2,
        location: &delivery_loc_2,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Delivered,
        delivered_at: at("2026-06-15T14:00:00+07:00"),
    })
    .await?;

    let freight = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin_zone,
        destination_zone: &dest_zone_1,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &freight,
        tonnage: tons("10"),
        price: vnd(1_250_000),
    })
    .await?;

    let wait_rate = create!(WaitingFeeRate::factory() {
        customer: &customer,
        block_minutes: 60,
        grace_minutes: 29,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &wait_rate,
        tonnage: tons("10"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    create!(RouteTravelTime::factory() {
        from_location: &pickup_loc,
        to_location: &delivery_loc_1,
        standard_minutes: 60_i16,
    })
    .await?;
    create!(RouteTravelTime::factory() {
        from_location: &delivery_loc_1,
        to_location: &delivery_loc_2,
        standard_minutes: 30_i16,
    })
    .await?;

    // Pickup 08:00 -> 08:30 (30'), travel 08:30 -> 09:50 (80', excess 20'),
    // D1 09:50 -> 10:30 (40' + 20' = 60', billable 30'),
    // travel 10:30 -> 11:20 (50', excess 20'),
    // D2 11:20 -> 12:10 (50' + 20' = 70', billable 40').
    // Total billable = 70' -> 1 block (100.000).
    for (stop, cp_type, time) in [
        (&pickup, CheckpointType::ArrivedPickup, "2026-06-15T08:00:00+07:00"),
        (&pickup, CheckpointType::LeftPickup, "2026-06-15T08:30:00+07:00"),
        (
            &delivery_1,
            CheckpointType::ArrivedDelivery,
            "2026-06-15T09:50:00+07:00",
        ),
        (&delivery_1, CheckpointType::Completed, "2026-06-15T10:30:00+07:00"),
        (
            &delivery_2,
            CheckpointType::ArrivedDelivery,
            "2026-06-15T11:20:00+07:00",
        ),
        (&delivery_2, CheckpointType::Completed, "2026-06-15T12:10:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: cp_type,
            occurred_at: at(time),
        })
        .await?;
    }

    create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        vat_percent: tons("8"),
    })
    .await?;

    let charge = calculate(trip.id).await?;

    assert_eq!(charge.base_price, Some(vnd(1_250_000)));
    assert_eq!(charge.adjusted_price, Some(vnd(1_294_000)));
    assert_eq!(charge.waiting_minutes, 70);
    assert_eq!(charge.waiting_fee, vnd(100_000));
    assert_eq!(charge.subtotal, vnd(1_394_000));
    assert_eq!(charge.vat_amount, vnd(111_520));
    assert_eq!(charge.total, vnd(1_505_520));

    Ok(())
}

#[laravel::test]
async fn weight_range_order_converts_billed_weight_to_waiting_vehicle_tier(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "9194",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;
    let mut order = f.order;
    update!(order {
        total_weight: Some(Decimal::from(2400)),
    })
    .await?;

    let rate = create!(FreightRate::factory() {
        customer: &f.customer,
        origin_zone: &f.origin_zone,
        destination_zone: &f.dest_zone,
        pricing_method: PricingMethod::ByWeightRange,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: None::<Decimal>,
        from_ton: tons("2"),
        to_ton: tons("3"),
        price: vnd(1_200_000),
    })
    .await?;

    let waiting_rate = create!(WaitingFeeRate::factory() {
        customer: &f.customer,
        stop_kind: WaitingStops::Delivery,
        waiting_mode: WaitingMode::Normal,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &waiting_rate,
        tonnage: tons("3.5"),
        fee: vnd(35_000),
        free_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &waiting_rate,
        tonnage: tons("5"),
        fee: vnd(50_000),
        free_minutes: 0,
    })
    .await?;

    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &f.trip,
        stop: &f.delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-15T10:30:00+07:00"),
    })
    .await?;

    let charge = calculate(f.trip.id).await?;

    assert_eq!(charge.chargeable_tonnage, None);
    assert_eq!(charge.base_price, Some(vnd(1_200_000)));
    assert_eq!(charge.waiting_minutes, 30);
    assert_eq!(charge.waiting_fee, vnd(35_000));

    Ok(())
}

#[laravel::test]
async fn manual_fee_with_same_code_prevents_auto_fee_duplicate(_app: Application) -> laravel::Result<()> {
    let f = setup_cargo_trip(
        VehicleType::Normal,
        "10",
        CargoType::Gcr,
        at("2026-06-15T08:00:00+07:00"),
    )
    .await?;

    let loading = create!(FeeType::factory() {
        code: "BXL",
        name: "Bốc xếp",
    })
    .await?;
    create!(FeeRate::factory() {
        fee_type: &loading,
        customer_id: None::<u64>,
        calc_method: FeeCalcMethod::Fixed,
        amount: vnd(200_000),
        auto_apply: true,
        location_match_mode: LocationMatchMode::Any,
    })
    .await?;

    let existing = create!(TripCharge::factory() {
        trip: &f.trip,
        customer: &f.customer,
    })
    .await?;
    let manual = create!(TripChargeFee::factory() {
        trip_charge: &existing,
        fee_type: &loading,
        amount: vnd(150_000),
        is_auto: false,
    })
    .await?;

    let charge = calculate(f.trip.id).await?;
    let fees = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(charge.id))
        .get()
        .await?;

    assert_eq!(charge.other_fees_total, vnd(150_000));
    assert_eq!(fees.len(), 1);
    assert_eq!(fees[0].id, manual.id);
    assert!(!fees[0].is_auto);

    Ok(())
}

#[laravel::test]
async fn deleting_route_travel_time_queues_waiting_recalculation(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let from = Location::factory().create().await?;
    let to = Location::factory().create().await?;
    let route = create!(RouteTravelTime::factory() {
        from_location: &from,
        to_location: &to,
        standard_minutes: 60_i16,
    })
    .await?;

    <RouteTravelTimeResource as ResourceHooks>::delete_record(route.clone(), &user).await?;

    queue.assert_pushed::<RecalculateWaitingAfterBenchmarkChange>();
    assert!(RouteTravelTime::find(route.id).await?.is_none());

    Ok(())
}
