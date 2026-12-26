use app::actions::charge_edits::{
    ChargeEditError, ChargeOverrideInput, DeliveryNoteInput, ManualFeeInput, delete_manual_fee, override_amounts,
    replace_notes, save_manual_fee,
};
use app::actions::charges::{ChargeError, refresh_waiting};
use app::actions::settlements::{settle, settle_batch};
use app::models::{
    ActivityLog, Customer, FeeType, Order, RouteStop, Trip, TripCharge, TripChargeFee, TripChargeNote, TripChargeWait,
    TripSettlement, User, WaitingFeeRate, WaitingMode,
};
use app::services::activity_log::with_actor;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn assert_charge_error<T: std::fmt::Debug>(result: laravel::Result<T>, expected: &ChargeError) {
    let error = result.expect_err("expected ChargeError");
    let actual = error
        .downcast_ref::<ChargeError>()
        .unwrap_or_else(|| panic!("expected ChargeError, got: {error:?}"));
    assert_eq!(actual, expected);
}

#[laravel::test]
async fn saves_updates_and_deletes_manual_fees_with_recomputed_totals_and_manual_timestamp(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        vat_percent: Decimal::from(8),
        subtotal: vnd(1_000_000),
        vat_amount: vnd(80_000),
        total: vnd(1_080_000),
    })
    .await?;
    assert!(charge.manually_updated_at.is_none());

    let loading_type = create!(FeeType::factory() { code: "loading", name: "Bốc xếp" }).await?;
    let toll_type = create!(FeeType::factory() { code: "toll", name: "Vé cao tốc" }).await?;
    let auto_fee = create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &loading_type,
        amount: vnd(200_000),
        is_auto: true,
    })
    .await?;

    let updated = with_actor(
        actor.id,
        save_manual_fee(
            trip.id,
            None,
            ManualFeeInput {
                fee_type_id: toll_type.id,
                stop_id: None,
                quantity: Some(Decimal::from(1)),
                unit_price: Some(vnd(90_000)),
                amount: vnd(90_000),
                note: Some("Vé cầu đường".to_owned()),
            },
        ),
    )
    .await?;

    assert!(updated.manually_updated_at.is_some());
    assert_eq!(updated.other_fees_total, vnd(290_000));
    assert_eq!(updated.subtotal, vnd(1_290_000));
    assert_eq!(updated.vat_amount, vnd(103_200));
    assert_eq!(updated.total, vnd(1_393_200));

    let manual_fee = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(charge.id) & TripChargeFee::is_auto.eq(false))
        .first_or_fail()
        .await?;
    assert_eq!(manual_fee.amount, vnd(90_000));

    let edited = with_actor(
        actor.id,
        save_manual_fee(
            trip.id,
            Some(manual_fee.id),
            ManualFeeInput {
                fee_type_id: toll_type.id,
                stop_id: None,
                quantity: Some(Decimal::from(2)),
                unit_price: Some(vnd(75_000)),
                amount: vnd(150_000),
                note: Some("Vé 2 lượt".to_owned()),
            },
        ),
    )
    .await?;

    assert_eq!(edited.other_fees_total, vnd(350_000));
    assert_eq!(edited.subtotal, vnd(1_350_000));
    assert_eq!(edited.vat_amount, vnd(108_000));
    assert_eq!(edited.total, vnd(1_458_000));

    let auto_edit_err = save_manual_fee(
        trip.id,
        Some(auto_fee.id),
        ManualFeeInput {
            fee_type_id: loading_type.id,
            stop_id: None,
            quantity: None,
            unit_price: None,
            amount: vnd(50_000),
            note: None,
        },
    )
    .await
    .expect_err("cannot edit auto fee as manual fee");
    assert_eq!(
        auto_edit_err.downcast_ref::<ChargeEditError>(),
        Some(&ChargeEditError::AutoFeeImmutable)
    );

    let after_delete = with_actor(actor.id, delete_manual_fee(trip.id, manual_fee.id)).await?;
    assert_eq!(after_delete.other_fees_total, vnd(200_000));
    assert_eq!(after_delete.subtotal, vnd(1_200_000));
    assert_eq!(after_delete.vat_amount, vnd(96_000));
    assert_eq!(after_delete.total, vnd(1_296_000));
    assert!(after_delete.manually_updated_at.is_some());

    let delete_logs = ActivityLog::query()
        .filter(
            ActivityLog::subject_type.eq("trip_charge")
                & ActivityLog::subject_id.eq(charge.id)
                & ActivityLog::event.eq("deleted_manual_fee"),
        )
        .get()
        .await?;
    assert_eq!(delete_logs.len(), 1);
    assert_eq!(delete_logs[0].actor_id, Some(actor.id));
    assert_eq!(
        delete_logs[0].properties["deletion_context"]["action"],
        "delete_manual_fee"
    );
    assert_eq!(delete_logs[0].properties["deletion_context"]["parent_id"], charge.id);

    Ok(())
}

