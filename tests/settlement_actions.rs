use app::actions::settlements::{InvoiceDetails, SettlementError, attach_invoice, settle, void};
use app::models::{
    Area, Customer, FeeType, Location, Order, RouteStop, SettlementItemKind, StopKind, Trip, TripCharge, TripChargeFee,
    TripChargeWait, TripSettlement, User, Vehicle, VehicleType, WaitingFeeRate, WaitingMode, Zone,
};
use app::testing::{on_own_database, overlap};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn assert_settlement_error<T: std::fmt::Debug>(result: laravel::Result<T>, expected: &SettlementError) {
    let error = result.expect_err("expected SettlementError");
    let actual = error
        .downcast_ref::<SettlementError>()
        .unwrap_or_else(|| panic!("expected SettlementError, got: {error:?}"));
    assert_eq!(actual, expected);
}

#[laravel::test]
async fn settling_a_trip_copies_snapshot_and_items_in_one_transaction(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let mut customer = create!(Customer::factory() { name: "Công ty A" }).await?;
    let area = Area::factory().create().await?;
    let mut origin_zone = create!(Zone::factory() { area: &area, name: "Nội Bài" }).await?;
    let mut destination_zone = create!(Zone::factory() { area: &area, name: "Thái Nguyên" }).await?;
    let mut pickup_location = create!(Location::factory() {
        zone: &origin_zone,
        address: "Địa chỉ cũ lấy hàng",
        statement_address: "KCN Nội Bài, Sóc Sơn",
    })
    .await?;
    let mut delivery_location = create!(Location::factory() {
        zone: &destination_zone,
        address: "KCN Yên Bình, Phổ Yên",
        statement_address: None::<String>,
    })
    .await?;
    let mut vehicle = create!(Vehicle::factory() {
        plate_number: "29C-12345",
        vehicle_type: VehicleType::Cold,
        load_capacity: Decimal::from(10),
    })
    .await?;
    let order = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_location,
        address: None::<String>,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_location,
        address: None::<String>,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        started_at: at("2026-12-25T08:00:00+07:00"),
    })
    .await?;

    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        base_price: vnd(1_250_000),
        adjusted_price: vnd(1_294_000),
        waiting_minutes: 70,
        waiting_fee: vnd(100_000),
        other_fees_total: vnd(440_000),
        subtotal: vnd(1_834_000),
        vat_percent: Decimal::from(8),
        vat_amount: vnd(146_720),
        total: vnd(1_980_720),
    })
    .await?;
    create!(TripChargeWait::factory() {
        trip_charge: &charge,
        stop: &pickup_stop,
        waiting_mode: WaitingMode::Normal,
        billable_minutes: 70,
        unit_price: vnd(100_000),
    })
    .await?;
    let lift_type = create!(FeeType::factory() { code: "lift", name: "Nâng hạ" }).await?;
    let loading_type = create!(FeeType::factory() { code: "loading", name: "Bốc xếp" }).await?;
    let toll_type = create!(FeeType::factory() { code: "toll", name: "Vé cao tốc" }).await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &lift_type,
        stop: &pickup_stop,
        amount: vnd(200_000),
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &loading_type,
        stop: &delivery_stop,
        amount: vnd(150_000),
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &toll_type,
        amount: vnd(90_000),
    })
    .await?;

    let settlement = settle(trip.id, &actor).await?;

    update!(customer { name: "Công ty B" }).await?;
    update!(vehicle {
        plate_number: "29C-99999"
    })
    .await?;
    update!(origin_zone {
        name: "Vùng đi mới"
    })
    .await?;
    update!(destination_zone {
        name: "Vùng đến mới"
    })
    .await?;
    update!(pickup_location {
        statement_address: "Địa chỉ mới"
    })
    .await?;
    update!(delivery_location {
        address: "Địa chỉ giao mới"
    })
    .await?;

    let saved = TripSettlement::query()
        .with(TripSettlement::items)
        .find_or_fail(settlement.id)
        .await?;

    assert_eq!(saved.total, vnd(1_980_720));
    assert_eq!(saved.subtotal, vnd(1_834_000));
    assert_eq!(saved.vat_amount, vnd(146_720));
    assert_eq!(saved.customer_name, "Công ty A");
    assert_eq!(saved.plate_number.as_deref(), Some("29C-12345"));
    assert_eq!(saved.vehicle_type.as_deref(), Some("cold"));
    assert_eq!(saved.tonnage, Some(Decimal::from(10).with_scale(2)));
    assert_eq!(saved.origin_zone_name.as_deref(), Some("Nội Bài"));
    assert_eq!(saved.destination_zone_name.as_deref(), Some("Thái Nguyên"));
    assert_eq!(saved.pickup_address.as_deref(), Some("KCN Nội Bài, Sóc Sơn"));
    assert_eq!(saved.delivery_address.as_deref(), Some("KCN Yên Bình, Phổ Yên"));
    assert_eq!(saved.run_on, Some("2026-12-25".parse().expect("valid date")));
    assert_eq!(saved.settled_by, Some(actor.id));

    assert_eq!(saved.items.len(), 5);
    assert_eq!(
        saved
            .items
            .iter()
            .filter(|item| item.kind == SettlementItemKind::Freight)
            .count(),
        1
    );
    assert_eq!(
        saved
            .items
            .iter()
            .filter(|item| item.kind == SettlementItemKind::Waiting)
            .count(),
        1
    );
    assert_eq!(
        saved
            .items
            .iter()
            .filter(|item| item.kind == SettlementItemKind::Fee)
            .count(),
        3
    );

    let items_sum: Decimal = saved.items.iter().map(|item| item.amount.clone()).sum();
    assert_eq!(items_sum, saved.subtotal);

    Ok(())
}

