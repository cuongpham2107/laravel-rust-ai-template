use app::models::{
    Customer, FeeType, RouteStop, StopKind, Trip, TripCharge, TripChargeFee, TripChargeNote, TripChargeWait,
    TripSettlement, TripSettlementItem,
};
use app::testing::{on_own_database, overlap, race, rejected_by};
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

const SETTLED: &str = "trip_charges_settled_check";
const FINAL: &str = "trip_settlements_final_check";

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

/// A trip's charge, and the settlement that copies it.
async fn settled_charge() -> laravel::Result<(TripCharge, TripSettlement)> {
    let charge = TripCharge::factory().create().await?;
    let settlement = create!(TripSettlement::factory() { trip_id: charge.trip_id }).await?;

    Ok((charge, settlement))
}

#[laravel::test]
async fn a_charge_adds_up(_app: Application) -> laravel::Result<()> {
    let charge = create!(TripCharge::factory() {
        adjusted_price: vnd(1_294_000),
        waiting_fee: vnd(100_000),
        other_fees_total: vnd(440_000),
        subtotal: vnd(1_834_000),
        vat_amount: vnd(146_720),
        total: vnd(1_980_720),
    })
    .await?;

    assert_eq!(charge.total, vnd(1_980_720));

    Ok(())
}

#[laravel::test]
async fn a_charge_that_does_not_add_up_is_refused(_app: Application) {
    let subtotal = rejected_by(create!(TripCharge::factory() {
        adjusted_price: vnd(1_294_000),
        waiting_fee: vnd(100_000),
        other_fees_total: vnd(440_000),
        subtotal: vnd(1_800_000),
        vat_amount: vnd(0),
        total: vnd(1_800_000),
    }))
    .await;
    let total = rejected_by(create!(TripCharge::factory() { total: vnd(1) })).await;

    assert_eq!(subtotal, "trip_charges_subtotal_check");
    assert_eq!(total, "trip_charges_total_check");
}

#[laravel::test]
async fn a_trip_has_one_charge(_app: Application) -> laravel::Result<()> {
    let charge = TripCharge::factory().create().await?;

    let constraint = rejected_by(create!(TripCharge::factory() { trip_id: charge.trip_id })).await;

    assert_eq!(constraint, "trip_charges_trip_id_unique");

    Ok(())
}

#[laravel::test]
async fn a_fee_is_for_one_stop_or_the_whole_trip(_app: Application) -> laravel::Result<()> {
    let charge = TripCharge::factory().create().await?;
    let pickup = create!(RouteStop::factory() { kind: StopKind::Pickup }).await?;
    create!(TripChargeFee::factory() { trip_charge: &charge, stop: &pickup, amount: vnd(200_000) }).await?;
    create!(TripChargeFee::factory() { trip_charge: &charge, amount: vnd(90_000) }).await?;

    let charge = TripCharge::query()
        .with(TripCharge::fees)
        .find_or_fail(charge.id)
        .await?;

    let stop_of = |amount| {
        charge
            .fees
            .iter()
            .find(|fee| fee.amount == vnd(amount))
            .map(|fee| fee.stop_id)
    };
    assert_eq!(stop_of(200_000), Some(Some(pickup.id)));
    assert_eq!(stop_of(90_000), Some(None));

    Ok(())
}

#[laravel::test]
async fn a_stop_has_one_wait(_app: Application) -> laravel::Result<()> {
    let wait = TripChargeWait::factory().create().await?;

    let constraint = rejected_by(create!(TripChargeWait::factory() {
        trip_charge_id: wait.trip_charge_id,
        stop_id: wait.stop_id,
    }))
    .await;

    assert_eq!(constraint, "trip_charge_waits_trip_charge_id_stop_id_unique");

    Ok(())
}

#[laravel::test]
async fn a_wait_may_have_no_mode_yet(_app: Application) -> laravel::Result<()> {
    let wait = create!(TripChargeWait::factory() { service_minutes: 120 }).await?;

    assert_eq!((wait.service_minutes, wait.waiting_mode), (120, None));

    Ok(())
}

#[laravel::test]
async fn a_trip_is_settled_once(_app: Application) -> laravel::Result<()> {
    let (_, settlement) = settled_charge().await?;

    let constraint = rejected_by(create!(TripSettlement::factory() { trip_id: settlement.trip_id })).await;

    assert_eq!(constraint, "trip_settlements_one_active_unique");

    Ok(())
}

#[laravel::test]
async fn settling_a_trip_twice_at_once_keeps_one_settlement(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let trip = Trip::factory().create().await?;
        let settle = async || create!(TripSettlement::factory() { trip: &trip }).await;
        race(settle, settle).await
    })
    .await?;

    assert_eq!(constraint, "trip_settlements_one_active_unique");

    Ok(())
}

