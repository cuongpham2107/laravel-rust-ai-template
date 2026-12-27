use std::collections::{HashMap, HashSet};

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{
    Area, CargoType, CheckpointType, Customer, FeeCalcMethod, FeeRate, FreightRate, FreightRateTier, Location,
    LocationMatchMode, Order, OrderType, PricingMethod, RouteStop, RouteTravelTime, StopKind, Trip, TripCharge,
    TripChargeFee, TripChargeNote, TripChargeWait, TripCheckpoint, TripKind, TripSettlement, TripStatus, Vehicle,
    VehicleType, WaitingFeeRate, WaitingFeeTier, WaitingMode, WaitingStops,
};
use crate::support::pricing::{self, WaitingGroup};

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum ChargeError {
    #[error("Chuyến đã chốt cước, không thể tính lại.")]
    #[status(409)]
    AlreadySettled,

    #[error("Chỉ chuyến chở hàng mới tính cước.")]
    #[status(422)]
    NotCargoTrip,
}

/// Tính và lưu toàn bộ cước tạm tính (giá gốc, phụ phí, giờ chờ từng điểm, phí tự cộng, VAT)
/// cho một chuyến; giữ nguyên phí nhập tay.
pub async fn calculate(trip_id: u64) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.kind != TripKind::Cargo {
            return Err(ChargeError::NotCargoTrip.into());
        }

        let existing_charge = TripCharge::query()
            .filter(TripCharge::trip_id.eq(trip_id))
            .lock_for_update()
            .first()
            .await?;

        ensure_not_settled(trip_id).await?;

        let order_id = trip
            .order_id
            .ok_or_else(|| laravel::Error::msg("cargo trip is missing order_id"))?;
        let order = Order::find_or_fail(order_id).await?;
        let customer = Customer::find_or_fail(order.customer_id).await?;
        let area = Area::find_or_fail(order.area_id).await?;
        let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;

        let stops = RouteStop::query()
            .filter(RouteStop::order_id.eq(order.id))
            .order_by(RouteStop::sequence.asc())
            .order_by(RouteStop::id.asc())
            .get()
            .await?;
        let locations = load_stop_locations(&stops).await?;
        let (pickup_stops, delivery_stops) = split_stops(&stops);

        let effective_date = pricing::vietnam_date(
            order
                .planned_loading_at
                .or(trip.started_at)
                .or(trip.planned_at)
                .unwrap_or_else(|| laravel::now().timestamp()),
        );

        let notes = match &existing_charge {
            Some(charge) => {
                TripChargeNote::query()
                    .filter(TripChargeNote::trip_charge_id.eq(charge.id))
                    .order_by(TripChargeNote::sequence.asc())
                    .order_by(TripChargeNote::id.asc())
                    .get()
                    .await?
            }
            None => Vec::new(),
        };

        let existing_waits = match &existing_charge {
            Some(charge) => {
                TripChargeWait::query()
                    .filter(TripChargeWait::trip_charge_id.eq(charge.id))
                    .get()
                    .await?
            }
            None => Vec::new(),
        };

        let normalized_rate_type = normalize_rate_type(order.rate_type.as_deref());
        let chargeable_tonnage = sanitize_chargeable_tonnage(
            existing_charge
                .as_ref()
                .and_then(|charge| charge.chargeable_tonnage.as_ref())
                .or(vehicle.load_capacity.as_ref()),
        );
        let is_return_load = order.is_return_load;
        let return_load_percent = existing_charge
            .as_ref()
            .map_or_else(|| Decimal::from(50), |charge| charge.return_load_percent.clone());
        let is_cancelled_trip = trip.status == TripStatus::Cancelled || trip.cancelled_at.is_some();
        let cancel_trip_percent = if is_cancelled_trip {
            existing_charge
                .as_ref()
                .filter(|charge| charge.cancel_trip_percent > Decimal::from(0))
                .map_or_else(
                    || customer.cancel_trip_percent.clone(),
                    |charge| charge.cancel_trip_percent.clone(),
                )
        } else {
            Decimal::from(0)
        };
        let fuel_adjustment_percent = customer.fuel_adjustment_percent.clone();
        let vat_percent = existing_charge
            .as_ref()
            .map_or_else(|| Decimal::from(0), |charge| charge.vat_percent.clone());
        let surcharge_type = existing_charge
            .as_ref()
            .and_then(|charge| charge.surcharge_type.clone());
        let price_code = existing_charge.as_ref().and_then(|charge| charge.price_code.clone());
        let note = existing_charge.as_ref().and_then(|charge| charge.note.clone());

        let origin_zone_id = first_zone_id(&pickup_stops, &locations);
        let dest_zone_id = first_zone_id(&delivery_stops, &locations);

        let matched_rate = match (origin_zone_id, dest_zone_id) {
            (Some(origin), Some(dest)) => {
                find_freight_rate(
                    order.customer_id,
                    origin,
                    dest,
                    order.cargo_type,
                    &normalized_rate_type,
                    effective_date,
                )
                .await?
            }
            _ => None,
        };

        let (freight_rate_id, pricing_method, unit_freight_price) = match &matched_rate {
            Some(rate) => {
                let price =
                    select_freight_price(rate, vehicle.vehicle_type, chargeable_tonnage.as_ref(), &notes, &order);
                (Some(rate.id), rate.pricing_method, price)
            }
            None => (None, PricingMethod::ByVehicle, None),
        };

        let base_price = unit_freight_price.map(|unit_price| {
            pricing::compute_base_price(
                unit_price,
                is_return_load,
                return_load_percent.clone(),
                is_cancelled_trip,
                cancel_trip_percent.clone(),
            )
        });

        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .get()
            .await?;

        let waiting_plan = build_waiting_plan(WaitingInput {
            order: &order,
            area: &area,
            pricing_method,
            chargeable_tonnage: chargeable_tonnage.as_ref(),
            surcharge_type: surcharge_type.as_deref(),
            notes: &notes,
            pickup_stops: &pickup_stops,
            delivery_stops: &delivery_stops,
            locations: &locations,
            checkpoints: &checkpoints,
            effective_date,
            existing_waits: &existing_waits,
            override_wait_mode: None,
        })
        .await?;

        let manual_fees = match &existing_charge {
            Some(charge) => {
                TripChargeFee::query()
                    .with(TripChargeFee::fee_type)
                    .filter(TripChargeFee::trip_charge_id.eq(charge.id) & TripChargeFee::is_auto.eq(false))
                    .get()
                    .await?
            }
            None => Vec::new(),
        };
        let manual_fee_codes: HashSet<String> = manual_fees
            .iter()
            .filter_map(|fee| fee.fee_type.try_loaded().map(|fee_type| fee_type.code.clone()))
            .collect();
        let manual_fees_total: Decimal = manual_fees.into_iter().map(|fee| fee.amount).sum();

        let auto_fees = build_auto_fees(
            &order,
            &pickup_stops,
            &delivery_stops,
            &locations,
            base_price.as_ref(),
            &manual_fee_codes,
        )
        .await?;
        let auto_fees_total: Decimal = auto_fees.iter().map(|fee| fee.amount.clone()).sum();
        let other_fees_total = manual_fees_total + auto_fees_total;

        let totals = pricing::compute_totals(
            base_price,
            fuel_adjustment_percent.clone(),
            waiting_plan.waiting_fee,
            other_fees_total,
            vat_percent.clone(),
        );

        let charge = match existing_charge {
            Some(mut charge) => {
                update!(charge {
                    customer_id: order.customer_id,
                    freight_rate_id: freight_rate_id,
                    price_code: price_code,
                    cargo_type: order.cargo_type,
                    rate_type: normalized_rate_type,
                    surcharge_type: surcharge_type,
                    chargeable_tonnage: chargeable_tonnage,
                    is_return_load: is_return_load,
                    return_load_percent: return_load_percent,
                    is_cancelled_trip: is_cancelled_trip,
                    cancel_trip_percent: cancel_trip_percent,
                    base_price: totals.base_price,
                    fuel_adjustment_percent: fuel_adjustment_percent,
                    adjusted_price: totals.adjusted_price,
                    waiting_minutes: waiting_plan.waiting_minutes,
                    waiting_fee: totals.waiting_fee,
                    other_fees_total: totals.other_fees_total,
                    subtotal: totals.subtotal,
                    vat_percent: vat_percent,
                    vat_amount: totals.vat_amount,
                    total: totals.total,
                    note: note,
                })
                .await?;
                charge
            }
            None => {
                create!(TripCharge {
                    trip_id: trip.id,
                    customer_id: order.customer_id,
                    freight_rate_id: freight_rate_id,
                    price_code: price_code,
                    cargo_type: order.cargo_type,
                    rate_type: normalized_rate_type,
                    surcharge_type: surcharge_type,
                    chargeable_tonnage: chargeable_tonnage,
                    is_return_load: is_return_load,
                    return_load_percent: return_load_percent,
                    is_cancelled_trip: is_cancelled_trip,
                    cancel_trip_percent: cancel_trip_percent,
                    base_price: totals.base_price,
                    fuel_adjustment_percent: fuel_adjustment_percent,
                    adjusted_price: totals.adjusted_price,
                    waiting_minutes: waiting_plan.waiting_minutes,
                    waiting_fee: totals.waiting_fee,
                    other_fees_total: totals.other_fees_total,
                    subtotal: totals.subtotal,
                    vat_percent: vat_percent,
                    vat_amount: totals.vat_amount,
                    total: totals.total,
                    note: note,
                })
                .await?
            }
        };

        sync_waits(charge.id, &existing_waits, &waiting_plan.rows).await?;
        sync_auto_fees(charge.id, &auto_fees).await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

