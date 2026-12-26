use std::collections::HashSet;

use halogen::Input;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::db_errors;
use crate::jobs::charges::{RecalculateCustomerCharges, RecalculateScope, RecalculateWaitingAfterBenchmarkChange};
use crate::models::{
    CargoType, FeeCalcMethod, FeeRate, FeeRatePlace, FreightRate, FreightRateTier, LocationMatchMode, PricingMethod,
    RouteTravelTime, VehicleType, WaitingFeeRate, WaitingFeeTier, WaitingMode, WaitingStops,
};

#[derive(Clone, Debug, PartialEq, Eq, Input, Serialize, Deserialize)]
pub struct FreightRateTierRow {
    #[serde(default)]
    pub vehicle_types: Vec<VehicleType>,
    #[serde(default)]
    pub tonnage: Option<Decimal>,
    #[serde(default)]
    pub from_ton: Option<Decimal>,
    #[serde(default)]
    pub to_ton: Option<Decimal>,
    pub price: Decimal,
    #[serde(default)]
    pub label: Option<String>,
}

pub struct SaveFreightRate {
    pub id: Option<u64>,
    pub customer_id: u64,
    pub origin_zone_id: u64,
    pub destination_zone_id: u64,
    pub cargo_type: CargoType,
    pub rate_type: String,
    pub pricing_method: PricingMethod,
    pub effective_from: Option<Date>,
    pub effective_to: Option<Date>,
    pub notes: Option<String>,
    pub tiers: Vec<FreightRateTierRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Input, Serialize, Deserialize)]
pub struct WaitingFeeTierRow {
    #[serde(default)]
    pub tonnage: Option<Decimal>,
    #[serde(default)]
    pub from_ton: Option<Decimal>,
    #[serde(default)]
    pub to_ton: Option<Decimal>,
    pub fee: Decimal,
    #[serde(default)]
    pub free_minutes: i32,
}

pub struct SaveWaitingFeeRate {
    pub id: Option<u64>,
    pub customer_id: Option<u64>,
    pub surcharge_type: Option<String>,
    pub stop_kind: WaitingStops,
    pub waiting_mode: WaitingMode,
    pub location_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub block_minutes: i32,
    pub grace_minutes: i32,
    pub effective_from: Option<Date>,
    pub effective_to: Option<Date>,
    pub tiers: Vec<WaitingFeeTierRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Input, Serialize, Deserialize)]
pub struct FeeRatePlaceRow {
    #[serde(default)]
    pub location_id: Option<u64>,
    #[serde(default)]
    pub zone_id: Option<u64>,
}

pub struct SaveFeeRate {
    pub id: Option<u64>,
    pub fee_type_id: u64,
    pub customer_id: Option<u64>,
    pub label: Option<String>,
    pub calc_method: FeeCalcMethod,
    pub amount: Option<Decimal>,
    pub auto_apply: bool,
    pub pickup_location_id: Option<u64>,
    pub destination_zone_id: Option<u64>,
    pub location_match_mode: LocationMatchMode,
    pub sort_order: i16,
    pub is_active: bool,
    pub description: Option<String>,
    pub places: Vec<FeeRatePlaceRow>,
}

pub struct SaveRouteTravelTime {
    pub id: Option<u64>,
    pub from_location_id: u64,
    pub to_location_id: u64,
    pub standard_minutes: i16,
    pub is_active: bool,
    pub note: Option<String>,
}

fn normalize_rate_type(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.to_lowercase() == "chuẩn" {
        String::new()
    } else {
        trimmed.to_owned()
    }
}

fn normalize_optional_surcharge(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.to_lowercase() == "chuẩn" {
            None
        } else {
            Some(trimmed.to_owned())
        }
    })
}

fn validate_date_range(effective_from: Option<Date>, effective_to: Option<Date>) -> laravel::Result<()> {
    if let (Some(from), Some(to)) = (effective_from, effective_to)
        && to < from
    {
        return Err(InvalidInput::new()
            .with(
                "effective_to",
                "Ngày kết thúc hiệu lực phải lớn hơn hoặc bằng ngày bắt đầu.",
            )
            .into());
    }
    Ok(())
}