#[laravel::test]
async fn run_on_uses_vietnam_timezone_on_first_day_of_month(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let trip = create!(Trip::factory() {
        started_at: at("2026-12-01T01:00:00+07:00"),
    })
    .await?;
    create!(TripCharge::factory() {
        trip: &trip,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;

    let settlement = settle(trip.id, &actor).await?;

    assert_eq!(settlement.run_on, Some("2026-12-01".parse().expect("valid date")));

    Ok(())
}

#[laravel::test]
async fn refuses_settling_when_charge_is_missing_or_waiting_mode_is_unselected(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let trip_without_charge = Trip::factory().create().await?;

    let missing_charge = settle(trip_without_charge.id, &actor).await;
    assert_settlement_error(missing_charge, &SettlementError::MissingCharge);
    assert_eq!(
        TripSettlement::query()
            .filter(TripSettlement::trip_id.eq(trip_without_charge.id))
            .count()
            .await?,
        0
    );

    let customer = Customer::factory().create().await?;
    create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOn,
    })
    .await?;
    let order = create!(Order::factory() { customer: &customer }).await?;
    let stop = create!(RouteStop::factory() { order: &order }).await?;
    let trip_missing_mode = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip_missing_mode,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    create!(TripChargeWait::factory() {
        trip_charge: &charge,
        stop: &stop,
        waiting_mode: None::<WaitingMode>,
    })
    .await?;

    let missing_mode = settle(trip_missing_mode.id, &actor).await;
    assert_settlement_error(missing_mode, &SettlementError::MissingWaitingMode);
    assert_eq!(
        TripSettlement::query()
            .filter(TripSettlement::trip_id.eq(trip_missing_mode.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn attaches_invoice_to_active_settlement_and_refuses_voided(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let trip = Trip::factory().create().await?;
    create!(TripCharge::factory() {
        trip: &trip,
        adjusted_price: vnd(1_834_000),
        subtotal: vnd(1_834_000),
        vat_percent: Decimal::from(8),
        vat_amount: vnd(146_720),
        total: vnd(1_980_720),
    })
    .await?;
    let settlement = settle(trip.id, &actor).await?;
    let invoice_date = "2026-12-25".parse().expect("valid date");

    let updated = attach_invoice(
        settlement.id,
        InvoiceDetails {
            symbol: Some("1C26TAA".to_owned()),
            number: "00000123".to_owned(),
            date: invoice_date,
        },
    )
    .await?;

    assert_eq!(updated.invoice_symbol.as_deref(), Some("1C26TAA"));
    assert_eq!(updated.invoice_number.as_deref(), Some("00000123"));
    assert_eq!(updated.invoice_date, Some(invoice_date));
    assert_eq!(updated.total, vnd(1_980_720));

    void(settlement.id, "Sai thông tin".to_owned(), &actor).await?;

    let rejected = attach_invoice(
        settlement.id,
        InvoiceDetails {
            symbol: Some("1C26TAB".to_owned()),
            number: "00000124".to_owned(),
            date: invoice_date,
        },
    )
    .await;
    assert_settlement_error(rejected, &SettlementError::AlreadyVoided);

    Ok(())
}

#[laravel::test]
async fn voids_with_reason_allows_resettling_and_refuses_blank_or_double_void(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let trip = Trip::factory().create().await?;
    let mut charge = create!(TripCharge::factory() {
        trip: &trip,
        adjusted_price: vnd(1_834_000),
        subtotal: vnd(1_834_000),
        vat_percent: Decimal::from(8),
        vat_amount: vnd(146_720),
        total: vnd(1_980_720),
    })
    .await?;
    let first = settle(trip.id, &actor).await?;

    for blank in ["", " ", "\n\t", "\u{00A0}"] {
        let result = void(first.id, blank.to_owned(), &actor).await;
        assert_settlement_error(result, &SettlementError::MissingVoidReason);
    }

    let voided = void(first.id, "Sai phí nâng hạ".to_owned(), &actor).await?;
    assert!(voided.voided_at.is_some());
    assert_eq!(voided.voided_by, Some(actor.id));
    assert_eq!(voided.void_reason.as_deref(), Some("Sai phí nâng hạ"));

    let second_void = void(first.id, "Hủy lại".to_owned(), &actor).await;
    assert_settlement_error(second_void, &SettlementError::AlreadyVoided);

    update!(charge {
        adjusted_price: vnd(1_734_000),
        subtotal: vnd(1_734_000),
        vat_amount: vnd(138_720),
        total: vnd(1_872_720),
    })
    .await?;

    let second = settle(trip.id, &actor).await?;
    assert_eq!(second.total, vnd(1_872_720));

    let history = TripSettlement::query()
        .filter(TripSettlement::trip_id.eq(trip.id))
        .order_by(TripSettlement::id)
        .get()
        .await?;
    assert_eq!(history.len(), 2);
    assert!(history[0].voided_at.is_some());
    assert!(history[1].voided_at.is_none());
    assert_eq!(history[1].total, vnd(1_872_720));

    Ok(())
}

#[laravel::test]
async fn two_accountants_settling_the_same_trip_concurrently_create_only_one_settlement(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let actor_a = User::factory().create().await?;
        let actor_b = User::factory().create().await?;
        let trip = Trip::factory().create().await?;
        create!(TripCharge::factory() {
            trip: &trip,
            adjusted_price: vnd(1_000_000),
            subtotal: vnd(1_000_000),
            total: vnd(1_000_000),
        })
        .await?;

        let (res_a, res_b) = tokio::join!(settle(trip.id, &actor_a), settle(trip.id, &actor_b));
        match (res_a, res_b) {
            (Ok(_), Err(err)) | (Err(err), Ok(_)) => {
                assert_settlement_error::<TripSettlement>(Err(err), &SettlementError::AlreadySettled);
            }
            other => panic!("expected one Ok and one AlreadySettled, got: {other:?}"),
        }

        assert_eq!(
            TripSettlement::query()
                .filter(TripSettlement::trip_id.eq(trip.id))
                .count()
                .await?,
            1
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn settling_waits_for_concurrent_charge_deletion_and_refuses_with_missing_charge(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let actor = User::factory().create().await?;
        let charge = TripCharge::factory().create().await?;
        let trip_id = charge.trip_id;

        let outcome = overlap(async || charge.delete().await, async || settle(trip_id, &actor).await).await?;
        assert_settlement_error(outcome, &SettlementError::MissingCharge);
        assert_eq!(
            TripSettlement::query()
                .filter(TripSettlement::trip_id.eq(trip_id))
                .count()
                .await?,
            0
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_accountants_voiding_concurrently_succeeds_only_once(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let actor_a = User::factory().create().await?;
        let actor_b = User::factory().create().await?;
        let trip = Trip::factory().create().await?;
        create!(TripCharge::factory() {
            trip: &trip,
            adjusted_price: vnd(1_000_000),
            subtotal: vnd(1_000_000),
            total: vnd(1_000_000),
        })
        .await?;
        let settlement = settle(trip.id, &actor_a).await?;

        let (res_a, res_b) = tokio::join!(
            void(settlement.id, "Lý do 1".to_owned(), &actor_a),
            void(settlement.id, "Lý do 2".to_owned(), &actor_b)
        );
        match (res_a, res_b) {
            (Ok(_), Err(err)) | (Err(err), Ok(_)) => {
                assert_settlement_error::<TripSettlement>(Err(err), &SettlementError::AlreadyVoided);
            }
            other => panic!("expected one Ok and one AlreadyVoided, got: {other:?}"),
        }

        Ok(())
    })
    .await
}