/// Chỉ tính lại giờ chờ và tổng tiền của một chuyến chưa chốt và chưa sửa tay;
/// trả `true` nếu số tiền thay đổi.
pub async fn refresh_waiting(trip_id: u64) -> laravel::Result<bool> {
    let outcome = db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.kind != TripKind::Cargo {
            return Err(ChargeError::NotCargoTrip.into());
        }

        let Some(mut charge) = TripCharge::query()
            .filter(TripCharge::trip_id.eq(trip_id))
            .lock_for_update()
            .first()
            .await?
        else {
            ensure_not_settled(trip_id).await?;
            return Ok(false);
        };

        ensure_not_settled(trip_id).await?;

        if charge.manually_updated_at.is_some() {
            return Ok(false);
        }

        let order_id = trip
            .order_id
            .ok_or_else(|| laravel::Error::msg("cargo trip is missing order_id"))?;
        let order = Order::find_or_fail(order_id).await?;
        let area = Area::find_or_fail(order.area_id).await?;

        let pricing_method = match charge.freight_rate_id {
            Some(rate_id) => FreightRate::find(rate_id)
                .await?
                .map_or(PricingMethod::ByVehicle, |rate| rate.pricing_method),
            None => PricingMethod::ByVehicle,
        };

        let stops = RouteStop::query()
            .filter(RouteStop::order_id.eq(order.id))
            .order_by(RouteStop::sequence.asc())
            .order_by(RouteStop::id.asc())
            .get()
            .await?;
        let locations = load_stop_locations(&stops).await?;
        let (pickup_stops, delivery_stops) = split_stops(&stops);
        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .get()
            .await?;
        let notes = TripChargeNote::query()
            .filter(TripChargeNote::trip_charge_id.eq(charge.id))
            .order_by(TripChargeNote::sequence.asc())
            .order_by(TripChargeNote::id.asc())
            .get()
            .await?;
        let existing_waits = TripChargeWait::query()
            .filter(TripChargeWait::trip_charge_id.eq(charge.id))
            .get()
            .await?;

        let effective_date = pricing::vietnam_date(
            order
                .planned_loading_at
                .or(trip.started_at)
                .or(trip.planned_at)
                .unwrap_or_else(|| laravel::now().timestamp()),
        );

        let chargeable_tonnage = sanitize_chargeable_tonnage(charge.chargeable_tonnage.as_ref());
        let waiting_plan = build_waiting_plan(WaitingInput {
            order: &order,
            area: &area,
            pricing_method,
            chargeable_tonnage: chargeable_tonnage.as_ref(),
            surcharge_type: charge.surcharge_type.as_deref(),
            notes: &notes,
            pickup_stops: &pickup_stops,
            delivery_stops: &delivery_stops,
            locations: &locations,
            checkpoints: &checkpoints,
            effective_date,
            existing_waits: &existing_waits,
            override_wait_mode: None,
        })
        .await?;

        let totals = compute_totals_preserving_freight(&charge, waiting_plan.waiting_fee.clone());
        let amount_changed = charge.waiting_fee != totals.waiting_fee
            || charge.subtotal != totals.subtotal
            || charge.vat_amount != totals.vat_amount
            || charge.total != totals.total;

        sync_waits(charge.id, &existing_waits, &waiting_plan.rows).await?;

        update!(charge {
            waiting_minutes: waiting_plan.waiting_minutes,
            waiting_fee: totals.waiting_fee,
            subtotal: totals.subtotal,
            vat_amount: totals.vat_amount,
            total: totals.total,
        })
        .await?;

        Ok(amount_changed)
    })
    .await;

    map_settled_error(outcome)
}