#[laravel::test]
async fn a_trip_is_settled_again_after_voiding(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let mut wrong = create!(TripSettlement::factory() { trip: &trip, total: vnd(1_980_720) }).await?;
    update!(wrong {
        voided_at: laravel::now(),
        void_reason: "Sai phí nâng hạ"
    })
    .await?;

    create!(TripSettlement::factory() {
        trip: &trip,
        adjusted_price: vnd(1_734_000),
        subtotal: vnd(1_734_000),
        vat_amount: vnd(138_720),
        total: vnd(1_872_720),
    })
    .await?;

    let trip = Trip::query().with(Trip::settlements).find_or_fail(trip.id).await?;
    assert_eq!(trip.settlements.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_settled_total_never_changes(_app: Application) -> laravel::Result<()> {
    let mut settlement = create!(TripSettlement::factory() { total: vnd(1_980_720) }).await?;

    let constraint = rejected_by(update!(settlement { total: vnd(2_000_000) })).await;

    assert_eq!(constraint, FINAL);
    assert_eq!(TripSettlement::find_or_fail(settlement.id).await?.total, vnd(1_980_720));

    Ok(())
}

#[laravel::test]
async fn a_settled_line_never_changes(_app: Application) -> laravel::Result<()> {
    let mut item = TripSettlementItem::factory().create().await?;

    let constraint = rejected_by(update!(item { amount: vnd(1) })).await;

    assert_eq!(constraint, "trip_settlement_items_final_check");

    Ok(())
}

#[laravel::test]
async fn a_settlement_is_never_deleted(_app: Application) -> laravel::Result<()> {
    let settlement = TripSettlement::factory().create().await?;
    let item = TripSettlementItem::factory().create().await?;

    assert_eq!(rejected_by(settlement.delete()).await, FINAL);
    assert_eq!(rejected_by(item.delete()).await, "trip_settlement_items_final_check");
    let truncated_settlements = rejected_by(db::query!("TRUNCATE trip_settlements CASCADE").statement()).await;
    let truncated_trips = rejected_by(db::query!("TRUNCATE trips CASCADE").statement()).await;
    assert!(
        truncated_settlements.ends_with("_final_check"),
        "{truncated_settlements}"
    );
    assert!(
        truncated_trips.ends_with("_final_check") || truncated_trips.ends_with("_settled_check"),
        "{truncated_trips}"
    );

    Ok(())
}

#[laravel::test]
async fn an_invoice_number_may_be_added_later(_app: Application) -> laravel::Result<()> {
    let mut settlement = create!(TripSettlement::factory() { total: vnd(1_980_720) }).await?;

    update!(settlement {
        invoice_number: "00000123"
    })
    .await?;

    let settlement = TripSettlement::find_or_fail(settlement.id).await?;
    assert_eq!(settlement.invoice_number.as_deref(), Some("00000123"));
    assert_eq!(settlement.total, vnd(1_980_720));

    Ok(())
}

#[laravel::test]
async fn a_settlement_keeps_the_customers_old_name(_app: Application) -> laravel::Result<()> {
    let mut customer = create!(Customer::factory() { name: "Công ty A" }).await?;
    let settlement = create!(TripSettlement::factory() { customer: &customer, customer_name: &customer.name }).await?;

    update!(customer { name: "Công ty B" }).await?;

    assert_eq!(
        TripSettlement::find_or_fail(settlement.id).await?.customer_name,
        "Công ty A"
    );

    Ok(())
}

#[laravel::test]
async fn voiding_needs_a_reason(_app: Application) -> laravel::Result<()> {
    let mut settlement = TripSettlement::factory().create().await?;

    for reason in [None, Some(" "), Some("\n\t"), Some("\u{00A0}")] {
        let constraint = rejected_by(update!(settlement {
            voided_at: laravel::now(),
            void_reason: reason
        }))
        .await;

        assert_eq!(constraint, "trip_settlements_void_reason_check", "{reason:?}");
    }

    Ok(())
}

#[laravel::test]
async fn a_voided_settlement_stays_voided(_app: Application) -> laravel::Result<()> {
    let mut settlement = TripSettlement::factory().voided().create().await?;

    let restored = rejected_by(update!(settlement { voided_at: None })).await;
    let edited = rejected_by(update!(settlement {
        invoice_number: "00000123"
    }))
    .await;

    assert_eq!((restored.as_str(), edited.as_str()), (FINAL, FINAL));

    Ok(())
}

#[laravel::test]
async fn a_settled_charge_is_locked(_app: Application) -> laravel::Result<()> {
    let (mut charge, _) = settled_charge().await?;

    let edited = rejected_by(update!(charge {
        waiting_fee: vnd(200_000)
    }))
    .await;
    let deleted = rejected_by(charge.delete()).await;
    let truncated_charges = rejected_by(db::query!("TRUNCATE trip_charges CASCADE").statement()).await;
    let truncated_fees = rejected_by(db::query!("TRUNCATE trip_charge_fees").statement()).await;

    assert_eq!((edited.as_str(), deleted.as_str()), (SETTLED, SETTLED));
    assert_eq!(truncated_charges, SETTLED);
    assert_eq!(truncated_fees, "trip_charge_fees_settled_check");

    Ok(())
}

#[laravel::test]
async fn an_open_charge_does_not_move_to_a_settled_trip(_app: Application) -> laravel::Result<()> {
    let settlement = TripSettlement::factory().create().await?;
    let mut open_charge = TripCharge::factory().create().await?;

    let constraint = rejected_by(update!(open_charge {
        trip_id: settlement.trip_id
    }))
    .await;

    assert_eq!(constraint, SETTLED);

    Ok(())
}

#[laravel::test]
async fn charge_waiting_minutes_are_never_negative(_app: Application) {
    let charge = rejected_by(create!(TripCharge::factory() { waiting_minutes: -10 })).await;
    let wait = rejected_by(create!(TripChargeWait::factory() { service_minutes: -120 })).await;

    assert_eq!(charge, "trip_charges_waiting_minutes_check");
    assert_eq!(wait, "trip_charge_waits_minutes_check");
}

#[laravel::test]
async fn a_settled_trip_takes_no_new_charge(_app: Application) -> laravel::Result<()> {
    let settlement = TripSettlement::factory().create().await?;

    let constraint = rejected_by(create!(TripCharge::factory() { trip_id: settlement.trip_id })).await;

    assert_eq!(constraint, SETTLED);

    Ok(())
}

#[laravel::test]
async fn the_details_of_a_settled_charge_are_locked(_app: Application) -> laravel::Result<()> {
    let charge = TripCharge::factory().create().await?;
    let mut fee = create!(TripChargeFee::factory() { trip_charge: &charge }).await?;
    create!(TripSettlement::factory() { trip_id: charge.trip_id }).await?;

    let note = rejected_by(create!(TripChargeNote::factory() { trip_charge: &charge })).await;
    let wait = rejected_by(create!(TripChargeWait::factory() { trip_charge: &charge })).await;
    let new_fee = rejected_by(create!(TripChargeFee::factory() { trip_charge: &charge })).await;
    let edited_fee = rejected_by(update!(fee { amount: vnd(1) })).await;
    let deleted_fee = rejected_by(fee.delete()).await;

    assert_eq!(note, "trip_charge_notes_settled_check");
    assert_eq!(wait, "trip_charge_waits_settled_check");
    for constraint in [new_fee, edited_fee, deleted_fee] {
        assert_eq!(constraint, "trip_charge_fees_settled_check");
    }

    Ok(())
}

#[laravel::test]
async fn a_fee_does_not_move_out_of_a_settled_charge(_app: Application) -> laravel::Result<()> {
    let open = TripCharge::factory().create().await?;
    let mut fee = TripChargeFee::factory().create().await?;
    let settled = TripCharge::find_or_fail(fee.trip_charge_id).await?;
    create!(TripSettlement::factory() { trip_id: settled.trip_id }).await?;

    let constraint = rejected_by(update!(fee {
        trip_charge_id: open.id
    }))
    .await;

    assert_eq!(constraint, "trip_charge_fees_settled_check");

    Ok(())
}

#[laravel::test]
async fn a_charge_changes_again_after_voiding(_app: Application) -> laravel::Result<()> {
    let charge = TripCharge::factory().create().await?;
    let mut fee = create!(TripChargeFee::factory() { trip_charge: &charge, amount: vnd(200_000) }).await?;
    let mut settlement = create!(TripSettlement::factory() { trip_id: charge.trip_id }).await?;
    update!(settlement {
        voided_at: laravel::now(),
        void_reason: "Sai phí nâng hạ"
    })
    .await?;

    update!(fee { amount: vnd(100_000) }).await?;

    assert_eq!(TripChargeFee::find_or_fail(fee.id).await?.amount, vnd(100_000));

    Ok(())
}

#[laravel::test]
async fn settling_waits_for_an_edit_in_progress(_app: Application) -> laravel::Result<()> {
    let amounts_seen = on_own_database(async || {
        let charge = TripCharge::factory().create().await?;
        let fee_type = FeeType::factory().create().await?;
        let mut edited = charge.clone();
        overlap(
            async || {
                create!(TripChargeFee::factory() {
                    trip_charge: &charge,
                    fee_type: &fee_type,
                    amount: vnd(150_000),
                })
                .await?;
                update!(edited {
                    note: "đã thêm bốc xếp"
                })
                .await
            },
            async || {
                create!(TripSettlement::factory() { trip_id: charge.trip_id }).await?;
                let seen = TripCharge::query()
                    .with(TripCharge::fees)
                    .find_or_fail(charge.id)
                    .await?;
                Ok((seen.note.clone(), seen.fees.len()))
            },
        )
        .await?
    })
    .await?;

    assert_eq!(amounts_seen, (Some("đã thêm bốc xếp".to_owned()), 1));

    Ok(())
}

#[laravel::test]
async fn an_edit_while_settling_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let charge = TripCharge::factory().create().await?;
        let mut edited = charge.clone();
        race(
            async || create!(TripSettlement::factory() { trip_id: charge.trip_id }).await,
            async || update!(edited { note: "sửa muộn" }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, SETTLED);

    Ok(())
}

#[laravel::test]
async fn a_fee_added_while_settling_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let charge = TripCharge::factory().create().await?;
        let fee_type = FeeType::factory().create().await?;
        race(
            async || create!(TripSettlement::factory() { trip_id: charge.trip_id }).await,
            async || create!(TripChargeFee::factory() { trip_charge: &charge, fee_type: &fee_type }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "trip_charge_fees_settled_check");

    Ok(())
}

#[laravel::test]
async fn a_settlement_takes_no_line_later(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let settlement = TripSettlement::factory().create().await?;
        Ok(rejected_by(create!(TripSettlementItem::factory() { trip_settlement: &settlement })).await)
    })
    .await?;

    assert_eq!(constraint, "trip_settlement_items_final_check");

    Ok(())
}

