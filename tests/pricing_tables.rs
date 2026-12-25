use app::models::{
    CargoType, Customer, FeeRate, FeeRatePlace, FeeType, FreightRate, FreightRateTier, Location, VehicleType,
    WaitingFeeRate, WaitingFeeTier, WaitingMode, WaitingStops, Zone,
};
use app::testing::{on_own_database, race, rejected_by};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::{Date, date};

const FIRST_HALF_END: Date = date(2026, 6, 30);
const SECOND_HALF_START: Date = date(2026, 7, 1);

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn tons(tonnage: i64) -> Decimal {
    Decimal::from(tonnage)
}

/// Save a rate with these dates, then a second one for the same route from `effective_from`.
async fn save_rates_in_a_row(
    first: (Date, Date),
    effective_from: Date,
) -> laravel::Result<laravel::Result<FreightRate>> {
    let rate = create!(FreightRate::factory() { effective_from: first.0, effective_to: first.1 }).await?;

    Ok(create!(FreightRate::factory() {
        customer_id: rate.customer_id,
        origin_zone_id: rate.origin_zone_id,
        destination_zone_id: rate.destination_zone_id,
        effective_from: effective_from,
    })
    .await)
}

#[laravel::test]
async fn rates_of_one_route_do_not_share_a_day(_app: Application) {
    for (first_ends, second_starts) in [
        (date(2026, 12, 31), SECOND_HALF_START),
        (FIRST_HALF_END, FIRST_HALF_END),
    ] {
        let constraint =
            rejected_by(async { save_rates_in_a_row((date(2026, 1, 1), first_ends), second_starts).await? }).await;

        assert_eq!(
            constraint, "freight_rates_dates_exclude",
            "{first_ends} then {second_starts}"
        );
    }
}

#[laravel::test]
async fn a_rate_may_start_the_day_after_the_last(_app: Application) -> laravel::Result<()> {
    let second = save_rates_in_a_row((date(2026, 1, 1), FIRST_HALF_END), SECOND_HALF_START).await??;

    assert_eq!(second.effective_from, Some(SECOND_HALF_START));

    Ok(())
}

#[laravel::test]
async fn saving_two_overlapping_rates_at_once_keeps_one(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let customer = Customer::factory().create().await?;
        let origin = Zone::factory().create().await?;
        let destination = Zone::factory().create().await?;
        let save = async || {
            create!(FreightRate::factory() {
                customer: &customer,
                origin_zone: &origin,
                destination_zone: &destination,
                effective_from: SECOND_HALF_START,
            })
            .await
        };
        race(save, save).await
    })
    .await?;

    assert_eq!(constraint, "freight_rates_dates_exclude");

    Ok(())
}

#[laravel::test]
async fn a_price_is_for_a_tonnage_or_a_range(_app: Application) {
    let constraint = rejected_by(create!(FreightRateTier::factory() {
        tonnage: tons(5),
        from_ton: tons(4),
        to_ton: tons(7),
    }))
    .await;

    assert_eq!(constraint, "freight_rate_tiers_size_check");
}

#[laravel::test]
async fn a_range_may_have_no_upper_end(_app: Application) -> laravel::Result<()> {
    let tier = create!(FreightRateTier::factory() { tonnage: None, from_ton: tons(7) }).await?;

    assert_eq!((tier.from_ton, tier.to_ton), (Some(tons(7)), None));

    Ok(())
}

#[laravel::test]
async fn a_range_runs_upwards(_app: Application) {
    let constraint = rejected_by(create!(FreightRateTier::factory() {
        tonnage: None,
        from_ton: tons(7),
        to_ton: tons(4),
    }))
    .await;

    assert_eq!(constraint, "freight_rate_tiers_range_check");
}

#[laravel::test]
async fn a_price_is_never_negative(_app: Application) {
    let constraint = rejected_by(create!(FreightRateTier::factory() { price: vnd(-1_000) })).await;

    assert_eq!(constraint, "freight_rate_tiers_price_check");
}

#[laravel::test]
async fn a_vehicle_type_may_have_its_own_price(_app: Application) -> laravel::Result<()> {
    let rate = FreightRate::factory().create().await?;

    create!(FreightRateTier::factory() { freight_rate: &rate, tonnage: tons(10), price: vnd(2_125_000) }).await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons(10),
        vehicle_type: VehicleType::BatWing,
        price: vnd(2_645_000),
    })
    .await?;

    let rate = FreightRate::query()
        .with(FreightRate::tiers)
        .find_or_fail(rate.id)
        .await?;
    assert_eq!(rate.tiers.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_tonnage_has_one_price_for_every_vehicle(_app: Application) -> laravel::Result<()> {
    let rate = FreightRate::factory().create().await?;
    create!(FreightRateTier::factory() { freight_rate: &rate, tonnage: tons(10) }).await?;

    let constraint = rejected_by(create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons(10),
        price: vnd(1),
    }))
    .await;

    assert_eq!(constraint, "freight_rate_tiers_tonnage_unique");

    Ok(())
}