/// Gán kiểu chờ (nổ máy / không nổ máy) cho một điểm chờ và tính lại ngay phí chờ và tổng cước tạm tính.
pub async fn set_waiting_mode(trip_charge_wait_id: u64, mode: WaitingMode) -> laravel::Result<TripCharge> {
    let outcome = db::transaction_with_attempts(3, async |_| {
        let initial_wait = TripChargeWait::find_or_fail(trip_charge_wait_id).await?;
        let initial_charge = TripCharge::find_or_fail(initial_wait.trip_charge_id).await?;
        let trip = Trip::query()
            .lock_for_update()
            .find_or_fail(initial_charge.trip_id)
            .await?;
        if trip.kind != TripKind::Cargo {
            return Err(ChargeError::NotCargoTrip.into());
        }

        let mut charge = TripCharge::query()
            .lock_for_update()
            .find_or_fail(initial_charge.id)
            .await?;
        ensure_not_settled(trip.id).await?;

        let order_id = trip
            .order_id
            .ok_or_else(|| laravel::Error::msg("cargo trip is missing order_id"))?;
        let order = Order::find_or_fail(order_id).await?;
        let area = Area::find_or_fail(order.area_id).await?;

        let pricing_method = match charge.freight_rate_id {
            Some(rate_id) => FreightRate::find(rate_id)
                .await?
                .map_or(PricingMethod::ByVehicle, |rate| rate.pricing_method),
            None => PricingMethod::ByVehicle,
        };

        let stops = RouteStop::query()
            .filter(RouteStop::order_id.eq(order.id))
            .order_by(RouteStop::sequence.asc())
            .order_by(RouteStop::id.asc())
            .get()
            .await?;
        let locations = load_stop_locations(&stops).await?;
        let (pickup_stops, delivery_stops) = split_stops(&stops);
        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .get()
            .await?;
        let notes = TripChargeNote::query()
            .filter(TripChargeNote::trip_charge_id.eq(charge.id))
            .order_by(TripChargeNote::sequence.asc())
            .order_by(TripChargeNote::id.asc())
            .get()
            .await?;
        let existing_waits = TripChargeWait::query()
            .filter(TripChargeWait::trip_charge_id.eq(charge.id))
            .get()
            .await?;

        let effective_date = pricing::vietnam_date(
            order
                .planned_loading_at
                .or(trip.started_at)
                .or(trip.planned_at)
                .unwrap_or_else(|| laravel::now().timestamp()),
        );

        let chargeable_tonnage = sanitize_chargeable_tonnage(charge.chargeable_tonnage.as_ref());
        let waiting_plan = build_waiting_plan(WaitingInput {
            order: &order,
            area: &area,
            pricing_method,
            chargeable_tonnage: chargeable_tonnage.as_ref(),
            surcharge_type: charge.surcharge_type.as_deref(),
            notes: &notes,
            pickup_stops: &pickup_stops,
            delivery_stops: &delivery_stops,
            locations: &locations,
            checkpoints: &checkpoints,
            effective_date,
            existing_waits: &existing_waits,
            override_wait_mode: Some((initial_wait.stop_id, mode)),
        })
        .await?;

        let totals = compute_totals_preserving_freight(&charge, waiting_plan.waiting_fee.clone());

        sync_waits(charge.id, &existing_waits, &waiting_plan.rows).await?;

        update!(charge {
            waiting_minutes: waiting_plan.waiting_minutes,
            waiting_fee: totals.waiting_fee,
            subtotal: totals.subtotal,
            vat_amount: totals.vat_amount,
            total: totals.total,
        })
        .await?;

        Ok(charge)
    })
    .await;

    map_settled_error(outcome)
}

pub(crate) async fn ensure_not_settled(trip_id: u64) -> laravel::Result<()> {
    let settled = TripSettlement::query()
        .filter(TripSettlement::trip_id.eq(trip_id) & TripSettlement::voided_at.is_null())
        .exists()
        .await?;
    if settled {
        return Err(ChargeError::AlreadySettled.into());
    }

    Ok(())
}

pub(crate) fn map_settled_error<T>(outcome: laravel::Result<T>) -> laravel::Result<T> {
    match outcome {
        Ok(value) => Ok(value),
        Err(error) if is_settled_violation(&error) => Err(ChargeError::AlreadySettled.into()),
        Err(error) => Err(error),
    }
}

fn is_settled_violation(error: &laravel::Error) -> bool {
    let Some(constraint) = error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
    else {
        return false;
    };

    matches!(
        constraint,
        "trip_charges_settled_check"
            | "trip_charge_notes_settled_check"
            | "trip_charge_waits_settled_check"
            | "trip_charge_fees_settled_check"
    )
}

fn compute_totals_preserving_freight(charge: &TripCharge, waiting_fee: Decimal) -> pricing::ChargeTotals {
    let cent: Decimal = "0.01".parse().expect("valid decimal");
    let freight = charge.adjusted_price.clone().unwrap_or_else(|| Decimal::from(0));
    let subtotal = freight + &waiting_fee + &charge.other_fees_total;
    let vat_amount = pricing::round_vnd(&subtotal * &charge.vat_percent * &cent);
    let total = &subtotal + &vat_amount;

    pricing::ChargeTotals {
        base_price: charge.base_price.clone(),
        adjusted_price: charge.adjusted_price.clone(),
        waiting_fee,
        other_fees_total: charge.other_fees_total.clone(),
        subtotal,
        vat_amount,
        total,
    }
}

