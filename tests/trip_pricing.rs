use app::support::pricing::{
    ChargeTotals, TravelSplit, WaitingGroup, ceil_thousand_vnd, compute_base_price, compute_totals, match_range_tier,
    round_vnd, split_travel_time, vietnam_date, waiting_fee_for_group,
};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

#[test]
fn round_vnd_rounds_half_away_from_zero() {
    assert_eq!(round_vnd(dec("625000.5")), vnd(625_001));
    assert_eq!(round_vnd(dec("625001.5")), vnd(625_002));
    assert_eq!(round_vnd(dec("1.49")), vnd(1));
    assert_eq!(round_vnd(dec("-2.5")), vnd(-3));
}

#[test]
fn base_price_applies_return_load_and_cancel_factors_with_half_up_rounding() {
    let return_price = compute_base_price(vnd(1_250_001), true, dec("50"), false, dec("0"));
    assert_eq!(return_price, vnd(625_001));

    let normal_price = compute_base_price(vnd(1_250_000), false, dec("50"), false, dec("0"));
    assert_eq!(normal_price, vnd(1_250_000));

    let cancelled_return = compute_base_price(vnd(1_000_000), true, dec("50"), true, dec("50"));
    assert_eq!(cancelled_return, vnd(250_000));
}

#[test]
fn ceil_thousand_vnd_rounds_up_to_next_thousand() {
    assert_eq!(ceil_thousand_vnd(vnd(1_293_750)), vnd(1_294_000));
    assert_eq!(ceil_thousand_vnd(vnd(1_293_000)), vnd(1_293_000));
    assert_eq!(ceil_thousand_vnd(dec("1293000.01")), vnd(1_294_000));
    assert_eq!(ceil_thousand_vnd(vnd(0)), vnd(0));
}

#[test]
fn compute_totals_matches_design_doc_example() {
    let totals = compute_totals(Some(vnd(1_250_000)), dec("3.5"), vnd(200_000), vnd(0), dec("8"));

    assert_eq!(
        totals,
        ChargeTotals {
            base_price: Some(vnd(1_250_000)),
            adjusted_price: Some(vnd(1_294_000)),
            waiting_fee: vnd(200_000),
            other_fees_total: vnd(0),
            subtotal: vnd(1_494_000),
            vat_amount: vnd(119_520),
            total: vnd(1_613_520),
        }
    );
}

#[test]
fn compute_totals_handles_missing_base_price() {
    let totals = compute_totals(None, dec("3.5"), vnd(100_000), vnd(50_000), dec("8"));

    assert_eq!(
        totals,
        ChargeTotals {
            base_price: None,
            adjusted_price: None,
            waiting_fee: vnd(100_000),
            other_fees_total: vnd(50_000),
            subtotal: vnd(150_000),
            vat_amount: vnd(12_000),
            total: vnd(162_000),
        }
    );
}

#[test]
fn split_travel_time_handles_normal_fast_missing_and_excess_as_loading() {
    assert_eq!(
        split_travel_time(86, Some(60), false),
        TravelSplit {
            moving_minutes: 60,
            warehouse_entry_minutes: 26,
            extra_loading_minutes: 0,
        }
    );

    assert_eq!(
        split_travel_time(40, Some(60), false),
        TravelSplit {
            moving_minutes: 40,
            warehouse_entry_minutes: 0,
            extra_loading_minutes: 0,
        }
    );

    assert_eq!(
        split_travel_time(90, Some(60), true),
        TravelSplit {
            moving_minutes: 60,
            warehouse_entry_minutes: 0,
            extra_loading_minutes: 30,
        }
    );

    assert_eq!(
        split_travel_time(75, None, true),
        TravelSplit {
            moving_minutes: 75,
            warehouse_entry_minutes: 0,
            extra_loading_minutes: 0,
        }
    );
}

#[test]
fn waiting_fee_for_group_splits_blocks_and_applies_grace_minutes() {
    assert_eq!(
        waiting_fee_for_group(&WaitingGroup {
            billable_minutes: 70,
            unit_price: vnd(100_000),
            block_minutes: 60,
            grace_minutes: 29,
        }),
        vnd(100_000)
    );

    assert_eq!(
        waiting_fee_for_group(&WaitingGroup {
            billable_minutes: 89,
            unit_price: vnd(100_000),
            block_minutes: 60,
            grace_minutes: 29,
        }),
        vnd(100_000)
    );

    assert_eq!(
        waiting_fee_for_group(&WaitingGroup {
            billable_minutes: 90,
            unit_price: vnd(100_000),
            block_minutes: 60,
            grace_minutes: 29,
        }),
        vnd(200_000)
    );

    assert_eq!(
        waiting_fee_for_group(&WaitingGroup {
            billable_minutes: 30,
            unit_price: vnd(50_000),
            block_minutes: 60,
            grace_minutes: 0,
        }),
        vnd(50_000)
    );

    assert_eq!(
        waiting_fee_for_group(&WaitingGroup {
            billable_minutes: 90,
            unit_price: vnd(0),
            block_minutes: 60,
            grace_minutes: 0,
        }),
        vnd(0)
    );
}

#[test]
fn range_tiers_include_lower_bound_and_upper_bound_only_for_last_tier() {
    let ranges = vec![
        (dec("3"), Some(dec("4")), 800_000),
        (dec("4"), Some(dec("7")), 1_200_000),
    ];
    fn bounds(range: &(Decimal, Option<Decimal>, i64)) -> Option<(&Decimal, Option<&Decimal>)> {
        Some((&range.0, range.1.as_ref()))
    }

    assert_eq!(match_range_tier(&ranges, &dec("2.99"), bounds), None);
    assert_eq!(match_range_tier(&ranges, &dec("3"), bounds).map(|r| r.2), Some(800_000));
    assert_eq!(
        match_range_tier(&ranges, &dec("4"), bounds).map(|r| r.2),
        Some(1_200_000)
    );
    assert_eq!(
        match_range_tier(&ranges, &dec("7"), bounds).map(|r| r.2),
        Some(1_200_000)
    );
    assert_eq!(match_range_tier(&ranges, &dec("7.01"), bounds), None);
}

#[test]
fn vietnam_date_converts_utc_to_asia_ho_chi_minh() {
    let at: Timestamp = "2026-06-30T18:00:00Z".parse().expect("valid timestamp");
    assert_eq!(vietnam_date(at), date(2026, 7, 1));
}