#[laravel::test]
async fn price_ranges_may_touch_but_not_overlap(_app: Application) -> laravel::Result<()> {
    let rate = FreightRate::factory().create().await?;
    let range = |from, to| {
        create!(FreightRateTier::factory() {
            freight_rate: &rate,
            tonnage: None,
            from_ton: tons(from),
            to_ton: tons(to),
        })
    };

    range(3, 4).await?;
    range(4, 7).await?;
    let constraint = rejected_by(range(6, 8)).await;

    assert_eq!(constraint, "freight_rate_tiers_range_exclude");

    Ok(())
}

#[laravel::test]
async fn a_customer_may_wait_for_free_in_one_zone(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let nba = Zone::factory().create().await?;
    create!(WaitingFeeRate::factory() { customer: &customer }).await?;

    let free = create!(WaitingFeeRate::factory() {
        customer: &customer,
        zone: &nba,
        stop_kind: WaitingStops::Pickup,
    })
    .await?;
    let tier = create!(WaitingFeeTier::factory() { waiting_fee_rate: &free, tonnage: None, fee: vnd(0) }).await?;

    assert_eq!((tier.tonnage, tier.from_ton, tier.fee), (None, None, vnd(0)));

    Ok(())
}

#[laravel::test]
async fn a_waiting_fee_is_for_one_place(_app: Application) -> laravel::Result<()> {
    let dbg = Location::factory().create().await?;
    let nba = Zone::factory().create().await?;

    let constraint = rejected_by(create!(WaitingFeeRate::factory() { location: &dbg, zone: &nba })).await;

    assert_eq!(constraint, "waiting_fee_rates_place_check");

    Ok(())
}

#[laravel::test]
async fn a_waiting_fee_for_every_customer_needs_a_place(_app: Application) {
    let constraint = rejected_by(create!(WaitingFeeRate::factory() { customer_id: None })).await;

    assert_eq!(constraint, "waiting_fee_rates_customer_or_place_check");
}

#[laravel::test]
async fn each_waiting_mode_has_its_own_price(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let tonnage: Decimal = "1.25".parse()?;

    for (mode, fee, free_minutes) in [
        (WaitingMode::EngineOn, 100_000, 30),
        (WaitingMode::EngineOff, 50_000, 60),
    ] {
        let rate = create!(WaitingFeeRate::factory() { customer: &customer, waiting_mode: mode }).await?;
        let tier = create!(WaitingFeeTier::factory() {
            waiting_fee_rate: &rate,
            tonnage: &tonnage,
            fee: vnd(fee),
            free_minutes: free_minutes,
        })
        .await?;

        assert_eq!((tier.fee, tier.free_minutes), (vnd(fee), free_minutes));
    }

    Ok(())
}

#[laravel::test]
async fn one_waiting_mode_has_one_price_a_day(_app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let engine_on_from = |effective_from| {
        create!(WaitingFeeRate::factory() {
            customer: &customer,
            waiting_mode: WaitingMode::EngineOn,
            effective_from: effective_from,
        })
    };
    engine_on_from(date(2026, 1, 1)).await?;

    let constraint = rejected_by(engine_on_from(SECOND_HALF_START)).await;

    assert_eq!(constraint, "waiting_fee_rates_dates_exclude");

    Ok(())
}

#[laravel::test]
async fn waiting_fees_mix_tonnages_ranges_and_any_weight(_app: Application) -> laravel::Result<()> {
    let rate = WaitingFeeRate::factory().create().await?;

    create!(WaitingFeeTier::factory() { waiting_fee_rate: &rate, tonnage: tons(5) }).await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &rate,
        tonnage: None,
        from_ton: tons(4),
        to_ton: tons(7),
    })
    .await?;
    create!(WaitingFeeTier::factory() { waiting_fee_rate: &rate, tonnage: None }).await?;

    let rate = WaitingFeeRate::query()
        .with(WaitingFeeRate::tiers)
        .find_or_fail(rate.id)
        .await?;
    assert_eq!(rate.tiers.len(), 3);

    Ok(())
}