async fn load_stop_locations(stops: &[RouteStop]) -> laravel::Result<HashMap<u64, Location>> {
    let location_ids: Vec<u64> = stops
        .iter()
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if location_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let locations = Location::query()
        .filter(Location::id.is_in(&location_ids))
        .get()
        .await?;

    Ok(locations.into_iter().map(|loc| (loc.id, loc)).collect())
}

fn split_stops(stops: &[RouteStop]) -> (Vec<&RouteStop>, Vec<&RouteStop>) {
    let pickups = stops.iter().filter(|stop| stop.kind == StopKind::Pickup).collect();
    let deliveries = stops.iter().filter(|stop| stop.kind == StopKind::Delivery).collect();

    (pickups, deliveries)
}

fn first_zone_id(stops: &[&RouteStop], locations: &HashMap<u64, Location>) -> Option<u64> {
    stops
        .first()
        .and_then(|stop| stop.location_id)
        .and_then(|loc_id| locations.get(&loc_id))
        .and_then(|loc| loc.zone_id)
}

fn normalize_rate_type(rate_type: Option<&str>) -> String {
    match rate_type.map(str::trim) {
        None | Some("" | "Chuẩn") => String::new(),
        Some(other) => other.to_owned(),
    }
}

/// Chặn tràn cột `trip_charges.chargeable_tonnage` (`decimal(5,2)`): chỉ nhận `0..=999.99`, làm tròn 2 chữ số.
#[must_use]
pub fn sanitize_chargeable_tonnage(value: Option<&Decimal>) -> Option<Decimal> {
    let value = value?.round(2);
    let max: Decimal = "999.99".parse().expect("valid decimal");
    if value < Decimal::from(0) || value > max {
        None
    } else {
        Some(value)
    }
}

fn is_vehicle_waiting_tier(value: &Decimal) -> bool {
    ["1.25", "2.5", "3.5", "5.0", "8.0"]
        .iter()
        .any(|tier| value == &tier.parse::<Decimal>().expect("valid decimal"))
}

/// Quy đổi trọng lượng tính cước (tấn) của đơn theo khoảng cân sang bậc tải trọng xe để tra phí chờ.
fn waiting_tonnage_for_by_weight(
    total_kg_tons: Option<&Decimal>,
    chargeable_tonnage: Option<&Decimal>,
) -> Option<Decimal> {
    let from_weight = total_kg_tons.filter(|weight| **weight > Decimal::from(0));
    let weight = match from_weight {
        Some(weight) => weight.clone(),
        None => {
            let fallback = chargeable_tonnage?.clone();
            if fallback <= Decimal::from(0) || is_vehicle_waiting_tier(&fallback) {
                return (fallback > Decimal::from(0)).then_some(fallback);
            }
            fallback
        }
    };

    let tier = |text: &str| text.parse::<Decimal>().expect("valid decimal");
    if weight < Decimal::from(2) {
        Some(tier("2.5"))
    } else if weight < Decimal::from(3) {
        Some(tier("3.5"))
    } else if weight < Decimal::from(4) {
        Some(tier("5.0"))
    } else if weight <= Decimal::from(7) {
        Some(tier("8.0"))
    } else {
        chargeable_tonnage.cloned()
    }
}

fn normalize_opt_str(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty() && *text != "Chuẩn")
}

async fn find_freight_rate(
    customer_id: u64,
    origin_zone_id: u64,
    dest_zone_id: u64,
    cargo_type: CargoType,
    rate_type: &str,
    effective_date: Date,
) -> laravel::Result<Option<FreightRate>> {
    let cargo_candidates = match cargo_type {
        CargoType::Dgr => vec![CargoType::Dgr, CargoType::Gcr],
        CargoType::Gcr => vec![CargoType::Gcr],
    };

    for cargo in cargo_candidates {
        for (origin, dest) in [(origin_zone_id, dest_zone_id), (dest_zone_id, origin_zone_id)] {
            let rate = FreightRate::query()
                .with(FreightRate::tiers)
                .filter(
                    FreightRate::customer_id.eq(customer_id)
                        & FreightRate::origin_zone_id.eq(origin)
                        & FreightRate::destination_zone_id.eq(dest)
                        & FreightRate::cargo_type.eq(cargo)
                        & FreightRate::rate_type.eq(rate_type)
                        & (FreightRate::effective_from.is_null() | FreightRate::effective_from.le(effective_date))
                        & (FreightRate::effective_to.is_null() | FreightRate::effective_to.ge(effective_date)),
                )
                .order_by(FreightRate::effective_from.desc())
                .order_by(FreightRate::id.desc())
                .first()
                .await?;

            if rate.is_some() {
                return Ok(rate);
            }
        }
    }

    Ok(None)
}

fn select_freight_price(
    rate: &FreightRate,
    vehicle_type: VehicleType,
    chargeable_tonnage: Option<&Decimal>,
    notes: &[TripChargeNote],
    order: &Order,
) -> Option<Decimal> {
    let tiers: &[FreightRateTier] = &rate.tiers;
    let milli: Decimal = "0.001".parse().expect("valid decimal");

    match rate.pricing_method {
        PricingMethod::ByVehicle => {
            let tonnage = chargeable_tonnage?;
            let exact = tiers
                .iter()
                .find(|tier| tier.vehicle_type == Some(vehicle_type) && tier.tonnage.as_ref() == Some(tonnage));
            let generic = tiers
                .iter()
                .find(|tier| tier.vehicle_type.is_none() && tier.tonnage.as_ref() == Some(tonnage));

            exact.or(generic).map(|tier| tier.price.clone())
        }
        PricingMethod::ByWeightRange => {
            let weights_in_tons: Vec<Decimal> = if notes.is_empty() {
                order
                    .chargeable_weight
                    .as_ref()
                    .or(order.total_weight.as_ref())
                    .map(|kg| vec![kg * &milli])
                    .unwrap_or_default()
            } else {
                notes
                    .iter()
                    .filter_map(|note| note.chargeable_kg.as_ref().or(note.actual_kg.as_ref()))
                    .map(|kg| kg * &milli)
                    .collect()
            };

            if weights_in_tons.is_empty() {
                return None;
            }

            let specific_tiers: Vec<&FreightRateTier> = tiers
                .iter()
                .filter(|tier| tier.vehicle_type == Some(vehicle_type) && tier.from_ton.is_some())
                .collect();
            let generic_tiers: Vec<&FreightRateTier> = tiers
                .iter()
                .filter(|tier| tier.vehicle_type.is_none() && tier.from_ton.is_some())
                .collect();

            let mut total = Decimal::from(0);
            for weight in &weights_in_tons {
                let matched = pricing::match_range_tier(&specific_tiers, weight, freight_tier_bounds)
                    .or_else(|| pricing::match_range_tier(&generic_tiers, weight, freight_tier_bounds))?;
                total += &matched.price;
            }

            Some(total)
        }
    }
}