fn validate_freight_tiers(tiers: &[FreightRateTierRow]) -> laravel::Result<()> {
    if tiers.is_empty() {
        return Err(InvalidInput::new()
            .with("tiers", "Bảng giá cước phải có ít nhất một bậc giá.")
            .into());
    }

    for row in tiers {
        if row.price < Decimal::from(0) {
            return Err(InvalidInput::new().with("tiers", "Đơn giá không được âm.").into());
        }

        match (&row.tonnage, &row.from_ton, &row.to_ton) {
            (Some(tonnage), None, None) => {
                if *tonnage <= Decimal::from(0) {
                    return Err(InvalidInput::new()
                        .with("tiers", "Số tấn cố định phải lớn hơn 0.")
                        .into());
                }
            }
            (None, Some(from_ton), Some(to_ton)) => {
                if *from_ton < Decimal::from(0) {
                    return Err(InvalidInput::new()
                        .with("tiers", "Mức tấn bắt đầu phải lớn hơn hoặc bằng 0.")
                        .into());
                }
                if to_ton <= from_ton {
                    return Err(InvalidInput::new()
                        .with("tiers", "Mức tấn kết thúc phải lớn hơn mức tấn bắt đầu.")
                        .into());
                }
            }
            _ => {
                return Err(InvalidInput::new()
                    .with(
                        "tiers",
                        "Mỗi bậc giá chỉ được nhập số tấn cố định hoặc khoảng từ–đến tấn.",
                    )
                    .into());
            }
        }
    }

    Ok(())
}

fn expand_vehicle_types(vehicle_types: &[VehicleType]) -> Vec<Option<VehicleType>> {
    if vehicle_types.is_empty() {
        return vec![None];
    }

    let mut seen = HashSet::new();
    let mut expanded = Vec::with_capacity(vehicle_types.len());
    for &vehicle_type in vehicle_types {
        if seen.insert(vehicle_type) {
            expanded.push(Some(vehicle_type));
        }
    }
    expanded
}

/// Lưu bảng giá cước cùng các bậc giá trong một transaction và xếp hàng tính lại cước vận chuyển.
pub async fn save_freight_rate(input: SaveFreightRate) -> laravel::Result<FreightRate> {
    validate_date_range(input.effective_from, input.effective_to)?;
    validate_freight_tiers(&input.tiers)?;

    let rate_type = normalize_rate_type(&input.rate_type);

    db::transaction_with_attempts(3, async |_| {
        let mut previous_customer_id = None;
        let rate = match input.id {
            Some(id) => {
                let mut existing = FreightRate::find_or_fail(id).await?;
                previous_customer_id = Some(existing.customer_id);
                update!(existing {
                    customer_id: input.customer_id,
                    origin_zone_id: input.origin_zone_id,
                    destination_zone_id: input.destination_zone_id,
                    cargo_type: input.cargo_type,
                    rate_type: rate_type.clone(),
                    pricing_method: input.pricing_method,
                    effective_from: input.effective_from,
                    effective_to: input.effective_to,
                    notes: input.notes.clone(),
                })
                .await
                .map_err(|error| db_errors::to_validation_error(error, "effective_from"))?;

                let rate_id_i64 = i64::try_from(existing.id)?;
                db::query!("DELETE FROM freight_rate_tiers WHERE freight_rate_id = {rate_id_i64}")
                    .statement()
                    .await?;

                existing
            }
            None => create!(FreightRate {
                customer_id: input.customer_id,
                origin_zone_id: input.origin_zone_id,
                destination_zone_id: input.destination_zone_id,
                cargo_type: input.cargo_type,
                rate_type: rate_type.clone(),
                pricing_method: input.pricing_method,
                effective_from: input.effective_from,
                effective_to: input.effective_to,
                notes: input.notes.clone(),
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "effective_from"))?,
        };

        for row in &input.tiers {
            for vehicle_type in expand_vehicle_types(&row.vehicle_types) {
                create!(FreightRateTier {
                    freight_rate_id: rate.id,
                    vehicle_type,
                    tonnage: row.tonnage.clone(),
                    from_ton: row.from_ton.clone(),
                    to_ton: row.to_ton.clone(),
                    price: row.price.clone(),
                    label: row.label.clone(),
                })
                .await
                .map_err(|error| db_errors::to_validation_error(error, "tiers"))?;
            }
        }

        let customer_id = rate.customer_id;
        db::after_commit(async move || {
            RecalculateCustomerCharges {
                customer_id,
                scope: RecalculateScope::Freight,
            }
            .dispatch()
            .await?;

            if let Some(old_customer_id) = previous_customer_id
                && old_customer_id != customer_id
            {
                RecalculateCustomerCharges {
                    customer_id: old_customer_id,
                    scope: RecalculateScope::Freight,
                }
                .dispatch()
                .await?;
            }

            Ok(())
        })
        .await?;

        Ok(rate)
    })
    .await
}