#[laravel::test]
async fn a_weight_has_one_waiting_fee(_app: Application) -> laravel::Result<()> {
    for (tonnage, constraint) in [
        (Some(tons(5)), "waiting_fee_tiers_tonnage_unique"),
        (None, "waiting_fee_tiers_any_weight_unique"),
    ] {
        let rate = WaitingFeeRate::factory().create().await?;
        create!(WaitingFeeTier::factory() { waiting_fee_rate: &rate, tonnage: &tonnage }).await?;

        let rejected = rejected_by(create!(WaitingFeeTier::factory() {
            waiting_fee_rate: &rate,
            tonnage: tonnage,
            fee: vnd(1),
        }))
        .await;

        assert_eq!(rejected, constraint);
    }

    Ok(())
}

#[laravel::test]
async fn waiting_ranges_do_not_overlap(_app: Application) -> laravel::Result<()> {
    let rate = WaitingFeeRate::factory().create().await?;
    let range = |from, to| {
        create!(WaitingFeeTier::factory() {
            waiting_fee_rate: &rate,
            tonnage: None,
            from_ton: tons(from),
            to_ton: tons(to),
        })
    };
    range(2, 4).await?;

    let constraint = rejected_by(range(3, 5)).await;

    assert_eq!(constraint, "waiting_fee_tiers_range_exclude");

    Ok(())
}

#[laravel::test]
async fn a_waiting_fee_is_never_negative(_app: Application) {
    let fee = rejected_by(create!(WaitingFeeTier::factory() { fee: vnd(-1) })).await;
    let free_minutes = rejected_by(create!(WaitingFeeTier::factory() { free_minutes: -1 })).await;

    assert_eq!(fee, "waiting_fee_tiers_fee_check");
    assert_eq!(free_minutes, "waiting_fee_tiers_free_minutes_check");
}

#[laravel::test]
async fn a_fee_may_be_free_in_one_zone(_app: Application) -> laravel::Result<()> {
    let loading = FeeType::factory().create().await?;
    let nba = Zone::factory().create().await?;

    create!(FeeRate::factory() { fee_type: &loading, amount: vnd(200_000) }).await?;
    let free = create!(FeeRate::factory() { fee_type: &loading, amount: vnd(0) }).await?;
    create!(FeeRatePlace::factory() { fee_rate: &free, zone: &nba }).await?;

    let free = FeeRate::query().with(FeeRate::places).find_or_fail(free.id).await?;
    assert_eq!(free.amount, Some(vnd(0)));
    assert_eq!(free.places[0].zone_id, Some(nba.id));

    Ok(())
}

#[laravel::test]
async fn a_fee_place_is_a_location_or_a_zone(_app: Application) -> laravel::Result<()> {
    let dbg = Location::factory().create().await?;
    let nba = Zone::factory().create().await?;

    let both = rejected_by(create!(FeeRatePlace::factory() { location: &dbg, zone: &nba })).await;
    let neither = rejected_by(create!(FeeRatePlace::factory() { location_id: None, zone_id: None })).await;

    assert_eq!(both, "fee_rate_places_place_check");
    assert_eq!(neither, "fee_rate_places_place_check");

    Ok(())
}

#[laravel::test]
async fn customers_and_fee_types_with_prices_stay(_app: Application) -> laravel::Result<()> {
    let asg = Customer::factory().create().await?;
    let loading = FeeType::factory().create().await?;
    let own = create!(FeeRate::factory() { fee_type: &loading, customer: &asg, amount: vnd(200_000) }).await?;

    assert_eq!(rejected_by(asg.delete()).await, "fee_rates_customer_id_foreign");
    assert_eq!(rejected_by(loading.delete()).await, "fee_rates_fee_type_id_foreign");
    assert_eq!(FeeRate::find_or_fail(own.id).await?.customer_id, own.customer_id);

    Ok(())
}