fn freight_tier_bounds<'a>(tier: &'a &FreightRateTier) -> Option<(&'a Decimal, Option<&'a Decimal>)> {
    tier.from_ton.as_ref().map(|from| (from, tier.to_ton.as_ref()))
}

fn waiting_tier_bounds<'a>(tier: &'a &WaitingFeeTier) -> Option<(&'a Decimal, Option<&'a Decimal>)> {
    tier.from_ton.as_ref().map(|from| (from, tier.to_ton.as_ref()))
}

struct WaitingInput<'a> {
    order: &'a Order,
    area: &'a Area,
    pricing_method: PricingMethod,
    chargeable_tonnage: Option<&'a Decimal>,
    surcharge_type: Option<&'a str>,
    notes: &'a [TripChargeNote],
    pickup_stops: &'a [&'a RouteStop],
    delivery_stops: &'a [&'a RouteStop],
    locations: &'a HashMap<u64, Location>,
    checkpoints: &'a [TripCheckpoint],
    effective_date: Date,
    existing_waits: &'a [TripChargeWait],
    override_wait_mode: Option<(u64, WaitingMode)>,
}

struct PlannedWaitRow {
    stop_id: u64,
    waiting_mode: Option<WaitingMode>,
    service_minutes: i32,
    queue_minutes: i32,
    free_minutes: i32,
    billable_minutes: i32,
    unit_price: Option<Decimal>,
    waiting_fee_rate_id: Option<u64>,
}

struct WaitingPlan {
    rows: Vec<PlannedWaitRow>,
    waiting_minutes: i32,
    waiting_fee: Decimal,
}

