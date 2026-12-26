use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::actions::charges::{ensure_not_settled, map_settled_error};
use crate::models::{FeeType, Order, RouteStop, Trip, TripCharge, TripChargeFee, TripChargeNote, TripKind};
use crate::services::activity_log::{self, ActivityEntry};
use crate::support::pricing;

/// Dữ liệu một dòng phí nhập tay do kế toán thêm hoặc sửa trên cước tạm tính.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualFeeInput {
    pub fee_type_id: u64,
    pub stop_id: Option<u64>,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
    pub note: Option<String>,
}

/// Dữ liệu một phiếu giao hàng do kế toán cập nhật trên cước tạm tính.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryNoteInput {
    pub number: Option<String>,
    pub actual_kg: Option<Decimal>,
    pub chargeable_kg: Option<Decimal>,
}

/// Dữ liệu sửa tay số tiền gốc, phụ phí nhiên liệu, giá sau điều chỉnh hoặc VAT của cước tạm tính.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChargeOverrideInput {
    pub base_price: Option<Decimal>,
    pub fuel_adjustment_percent: Option<Decimal>,
    pub adjusted_price: Option<Decimal>,
    pub vat_percent: Option<Decimal>,
    pub note: Option<String>,
}

/// Lỗi nghiệp vụ khi kế toán chỉnh sửa cước tạm tính.
#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum ChargeEditError {
    #[error("Chuyến chưa có cước tạm tính.")]
    #[status(422)]
    MissingCharge,

    #[error("Không thể sửa hoặc xóa phí tự động bằng thao tác phí nhập tay.")]
    #[status(422)]
    AutoFeeImmutable,

    #[error("Chỉ chuyến chở hàng mới sửa được cước tạm tính.")]
    #[status(422)]
    NotCargoTrip,
}

/// Thêm mới hoặc cập nhật một dòng phí nhập tay (`is_auto = false`), tự tính lại tổng cước và ghi
/// `manually_updated_at`.
pub async fn save_manual_fee(trip_id: u64, fee_id: Option<u64>, input: ManualFeeInput) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async move |_| {
        let trip = lock_cargo_trip(trip_id).await?;
        ensure_not_settled(trip_id).await?;

        let mut charge = lock_charge(trip_id).await?;
        let fee_type = FeeType::find_or_fail(input.fee_type_id).await?;
        if let Some(stop_id) = input.stop_id {
            RouteStop::find_or_fail(stop_id).await?;
        }

        let clean_note = normalize_optional_text(input.note.as_deref());
        let event = match fee_id {
            Some(id) => {
                let mut existing = TripChargeFee::query()
                    .filter(TripChargeFee::id.eq(id) & TripChargeFee::trip_charge_id.eq(charge.id))
                    .lock_for_update()
                    .first_or_fail()
                    .await?;
                if existing.is_auto {
                    return Err(ChargeEditError::AutoFeeImmutable.into());
                }

                update!(existing {
                    fee_type_id: fee_type.id,
                    stop_id: input.stop_id,
                    quantity: input.quantity.clone(),
                    unit_price: input.unit_price.clone(),
                    amount: input.amount.clone(),
                    note: clean_note.clone(),
                })
                .await?;
                "updated_manual_fee"
            }
            None => {
                create!(TripChargeFee {
                    trip_charge_id: charge.id,
                    fee_type_id: fee_type.id,
                    stop_id: input.stop_id,
                    quantity: input.quantity.clone(),
                    unit_price: input.unit_price.clone(),
                    amount: input.amount.clone(),
                    note: clean_note.clone(),
                    is_auto: false,
                })
                .await?;
                "created_manual_fee"
            }
        };

        let other_fees_total = sum_fees(charge.id).await?;
        recalculate_fee_totals(&mut charge, other_fees_total).await?;

        let order_code = load_order_code(&trip).await?;
        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "trip_charge".to_owned(),
            subject_id: charge.id,
            event: event.to_owned(),
            description: format!("Cập nhật phí {} cho chuyến {}", fee_type.name, trip_id),
            properties: serde_json::json!({
                "trip_id": trip_id,
                "order_code": order_code,
                "fee_type": fee_type.code,
                "amount": input.amount.to_string(),
            }),
        }))
        .await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