#[laravel::test]
async fn a_settlement_and_its_lines_are_saved_together(_app: Application) -> laravel::Result<()> {
    let lines = on_own_database(async || {
        db::transaction(async |_| {
            let settlement = TripSettlement::factory().create().await?;
            for _ in 0..2 {
                create!(TripSettlementItem::factory() { trip_settlement: &settlement }).await?;
            }
            Ok(())
        })
        .await?;
        TripSettlementItem::query().count().await
    })
    .await?;

    assert_eq!(lines, 2);

    Ok(())
}

#[laravel::test]
async fn a_first_charge_added_while_settling_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let trip = Trip::factory().create().await?;
        race(
            async || create!(TripSettlement::factory() { trip: &trip }).await,
            async || create!(TripCharge::factory() { trip: &trip }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, SETTLED);

    Ok(())
}

#[laravel::test]
async fn a_trip_with_a_charge_stays(_app: Application) -> laravel::Result<()> {
    let charge = TripCharge::factory().create().await?;

    let constraint = rejected_by(Trip::find_or_fail(charge.trip_id).await?.delete()).await;

    assert_eq!(constraint, "trip_charges_trip_id_foreign");

    Ok(())
}

#[laravel::test]
async fn a_settlement_adds_up(_app: Application) {
    let total = rejected_by(create!(TripSettlement::factory() {
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        vat_amount: vnd(80_000),
        total: vnd(1_800_000),
    }))
    .await;
    let subtotal = rejected_by(create!(TripSettlement::factory() { waiting_fee: vnd(1) })).await;

    assert_eq!(total, "trip_settlements_total_check");
    assert_eq!(subtotal, "trip_settlements_subtotal_check");
}

