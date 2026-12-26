use std::collections::HashSet;
use std::future::Future;

use laravel::context::{self, Context};
use laravel::db::{self, Condition};
use laravel::model::create;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    ActivityLog, RouteStop, Trip, TripCharge, TripCheckpoint, TripKmReport, TripLeg, TripSettlement,
    VehicleMaintenanceJob,
};

const REQUEST_CONTEXT_KEY: &str = "activity_log.request_context";
const ACTOR_ID_KEY: &str = "activity_log.actor_id";
const MAX_USER_AGENT_LEN: usize = 200;
const MAX_SEARCH_LIMIT: usize = 500;

tokio::task_local! {
    static TASK_REQUEST_CONTEXT: RequestContext;
    static TASK_ACTOR_ID: Option<u64>;
}

/// Dữ liệu ghi nhận một dòng nhật ký thao tác hoặc ngữ cảnh xóa bản ghi.
pub struct ActivityEntry {
    pub actor_id: Option<u64>,
    pub subject_type: String,
    pub subject_id: u64,
    pub event: String,
    pub description: String,
    pub properties: serde_json::Value,
}

/// Ngữ cảnh HTTP rút gọn đi kèm thao tác người dùng.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestContext {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Bản ghi nhật ký trả về cho tra cứu lịch sử thao tác.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityRecord {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub subject_type: String,
    pub subject_id: u64,
    pub event: String,
    pub description: String,
    pub properties: serde_json::Value,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
}

impl From<ActivityLog> for ActivityRecord {
    fn from(log: ActivityLog) -> Self {
        Self {
            id: log.id,
            actor_id: log.actor_id,
            subject_type: log.subject_type,
            subject_id: log.subject_id,
            event: log.event,
            description: log.description,
            properties: log.properties,
            ip_address: log.ip_address,
            user_agent: log.user_agent,
            created_at: log.created_at,
        }
    }
}

/// Gắn ngữ cảnh yêu cầu (`ip_address`, `user_agent`) trong phạm vi thực thi `future`.
pub async fn with_request_context<F, T>(request_context: RequestContext, future: F) -> T
where
    F: Future<Output = T>,
{
    if Context::current().is_some() {
        context::add_hidden(REQUEST_CONTEXT_KEY, &request_context);
    }

    TASK_REQUEST_CONTEXT.scope(request_context, future).await
}

/// Gắn `actor_id` hiện tại trong phạm vi thực thi `future` cho các hàm không nhận `&User`.
pub async fn with_actor<F, T>(actor_id: u64, future: F) -> T
where
    F: Future<Output = T>,
{
    if Context::current().is_some() {
        context::add_hidden(ACTOR_ID_KEY, actor_id);
    }

    TASK_ACTOR_ID.scope(Some(actor_id), future).await
}

/// Ghi một dòng nhật ký thao tác vào `activity_logs`, tự đính kèm IP và trình duyệt rút gọn nếu có.
pub async fn record(entry: ActivityEntry) -> laravel::Result<()> {
    let actor_id = entry.actor_id.or_else(current_actor_id);
    if i64::try_from(entry.subject_id).is_err() {
        return Err(laravel::Error::msg("subject_id exceeds i64::MAX"));
    }
    if let Some(actor_id) = actor_id
        && i64::try_from(actor_id).is_err()
    {
        return Err(laravel::Error::msg("actor_id exceeds i64::MAX"));
    }

    let req_ctx = current_request_context();
    let ip_address = req_ctx
        .ip_address
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let user_agent = req_ctx.user_agent.as_deref().and_then(shorten_user_agent);

    create!(ActivityLog {
        actor_id: actor_id,
        subject_type: entry.subject_type,
        subject_id: entry.subject_id,
        event: entry.event,
        description: entry.description,
        properties: entry.properties,
        ip_address: ip_address,
        user_agent: user_agent,
    })
    .await?;

    Ok(())
}