#[laravel::test]
async fn deleting_a_rate_deletes_its_prices(_app: Application) -> laravel::Result<()> {
    let rate = FreightRate::factory().create().await?;
    for tonnage in [5, 10] {
        create!(FreightRateTier::factory() { freight_rate: &rate, tonnage: tons(tonnage) }).await?;
    }

    rate.delete().await?;

    assert_eq!(FreightRateTier::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_customer_with_a_freight_rate_stays(_app: Application) -> laravel::Result<()> {
    let rate = FreightRate::factory().create().await?;

    let constraint = rejected_by(Customer::find_or_fail(rate.customer_id).await?.delete()).await;

    assert_eq!(constraint, "freight_rates_customer_id_foreign");

    Ok(())
}

#[laravel::test]
async fn prices_do_not_end_before_they_start(_app: Application) {
    let freight = rejected_by(create!(FreightRate::factory() {
        effective_from: SECOND_HALF_START,
        effective_to: FIRST_HALF_END,
    }))
    .await;
    let waiting = rejected_by(create!(WaitingFeeRate::factory() {
        effective_from: SECOND_HALF_START,
        effective_to: FIRST_HALF_END,
    }))
    .await;

    assert_eq!(freight, "freight_rates_effective_to_check");
    assert_eq!(waiting, "waiting_fee_rates_effective_to_check");
}

#[laravel::test]
async fn a_price_may_last_one_day(_app: Application) -> laravel::Result<()> {
    let rate = create!(FreightRate::factory() { effective_from: FIRST_HALF_END, effective_to: FIRST_HALF_END }).await?;

    assert_eq!(rate.effective_from, rate.effective_to);

    Ok(())
}

#[laravel::test]
async fn gcr_and_dgr_have_their_own_rates_on_the_same_route(_app: Application) -> laravel::Result<()> {
    let first = create!(FreightRate::factory() {
        cargo_type: CargoType::Gcr,
        effective_from: date(2026, 1, 1),
    })
    .await?;

    let dgr = create!(FreightRate::factory() {
        customer_id: first.customer_id,
        origin_zone_id: first.origin_zone_id,
        destination_zone_id: first.destination_zone_id,
        cargo_type: CargoType::Dgr,
        effective_from: date(2026, 1, 1),
    })
    .await?;

    assert_eq!(dgr.cargo_type, CargoType::Dgr);

    Ok(())
}

#[laravel::test]
async fn waiting_fee_rates_separate_by_zone_and_stop_kind_and_reject_single_day_overlap(
    _app: Application,
) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let nba = Zone::factory().create().await?;
    let hcm = Zone::factory().create().await?;
    create!(WaitingFeeRate::factory() {
        customer: &customer,
        zone: &nba,
        stop_kind: WaitingStops::Pickup,
        effective_from: date(2026, 1, 1),
        effective_to: FIRST_HALF_END,
    })
    .await?;

    create!(WaitingFeeRate::factory() {
        customer: &customer,
        zone: &hcm,
        stop_kind: WaitingStops::Pickup,
        effective_from: FIRST_HALF_END,
    })
    .await?;
    create!(WaitingFeeRate::factory() {
        customer: &customer,
        zone: &nba,
        stop_kind: WaitingStops::Delivery,
        effective_from: FIRST_HALF_END,
    })
    .await?;
    let overlap = rejected_by(create!(WaitingFeeRate::factory() {
        customer: &customer,
        zone: &nba,
        stop_kind: WaitingStops::Pickup,
        effective_from: FIRST_HALF_END,
    }))
    .await;

    assert_eq!(overlap, "waiting_fee_rates_dates_exclude");

    Ok(())
}

#[laravel::test]
async fn waiting_fee_tiers_validate_size_and_range(_app: Application) {
    let both = rejected_by(create!(WaitingFeeTier::factory() {
        tonnage: tons(5),
        from_ton: tons(4),
        to_ton: tons(7),
    }))
    .await;
    let backwards = rejected_by(create!(WaitingFeeTier::factory() {
        tonnage: None,
        from_ton: tons(7),
        to_ton: tons(4),
    }))
    .await;

    assert_eq!(both, "waiting_fee_tiers_size_check");
    assert_eq!(backwards, "waiting_fee_tiers_range_check");
}

#[laravel::test]
async fn pricing_tonnages_and_fee_amounts_are_not_negative(_app: Application) {
    let freight_tonnage = rejected_by(create!(FreightRateTier::factory() { tonnage: tons(0) })).await;
    let freight_from = rejected_by(create!(FreightRateTier::factory() {
        tonnage: None,
        from_ton: tons(-3),
        to_ton: tons(2),
    }))
    .await;
    let waiting_tonnage = rejected_by(create!(WaitingFeeTier::factory() { tonnage: tons(-5) })).await;
    let waiting_from = rejected_by(create!(WaitingFeeTier::factory() {
        tonnage: None,
        from_ton: tons(-1),
        to_ton: tons(2),
    }))
    .await;
    let fee_amount = rejected_by(create!(FeeRate::factory() { amount: vnd(-200_000) })).await;

    assert_eq!(freight_tonnage, "freight_rate_tiers_tonnage_check");
    assert_eq!(freight_from, "freight_rate_tiers_from_ton_check");
    assert_eq!(waiting_tonnage, "waiting_fee_tiers_tonnage_check");
    assert_eq!(waiting_from, "waiting_fee_tiers_from_ton_check");
    assert_eq!(fee_amount, "fee_rates_amount_check");
}