fn validate_waiting_tiers(tiers: &[WaitingFeeTierRow]) -> laravel::Result<()> {
    if tiers.is_empty() {
        return Err(InvalidInput::new()
            .with("tiers", "Bảng phí chờ phải có ít nhất một bậc phí.")
            .into());
    }

    for row in tiers {
        if row.fee < Decimal::from(0) {
            return Err(InvalidInput::new()
                .with("tiers", "Đơn giá phí chờ không được âm.")
                .into());
        }
        if row.free_minutes < 0 {
            return Err(InvalidInput::new()
                .with("tiers", "Số phút miễn phí phải lớn hơn hoặc bằng 0.")
                .into());
        }

        match (&row.tonnage, &row.from_ton, &row.to_ton) {
            (None, None, None) => {}
            (Some(tonnage), None, None) => {
                if *tonnage <= Decimal::from(0) {
                    return Err(InvalidInput::new()
                        .with("tiers", "Số tấn cố định phải lớn hơn 0.")
                        .into());
                }
            }
            (None, Some(from_ton), Some(to_ton)) => {
                if *from_ton < Decimal::from(0) {
                    return Err(InvalidInput::new()
                        .with("tiers", "Mức tấn bắt đầu phải lớn hơn hoặc bằng 0.")
                        .into());
                }
                if to_ton <= from_ton {
                    return Err(InvalidInput::new()
                        .with("tiers", "Mức tấn kết thúc phải lớn hơn mức tấn bắt đầu.")
                        .into());
                }
            }
            _ => {
                return Err(InvalidInput::new()
                    .with("tiers", "Mỗi bậc phí chờ chỉ được nhập số tấn cố định hoặc khoảng tấn.")
                    .into());
            }
        }
    }

    Ok(())
}

/// Lưu bảng phí chờ cùng các bậc phí trong một transaction và xếp hàng tính lại phí chờ.
pub async fn save_waiting_fee_rate(input: SaveWaitingFeeRate) -> laravel::Result<WaitingFeeRate> {
    if input.location_id.is_some() && input.zone_id.is_some() {
        return Err(InvalidInput::new()
            .with(
                "zone_id",
                "Chỉ được chọn địa điểm hoặc vùng áp dụng, không chọn cả hai.",
            )
            .into());
    }
    if input.customer_id.is_none() && input.location_id.is_none() && input.zone_id.is_none() {
        return Err(InvalidInput::new()
            .with("zone_id", "Phải chọn ít nhất khách hàng, địa điểm hoặc vùng áp dụng.")
            .into());
    }
    if input.block_minutes <= 0 {
        return Err(InvalidInput::new()
            .with("block_minutes", "Số phút mỗi khối tính phí phải lớn hơn 0.")
            .into());
    }
    if input.grace_minutes < 0 {
        return Err(InvalidInput::new()
            .with("grace_minutes", "Số phút gia hạn miễn phí phải lớn hơn hoặc bằng 0.")
            .into());
    }

    validate_date_range(input.effective_from, input.effective_to)?;
    validate_waiting_tiers(&input.tiers)?;

    let surcharge_type = normalize_optional_surcharge(input.surcharge_type);

    db::transaction_with_attempts(3, async |_| {
        let mut previous_customer_id = None;
        let rate = match input.id {
            Some(id) => {
                let mut existing = WaitingFeeRate::find_or_fail(id).await?;
                previous_customer_id = existing.customer_id;
                update!(existing {
                    customer_id: input.customer_id,
                    surcharge_type: surcharge_type.clone(),
                    stop_kind: input.stop_kind,
                    waiting_mode: input.waiting_mode,
                    location_id: input.location_id,
                    zone_id: input.zone_id,
                    block_minutes: input.block_minutes,
                    grace_minutes: input.grace_minutes,
                    effective_from: input.effective_from,
                    effective_to: input.effective_to,
                })
                .await
                .map_err(|error| db_errors::to_validation_error(error, "effective_from"))?;

                let rate_id_i64 = i64::try_from(existing.id)?;
                db::query!("DELETE FROM waiting_fee_tiers WHERE waiting_fee_rate_id = {rate_id_i64}")
                    .statement()
                    .await?;

                existing
            }
            None => create!(WaitingFeeRate {
                customer_id: input.customer_id,
                surcharge_type: surcharge_type.clone(),
                stop_kind: input.stop_kind,
                waiting_mode: input.waiting_mode,
                location_id: input.location_id,
                zone_id: input.zone_id,
                block_minutes: input.block_minutes,
                grace_minutes: input.grace_minutes,
                effective_from: input.effective_from,
                effective_to: input.effective_to,
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "effective_from"))?,
        };

        for row in &input.tiers {
            create!(WaitingFeeTier {
                waiting_fee_rate_id: rate.id,
                tonnage: row.tonnage.clone(),
                from_ton: row.from_ton.clone(),
                to_ton: row.to_ton.clone(),
                fee: row.fee.clone(),
                free_minutes: row.free_minutes,
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "tiers"))?;
        }

        let customer_id = rate.customer_id;
        db::after_commit(async move || {
            match customer_id {
                Some(customer_id) => {
                    RecalculateCustomerCharges {
                        customer_id,
                        scope: RecalculateScope::Waiting,
                    }
                    .dispatch()
                    .await?;

                    if let Some(old_customer_id) = previous_customer_id
                        && old_customer_id != customer_id
                    {
                        RecalculateCustomerCharges {
                            customer_id: old_customer_id,
                            scope: RecalculateScope::Waiting,
                        }
                        .dispatch()
                        .await?;
                    }
                }
                None => {
                    RecalculateWaitingAfterBenchmarkChange.dispatch().await?;
                }
            }

            Ok(())
        })
        .await?;

        Ok(rate)
    })
    .await
}

