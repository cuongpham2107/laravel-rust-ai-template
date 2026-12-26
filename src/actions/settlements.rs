use std::collections::{HashMap, HashSet};

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    Customer, FeeType, Location, Order, RouteStop, SettlementItemKind, StopKind, Trip, TripCharge, TripChargeFee,
    TripChargeWait, TripSettlement, TripSettlementItem, User, Vehicle, VehicleType, WaitingFeeRate, WaitingMode, Zone,
};
use crate::services::activity_log::{self, ActivityEntry};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Thông tin hóa đơn gắn thêm sau khi đã chốt cước.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvoiceDetails {
    pub symbol: Option<String>,
    pub number: String,
    pub date: Date,
}

/// Các lỗi nghiệp vụ của chốt cước, hóa đơn, hủy chốt và xuất bảng kê.
#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum SettlementError {
    #[error("Chuyến này đã có bản chốt hiệu lực.")]
    #[status(409)]
    AlreadySettled,

    #[error("Bản chốt này đã bị hủy.")]
    #[status(409)]
    AlreadyVoided,

    #[error("Chuyến chưa có cước tạm tính.")]
    #[status(422)]
    MissingCharge,

    #[error("Còn điểm chờ chưa chọn kiểu chờ.")]
    #[status(422)]
    MissingWaitingMode,

    #[error("Vui lòng nhập lý do hủy bản chốt.")]
    #[status(422)]
    MissingVoidReason,

    #[error("Không tìm thấy mẫu bảng kê '{key}'.")]
    #[status(422)]
    UnknownTemplate { key: String },

    #[error("Có chuyến chưa chốt cước: {trip_ids:?}.")]
    #[status(422)]
    UnsettledTrips { trip_ids: Vec<u64> },
}

/// Khóa chuyến và cước tạm tính, kiểm tra đủ điều kiện rồi lưu `TripSettlement` cùng `TripSettlementItem`
/// trong một giao dịch.
pub async fn settle(trip_id: u64, actor: &User) -> laravel::Result<TripSettlement> {
    let actor_id = actor.id;

    db::transaction_with_attempts(3, async move |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;

        let Some(charge) = TripCharge::query()
            .filter(TripCharge::trip_id.eq(trip.id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Err(SettlementError::MissingCharge.into());
        };

        let already_settled = TripSettlement::query()
            .filter(TripSettlement::trip_id.eq(trip.id) & TripSettlement::voided_at.is_null())
            .exists()
            .await?;
        if already_settled {
            return Err(SettlementError::AlreadySettled.into());
        }

        let waits = TripChargeWait::query()
            .filter(TripChargeWait::trip_charge_id.eq(charge.id))
            .order_by(TripChargeWait::id)
            .get()
            .await?;
        if waits.iter().any(|wait| wait.waiting_mode.is_none()) {
            let requires_waiting_mode = WaitingFeeRate::query()
                .filter(WaitingFeeRate::customer_id.eq(charge.customer_id))
                .filter(WaitingFeeRate::waiting_mode.is_in([WaitingMode::EngineOn, WaitingMode::EngineOff]))
                .exists()
                .await?;
            if requires_waiting_mode {
                return Err(SettlementError::MissingWaitingMode.into());
            }
        }

        let fees = TripChargeFee::query()
            .filter(TripChargeFee::trip_charge_id.eq(charge.id))
            .order_by(TripChargeFee::id)
            .get()
            .await?;
        let customer = Customer::find_or_fail(charge.customer_id).await?;
        let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
        let order = match trip.order_id {
            Some(order_id) => Order::find(order_id).await?,
            None => None,
        };
        let route_snapshot = load_route_snapshot(&trip).await?;
        let run_on = resolve_run_on(&trip, order.as_ref())?;
        let tonnage = charge.chargeable_tonnage.clone().or(vehicle.load_capacity.clone());

        let settlement = match create!(TripSettlement {
            trip_id: trip.id,
            customer_id: customer.id,
            base_price: charge.base_price.clone(),
            adjusted_price: charge.adjusted_price.clone(),
            waiting_fee: charge.waiting_fee.clone(),
            other_fees_total: charge.other_fees_total.clone(),
            subtotal: charge.subtotal.clone(),
            vat_percent: charge.vat_percent.clone(),
            vat_amount: charge.vat_amount.clone(),
            total: charge.total.clone(),
            customer_name: customer.name,
            plate_number: vehicle.plate_number,
            vehicle_type: vehicle_type_code(vehicle.vehicle_type),
            tonnage: tonnage,
            origin_zone_name: route_snapshot.origin_zone_name,
            destination_zone_name: route_snapshot.destination_zone_name,
            pickup_address: route_snapshot.pickup_address,
            delivery_address: route_snapshot.delivery_address,
            run_on: run_on,
            settled_at: laravel::now().timestamp(),
            settled_by: actor_id,
        })
        .await
        {
            Ok(settlement) => settlement,
            Err(error) if is_constraint(&error, "trip_settlements_one_active_unique") => {
                return Err(SettlementError::AlreadySettled.into());
            }
            Err(error) => return Err(error),
        };

        insert_settlement_items(&settlement, &charge, &waits, &fees).await?;

        let order_code = order.as_ref().map(|ord| ord.order_code.clone());
        Box::pin(activity_log::record(ActivityEntry {
            actor_id: Some(actor_id),
            subject_type: "trip_settlement".to_owned(),
            subject_id: settlement.id,
            event: "settled".to_owned(),
            description: format!("Chốt cước chuyến {}", settlement.trip_id),
            properties: serde_json::json!({
                "trip_id": settlement.trip_id,
                "order_code": order_code,
                "total": settlement.total.to_string(),
            }),
        }))
        .await?;

        Ok(settlement)
    })
    .await
}