/// Xóa một dòng phí nhập tay (`is_auto = false`), tính lại tổng cước và ghi `manually_updated_at`.
pub async fn delete_manual_fee(trip_id: u64, fee_id: u64) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async move |_| {
        let trip = lock_cargo_trip(trip_id).await?;
        ensure_not_settled(trip_id).await?;

        let mut charge = lock_charge(trip_id).await?;
        let fee = TripChargeFee::query()
            .filter(TripChargeFee::id.eq(fee_id) & TripChargeFee::trip_charge_id.eq(charge.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if fee.is_auto {
            return Err(ChargeEditError::AutoFeeImmutable.into());
        }

        let deleted_amount = fee.amount.clone();
        let deleted_fee_type_id = fee.fee_type_id;
        fee.delete().await?;

        let other_fees_total = sum_fees(charge.id).await?;
        recalculate_fee_totals(&mut charge, other_fees_total).await?;

        let order_code = load_order_code(&trip).await?;
        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "trip_charge".to_owned(),
            subject_id: charge.id,
            event: "deleted_manual_fee".to_owned(),
            description: format!("Xóa phí nhập tay trên chuyến {trip_id}"),
            properties: serde_json::json!({
                "trip_id": trip_id,
                "order_code": order_code,
                "fee_type_id": deleted_fee_type_id,
                "amount": deleted_amount.to_string(),
                "deletion_context": {
                    "action": "delete_manual_fee",
                    "parent_type": "trip_charge",
                    "parent_id": charge.id,
                    "trip_id": trip_id,
                },
            }),
        }))
        .await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

/// Thay thế toàn bộ danh sách phiếu giao hàng của cước tạm tính và đánh dấu `manually_updated_at`.
pub async fn replace_notes(trip_id: u64, notes: Vec<DeliveryNoteInput>) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async move |_| {
        let trip = lock_cargo_trip(trip_id).await?;
        ensure_not_settled(trip_id).await?;

        let mut charge = lock_charge(trip_id).await?;
        let existing_notes = TripChargeNote::query()
            .filter(TripChargeNote::trip_charge_id.eq(charge.id))
            .get()
            .await?;
        for existing in existing_notes {
            existing.delete().await?;
        }

        for (index, item) in notes.iter().enumerate() {
            let sequence = i16::try_from(index + 1)?;
            create!(TripChargeNote {
                trip_charge_id: charge.id,
                sequence: sequence,
                number: normalize_optional_text(item.number.as_deref()),
                actual_kg: item.actual_kg.clone(),
                chargeable_kg: item.chargeable_kg.clone(),
            })
            .await?;
        }

        update!(charge {
            manually_updated_at: laravel::now(),
        })
        .await?;

        let order_code = load_order_code(&trip).await?;
        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "trip_charge".to_owned(),
            subject_id: charge.id,
            event: "updated_notes".to_owned(),
            description: format!("Cập nhật phiếu giao hàng cho chuyến {trip_id}"),
            properties: serde_json::json!({
                "trip_id": trip_id,
                "order_code": order_code,
                "note_count": notes.len(),
            }),
        }))
        .await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