/// Nhãn tiếng Việt cho tên trường trong bảng so sánh biến động nhật ký hoạt động.
#[must_use]
pub fn field_label(field: &str) -> &'static str {
    format_field_label(field)
}

/// Ánh xạ tên cột kỹ thuật sang nhãn tiếng Việt dễ đọc.
#[must_use]
pub fn format_field_label(field: &str) -> &'static str {
    match field {
        "waiting_minutes" => "Phút chờ tính tiền",
        "waiting_fee" => "Phí giờ chờ",
        "base_price" => "Giá cước gốc",
        "adjusted_price" => "Giá sau điều chỉnh",
        "other_fees_total" => "Tổng phí khác",
        "subtotal" => "Tạm tính trước VAT",
        "vat_percent" => "Thuế suất VAT (%)",
        "vat_amount" => "Tiền thuế VAT",
        "total" => "Tổng tiền",
        "fuel_adjustment_percent" => "Điều chỉnh nhiên liệu (%)",
        "is_return_load" => "Hàng quay đầu",
        "return_load_percent" => "Hệ số quay đầu (%)",
        "is_cancelled_trip" => "Chuyến hủy",
        "cancel_trip_percent" => "Hệ số chuyến hủy (%)",
        "chargeable_tonnage" => "Tải trọng tính cước",
        "chargeable_weight" => "Trọng tải tính cước",
        "total_weight" => "Tổng trọng lượng",
        "total_packages" => "Tổng số kiện",
        "cargo_name" => "Tên hàng hóa",
        "cargo_type" => "Loại hàng",
        "order_code" => "Mã đơn hàng",
        "trip_code" => "Mã chuyến",
        "status" => "Trạng thái",
        "plate_number" => "Biển số xe",
        "vehicle_id" => "Xe",
        "driver_id" => "Lái xe",
        "external_driver_name" => "Lái xe thuê ngoài",
        "planned_loading_at" => "Thời gian đóng hàng dự kiến",
        "planned_at" => "Thời gian dự kiến",
        "sent_at" => "Thời gian gửi lệnh",
        "started_at" => "Thời gian bắt đầu",
        "delivered_at" => "Thời gian giao xong",
        "completed_at" => "Thời gian hoàn thành",
        "cancelled_at" => "Thời gian hủy",
        "cancel_reason" => "Lý do hủy",
        "voided_at" => "Thời gian hủy bản chốt",
        "void_reason" => "Lý do hủy bản chốt",
        "invoice_symbol" => "Ký hiệu hóa đơn",
        "invoice_number" => "Số hóa đơn",
        "invoice_date" => "Ngày hóa đơn",
        "occurred_at" => "Thời gian thực tế",
        "adjusted_at" => "Thời gian điều chỉnh",
        "km_reading" => "Số km đồng hồ",
        "start_km" => "Km bắt đầu",
        "end_km" => "Km kết thúc",
        "loaded_km" => "Km có hàng",
        "planned_date" => "Ngày dự kiến",
        "garage" => "Gara",
        "actual_cost" => "Chi phí thực tế",
        "estimated_cost" => "Chi phí dự kiến",
        "km_at_service" => "Km lúc bảo dưỡng",
        "next_service_date" => "Ngày bảo dưỡng kế tiếp",
        "note" | "notes" => "Ghi chú",
        "reason" => "Lý do",
        "deletion_context" => "Ngữ cảnh xóa",
        _ => "Khác",
    }
}