/// Kết quả chốt cước hàng loạt: danh sách chuyến chốt thành công và lỗi theo từng chuyến.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BatchSettleResult {
    pub settled_ids: Vec<u64>,
    pub failures: Vec<(u64, String)>,
}

/// Chốt lần lượt nhiều chuyến trong giao dịch riêng, trả danh sách chuyến thành công và lý do lỗi từng chuyến.
pub async fn settle_batch(trip_ids: &[u64], actor: &User) -> laravel::Result<BatchSettleResult> {
    let mut result = BatchSettleResult::default();
    let mut seen = HashSet::with_capacity(trip_ids.len());

    for &trip_id in trip_ids {
        if !seen.insert(trip_id) {
            continue;
        }
        match settle(trip_id, actor).await {
            Ok(_) => result.settled_ids.push(trip_id),
            Err(error) => result.failures.push((trip_id, error.to_string())),
        }
    }

    Ok(result)
}

/// Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực mà không đổi số tiền.
pub async fn attach_invoice(settlement_id: u64, invoice: InvoiceDetails) -> laravel::Result<TripSettlement> {
    db::transaction(async |_| {
        let mut settlement = TripSettlement::query()
            .lock_for_update()
            .find_or_fail(settlement_id)
            .await?;

        if settlement.voided_at.is_some() {
            return Err(SettlementError::AlreadyVoided.into());
        }

        update!(settlement {
            invoice_symbol: invoice.symbol,
            invoice_number: invoice.number,
            invoice_date: invoice.date,
        })
        .await?;

        Ok(settlement)
    })
    .await
}

/// Hủy bản chốt hiệu lực với lý do bắt buộc, mở khóa lại cước tạm tính.
pub async fn void(settlement_id: u64, reason: String, actor: &User) -> laravel::Result<TripSettlement> {
    let trimmed_reason = reason.trim();
    if trimmed_reason.is_empty() {
        return Err(SettlementError::MissingVoidReason.into());
    }
    let reason_text = trimmed_reason.to_owned();
    let actor_id = actor.id;

    db::transaction(async |_| {
        let mut settlement = TripSettlement::query()
            .lock_for_update()
            .find_or_fail(settlement_id)
            .await?;

        if settlement.voided_at.is_some() {
            return Err(SettlementError::AlreadyVoided.into());
        }

        update!(settlement {
            voided_at: laravel::now().timestamp(),
            voided_by: actor_id,
            void_reason: reason_text.clone(),
        })
        .await?;

        let order_code = match Trip::find(settlement.trip_id).await? {
            Some(trip) => match trip.order_id {
                Some(order_id) => Order::find(order_id).await?.map(|order| order.order_code),
                None => None,
            },
            None => None,
        };

        Box::pin(activity_log::record(ActivityEntry {
            actor_id: Some(actor_id),
            subject_type: "trip_settlement".to_owned(),
            subject_id: settlement.id,
            event: "voided".to_owned(),
            description: format!("Hủy bản chốt chuyến {}", settlement.trip_id),
            properties: serde_json::json!({
                "trip_id": settlement.trip_id,
                "order_code": order_code,
                "attributes": {
                    "void_reason": reason_text,
                },
            }),
        }))
        .await?;

        Ok(settlement)
    })
    .await
}