async fn build_waiting_plan(input: WaitingInput<'_>) -> laravel::Result<WaitingPlan> {
    let mut ordered_stops: Vec<&RouteStop> = Vec::with_capacity(input.pickup_stops.len() + input.delivery_stops.len());
    ordered_stops.extend(input.pickup_stops.iter().copied());
    ordered_stops.extend(input.delivery_stops.iter().copied());

    if ordered_stops.is_empty() {
        return Ok(WaitingPlan {
            rows: Vec::new(),
            waiting_minutes: 0,
            waiting_fee: Decimal::from(0),
        });
    }

    let mut arrived_at: HashMap<u64, Timestamp> = HashMap::new();
    let mut departed_at: HashMap<u64, Timestamp> = HashMap::new();
    for checkpoint in input.checkpoints {
        let Some(stop_id) = checkpoint.stop_id else {
            continue;
        };
        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
        match checkpoint.checkpoint_type {
            CheckpointType::ArrivedPickup | CheckpointType::ArrivedDelivery => {
                arrived_at.insert(stop_id, at);
            }
            CheckpointType::LeftPickup | CheckpointType::Completed => {
                departed_at.insert(stop_id, at);
            }
            _ => {}
        }
    }

    let mut service_minutes_by_stop: HashMap<u64, u32> = HashMap::new();
    let mut queue_minutes_by_stop: HashMap<u64, u32> = HashMap::new();
    for stop in &ordered_stops {
        let service = match (arrived_at.get(&stop.id), departed_at.get(&stop.id)) {
            (Some(&start), Some(&end)) => minutes_between(start, end),
            _ => 0,
        };
        service_minutes_by_stop.insert(stop.id, service);
        queue_minutes_by_stop.insert(stop.id, 0);
    }

    let travel_benchmarks = load_travel_benchmarks(&ordered_stops).await?;
    let excess_as_loading = input.order.order_type == OrderType::Hhhk
        && input.area.excess_travel_as_loading
        && input.delivery_stops.len() == 1;
    let last_pickup_id = input.pickup_stops.last().map(|stop| stop.id);

    for pair in ordered_stops.windows(2) {
        let from_stop = pair[0];
        let to_stop = pair[1];
        let (Some(&from_time), Some(&to_time)) = (departed_at.get(&from_stop.id), arrived_at.get(&to_stop.id)) else {
            continue;
        };
        let actual_minutes = minutes_between(from_time, to_time);
        let standard = match (from_stop.location_id, to_stop.location_id) {
            (Some(from_loc), Some(to_loc)) => travel_benchmarks.get(&(from_loc, to_loc)).copied(),
            _ => None,
        };
        let split = pricing::split_travel_time(actual_minutes, standard, excess_as_loading);

        if split.warehouse_entry_minutes > 0 {
            *queue_minutes_by_stop.entry(to_stop.id).or_insert(0) += split.warehouse_entry_minutes;
        }
        if split.extra_loading_minutes > 0 {
            let target_stop = if from_stop.kind == StopKind::Pickup {
                Some(from_stop.id)
            } else {
                last_pickup_id
            };
            if let Some(pickup_id) = target_stop {
                *service_minutes_by_stop.entry(pickup_id).or_insert(0) += split.extra_loading_minutes;
            }
        }
    }

    let candidate_rates = WaitingFeeRate::query()
        .with(WaitingFeeRate::tiers)
        .filter(
            (WaitingFeeRate::customer_id.is_null() | WaitingFeeRate::customer_id.eq(input.order.customer_id))
                & (WaitingFeeRate::effective_from.is_null() | WaitingFeeRate::effective_from.le(input.effective_date))
                & (WaitingFeeRate::effective_to.is_null() | WaitingFeeRate::effective_to.ge(input.effective_date)),
        )
        .get()
        .await?;

    let milli: Decimal = "0.001".parse().expect("valid decimal");
    let total_kg_tons: Option<Decimal> = if input.notes.is_empty() {
        input
            .order
            .chargeable_weight
            .as_ref()
            .or(input.order.total_weight.as_ref())
            .map(|kg| kg * &milli)
    } else {
        let sum_kg: Decimal = input
            .notes
            .iter()
            .filter_map(|note| note.chargeable_kg.as_ref().or(note.actual_kg.as_ref()))
            .cloned()
            .sum();
        if sum_kg > Decimal::from(0) {
            Some(sum_kg * &milli)
        } else {
            None
        }
    };

    let trip_surcharge = normalize_opt_str(input.surcharge_type);
    let waiting_tonnage = match input.pricing_method {
        PricingMethod::ByWeightRange => waiting_tonnage_for_by_weight(total_kg_tons.as_ref(), input.chargeable_tonnage),
        PricingMethod::ByVehicle => input.chargeable_tonnage.cloned(),
    };
    let waiting_tonnage_ref = waiting_tonnage.as_ref();

    #[derive(Hash, PartialEq, Eq)]
    struct GroupKey {
        unit_price: Decimal,
        block_minutes: u32,
        grace_minutes: u32,
    }

    let mut groups: HashMap<GroupKey, u32> = HashMap::new();
    let mut rows = Vec::with_capacity(ordered_stops.len());
    let mut total_billable_minutes: i32 = 0;

    for stop in ordered_stops {
        let stop_zone_id = stop
            .location_id
            .and_then(|loc_id| input.locations.get(&loc_id))
            .and_then(|loc| loc.zone_id);
        let service_minutes = service_minutes_by_stop.get(&stop.id).copied().unwrap_or(0);
        let queue_minutes = queue_minutes_by_stop.get(&stop.id).copied().unwrap_or(0);
        let total_minutes = service_minutes.saturating_add(queue_minutes);

        let existing_mode = if let Some((override_stop_id, mode)) = input.override_wait_mode
            && override_stop_id == stop.id
        {
            Some(mode)
        } else {
            input
                .existing_waits
                .iter()
                .find(|wait| wait.stop_id == stop.id)
                .and_then(|wait| wait.waiting_mode)
        };

        // Match rates by place, customer, surcharge_type, stop_kind, and having a matching tier
        struct ScoredRate<'r> {
            rate: &'r WaitingFeeRate,
            tier: &'r WaitingFeeTier,
            base_rank: (i32, i32, i32, i32),
        }

        let mut scored: Vec<ScoredRate<'_>> = Vec::new();
        for rate in &candidate_rates {
            let place_rank = if rate.location_id.is_some() && rate.location_id == stop.location_id {
                2
            } else if rate.zone_id.is_some() && rate.zone_id == stop_zone_id {
                1
            } else if rate.location_id.is_none() && rate.zone_id.is_none() {
                0
            } else {
                continue;
            };

            let stop_kind_rank = match (stop.kind, rate.stop_kind) {
                (StopKind::Pickup, WaitingStops::Pickup) | (StopKind::Delivery, WaitingStops::Delivery) => 1,
                (_, WaitingStops::Both) => 0,
                _ => continue,
            };

            let rate_surcharge = normalize_opt_str(rate.surcharge_type.as_deref());
            let surcharge_rank = match (rate_surcharge, trip_surcharge) {
                (Some(rs), Some(ts)) if rs == ts => 1,
                (None, _) => 0,
                _ => continue,
            };

            let customer_rank = i32::from(rate.customer_id.is_some());

            let Some(tier) = select_waiting_tier(&rate.tiers, input.pricing_method, waiting_tonnage_ref) else {
                continue;
            };

            scored.push(ScoredRate {
                rate,
                tier,
                base_rank: (place_rank, customer_rank, surcharge_rank, stop_kind_rank),
            });
        }

        let top_base_rank = scored.iter().map(|entry| entry.base_rank).max();
        let requires_mode_choice = top_base_rank.is_some_and(|top| {
            scored.iter().any(|entry| {
                entry.base_rank >= top
                    && matches!(entry.rate.waiting_mode, WaitingMode::EngineOn | WaitingMode::EngineOff)
            })
        });

        let (final_mode, chosen_rate) = if requires_mode_choice {
            let chosen_mode = match existing_mode {
                Some(WaitingMode::EngineOn | WaitingMode::EngineOff) => existing_mode,
                _ => None,
            };
            let matched = chosen_mode.and_then(|mode| {
                scored
                    .into_iter()
                    .filter(|entry| entry.rate.waiting_mode == mode)
                    .max_by_key(|entry| (entry.base_rank, entry.rate.id))
            });
            (chosen_mode, matched)
        } else {
            let matched = scored
                .into_iter()
                .filter(|entry| entry.rate.waiting_mode == WaitingMode::Normal)
                .max_by_key(|entry| (entry.base_rank, 0_i32, entry.rate.id));
            (Some(WaitingMode::Normal), matched)
        };

        let row = match chosen_rate {
            Some(entry) => {
                let free_minutes = u32::try_from(entry.tier.free_minutes.max(0)).unwrap_or(0);
                let billable_minutes = total_minutes.saturating_sub(free_minutes);
                total_billable_minutes += i32::try_from(billable_minutes).unwrap_or(i32::MAX);

                if billable_minutes > 0 && entry.tier.fee > Decimal::from(0) {
                    let key = GroupKey {
                        unit_price: entry.tier.fee.normalized(),
                        block_minutes: u32::try_from(entry.rate.block_minutes.max(1)).unwrap_or(60),
                        grace_minutes: u32::try_from(entry.rate.grace_minutes.max(0)).unwrap_or(0),
                    };
                    *groups.entry(key).or_insert(0) += billable_minutes;
                }

                PlannedWaitRow {
                    stop_id: stop.id,
                    waiting_mode: final_mode,
                    service_minutes: i32::try_from(service_minutes).unwrap_or(i32::MAX),
                    queue_minutes: i32::try_from(queue_minutes).unwrap_or(i32::MAX),
                    free_minutes: entry.tier.free_minutes.max(0),
                    billable_minutes: i32::try_from(billable_minutes).unwrap_or(i32::MAX),
                    unit_price: Some(entry.tier.fee.clone()),
                    waiting_fee_rate_id: Some(entry.rate.id),
                }
            }
            None => PlannedWaitRow {
                stop_id: stop.id,
                waiting_mode: final_mode,
                service_minutes: i32::try_from(service_minutes).unwrap_or(i32::MAX),
                queue_minutes: i32::try_from(queue_minutes).unwrap_or(i32::MAX),
                free_minutes: 0,
                billable_minutes: 0,
                unit_price: None,
                waiting_fee_rate_id: None,
            },
        };

        rows.push(row);
    }

    let waiting_fee = groups
        .into_iter()
        .map(|(key, billable_minutes)| {
            pricing::waiting_fee_for_group(&WaitingGroup {
                billable_minutes,
                unit_price: key.unit_price,
                block_minutes: key.block_minutes,
                grace_minutes: key.grace_minutes,
            })
        })
        .sum();

    Ok(WaitingPlan {
        rows,
        waiting_minutes: total_billable_minutes,
        waiting_fee,
    })
}