/// Tìm toàn bộ nhật ký liên quan theo mã đơn hàng (vd `ASG-100`) hoặc biển số xe chuẩn hóa
/// (vd `29c12345` khớp `29C-123.45`).
pub async fn search_by_order_or_plate(query: &str, limit: usize) -> laravel::Result<Vec<ActivityRecord>> {
    let trimmed = query.trim();
    if trimmed.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }

    let normalized_plate = normalize_plate(trimmed);
    let escaped_plate = escape_like(&normalized_plate);
    let lower_query = trimmed.to_lowercase();

    let mut order_ids: Vec<u64> = db::query!("SELECT id FROM orders WHERE lower(order_code) = {lower_query}")
        .select_as::<i64>()
        .await?
        .into_iter()
        .filter_map(|id| u64::try_from(id).ok())
        .collect();

    let vehicle_ids: Vec<u64> = if normalized_plate.is_empty() {
        Vec::new()
    } else {
        let pattern = format!("%{escaped_plate}%");
        db::query!(
            "SELECT id FROM vehicles
             WHERE lower(regexp_replace(plate_number, '[[:space:]._-]+', '', 'g')) LIKE {pattern} ESCAPE '!'"
        )
        .select_as::<i64>()
        .await?
        .into_iter()
        .filter_map(|id| u64::try_from(id).ok())
        .collect()
    };

    let mut trip_id_set: HashSet<u64> = HashSet::new();
    if !order_ids.is_empty() {
        for trip in Trip::query().filter(Trip::order_id.is_in(&order_ids)).get().await? {
            trip_id_set.insert(trip.id);
        }
    }
    if !vehicle_ids.is_empty() {
        for trip in Trip::query().filter(Trip::vehicle_id.is_in(&vehicle_ids)).get().await? {
            trip_id_set.insert(trip.id);
            if let Some(order_id) = trip.order_id
                && !order_ids.contains(&order_id)
            {
                order_ids.push(order_id);
            }
        }
    }
    let trip_ids: Vec<u64> = trip_id_set.into_iter().collect();

    let stop_ids: Vec<u64> = match (!order_ids.is_empty(), !trip_ids.is_empty()) {
        (true, true) => {
            RouteStop::query()
                .filter(RouteStop::order_id.is_in(&order_ids) | RouteStop::trip_id.is_in(&trip_ids))
                .pluck(RouteStop::id)
                .await?
        }
        (true, false) => {
            RouteStop::query()
                .filter(RouteStop::order_id.is_in(&order_ids))
                .pluck(RouteStop::id)
                .await?
        }
        (false, true) => {
            RouteStop::query()
                .filter(RouteStop::trip_id.is_in(&trip_ids))
                .pluck(RouteStop::id)
                .await?
        }
        (false, false) => Vec::new(),
    };

    let checkpoint_ids: Vec<u64> = match (!trip_ids.is_empty(), !vehicle_ids.is_empty()) {
        (true, true) => {
            TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.is_in(&trip_ids) | TripCheckpoint::vehicle_id.is_in(&vehicle_ids))
                .pluck(TripCheckpoint::id)
                .await?
        }
        (true, false) => {
            TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.is_in(&trip_ids))
                .pluck(TripCheckpoint::id)
                .await?
        }
        (false, true) => {
            TripCheckpoint::query()
                .filter(TripCheckpoint::vehicle_id.is_in(&vehicle_ids))
                .pluck(TripCheckpoint::id)
                .await?
        }
        (false, false) => Vec::new(),
    };

    let maintenance_job_ids: Vec<u64> = if vehicle_ids.is_empty() {
        Vec::new()
    } else {
        VehicleMaintenanceJob::query()
            .filter(VehicleMaintenanceJob::vehicle_id.is_in(&vehicle_ids))
            .pluck(VehicleMaintenanceJob::id)
            .await?
    };

    let (charge_ids, settlement_ids, km_report_ids, leg_ids) = if trip_ids.is_empty() {
        (Vec::new(), Vec::new(), Vec::new(), Vec::new())
    } else {
        (
            TripCharge::query()
                .filter(TripCharge::trip_id.is_in(&trip_ids))
                .pluck(TripCharge::id)
                .await?,
            TripSettlement::query()
                .filter(TripSettlement::trip_id.is_in(&trip_ids))
                .pluck(TripSettlement::id)
                .await?,
            TripKmReport::query()
                .filter(TripKmReport::trip_id.is_in(&trip_ids))
                .pluck(TripKmReport::id)
                .await?,
            TripLeg::query()
                .filter(TripLeg::trip_id.is_in(&trip_ids))
                .pluck(TripLeg::id)
                .await?,
        )
    };

    let mut condition: Condition = db::raw!("lower(properties->>'order_code') = {lower_query}").into();
    if !normalized_plate.is_empty() {
        let plate_condition: Condition = db::raw!(
            "lower(regexp_replace(COALESCE(properties->>'plate_number', ''), '[[:space:]._-]+', '', 'g')) = {normalized_plate}"
        )
        .into();
        condition |= plate_condition;
    }

    if !order_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["order", "Order"]) & ActivityLog::subject_id.is_in(&order_ids);
    }
    if !stop_ids.is_empty() {
        condition |=
            ActivityLog::subject_type.is_in(["route_stop", "RouteStop"]) & ActivityLog::subject_id.is_in(&stop_ids);
    }
    if !vehicle_ids.is_empty() {
        condition |=
            ActivityLog::subject_type.is_in(["vehicle", "Vehicle"]) & ActivityLog::subject_id.is_in(&vehicle_ids);
    }
    if !maintenance_job_ids.is_empty() {
        condition |=
            ActivityLog::subject_type.is_in(["vehicle_maintenance_job", "VehicleMaintenanceJob", "maintenance_job"])
                & ActivityLog::subject_id.is_in(&maintenance_job_ids);
    }
    if !trip_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["trip", "Trip"]) & ActivityLog::subject_id.is_in(&trip_ids);
    }
    if !checkpoint_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["trip_checkpoint", "TripCheckpoint", "checkpoint"])
            & ActivityLog::subject_id.is_in(&checkpoint_ids);
    }
    if !charge_ids.is_empty() {
        condition |=
            ActivityLog::subject_type.is_in(["trip_charge", "TripCharge"]) & ActivityLog::subject_id.is_in(&charge_ids);
    }
    if !settlement_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["trip_settlement", "TripSettlement", "settlement"])
            & ActivityLog::subject_id.is_in(&settlement_ids);
    }
    if !km_report_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["trip_km_report", "TripKmReport"])
            & ActivityLog::subject_id.is_in(&km_report_ids);
    }
    if !leg_ids.is_empty() {
        condition |= ActivityLog::subject_type.is_in(["trip_leg", "TripLeg"]) & ActivityLog::subject_id.is_in(&leg_ids);
    }

    let limit_u64 = u64::try_from(limit.min(MAX_SEARCH_LIMIT)).unwrap_or(500);
    let rows = ActivityLog::query()
        .filter(condition)
        .order_by(ActivityLog::created_at.desc())
        .order_by(ActivityLog::id.desc())
        .limit(limit_u64)
        .get()
        .await?;

    Ok(rows.into_iter().map(ActivityRecord::from).collect())
}

fn current_actor_id() -> Option<u64> {
    if let Ok(Some(actor_id)) = TASK_ACTOR_ID.try_with(|id| *id) {
        return Some(actor_id);
    }

    if Context::current().is_some() {
        return context::get_hidden::<u64>(ACTOR_ID_KEY);
    }

    None
}

fn current_request_context() -> RequestContext {
    if let Ok(ctx) = TASK_REQUEST_CONTEXT.try_with(Clone::clone) {
        return ctx;
    }

    if Context::current().is_some()
        && let Some(ctx) = context::get_hidden::<RequestContext>(REQUEST_CONTEXT_KEY)
    {
        return ctx;
    }

    RequestContext::default()
}

fn shorten_user_agent(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    Some(trimmed.chars().take(MAX_USER_AGENT_LEN).collect())
}

fn normalize_plate(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !matches!(ch, ' ' | '-' | '.' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '!' | '%' | '_') {
            escaped.push('!');
        }
        escaped.push(ch);
    }

    escaped
}