struct RouteSnapshot {
    origin_zone_name: Option<String>,
    destination_zone_name: Option<String>,
    pickup_address: Option<String>,
    delivery_address: Option<String>,
}

async fn load_route_snapshot(trip: &Trip) -> laravel::Result<RouteSnapshot> {
    let stops = match trip.order_id {
        Some(order_id) => {
            RouteStop::query()
                .filter(RouteStop::order_id.eq(order_id))
                .order_by(RouteStop::sequence)
                .order_by(RouteStop::id)
                .get()
                .await?
        }
        None => {
            RouteStop::query()
                .filter(RouteStop::trip_id.eq(trip.id))
                .order_by(RouteStop::sequence)
                .order_by(RouteStop::id)
                .get()
                .await?
        }
    };

    let location_ids: Vec<u64> = stops.iter().filter_map(|stop| stop.location_id).collect();
    let locations: HashMap<u64, Location> = if location_ids.is_empty() {
        HashMap::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(&location_ids))
            .get()
            .await?
            .into_iter()
            .map(|location| (location.id, location))
            .collect()
    };

    let zone_ids: Vec<u64> = locations.values().filter_map(|location| location.zone_id).collect();
    let zones: HashMap<u64, Zone> = if zone_ids.is_empty() {
        HashMap::new()
    } else {
        Zone::query()
            .filter(Zone::id.is_in(&zone_ids))
            .get()
            .await?
            .into_iter()
            .map(|zone| (zone.id, zone))
            .collect()
    };

    let origin_stops: Vec<&RouteStop> = stops
        .iter()
        .filter(|stop| matches!(stop.kind, StopKind::Pickup | StopKind::Start))
        .collect();
    let destination_stops: Vec<&RouteStop> = stops
        .iter()
        .filter(|stop| matches!(stop.kind, StopKind::Delivery | StopKind::End))
        .collect();

    Ok(RouteSnapshot {
        origin_zone_name: first_zone_name(&origin_stops, &locations, &zones),
        destination_zone_name: first_zone_name(&destination_stops, &locations, &zones),
        pickup_address: join_stop_addresses(&origin_stops, &locations),
        delivery_address: join_stop_addresses(&destination_stops, &locations),
    })
}

fn first_zone_name(
    stops: &[&RouteStop],
    locations: &HashMap<u64, Location>,
    zones: &HashMap<u64, Zone>,
) -> Option<String> {
    stops
        .first()
        .and_then(|stop| stop.location_id)
        .and_then(|location_id| locations.get(&location_id))
        .and_then(|location| location.zone_id)
        .and_then(|zone_id| zones.get(&zone_id))
        .map(|zone| zone.name.clone())
}

fn join_stop_addresses(stops: &[&RouteStop], locations: &HashMap<u64, Location>) -> Option<String> {
    let parts: Vec<&str> = stops.iter().filter_map(|stop| stop_address(stop, locations)).collect();

    if parts.is_empty() { None } else { Some(parts.join("; ")) }
}

fn stop_address<'a>(stop: &'a RouteStop, locations: &'a HashMap<u64, Location>) -> Option<&'a str> {
    let location = stop.location_id.and_then(|id| locations.get(&id));

    location
        .and_then(|loc| loc.statement_address.as_deref())
        .and_then(non_blank)
        .or_else(|| stop.address.as_deref().and_then(non_blank))
        .or_else(|| location.and_then(|loc| loc.address.as_deref()).and_then(non_blank))
        .or_else(|| location.map(|loc| loc.name.as_str()).and_then(non_blank))
}