#[laravel::test]
async fn a_migrated_settlement_keeps_the_amount_the_customer_got(_app: Application) -> laravel::Result<()> {
    let settlement = create!(TripSettlement::factory() {
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        vat_amount: vnd(80_000),
        total: vnd(1_090_000),
        is_migrated: true,
    })
    .await?;

    assert_eq!(settlement.total, vnd(1_090_000));

    Ok(())
}

#[laravel::test]
async fn deleting_a_charge_while_settling_is_refused(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let charge = TripCharge::factory().create().await?;
        let trip_id = charge.trip_id;
        race(
            async || create!(TripSettlement::factory() { trip_id: trip_id }).await,
            async || charge.delete().await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, SETTLED);

    Ok(())
}

// Settling locks the trip and then the charge, so a deletion that also wants the trip would deadlock.
#[laravel::test]
async fn deleting_a_charge_leaves_its_trip_unlocked(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let charge = TripCharge::factory().create().await?;
        let trip_id = charge.trip_id;
        let mut deletion = db::default_connection()?.begin().await?;
        deletion.scope(async |_| charge.delete().await).await?;

        db::query!("SELECT id FROM trips WHERE id = {trip_id} FOR NO KEY UPDATE NOWAIT")
            .statement()
            .await?;

        deletion.commit().await
    })
    .await
}
