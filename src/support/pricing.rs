use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Kết quả tách thời gian di chuyển theo định mức tuyến.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelSplit {
    pub moving_minutes: u32,
    pub warehouse_entry_minutes: u32,
    pub extra_loading_minutes: u32,
}

/// Một nhóm phút chờ cùng đơn giá, độ dài khối và phút miễn lẻ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingGroup {
    pub billable_minutes: u32,
    pub unit_price: Decimal,
    pub block_minutes: u32,
    pub grace_minutes: u32,
}

/// Kết quả tính tổng tiền một chuyến.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChargeTotals {
    pub base_price: Option<Decimal>,
    pub adjusted_price: Option<Decimal>,
    pub waiting_fee: Decimal,
    pub other_fees_total: Decimal,
    pub subtotal: Decimal,
    pub vat_amount: Decimal,
    pub total: Decimal,
}

/// Làm tròn đến đồng theo quy tắc 0,5 ra xa số 0 (khớp `round()` của PHP).
#[must_use]
pub fn round_vnd(amount: Decimal) -> Decimal {
    amount.round(0)
}

/// Làm tròn lên bội số 1.000 đồng cho giá sau phụ phí nhiên liệu.
#[must_use]
pub fn ceil_thousand_vnd(amount: Decimal) -> Decimal {
    let thousand = Decimal::from(1_000);
    let milli: Decimal = "0.001".parse().expect("valid decimal");
    if let Some(thousands) = (&amount * &milli).to_i64() {
        let base = Decimal::from(thousands) * &thousand;
        return if amount > base { base + thousand } else { base };
    }

    amount
}

/// Tính giá gốc từ đơn giá bảng giá, hệ số quay đầu và hệ số hủy chuyến.
#[must_use]
pub fn compute_base_price(
    unit_price: Decimal,
    is_return_load: bool,
    return_load_percent: Decimal,
    is_cancelled_trip: bool,
    cancel_trip_percent: Decimal,
) -> Decimal {
    let cent: Decimal = "0.01".parse().expect("valid decimal");
    let mut price = unit_price;
    if is_return_load {
        price = price * return_load_percent * &cent;
    }
    if is_cancelled_trip {
        price = price * cancel_trip_percent * &cent;
    }

    round_vnd(price)
}

/// Tách thời gian di chuyển thực tế thành di chuyển định mức và chờ vào kho hoặc đóng hàng.
#[must_use]
pub fn split_travel_time(
    actual_travel_minutes: u32,
    standard_minutes: Option<u32>,
    excess_as_loading: bool,
) -> TravelSplit {
    let Some(standard) = standard_minutes else {
        return TravelSplit {
            moving_minutes: actual_travel_minutes,
            warehouse_entry_minutes: 0,
            extra_loading_minutes: 0,
        };
    };

    let moving_minutes = actual_travel_minutes.min(standard);
    let excess = actual_travel_minutes.saturating_sub(standard);
    if excess_as_loading {
        TravelSplit {
            moving_minutes,
            warehouse_entry_minutes: 0,
            extra_loading_minutes: excess,
        }
    } else {
        TravelSplit {
            moving_minutes,
            warehouse_entry_minutes: excess,
            extra_loading_minutes: 0,
        }
    }
}

/// Tính phí chờ cho một nhóm: số khối nguyên cộng 1 nếu phần dư lớn hơn `grace_minutes`.
#[must_use]
pub fn waiting_fee_for_group(group: &WaitingGroup) -> Decimal {
    if group.billable_minutes == 0 || group.block_minutes == 0 || group.unit_price.is_zero() {
        return Decimal::from(0);
    }

    let full_blocks = group.billable_minutes / group.block_minutes;
    let remainder = group.billable_minutes % group.block_minutes;
    let extra_block = u32::from(remainder > group.grace_minutes);
    let blocks = full_blocks + extra_block;

    round_vnd(Decimal::from(blocks) * &group.unit_price)
}

/// Tính toàn bộ các dòng tiền của chuyến từ giá gốc, phụ phí nhiên liệu, phí chờ, phí khác và VAT.
#[must_use]
pub fn compute_totals(
    base_price: Option<Decimal>,
    fuel_adjustment_percent: Decimal,
    waiting_fee: Decimal,
    other_fees_total: Decimal,
    vat_percent: Decimal,
) -> ChargeTotals {
    let cent: Decimal = "0.01".parse().expect("valid decimal");
    let adjusted_price = base_price.as_ref().map(|base| {
        let factor = Decimal::from(1) + &fuel_adjustment_percent * &cent;
        ceil_thousand_vnd(base * factor)
    });

    let freight = adjusted_price.clone().unwrap_or_else(|| Decimal::from(0));
    let subtotal = freight + &waiting_fee + &other_fees_total;
    let vat_amount = round_vnd(&subtotal * &vat_percent * &cent);
    let total = &subtotal + &vat_amount;

    ChargeTotals {
        base_price,
        adjusted_price,
        waiting_fee,
        other_fees_total,
        subtotal,
        vat_amount,
        total,
    }
}

/// Tìm dòng khoảng tấn khớp tải trọng (`from <= tons < to`), riêng khoảng cuối tính cả mốc trên.
#[must_use]
pub fn match_range_tier<'a, T>(
    tiers: &'a [T],
    tons: &Decimal,
    bounds: impl Fn(&T) -> Option<(&Decimal, Option<&Decimal>)>,
) -> Option<&'a T> {
    let mut indexed: Vec<(&'a T, &Decimal, Option<&Decimal>)> = tiers
        .iter()
        .filter_map(|tier| bounds(tier).map(|(from, to)| (tier, from, to)))
        .collect();
    indexed.sort_by(|left, right| left.1.cmp(right.1));

    let count = indexed.len();
    for (index, (tier, from_ton, to_ton)) in indexed.into_iter().enumerate() {
        if tons < from_ton {
            continue;
        }
        let is_last = index + 1 == count;
        let within_upper = match to_ton {
            None => true,
            Some(to) if is_last => tons <= to,
            Some(to) => tons < to,
        };
        if within_upper {
            return Some(tier);
        }
    }

    None
}

/// Quy đổi thời điểm UTC sang ngày lịch tại múi giờ `Asia/Ho_Chi_Minh`.
#[must_use]
pub fn vietnam_date(at: Timestamp) -> Date {
    at.in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh timezone is bundled")
        .date()
}