fn non_blank(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

fn resolve_run_on(trip: &Trip, order: Option<&Order>) -> laravel::Result<Option<Date>> {
    let instant = trip
        .started_at
        .or(trip.planned_at)
        .or_else(|| order.and_then(|ord| ord.planned_loading_at))
        .or(trip.delivered_at)
        .unwrap_or(trip.created_at);

    Ok(Some(instant.in_tz(VIETNAM_TZ)?.date()))
}

async fn insert_settlement_items(
    settlement: &TripSettlement,
    charge: &TripCharge,
    waits: &[TripChargeWait],
    fees: &[TripChargeFee],
) -> laravel::Result<()> {
    if let Some(adjusted_price) = &charge.adjusted_price {
        create!(TripSettlementItem {
            trip_settlement_id: settlement.id,
            kind: SettlementItemKind::Freight,
            description: "Cước vận chuyển",
            amount: adjusted_price.clone(),
        })
        .await?;
    }

    let total_billable_minutes: i32 = waits.iter().map(|wait| wait.billable_minutes).sum();
    if charge.waiting_fee > Decimal::from(0) || total_billable_minutes > 0 {
        let billable_waits: Vec<&TripChargeWait> = waits.iter().filter(|wait| wait.billable_minutes > 0).collect();
        let waiting_mode = if billable_waits.len() == 1 {
            billable_waits[0].waiting_mode
        } else if waits.len() == 1 {
            waits[0].waiting_mode
        } else {
            let mut modes = billable_waits.iter().filter_map(|wait| wait.waiting_mode);
            let first = modes.next();
            if first.is_some() && modes.all(|mode| Some(mode) == first) {
                first
            } else {
                None
            }
        };

        let unit_price = if billable_waits.len() == 1 {
            billable_waits[0].unit_price.clone()
        } else if waits.len() == 1 {
            waits[0].unit_price.clone()
        } else {
            None
        };

        let quantity_minutes = if total_billable_minutes > 0 {
            Some(Decimal::from(total_billable_minutes))
        } else if charge.waiting_minutes > 0 {
            Some(Decimal::from(charge.waiting_minutes))
        } else {
            None
        };

        create!(TripSettlementItem {
            trip_settlement_id: settlement.id,
            kind: SettlementItemKind::Waiting,
            description: "Phí chờ",
            waiting_mode: waiting_mode,
            quantity: quantity_minutes,
            unit_price: unit_price,
            amount: charge.waiting_fee.clone(),
        })
        .await?;
    }

    let fee_type_ids: Vec<u64> = fees.iter().map(|fee| fee.fee_type_id).collect();
    let fee_types: HashMap<u64, FeeType> = if fee_type_ids.is_empty() {
        HashMap::new()
    } else {
        FeeType::query()
            .filter(FeeType::id.is_in(&fee_type_ids))
            .get()
            .await?
            .into_iter()
            .map(|fee_type| (fee_type.id, fee_type))
            .collect()
    };

    for fee in fees {
        let description = match fee_types.get(&fee.fee_type_id) {
            Some(fee_type) => format_fee_description(&fee_type.code, &fee_type.name),
            None => "Phí khác".to_owned(),
        };

        create!(TripSettlementItem {
            trip_settlement_id: settlement.id,
            kind: SettlementItemKind::Fee,
            description: description,
            quantity: fee.quantity.clone(),
            unit_price: fee.unit_price.clone(),
            amount: fee.amount.clone(),
        })
        .await?;
    }

    Ok(())
}

fn format_fee_description(code: &str, name: &str) -> String {
    let full = format!("[{code}] {name}");
    if full.chars().count() <= 255 {
        full
    } else {
        full.chars().take(255).collect()
    }
}

fn vehicle_type_code(vehicle_type: VehicleType) -> &'static str {
    match vehicle_type {
        VehicleType::Normal => "normal",
        VehicleType::Cold => "cold",
        VehicleType::AntiVibration => "anti_vibration",
        VehicleType::Container => "container",
        VehicleType::Flatbed => "flatbed",
        VehicleType::BatWing => "bat_wing",
        VehicleType::AviationSecurity => "aviation_security",
        VehicleType::Other => "other",
    }
}

fn is_constraint(error: &laravel::Error, expected: &str) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        == Some(expected)
}