async fn load_travel_benchmarks(ordered_stops: &[&RouteStop]) -> laravel::Result<HashMap<(u64, u64), u32>> {
    let from_ids: Vec<u64> = ordered_stops
        .windows(2)
        .filter_map(|pair| pair[0].location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if from_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let benchmarks = RouteTravelTime::query()
        .filter(RouteTravelTime::is_active.eq(true) & RouteTravelTime::from_location_id.is_in(&from_ids))
        .get()
        .await?;

    Ok(benchmarks
        .into_iter()
        .filter_map(|row| {
            u32::try_from(row.standard_minutes)
                .ok()
                .map(|minutes| ((row.from_location_id, row.to_location_id), minutes))
        })
        .collect())
}

fn select_waiting_tier<'a>(
    tiers: &'a [WaitingFeeTier],
    pricing_method: PricingMethod,
    chargeable_tonnage: Option<&Decimal>,
) -> Option<&'a WaitingFeeTier> {
    let fixed_tiers: Vec<&WaitingFeeTier> = tiers.iter().filter(|tier| tier.tonnage.is_some()).collect();
    let range_tiers: Vec<&WaitingFeeTier> = tiers.iter().filter(|tier| tier.from_ton.is_some()).collect();
    let any_weight = || {
        tiers
            .iter()
            .find(|tier| tier.tonnage.is_none() && tier.from_ton.is_none())
    };
    let find_fixed = |tonnage: Option<&Decimal>| {
        tonnage.and_then(|t| {
            fixed_tiers
                .iter()
                .copied()
                .find(|tier| tier.tonnage.as_ref() == Some(t))
        })
    };
    let find_range = |tons: Option<&Decimal>| {
        tons.and_then(|t| pricing::match_range_tier(&range_tiers, t, waiting_tier_bounds).copied())
    };

    match pricing_method {
        PricingMethod::ByWeightRange => find_fixed(chargeable_tonnage)
            .or_else(|| find_range(chargeable_tonnage))
            .or_else(any_weight),
        PricingMethod::ByVehicle => find_fixed(chargeable_tonnage).or_else(any_weight).or_else(|| {
            if fixed_tiers.is_empty() {
                find_range(chargeable_tonnage)
            } else {
                None
            }
        }),
    }
}

fn minutes_between(start: Timestamp, end: Timestamp) -> u32 {
    let seconds = end.as_second() - start.as_second();
    if seconds <= 0 {
        return 0;
    }

    u32::try_from(seconds / 60).unwrap_or(u32::MAX)
}

async fn sync_waits(
    trip_charge_id: u64,
    existing: &[TripChargeWait],
    planned: &[PlannedWaitRow],
) -> laravel::Result<()> {
    let planned_stop_ids: HashSet<u64> = planned.iter().map(|row| row.stop_id).collect();
    for old in existing {
        if !planned_stop_ids.contains(&old.stop_id) {
            old.clone().delete().await?;
        }
    }

    for row in planned {
        if let Some(existing_row) = existing.iter().find(|wait| wait.stop_id == row.stop_id) {
            let mut wait = existing_row.clone();
            update!(wait {
                waiting_mode: row.waiting_mode,
                service_minutes: row.service_minutes,
                queue_minutes: row.queue_minutes,
                free_minutes: row.free_minutes,
                billable_minutes: row.billable_minutes,
                unit_price: row.unit_price.clone(),
                waiting_fee_rate_id: row.waiting_fee_rate_id,
            })
            .await?;
        } else {
            create!(TripChargeWait {
                trip_charge_id: trip_charge_id,
                stop_id: row.stop_id,
                waiting_mode: row.waiting_mode,
                service_minutes: row.service_minutes,
                queue_minutes: row.queue_minutes,
                free_minutes: row.free_minutes,
                billable_minutes: row.billable_minutes,
                unit_price: row.unit_price.clone(),
                waiting_fee_rate_id: row.waiting_fee_rate_id,
            })
            .await?;
        }
    }

    Ok(())
}

struct PlannedAutoFee {
    fee_type_id: u64,
    fee_rate_id: u64,
    stop_id: Option<u64>,
    quantity: Option<Decimal>,
    unit_price: Option<Decimal>,
    amount: Decimal,
}