/// Lưu đơn giá phí khác cùng danh sách địa điểm/vùng áp dụng trong một transaction.
pub async fn save_fee_rate(input: SaveFeeRate) -> laravel::Result<FeeRate> {
    if let Some(amount) = &input.amount
        && *amount < Decimal::from(0)
    {
        return Err(InvalidInput::new().with("amount", "Số tiền phí không được âm.").into());
    }

    for place in &input.places {
        if place.location_id.is_some() == place.zone_id.is_some() {
            return Err(InvalidInput::new()
                .with("places", "Mỗi nơi áp dụng phải chọn đúng một địa điểm hoặc một vùng.")
                .into());
        }
    }

    db::transaction_with_attempts(3, async |_| {
        let rate = match input.id {
            Some(id) => {
                let mut existing = FeeRate::find_or_fail(id).await?;
                update!(existing {
                    fee_type_id: input.fee_type_id,
                    customer_id: input.customer_id,
                    label: input.label.clone(),
                    calc_method: input.calc_method,
                    amount: input.amount,
                    auto_apply: input.auto_apply,
                    pickup_location_id: input.pickup_location_id,
                    destination_zone_id: input.destination_zone_id,
                    location_match_mode: input.location_match_mode,
                    sort_order: input.sort_order,
                    is_active: input.is_active,
                    description: input.description.clone(),
                })
                .await
                .map_err(|error| db_errors::to_validation_error(error, "fee_type_id"))?;

                let rate_id_i64 = i64::try_from(existing.id)?;
                db::query!("DELETE FROM fee_rate_places WHERE fee_rate_id = {rate_id_i64}")
                    .statement()
                    .await?;

                existing
            }
            None => create!(FeeRate {
                fee_type_id: input.fee_type_id,
                customer_id: input.customer_id,
                label: input.label.clone(),
                calc_method: input.calc_method,
                amount: input.amount,
                auto_apply: input.auto_apply,
                pickup_location_id: input.pickup_location_id,
                destination_zone_id: input.destination_zone_id,
                location_match_mode: input.location_match_mode,
                sort_order: input.sort_order,
                is_active: input.is_active,
                description: input.description.clone(),
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "fee_type_id"))?,
        };

        for place in &input.places {
            create!(FeeRatePlace {
                fee_rate_id: rate.id,
                location_id: place.location_id,
                zone_id: place.zone_id,
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "places"))?;
        }

        Ok(rate)
    })
    .await
}

/// Lưu định mức thời gian chạy tuyến và xếp hàng tính lại phí chờ liên quan.
pub async fn save_route_travel_time(input: SaveRouteTravelTime) -> laravel::Result<RouteTravelTime> {
    if input.standard_minutes <= 0 {
        return Err(InvalidInput::new()
            .with("standard_minutes", "Thời gian định mức phải lớn hơn 0 phút.")
            .into());
    }

    db::transaction_with_attempts(3, async |_| {
        let route_time = match input.id {
            Some(id) => {
                let mut existing = RouteTravelTime::find_or_fail(id).await?;
                update!(existing {
                    from_location_id: input.from_location_id,
                    to_location_id: input.to_location_id,
                    standard_minutes: input.standard_minutes,
                    is_active: input.is_active,
                    note: input.note.clone(),
                })
                .await
                .map_err(|error| db_errors::to_validation_error(error, "to_location_id"))?;
                existing
            }
            None => create!(RouteTravelTime {
                from_location_id: input.from_location_id,
                to_location_id: input.to_location_id,
                standard_minutes: input.standard_minutes,
                is_active: input.is_active,
                note: input.note.clone(),
            })
            .await
            .map_err(|error| db_errors::to_validation_error(error, "to_location_id"))?,
        };

        db::after_commit(async || {
            RecalculateWaitingAfterBenchmarkChange.dispatch().await?;
            Ok(())
        })
        .await?;

        Ok(route_time)
    })
    .await
}