/// Ghi đè số tiền cước hoặc VAT theo chỉnh sửa tay của kế toán và đặt `manually_updated_at`.
pub async fn override_amounts(trip_id: u64, input: ChargeOverrideInput) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async move |_| {
        let trip = lock_cargo_trip(trip_id).await?;
        ensure_not_settled(trip_id).await?;

        let mut charge = lock_charge(trip_id).await?;
        let base_price = input.base_price.or_else(|| charge.base_price.clone());
        let fuel_adjustment_percent = input
            .fuel_adjustment_percent
            .unwrap_or_else(|| charge.fuel_adjustment_percent.clone());
        let adjusted_price = match input.adjusted_price {
            Some(value) => Some(value),
            None => base_price.as_ref().map(|base| {
                let cent: Decimal = "0.01".parse().expect("valid decimal");
                let factor = Decimal::from(1) + &fuel_adjustment_percent * &cent;
                pricing::ceil_thousand_vnd(base * factor)
            }),
        };
        let vat_percent = input.vat_percent.unwrap_or_else(|| charge.vat_percent.clone());
        let note = match input.note {
            Some(text) => normalize_optional_text(Some(&text)),
            None => charge.note.clone(),
        };
        let other_fees_total = charge.other_fees_total.clone();

        recalculate_charge_totals(
            &mut charge,
            base_price,
            fuel_adjustment_percent,
            adjusted_price,
            other_fees_total,
            vat_percent,
            note,
        )
        .await?;

        let order_code = load_order_code(&trip).await?;
        Box::pin(activity_log::record(ActivityEntry {
            actor_id: None,
            subject_type: "trip_charge".to_owned(),
            subject_id: charge.id,
            event: "updated_amounts".to_owned(),
            description: format!("Sửa tay số tiền cước cho chuyến {trip_id}"),
            properties: serde_json::json!({
                "trip_id": trip_id,
                "order_code": order_code,
                "total": charge.total.to_string(),
            }),
        }))
        .await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

async fn lock_cargo_trip(trip_id: u64) -> laravel::Result<Trip> {
    let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
    if trip.kind != TripKind::Cargo {
        return Err(ChargeEditError::NotCargoTrip.into());
    }

    Ok(trip)
}

async fn lock_charge(trip_id: u64) -> laravel::Result<TripCharge> {
    let charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(trip_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(ChargeEditError::MissingCharge)?;

    Ok(charge)
}

async fn sum_fees(trip_charge_id: u64) -> laravel::Result<Decimal> {
    let fees = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(trip_charge_id))
        .get()
        .await?;

    Ok(fees.into_iter().map(|fee| fee.amount).sum())
}

async fn recalculate_fee_totals(charge: &mut TripCharge, other_fees_total: Decimal) -> laravel::Result<()> {
    let base_price = charge.base_price.clone();
    let fuel_adjustment_percent = charge.fuel_adjustment_percent.clone();
    let adjusted_price = charge.adjusted_price.clone();
    let vat_percent = charge.vat_percent.clone();
    let note = charge.note.clone();

    recalculate_charge_totals(
        charge,
        base_price,
        fuel_adjustment_percent,
        adjusted_price,
        other_fees_total,
        vat_percent,
        note,
    )
    .await
}

async fn recalculate_charge_totals(
    charge: &mut TripCharge,
    base_price: Option<Decimal>,
    fuel_adjustment_percent: Decimal,
    adjusted_price: Option<Decimal>,
    other_fees_total: Decimal,
    vat_percent: Decimal,
    note: Option<String>,
) -> laravel::Result<()> {
    let cent: Decimal = "0.01".parse().expect("valid decimal");
    let freight = adjusted_price.clone().unwrap_or_else(|| Decimal::from(0));
    let subtotal = freight + &charge.waiting_fee + &other_fees_total;
    let vat_amount = pricing::round_vnd(&subtotal * &vat_percent * &cent);
    let total = &subtotal + &vat_amount;

    update!(*charge {
        base_price: base_price,
        fuel_adjustment_percent: fuel_adjustment_percent,
        adjusted_price: adjusted_price,
        other_fees_total: other_fees_total,
        subtotal: subtotal,
        vat_percent: vat_percent,
        vat_amount: vat_amount,
        total: total,
        note: note,
        manually_updated_at: laravel::now(),
    })
    .await?;

    Ok(())
}

async fn load_order_code(trip: &Trip) -> laravel::Result<Option<String>> {
    let Some(order_id) = trip.order_id else {
        return Ok(None);
    };

    Ok(Order::find(order_id).await?.map(|order| order.order_code))
}

fn normalize_optional_text(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}