async fn build_auto_fees(
    order: &Order,
    pickup_stops: &[&RouteStop],
    delivery_stops: &[&RouteStop],
    locations: &HashMap<u64, Location>,
    base_price: Option<&Decimal>,
    manual_fee_codes: &HashSet<String>,
) -> laravel::Result<Vec<PlannedAutoFee>> {
    let rates = FeeRate::query()
        .with((FeeRate::fee_type, FeeRate::places))
        .filter(
            FeeRate::is_active.eq(true)
                & FeeRate::auto_apply.eq(true)
                & (FeeRate::customer_id.is_null() | FeeRate::customer_id.eq(order.customer_id)),
        )
        .get()
        .await?;

    let first_pickup_location_id = pickup_stops.first().and_then(|stop| stop.location_id);
    let first_delivery_zone_id = first_zone_id(delivery_stops, locations);
    let mut all_stops: Vec<&RouteStop> = Vec::with_capacity(pickup_stops.len() + delivery_stops.len());
    all_stops.extend(pickup_stops.iter().copied());
    all_stops.extend(delivery_stops.iter().copied());

    struct Candidate<'r> {
        rate: &'r FeeRate,
        stop_id: Option<u64>,
        rank: (i32, i32, u64),
    }

    let mut by_fee_type: HashMap<u64, Vec<Candidate<'_>>> = HashMap::new();
    for rate in &rates {
        if !rate.fee_type.is_active || manual_fee_codes.contains(&rate.fee_type.code) {
            continue;
        }
        if rate.pickup_location_id.is_some() && first_pickup_location_id != rate.pickup_location_id {
            continue;
        }
        if rate.destination_zone_id.is_some() && first_delivery_zone_id != rate.destination_zone_id {
            continue;
        }

        let customer_rank = i32::from(rate.customer_id.is_some());
        if rate.places.is_empty() {
            let route_rank = if rate.pickup_location_id.is_some() {
                2
            } else if rate.destination_zone_id.is_some() {
                1
            } else {
                0
            };
            by_fee_type.entry(rate.fee_type_id).or_default().push(Candidate {
                rate,
                stop_id: None,
                rank: (route_rank, customer_rank, rate.id),
            });
            continue;
        }

        let target_stops: &[&RouteStop] = match rate.location_match_mode {
            LocationMatchMode::Pickup => pickup_stops,
            LocationMatchMode::Delivery => delivery_stops,
            LocationMatchMode::Any => &all_stops,
        };

        for stop in target_stops {
            let stop_zone_id = stop
                .location_id
                .and_then(|loc_id| locations.get(&loc_id))
                .and_then(|loc| loc.zone_id);
            let matches_location = rate
                .places
                .iter()
                .any(|place| place.location_id.is_some() && place.location_id == stop.location_id);
            let matches_zone = rate
                .places
                .iter()
                .any(|place| place.zone_id.is_some() && place.zone_id == stop_zone_id);
            let place_rank = if matches_location {
                2
            } else if matches_zone {
                1
            } else {
                continue;
            };

            by_fee_type.entry(rate.fee_type_id).or_default().push(Candidate {
                rate,
                stop_id: Some(stop.id),
                rank: (place_rank, customer_rank, rate.id),
            });
        }
    }

    let mut fee_type_ids: Vec<u64> = by_fee_type.keys().copied().collect();
    fee_type_ids.sort_unstable();

    let mut planned = Vec::new();
    for fee_type_id in fee_type_ids {
        let Some(candidates) = by_fee_type.remove(&fee_type_id) else {
            continue;
        };

        let mut per_stop: HashMap<u64, Candidate<'_>> = HashMap::new();
        let mut trip_level: Option<Candidate<'_>> = None;

        for candidate in candidates {
            match candidate.stop_id {
                Some(stop_id) => {
                    let replace = per_stop
                        .get(&stop_id)
                        .is_none_or(|current| candidate.rank > current.rank);
                    if replace {
                        per_stop.insert(stop_id, candidate);
                    }
                }
                None => {
                    let replace = trip_level.as_ref().is_none_or(|current| candidate.rank > current.rank);
                    if replace {
                        trip_level = Some(candidate);
                    }
                }
            }
        }

        let max_stop_specificity = per_stop
            .values()
            .map(|candidate| (candidate.rank.0, candidate.rank.1))
            .max();
        let trip_overridden = max_stop_specificity.is_some_and(|stop_spec| {
            trip_level
                .as_ref()
                .is_none_or(|trip_cand| stop_spec >= (trip_cand.rank.0, trip_cand.rank.1))
        });

        let selected: Vec<Candidate<'_>> = if trip_overridden || trip_level.is_none() {
            let mut stop_ids: Vec<u64> = per_stop.keys().copied().collect();
            stop_ids.sort_unstable();
            stop_ids.into_iter().filter_map(|id| per_stop.remove(&id)).collect()
        } else {
            trip_level.into_iter().collect()
        };

        for candidate in selected {
            if let Some(fee) = compute_auto_fee(
                candidate.rate,
                candidate.stop_id,
                order,
                delivery_stops.len(),
                base_price,
            ) {
                planned.push(fee);
            }
        }
    }

    Ok(planned)
}

fn compute_auto_fee(
    rate: &FeeRate,
    stop_id: Option<u64>,
    order: &Order,
    delivery_count: usize,
    base_price: Option<&Decimal>,
) -> Option<PlannedAutoFee> {
    let rate_amount = rate.amount.as_ref()?;
    let cent: Decimal = "0.01".parse().expect("valid decimal");

    let (quantity, unit_price, amount) = match rate.calc_method {
        FeeCalcMethod::Fixed | FeeCalcMethod::Manual => (
            Some(Decimal::from(1)),
            Some(rate_amount.clone()),
            pricing::round_vnd(rate_amount.clone()),
        ),
        FeeCalcMethod::PerPallet => {
            let qty = order.pallet_count.unwrap_or(0);
            if qty <= 0 && !rate_amount.is_zero() {
                return None;
            }
            let quantity = Decimal::from(qty);
            let amount = pricing::round_vnd(&quantity * rate_amount);
            (Some(quantity), Some(rate_amount.clone()), amount)
        }
        FeeCalcMethod::PerPackage => {
            let qty = order.total_packages.unwrap_or(0);
            if qty <= 0 && !rate_amount.is_zero() {
                return None;
            }
            let quantity = Decimal::from(qty);
            let amount = pricing::round_vnd(&quantity * rate_amount);
            (Some(quantity), Some(rate_amount.clone()), amount)
        }
        FeeCalcMethod::PerExtraDrop => {
            let extra = delivery_count.saturating_sub(1);
            if extra == 0 && !rate_amount.is_zero() {
                return None;
            }
            let quantity = Decimal::from(extra);
            let amount = pricing::round_vnd(&quantity * rate_amount);
            (Some(quantity), Some(rate_amount.clone()), amount)
        }
        FeeCalcMethod::PercentOfBase => {
            let base = base_price?;
            let amount = pricing::round_vnd(base * rate_amount * &cent);
            (Some(rate_amount.clone()), Some(base.clone()), amount)
        }
    };

    Some(PlannedAutoFee {
        fee_type_id: rate.fee_type_id,
        fee_rate_id: rate.id,
        stop_id,
        quantity,
        unit_price,
        amount,
    })
}

async fn sync_auto_fees(trip_charge_id: u64, auto_fees: &[PlannedAutoFee]) -> laravel::Result<()> {
    TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(trip_charge_id) & TripChargeFee::is_auto.eq(true))
        .delete()
        .await?;

    for fee in auto_fees {
        create!(TripChargeFee {
            trip_charge_id: trip_charge_id,
            fee_type_id: fee.fee_type_id,
            fee_rate_id: fee.fee_rate_id,
            stop_id: fee.stop_id,
            quantity: fee.quantity.clone(),
            unit_price: fee.unit_price.clone(),
            amount: fee.amount.clone(),
            is_auto: true,
        })
        .await?;
    }

    Ok(())
}