#[laravel::test]
async fn replaces_delivery_notes_and_overrides_amounts_setting_manually_updated_at(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        base_price: vnd(1_000_000),
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;

    create!(TripChargeNote::factory() {
        trip_charge: &charge,
        sequence: 1,
        number: Some("OLD-01".to_owned()),
    })
    .await?;

    let after_notes = with_actor(
        actor.id,
        replace_notes(
            trip.id,
            vec![
                DeliveryNoteInput {
                    number: Some("PGH-01".to_owned()),
                    actual_kg: Some(Decimal::from(1_200)),
                    chargeable_kg: Some(Decimal::from(1_500)),
                },
                DeliveryNoteInput {
                    number: Some("PGH-02".to_owned()),
                    actual_kg: Some(Decimal::from(800)),
                    chargeable_kg: Some(Decimal::from(1_000)),
                },
            ],
        ),
    )
    .await?;
    assert!(after_notes.manually_updated_at.is_some());

    let saved_notes = TripChargeNote::query()
        .filter(TripChargeNote::trip_charge_id.eq(charge.id))
        .order_by(TripChargeNote::sequence.asc())
        .get()
        .await?;
    assert_eq!(saved_notes.len(), 2);
    assert_eq!(saved_notes[0].sequence, 1);
    assert_eq!(saved_notes[0].number.as_deref(), Some("PGH-01"));
    assert_eq!(saved_notes[1].sequence, 2);
    assert_eq!(saved_notes[1].number.as_deref(), Some("PGH-02"));

    let overridden = with_actor(
        actor.id,
        override_amounts(
            trip.id,
            ChargeOverrideInput {
                base_price: Some(vnd(1_500_000)),
                fuel_adjustment_percent: Some(Decimal::from(10)),
                adjusted_price: None,
                vat_percent: Some(Decimal::from(8)),
                note: Some("Kế toán chốt lại giá".to_owned()),
            },
        ),
    )
    .await?;
    assert!(overridden.manually_updated_at.is_some());
    assert_eq!(overridden.base_price, Some(vnd(1_500_000)));
    assert_eq!(overridden.adjusted_price, Some(vnd(1_650_000)));
    assert_eq!(overridden.subtotal, vnd(1_650_000));
    assert_eq!(overridden.vat_amount, vnd(132_000));
    assert_eq!(overridden.total, vnd(1_782_000));
    assert_eq!(overridden.note.as_deref(), Some("Kế toán chốt lại giá"));

    assert!(!refresh_waiting(trip.id).await?);

    Ok(())
}

#[laravel::test]
async fn refuses_manual_edits_with_409_when_trip_is_settled(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    let toll_type = create!(FeeType::factory() { code: "toll", name: "Vé cao tốc" }).await?;
    let existing_fee = create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &toll_type,
        amount: vnd(50_000),
        is_auto: false,
    })
    .await?;
    settle(trip.id, &actor).await?;

    let add_err = save_manual_fee(
        trip.id,
        None,
        ManualFeeInput {
            fee_type_id: toll_type.id,
            stop_id: None,
            quantity: None,
            unit_price: None,
            amount: vnd(90_000),
            note: None,
        },
    )
    .await;
    assert_charge_error(add_err, &ChargeError::AlreadySettled);

    let del_err = delete_manual_fee(trip.id, existing_fee.id).await;
    assert_charge_error(del_err, &ChargeError::AlreadySettled);

    let notes_err = replace_notes(
        trip.id,
        vec![DeliveryNoteInput {
            number: Some("PGH-99".to_owned()),
            actual_kg: None,
            chargeable_kg: None,
        }],
    )
    .await;
    assert_charge_error(notes_err, &ChargeError::AlreadySettled);

    let override_err = override_amounts(
        trip.id,
        ChargeOverrideInput {
            base_price: Some(vnd(2_000_000)),
            ..Default::default()
        },
    )
    .await;
    assert_charge_error(override_err, &ChargeError::AlreadySettled);

    let fees = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(charge.id))
        .get()
        .await?;
    assert_eq!(fees.len(), 1);

    Ok(())
}

#[laravel::test]
async fn batch_settle_settles_valid_trips_and_reports_per_trip_failures(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOn,
    })
    .await?;

    let order1 = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let trip1 = create!(Trip::factory() { order: &order1 }).await?;
    create!(TripCharge::factory() {
        trip: &trip1,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;

    let order2 = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let trip2 = create!(Trip::factory() { order: &order2 }).await?;
    create!(TripCharge::factory() {
        trip: &trip2,
        customer: &customer,
        adjusted_price: vnd(1_200_000),
        subtotal: vnd(1_200_000),
        total: vnd(1_200_000),
    })
    .await?;

    let order_missing_mode = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let stop = create!(RouteStop::factory() { order: &order_missing_mode }).await?;
    let trip_missing_mode = create!(Trip::factory() { order: &order_missing_mode }).await?;
    let missing_mode_charge = create!(TripCharge::factory() {
        trip: &trip_missing_mode,
        customer: &customer,
        adjusted_price: vnd(900_000),
        subtotal: vnd(900_000),
        total: vnd(900_000),
    })
    .await?;
    create!(TripChargeWait::factory() {
        trip_charge: &missing_mode_charge,
        stop: &stop,
        waiting_mode: None::<WaitingMode>,
    })
    .await?;

    let result = settle_batch(&[trip1.id, trip_missing_mode.id, trip2.id], &actor).await?;

    assert_eq!(result.settled_ids, vec![trip1.id, trip2.id]);
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].0, trip_missing_mode.id);
    assert!(result.failures[0].1.contains("kiểu chờ"));

    assert_eq!(
        TripSettlement::query()
            .filter(TripSettlement::trip_id.is_in([trip1.id, trip2.id]) & TripSettlement::voided_at.is_null())
            .count()
            .await?,
        2
    );
    assert_eq!(
        TripSettlement::query()
            .filter(TripSettlement::trip_id.eq(trip_missing_mode.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
