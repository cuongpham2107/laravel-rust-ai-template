use std::collections::{HashMap, HashSet};

use laravel::auth::{Ability, Access, Authenticated};
use laravel::db::{self, Builder, Json};
use laravel::http::{Download, Query};
use laravel::model::{ModelNotFound, create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction, FooterAction, InputField, ResourceAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{
    DatePicker, DateTimePicker, Form, Hidden, Repeater, Select, Tab, TableColumn, Tabs, TextInput, Textarea, Toggle,
};
use halogen::table::{
    DateFilter, QueryFilter, SelectFilter, SortDirection, Tab as TableTab, Table, TableQuery, TextColumn,
};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{Badge, Color, HasLabel, Icon, Notification, Status, Width};

use crate::actions::checkpoint_edits::{
    CheckpointEdit, CheckpointEditError, CheckpointEdits, NewTripCheckpoint, add_checkpoint, apply_checkpoint_edits,
    is_checkpoint_allowed,
};
use crate::actions::km_reports::{ResolveKmReport, reject as reject_km_report, resolve as resolve_km_report};
use crate::actions::orders::NewStop;
use crate::actions::special_trips::{self, NewSpecialTrip, SpecialTripKind};
use crate::actions::trips::{self, DriverSwapInput as ActionDriverSwapInput, ReassignDriverInput};
use crate::actions::{checkpoints, handovers, maintenance};
use crate::admin::AdminNavGroup;
use crate::models::{
    CheckpointType, Driver, KmReportStatus, MaintenanceJobType, MaintenanceType, Order, RouteStop, StopKind, Trip,
    TripCheckpoint, TripKind, TripKmReport, TripPolicy, TripStatus, User, Vehicle, VehicleOwner,
};
use crate::services::exports::export_trips_xlsx;
use crate::support::pricing::vietnam_date;

use super::orders::{
    encode_query_value, filter_list, filter_single, label_area_values, label_driver, label_driver_values,
    label_location, label_vehicle, label_vehicle_values, location_label, parse_date_range, search_areas,
    search_drivers, search_locations, search_vehicles, vn_day_start,
};

fn default_bdsc_mode() -> String {
    "send".to_owned()
}

fn trip_status_label(status: TripStatus) -> &'static str {
    match status {
        TripStatus::Pending => "Chờ chạy",
        TripStatus::Started => "Đã bắt đầu",
        TripStatus::Delivering => "Đang giao",
        TripStatus::Delivered => "Đã giao",
        TripStatus::Handover => "Chờ đổi lái",
        TripStatus::Completed => "Hoàn thành",
        TripStatus::Cancelled => "Đã hủy",
    }
}

fn trip_kind_label(kind: TripKind) -> &'static str {
    match kind {
        TripKind::Cargo => "Chở hàng",
        TripKind::Empty => "Chạy rỗng",
        TripKind::Maintenance => "BDSC",
    }
}

fn checkpoint_label(kind: CheckpointType) -> &'static str {
    match kind {
        CheckpointType::Started => "Bắt đầu",
        CheckpointType::ArrivedPickup => "Đến lấy",
        CheckpointType::LeftPickup => "Rời lấy",
        CheckpointType::ArrivedDelivery => "Đến giao",
        CheckpointType::Completed => "Hoàn tất",
        CheckpointType::DriverSwap => "Đảo lái",
        CheckpointType::End => "Kết thúc",
        CheckpointType::Cancelled => "Hủy",
    }
}

fn parse_trip_kind(raw: &str) -> Option<TripKind> {
    match raw {
        "cargo" => Some(TripKind::Cargo),
        "empty" => Some(TripKind::Empty),
        "maintenance" => Some(TripKind::Maintenance),
        _ => None,
    }
}

fn parse_export_status(raw: &str) -> Option<Vec<TripStatus>> {
    match raw {
        "pending" => Some(vec![TripStatus::Pending]),
        "running" | "active" => Some(vec![TripStatus::Started, TripStatus::Delivering, TripStatus::Handover]),
        "started" => Some(vec![TripStatus::Started]),
        "delivering" => Some(vec![TripStatus::Delivering]),
        "delivered" => Some(vec![TripStatus::Delivered]),
        "handover" => Some(vec![TripStatus::Handover]),
        "completed" => Some(vec![TripStatus::Completed, TripStatus::Delivered]),
        "cancelled" => Some(vec![TripStatus::Cancelled]),
        _ => None,
    }
}

async fn search_owners(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let owners = VehicleOwner::query().order_by(VehicleOwner::id.asc()).get().await?;
    Ok(owners
        .into_iter()
        .map(|owner| (owner.id, owner.name))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

async fn label_owner(id: u64) -> laravel::Result<Option<String>> {
    Ok(VehicleOwner::find(id).await?.map(|owner| owner.name))
}

async fn label_owner_values(values: Vec<String>) -> laravel::Result<Vec<(u64, String)>> {
    let ids = values
        .iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let owners = VehicleOwner::query().filter(VehicleOwner::id.is_in(ids)).get().await?;
    Ok(owners.into_iter().map(|owner| (owner.id, owner.name)).collect())
}

async fn search_orders(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let orders = Order::query().order_by(Order::id.desc()).get().await?;
    Ok(orders
        .into_iter()
        .map(|order| (order.id, order.order_code))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

async fn label_order(id: u64) -> laravel::Result<Option<String>> {
    Ok(Order::find(id).await?.map(|order| order.order_code))
}

fn trip_driver_name(trip: &Trip) -> String {
    trip.driver
        .as_ref()
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
        .unwrap_or_else(|| "—".to_owned())
}

fn trip_status_color(status: TripStatus) -> Color {
    match status {
        TripStatus::Pending => Color::Gray,
        TripStatus::Started => Color::Info,
        TripStatus::Delivering => Color::Primary,
        TripStatus::Delivered => Color::Success,
        TripStatus::Handover => Color::Warning,
        TripStatus::Completed => Color::Success,
        TripStatus::Cancelled => Color::Danger,
    }
}

fn maintenance_type_label(kind: MaintenanceType) -> &'static str {
    match kind {
        MaintenanceType::Maintenance => "Bảo dưỡng",
        MaintenanceType::Repair => "Sửa chữa",
        MaintenanceType::Inspection => "Đăng kiểm",
    }
}

fn trip_is_bdsc(trip: &Trip) -> bool {
    trip.order.is_none()
        && (trip.kind == TripKind::Maintenance
            || trip.maintenance_types.as_ref().is_some_and(|types| !types.0.is_empty()))
}

fn trip_order_table_text(trip: &Trip) -> String {
    if let Some(order) = trip.order.as_ref() {
        return order.order_code.clone();
    }
    if trip_is_bdsc(trip) {
        let types = trip
            .maintenance_types
            .as_ref()
            .map(|types| {
                types
                    .0
                    .iter()
                    .map(|kind| maintenance_type_label(*kind))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        return if types.is_empty() {
            "BDSC".to_owned()
        } else {
            format!("BDSC · {types}")
        };
    }
    "—".to_owned()
}

fn trip_vehicle_description(trip: &Trip) -> String {
    let vehicle = &trip.vehicle;
    let mut details = vec![vehicle.vehicle_type.label().text()];
    if let Some(capacity) = vehicle.load_capacity.as_ref() {
        details.push(format!("{capacity} t"));
    }
    format!("{} · {}", trip.trip_code, details.join(" · "))
}

fn trip_route_stop_label(stop: &RouteStop) -> String {
    stop.location
        .as_ref()
        .map(location_label)
        .or_else(|| stop.address.clone())
        .unwrap_or_else(|| "—".to_owned())
}

fn trip_stop_labels(trip: &Trip, primary: StopKind, fallback: StopKind) -> String {
    let mut stops = trip.stops.iter().collect::<Vec<_>>();
    if let Some(order) = trip.order.as_ref() {
        stops.extend(order.stops.iter());
    }
    let mut selected = stops
        .iter()
        .copied()
        .filter(|stop| stop.kind == primary)
        .collect::<Vec<_>>();
    if selected.is_empty() {
        selected = stops
            .iter()
            .copied()
            .filter(|stop| stop.kind == fallback)
            .collect::<Vec<_>>();
    }
    selected.sort_by_key(|stop| (stop.sequence, stop.id));
    if selected.is_empty() {
        "—".to_owned()
    } else {
        selected
            .into_iter()
            .map(trip_route_stop_label)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn trip_driver_swap_text(trip: &Trip) -> &'static str {
    if trip.legs.len() > 1 { "Có" } else { "—" }
}

fn trip_total_km_text(trip: &Trip) -> String {
    if trip.legs.is_empty() {
        return "—".to_owned();
    }
    let total: Decimal = trip.legs.iter().map(|leg| leg.total_km.clone()).sum();
    total.normalized().to_string()
}

fn pending_km_report(trip: &Trip) -> Option<&TripKmReport> {
    trip.km_reports
        .iter()
        .find(|report| report.status == KmReportStatus::Pending)
}

fn trip_km_report_text(trip: &Trip) -> String {
    pending_km_report(trip).map_or_else(
        || "—".to_owned(),
        |report| format!("{} km", report.reported_km.normalized()),
    )
}

fn trip_is_finished(trip: &Trip) -> bool {
    matches!(trip.status, TripStatus::Completed | TripStatus::Delivered)
}

fn trip_speed_text(trip: &Trip) -> String {
    if trip_is_finished(trip) {
        return "—".to_owned();
    }
    trip.vehicle
        .position
        .as_ref()
        .and_then(|position| position.speed.as_ref())
        .map_or_else(|| "—".to_owned(), |speed| format!("{speed} km/h"))
}

fn trip_gps_text(trip: &Trip) -> String {
    if trip_is_finished(trip) {
        return "—".to_owned();
    }
    let Some(position) = trip.vehicle.position.as_ref() else {
        return "—".to_owned();
    };
    position
        .address
        .as_deref()
        .map(str::trim)
        .filter(|address| !address.is_empty())
        .map_or_else(|| "Có GPS".to_owned(), str::to_owned)
}

fn trip_legs_text(trip: &Trip) -> String {
    let mut legs = trip.legs.iter().collect::<Vec<_>>();
    legs.sort_by_key(|leg| (leg.sequence, leg.id));
    legs.iter()
        .map(|leg| {
            format!(
                "#{} {} → {} km (có hàng {}, rỗng {})",
                leg.sequence,
                leg.start_km
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), ToString::to_string),
                leg.end_km.as_ref().map_or_else(|| "-".to_owned(), ToString::to_string),
                leg.loaded_km,
                leg.empty_km
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn trip_checkpoints_text(trip: &Trip) -> String {
    let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
    checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
    checkpoints
        .iter()
        .map(|checkpoint| {
            format!(
                "{} lúc {} km {} (geofence xe: {}, điểm: {})",
                checkpoint_label(checkpoint.checkpoint_type),
                checkpoint.occurred_at,
                checkpoint
                    .km_reading
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), ToString::to_string),
                checkpoint
                    .vehicle_geo_status
                    .map_or_else(|| "—".to_owned(), |status| format!("{status:?}")),
                checkpoint
                    .location_geo_status
                    .map_or_else(|| "—".to_owned(), |status| format!("{status:?}")),
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn trip_photos_text(trip: &Trip) -> String {
    let mut lines = Vec::new();
    let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
    checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
    for checkpoint in checkpoints {
        for photo in &checkpoint.photos {
            lines.push(format!(
                "{} {} - {}",
                checkpoint_label(checkpoint.checkpoint_type),
                checkpoint.occurred_at,
                photo.photo_path
            ));
        }
    }
    if lines.is_empty() {
        "Chưa có ảnh chuyến đi".to_owned()
    } else {
        lines.join("\n")
    }
}

fn trip_order_text(trip: &Trip) -> String {
    let Some(order) = trip.order.as_ref() else {
        return "Chuyến không gắn đơn hàng".to_owned();
    };
    format!(
        "{} - {} - {} - {} kiện - {}",
        order.order_code,
        super::helpers::customer_code_label(&order.customer),
        order.status().label_vi(),
        order
            .total_packages
            .map_or_else(|| "—".to_owned(), |value| value.to_string()),
        order
            .total_weight
            .as_ref()
            .map_or_else(|| "—".to_owned(), ToString::to_string),
    )
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HandoverTripInput {
    pub km: Decimal,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub receiver_id: Option<u64>,
}

impl HandoverTripInput {
    const KM: InputField<Self, Decimal> = InputField::new("km");
    const REASON: InputField<Self, Option<String>> = InputField::new("reason");
    const NOTE: InputField<Self, Option<String>> = InputField::new("note");
    const RECEIVER_ID: InputField<Self, Option<u64>> = InputField::new("receiver_id");
}

#[derive(halogen::Action)]
pub struct HandoverTrip;

impl halogen::Action<TripResource> for HandoverTrip {
    type Input = HandoverTripInput;

    fn definition(definition: ActionDefinition<Trip, HandoverTripInput>) -> ActionDefinition<Trip, HandoverTripInput> {
        definition
            .label("Bàn giao chuyến")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .requires_confirmation()
            .visible_with(|trip| matches!(trip.status, TripStatus::Started | TripStatus::Delivering))
            .schema((
                TextInput::new(HandoverTripInput::KM).label("Km bàn giao").required(),
                Select::new(HandoverTripInput::REASON).label("Lý do").options([
                    ("shift_handover", "Bàn giao ca"),
                    ("cargo_not_unloaded", "Chưa dỡ hàng"),
                    ("other", "Khác"),
                ]),
                Textarea::new(HandoverTripInput::NOTE).label("Ghi chú"),
                TextInput::new(HandoverTripInput::RECEIVER_ID)
                    .label("Mã lái xe nhận")
                    .integer(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, input: HandoverTripInput) -> laravel::Result<ActionResult> {
        let reason = match input.reason.as_deref() {
            Some("cargo_not_unloaded") => crate::models::HandoverReason::CargoNotUnloaded,
            Some("other") => crate::models::HandoverReason::Other,
            _ => crate::models::HandoverReason::ShiftHandover,
        };
        Box::pin(handovers::hand_over(handovers::HandOver {
            trip_id: trip.id,
            km: input.km,
            reason,
            note: input.note,
            receiver_id: input.receiver_id,
            occurred_at: None,
            photo_paths: Vec::new(),
        }))
        .await?;
        Ok(ActionResult::success("Đã bàn giao chuyến."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct AssignReceiverInput {
    pub receiver_id: u64,
}

impl AssignReceiverInput {
    const RECEIVER_ID: InputField<Self, u64> = InputField::new("receiver_id");
}

#[derive(halogen::Action)]
pub struct AssignReceiver;

impl halogen::Action<TripResource> for AssignReceiver {
    type Input = AssignReceiverInput;

    fn definition(
        definition: ActionDefinition<Trip, AssignReceiverInput>,
    ) -> ActionDefinition<Trip, AssignReceiverInput> {
        definition
            .label("Đổi người nhận")
            .icon(Icon::Users)
            .visible_with(|trip| trip.status == TripStatus::Handover)
            .schema((TextInput::new(AssignReceiverInput::RECEIVER_ID)
                .label("Mã lái xe nhận")
                .integer()
                .required(),))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, input: AssignReceiverInput) -> laravel::Result<ActionResult> {
        handovers::assign_receiver(trip.id, input.receiver_id).await?;
        Ok(ActionResult::success("Đã đổi người nhận chuyến."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct AddTripCheckpointInput {
    pub checkpoint_type: String,
    #[serde(default)]
    pub occurred_at: Option<Timestamp>,
    #[serde(default)]
    pub stop_id: Option<u64>,
}

impl AddTripCheckpointInput {
    const CHECKPOINT_TYPE: InputField<Self, String> = InputField::new("checkpoint_type");
    const OCCURRED_AT: InputField<Self, Option<Timestamp>> = InputField::new("occurred_at");
    const STOP_ID: InputField<Self, Option<u64>> = InputField::new("stop_id");
}

#[derive(halogen::Action)]
pub struct AddTripCheckpoint;

impl halogen::Action<TripResource> for AddTripCheckpoint {
    type Input = AddTripCheckpointInput;

    fn definition(
        definition: ActionDefinition<Trip, AddTripCheckpointInput>,
    ) -> ActionDefinition<Trip, AddTripCheckpointInput> {
        definition
            .label("Thêm mốc hành trình")
            .icon(Icon::Plus)
            .color(Color::Primary)
            .modal_heading("Thêm mốc hành trình")
            .fill_with(|trip, _: &User| AddTripCheckpointInput {
                checkpoint_type: default_next_checkpoint_key(trip),
                occurred_at: None,
                stop_id: None,
            })
            .schema((
                Select::new(AddTripCheckpointInput::CHECKPOINT_TYPE)
                    .label("Loại mốc")
                    .options([
                        ("started", "Bắt đầu"),
                        ("arrived_pickup", "Đến lấy hàng"),
                        ("left_pickup", "Rời lấy hàng"),
                        ("arrived_delivery", "Đến giao hàng"),
                        ("completed", "Hoàn thành"),
                        ("driver_swap", "Đảo lái"),
                        ("end", "Kết thúc"),
                        ("cancelled", "Hủy"),
                    ])
                    .required(),
                DateTimePicker::new(AddTripCheckpointInput::OCCURRED_AT)
                    .label("Thời gian")
                    .native()
                    .without_seconds(),
                TextInput::new(AddTripCheckpointInput::STOP_ID)
                    .label("Mã điểm dừng")
                    .integer(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: AddTripCheckpointInput) -> laravel::Result<ActionResult> {
        let checkpoint_type = parse_checkpoint_type(&input.checkpoint_type)
            .ok_or_else(|| laravel::abort_with(422, "Loại mốc không hợp lệ."))?;
        if !is_checkpoint_allowed(trip.kind, checkpoint_type) {
            return Err(CheckpointEditError::InvalidChain {
                message: "Loại mốc này không hợp lệ cho chuyến rỗng hoặc bảo dưỡng.".to_owned(),
            }
            .into());
        }
        Box::pin(add_checkpoint(
            trip.id,
            NewTripCheckpoint {
                checkpoint_type,
                occurred_at: input.occurred_at,
                stop_id: input.stop_id,
            },
            user,
        ))
        .await?;
        Ok(ActionResult::success("Đã thêm mốc hành trình."))
    }
}

fn checkpoint_type_key(kind: CheckpointType) -> &'static str {
    match kind {
        CheckpointType::Started => "started",
        CheckpointType::ArrivedPickup => "arrived_pickup",
        CheckpointType::LeftPickup => "left_pickup",
        CheckpointType::ArrivedDelivery => "arrived_delivery",
        CheckpointType::Completed => "completed",
        CheckpointType::DriverSwap => "driver_swap",
        CheckpointType::End => "end",
        CheckpointType::Cancelled => "cancelled",
    }
}

fn checkpoint_type_options() -> [(&'static str, &'static str); 8] {
    [
        ("started", "Bắt đầu"),
        ("arrived_pickup", "Đến lấy hàng"),
        ("left_pickup", "Rời lấy hàng"),
        ("arrived_delivery", "Đến giao hàng"),
        ("completed", "Hoàn thành"),
        ("driver_swap", "Đảo lái"),
        ("end", "Kết thúc"),
        ("cancelled", "Hủy"),
    ]
}

fn parse_checkpoint_type(raw: &str) -> Option<CheckpointType> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "started" | "bắt đầu" | "bat dau" => Some(CheckpointType::Started),
        "arrived_pickup" | "đến lấy" | "den lay" | "đến lấy hàng" => Some(CheckpointType::ArrivedPickup),
        "left_pickup" | "rời lấy" | "roi lay" | "rời lấy hàng" => Some(CheckpointType::LeftPickup),
        "arrived_delivery" | "đến giao" | "den giao" | "đến giao hàng" => Some(CheckpointType::ArrivedDelivery),
        "completed" | "hoàn thành" | "hoan thanh" | "hoàn tất" => Some(CheckpointType::Completed),
        "driver_swap" | "đảo lái" | "dao lai" => Some(CheckpointType::DriverSwap),
        "end" | "kết thúc" | "ket thuc" => Some(CheckpointType::End),
        "cancelled" | "canceled" | "hủy" | "huy" | "hủy chuyến" => Some(CheckpointType::Cancelled),
        _ => None,
    }
}

fn route_stop_label(stop: &RouteStop) -> String {
    let place = stop
        .location
        .try_loaded()
        .and_then(Option::as_ref)
        .map(location_label)
        .or_else(|| stop.address.clone())
        .unwrap_or_else(|| format!("Điểm #{}", stop.id));
    format!("{place} (#{})", stop.id)
}

async fn search_route_stops(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let stops = RouteStop::query().with(RouteStop::location).get().await?;
    Ok(stops
        .into_iter()
        .map(|stop| {
            let label = route_stop_label(&stop);
            (stop.id, label)
        })
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

async fn label_route_stop(id: u64) -> laravel::Result<Option<String>> {
    Ok(RouteStop::query()
        .with(RouteStop::location)
        .find(id)
        .await?
        .map(|stop| route_stop_label(&stop)))
}

#[derive(Clone, Debug, halogen::Input, Serialize, Deserialize)]
pub struct TripCheckpointRowInput {
    #[serde(default)]
    pub id: Option<u64>,
    pub checkpoint_type: String,
    #[serde(default)]
    pub order_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub km_reading: Option<Decimal>,
    #[serde(default)]
    pub occurred_at: Option<Timestamp>,
    #[serde(default)]
    pub stop_id: Option<u64>,
}

impl TripCheckpointRowInput {
    pub const ID: InputField<Self, Option<u64>> = InputField::new("id");
    pub const CHECKPOINT_TYPE: InputField<Self, String> = InputField::new("checkpoint_type");
    pub const ORDER_ID: InputField<Self, Option<u64>> = InputField::new("order_id");
    pub const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    pub const KM_READING: InputField<Self, Option<Decimal>> = InputField::new("km_reading");
    pub const OCCURRED_AT: InputField<Self, Option<Timestamp>> = InputField::new("occurred_at");
    pub const STOP_ID: InputField<Self, Option<u64>> = InputField::new("stop_id");
}

fn checkpoint_row(trip: &Trip, checkpoint: &TripCheckpoint) -> TripCheckpointRowInput {
    TripCheckpointRowInput {
        id: Some(checkpoint.id),
        checkpoint_type: checkpoint_type_key(checkpoint.checkpoint_type).to_owned(),
        order_id: trip.order_id,
        driver_id: checkpoint.driver_id,
        km_reading: checkpoint.km_reading.clone(),
        occurred_at: Some(checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at)),
        stop_id: checkpoint.stop_id,
    }
}

fn checkpoint_rows(trip: &Trip) -> Json<Vec<TripCheckpointRowInput>> {
    let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
    checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
    Json(
        checkpoints
            .into_iter()
            .map(|checkpoint| checkpoint_row(trip, checkpoint))
            .collect(),
    )
}

fn checkpoint_repeater<M: 'static>(
    column: InputField<M, Json<Vec<TripCheckpointRowInput>>>,
) -> Repeater<M, TripCheckpointRowInput> {
    Repeater::new(column)
        .label("Mốc hành trình")
        .add_action_label("Thêm mốc hành trình")
        .without_reordering()
        .compact()
        .column_span_full()
        .table([
            TableColumn::new("Loại"),
            TableColumn::new("Đơn hàng"),
            TableColumn::new("Tài xế"),
            TableColumn::new("Km"),
            TableColumn::new("Giờ"),
            TableColumn::new("Điểm"),
        ])
        .schema(|item: Form<TripCheckpointRowInput>| {
            item.columns(6).components((
                Select::new(TripCheckpointRowInput::CHECKPOINT_TYPE)
                    .label("Loại")
                    .options(checkpoint_type_options())
                    .required(),
                Select::new(TripCheckpointRowInput::ORDER_ID)
                    .label("Đơn hàng")
                    .search_results_with(search_orders)
                    .option_label_with(label_order),
                Select::new(TripCheckpointRowInput::DRIVER_ID)
                    .label("Tài xế")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
                TextInput::new(TripCheckpointRowInput::KM_READING).label("Km").numeric(),
                DateTimePicker::new(TripCheckpointRowInput::OCCURRED_AT)
                    .label("Giờ")
                    .native()
                    .without_seconds(),
                Select::new(TripCheckpointRowInput::STOP_ID)
                    .label("Điểm")
                    .search_results_with(search_route_stops)
                    .option_label_with(label_route_stop),
            ))
        })
}

fn default_next_checkpoint_key(trip: &Trip) -> String {
    let has = |kind: CheckpointType| {
        trip.checkpoints
            .iter()
            .any(|checkpoint| checkpoint.checkpoint_type == kind)
    };
    if trip.kind != TripKind::Cargo {
        if has(CheckpointType::Started) || trip.status != TripStatus::Pending {
            return "end".to_owned();
        }
        return "started".to_owned();
    }
    if !has(CheckpointType::Started) {
        "started".to_owned()
    } else if !has(CheckpointType::ArrivedPickup) {
        "arrived_pickup".to_owned()
    } else if !has(CheckpointType::LeftPickup) {
        "left_pickup".to_owned()
    } else if !has(CheckpointType::ArrivedDelivery) {
        "arrived_delivery".to_owned()
    } else if !has(CheckpointType::Completed) {
        "completed".to_owned()
    } else {
        "end".to_owned()
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct EditTripCheckpointInput {
    pub checkpoint_id: u64,
    #[serde(default)]
    pub km_reading: Option<Decimal>,
    #[serde(default)]
    pub adjusted_at: Option<Timestamp>,
}

impl EditTripCheckpointInput {
    const CHECKPOINT_ID: InputField<Self, u64> = InputField::new("checkpoint_id");
    const KM_READING: InputField<Self, Option<Decimal>> = InputField::new("km_reading");
    const ADJUSTED_AT: InputField<Self, Option<Timestamp>> = InputField::new("adjusted_at");
}

#[derive(halogen::Action)]
pub struct EditTripCheckpoint;

impl halogen::Action<TripResource> for EditTripCheckpoint {
    type Input = EditTripCheckpointInput;

    fn definition(
        definition: ActionDefinition<Trip, EditTripCheckpointInput>,
    ) -> ActionDefinition<Trip, EditTripCheckpointInput> {
        definition
            .label("Sửa mốc lịch sử")
            .icon(Icon::Pencil)
            .fill_with(|trip, _: &User| {
                let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
                checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
                let checkpoint = checkpoints.last().copied();
                EditTripCheckpointInput {
                    checkpoint_id: checkpoint.map_or(0, |checkpoint| checkpoint.id),
                    km_reading: checkpoint.and_then(|checkpoint| checkpoint.km_reading.clone()),
                    adjusted_at: checkpoint.and_then(|checkpoint| checkpoint.adjusted_at),
                }
            })
            .schema((
                TextInput::new(EditTripCheckpointInput::CHECKPOINT_ID)
                    .label("Mã mốc")
                    .integer()
                    .required(),
                TextInput::new(EditTripCheckpointInput::KM_READING).label("Số km"),
                DateTimePicker::new(EditTripCheckpointInput::ADJUSTED_AT)
                    .label("Giờ điều chỉnh")
                    .native()
                    .without_seconds(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: EditTripCheckpointInput) -> laravel::Result<ActionResult> {
        apply_checkpoint_edits(
            trip.id,
            CheckpointEdits {
                edits: vec![CheckpointEdit {
                    checkpoint_id: input.checkpoint_id,
                    adjusted_at: input.adjusted_at,
                    km_reading: input.km_reading,
                }],
                deletes: Vec::new(),
            },
            user,
        )
        .await?;
        Ok(ActionResult::success("Đã sửa mốc lịch sử."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DeleteTripCheckpointInput {
    pub checkpoint_id: u64,
}

impl DeleteTripCheckpointInput {
    const CHECKPOINT_ID: InputField<Self, u64> = InputField::new("checkpoint_id");
}

#[derive(halogen::Action)]
pub struct DeleteTripCheckpoint;

impl halogen::Action<TripResource> for DeleteTripCheckpoint {
    type Input = DeleteTripCheckpointInput;

    fn definition(
        definition: ActionDefinition<Trip, DeleteTripCheckpointInput>,
    ) -> ActionDefinition<Trip, DeleteTripCheckpointInput> {
        definition
            .label("Xóa mốc ghi nhầm")
            .icon(Icon::Delete)
            .color(Color::Danger)
            .requires_confirmation()
            .schema((TextInput::new(DeleteTripCheckpointInput::CHECKPOINT_ID)
                .label("Mã mốc")
                .integer()
                .required(),))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: DeleteTripCheckpointInput) -> laravel::Result<ActionResult> {
        apply_checkpoint_edits(
            trip.id,
            CheckpointEdits {
                edits: Vec::new(),
                deletes: vec![input.checkpoint_id],
            },
            user,
        )
        .await?;
        Ok(ActionResult::success("Đã xóa mốc ghi nhầm."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CancelRunningTripInput {
    pub km: Decimal,
    pub reason: String,
}

impl CancelRunningTripInput {
    const KM: InputField<Self, Decimal> = InputField::new("km");
    const REASON: InputField<Self, String> = InputField::new("reason");
}

#[derive(halogen::Action)]
pub struct CancelRunningTrip;

pub type CancelTrip = CancelRunningTrip;

impl halogen::Action<TripResource> for CancelRunningTrip {
    type Input = CancelRunningTripInput;

    fn definition(
        definition: ActionDefinition<Trip, CancelRunningTripInput>,
    ) -> ActionDefinition<Trip, CancelRunningTripInput> {
        definition
            .label("Huỷ chuyến")
            .icon(Icon::X)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_heading("Huỷ chuyến")
            .modal_description("Nhập số km và lý do huỷ chuyến")
            .visible_with(|trip| !matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled))
            .schema((
                TextInput::new(CancelRunningTripInput::KM).label("Km hủy").required(),
                Textarea::new(CancelRunningTripInput::REASON)
                    .label("Lý do hủy")
                    .required(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: CancelRunningTripInput) -> laravel::Result<ActionResult> {
        Box::pin(checkpoints::cancel_running(trip.id, input.km, input.reason, user)).await?;
        Ok(ActionResult::success("Đã hủy chuyến đang chạy."))
    }
}

#[derive(Clone, Debug, Default, halogen::Input, Serialize, Deserialize)]
pub struct ResolveKmReportActionInput {
    #[serde(default)]
    pub report_id: Option<u64>,
    #[serde(default)]
    pub checkpoint_id: Option<u64>,
    #[serde(default)]
    pub new_km: Option<Decimal>,
    #[serde(default)]
    pub pending_start_km: Option<Decimal>,
    #[serde(default)]
    pub previous_checkpoint_id: Option<u64>,
    #[serde(default)]
    pub previous_new_km: Option<Decimal>,
    #[serde(default)]
    pub admin_note: Option<String>,
    #[serde(default)]
    pub checkpoints: Json<Vec<TripCheckpointRowInput>>,
}

impl ResolveKmReportActionInput {
    pub const REPORT_ID: InputField<Self, Option<u64>> = InputField::new("report_id");
    pub const CHECKPOINT_ID: InputField<Self, Option<u64>> = InputField::new("checkpoint_id");
    pub const NEW_KM: InputField<Self, Option<Decimal>> = InputField::new("new_km");
    pub const PENDING_START_KM: InputField<Self, Option<Decimal>> = InputField::new("pending_start_km");
    pub const PREVIOUS_CHECKPOINT_ID: InputField<Self, Option<u64>> = InputField::new("previous_checkpoint_id");
    pub const PREVIOUS_NEW_KM: InputField<Self, Option<Decimal>> = InputField::new("previous_new_km");
    pub const ADMIN_NOTE: InputField<Self, Option<String>> = InputField::new("admin_note");
    pub const CHECKPOINTS: InputField<Self, Json<Vec<TripCheckpointRowInput>>> = InputField::new("checkpoints");
}

#[derive(halogen::Action)]
pub struct ResolveTripKmReport;

impl halogen::Action<TripResource> for ResolveTripKmReport {
    type Input = ResolveKmReportActionInput;

    fn definition(
        definition: ActionDefinition<Trip, ResolveKmReportActionInput>,
    ) -> ActionDefinition<Trip, ResolveKmReportActionInput> {
        definition
            .label("Xử lý báo sai km")
            .icon(Icon::Gauge)
            .color(Color::Warning)
            .visible_with(|trip| {
                trip.km_reports
                    .iter()
                    .any(|report| report.status == KmReportStatus::Pending)
            })
            .fill_with(|trip, _: &User| {
                let pending = trip
                    .km_reports
                    .iter()
                    .find(|report| report.status == KmReportStatus::Pending);
                ResolveKmReportActionInput {
                    report_id: pending.map(|report| report.id),
                    checkpoint_id: pending.and_then(|report| report.checkpoint_id),
                    new_km: pending.map(|report| report.reported_km.clone()),
                    pending_start_km: None,
                    previous_checkpoint_id: None,
                    previous_new_km: None,
                    admin_note: None,
                    checkpoints: checkpoint_rows(trip),
                }
            })
            .schema((
                TextInput::new(ResolveKmReportActionInput::REPORT_ID)
                    .label("Mã báo cáo")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::CHECKPOINT_ID)
                    .label("Mã mốc cần sửa")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::NEW_KM).label("Km đúng"),
                TextInput::new(ResolveKmReportActionInput::PENDING_START_KM).label("Km bắt đầu đúng"),
                TextInput::new(ResolveKmReportActionInput::PREVIOUS_CHECKPOINT_ID)
                    .label("Mã mốc cuối chuyến trước")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::PREVIOUS_NEW_KM).label("Km mốc cuối chuyến trước"),
                Textarea::new(ResolveKmReportActionInput::ADMIN_NOTE).label("Ghi chú xử lý"),
                checkpoint_repeater(ResolveKmReportActionInput::CHECKPOINTS),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: ResolveKmReportActionInput) -> laravel::Result<ActionResult> {
        let report_id = match input.report_id {
            Some(report_id) => report_id,
            None => {
                TripKmReport::query()
                    .filter(TripKmReport::trip_id.eq(trip.id))
                    .filter(TripKmReport::status.eq(KmReportStatus::Pending))
                    .first()
                    .await?
                    .ok_or(ModelNotFound {
                        model: "TripKmReport",
                        key: None,
                    })?
                    .id
            }
        };

        let mut corrections = Vec::new();
        if !input.checkpoints.0.is_empty() {
            let existing = TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.eq(trip.id))
                .get()
                .await?;
            for row in &input.checkpoints.0 {
                let Some(id) = row.id else {
                    continue;
                };
                let Some(checkpoint) = existing.iter().find(|checkpoint| checkpoint.id == id) else {
                    continue;
                };
                let Some(new_km) = row.km_reading.clone() else {
                    continue;
                };
                if checkpoint.km_reading.as_ref() != Some(&new_km) {
                    corrections.push(crate::actions::km_reports::CheckpointCorrection {
                        checkpoint_id: id,
                        new_km,
                    });
                }
            }
        }
        if let (Some(checkpoint_id), Some(new_km)) = (input.checkpoint_id, input.new_km.clone())
            && !corrections
                .iter()
                .any(|correction| correction.checkpoint_id == checkpoint_id)
        {
            corrections.push(crate::actions::km_reports::CheckpointCorrection { checkpoint_id, new_km });
        }
        let previous_trip_correction = match (input.previous_checkpoint_id, input.previous_new_km) {
            (Some(checkpoint_id), Some(new_km)) => {
                Some(crate::actions::km_reports::CheckpointCorrection { checkpoint_id, new_km })
            }
            _ => None,
        };

        resolve_km_report(
            report_id,
            ResolveKmReport {
                corrections,
                pending_start_km: input.pending_start_km,
                previous_trip_correction,
                admin_note: input.admin_note,
            },
            user,
        )
        .await?;

        Ok(ActionResult::success("Đã xử lý báo sai km."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct RejectKmReportActionInput {
    #[serde(default)]
    pub report_id: Option<u64>,
    pub admin_note: String,
}

impl RejectKmReportActionInput {
    const REPORT_ID: InputField<Self, Option<u64>> = InputField::new("report_id");
    const ADMIN_NOTE: InputField<Self, String> = InputField::new("admin_note");
}

#[derive(halogen::Action)]
pub struct RejectTripKmReport;

impl halogen::Action<TripResource> for RejectTripKmReport {
    type Input = RejectKmReportActionInput;

    fn definition(
        definition: ActionDefinition<Trip, RejectKmReportActionInput>,
    ) -> ActionDefinition<Trip, RejectKmReportActionInput> {
        definition
            .label("Từ chối báo sai km")
            .icon(Icon::X)
            .color(Color::Danger)
            .schema((
                TextInput::new(RejectKmReportActionInput::REPORT_ID)
                    .label("Mã báo cáo")
                    .integer(),
                Textarea::new(RejectKmReportActionInput::ADMIN_NOTE)
                    .label("Lý do từ chối")
                    .required(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: RejectKmReportActionInput) -> laravel::Result<ActionResult> {
        let report_id = match input.report_id {
            Some(report_id) => report_id,
            None => {
                TripKmReport::query()
                    .filter(TripKmReport::trip_id.eq(trip.id))
                    .filter(TripKmReport::status.eq(KmReportStatus::Pending))
                    .first()
                    .await?
                    .ok_or(ModelNotFound {
                        model: "TripKmReport",
                        key: None,
                    })?
                    .id
            }
        };

        reject_km_report(report_id, input.admin_note, user).await?;
        Ok(ActionResult::success("Đã từ chối báo sai km."))
    }
}

#[derive(halogen::Action)]
pub struct CreateTrackingLink;

pub type CopyTrackingLink = CreateTrackingLink;

impl halogen::Action<TripResource> for CreateTrackingLink {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Copy link theo dõi")
            .icon(Icon::Link)
            .color(Color::Gray)
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let url = trips::public_tracking_url(trip.id)?;
        Ok(ActionResult::success(
            Notification::new("Đã tạo link theo dõi").body(format!("Link có hiệu lực 3 ngày: {url}")),
        )
        .data(serde_json::json!({ "url": url })))
    }
}

#[derive(halogen::Action)]
pub struct ViewTripPhotos;

impl halogen::Action<TripResource> for ViewTripPhotos {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Ảnh chuyến đi")
            .icon(Icon::Camera)
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Đóng")
            .extra_footer_action::<DownloadTripPhotos>()
            .content(
                Infolist::new().components((TextEntry::loaded(
                    "photos",
                    |trip: &Trip| trip.id,
                    |trip_ids: Vec<u64>| async move {
                        let mut values = HashMap::new();
                        for trip_id in trip_ids {
                            let checkpoints = TripCheckpoint::query()
                                .filter(TripCheckpoint::trip_id.eq(trip_id))
                                .with(TripCheckpoint::photos)
                                .order_by(TripCheckpoint::occurred_at.asc())
                                .get()
                                .await?;
                            let mut lines = Vec::new();
                            for checkpoint in checkpoints {
                                for photo in &checkpoint.photos {
                                    lines.push(format!(
                                        "{} · {} · {} km · {}",
                                        checkpoint_label(checkpoint.checkpoint_type),
                                        checkpoint.occurred_at,
                                        checkpoint
                                            .km_reading
                                            .as_ref()
                                            .map_or_else(|| "—".to_owned(), ToString::to_string),
                                        photo.photo_path
                                    ));
                                }
                            }
                            if lines.is_empty() {
                                lines.push("Chưa có ảnh chuyến đi".to_owned());
                            }
                            values.insert(trip_id, lines.join("\n"));
                        }
                        Ok(values)
                    },
                )
                .label("Danh sách ảnh"),)),
            )
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(_trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[derive(halogen::Action)]
pub struct DownloadTripPhotos;

impl halogen::Action<TripResource> for DownloadTripPhotos {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Tải tất cả ảnh (.zip)")
            .icon(Icon::Download)
            .color(Color::Primary)
            .downloads()
            .visible_with(|trip| trip.checkpoints.iter().any(|checkpoint| !checkpoint.photos.is_empty()))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let bytes = trips::trip_photos_zip(trip.id).await?;
        Ok(ActionResult::download(Download::new(
            format!("{}-photos.zip", trip.trip_code),
            bytes,
        )))
    }
}

impl FooterAction<()> for DownloadTripPhotos {
    type Resource = TripResource;

    fn fill(_record: &Trip, _user: &User, _parent: ()) {}
}

#[derive(halogen::Action)]
pub struct CopyTransportInfoAction;

impl halogen::Action<TripResource> for CopyTransportInfoAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Copy thông tin xe+lái")
            .icon(Icon::Copy)
            .color(Color::Gray)
            .visible_with(|trip| {
                trip.driver_id.is_some()
                    || trip
                        .external_driver_name
                        .as_deref()
                        .is_some_and(|name| !name.is_empty())
                    || trip.vehicle_id > 0
            })
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let info = trips::format_transport_info(trip.id).await?;
        Ok(
            ActionResult::success(Notification::new("Đã copy thông tin").body(info.clone()))
                .data(serde_json::json!({ "text": info })),
        )
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CreateEmptyRunInput {
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub start_location_id: Option<u64>,
    #[serde(default)]
    pub end_location_id: Option<u64>,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateEmptyRunInput {
    const VEHICLE_ID: InputField<Self, u64> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const START_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("start_location_id");
    const END_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("end_location_id");
    const NOTE: InputField<Self, Option<String>> = InputField::new("note");
}

#[derive(halogen::Action)]
pub struct CreateEmptyRunAction;

impl ResourceAction<TripResource> for CreateEmptyRunAction {
    type Input = CreateEmptyRunInput;

    fn definition(definition: ActionDefinition<(), CreateEmptyRunInput>) -> ActionDefinition<(), CreateEmptyRunInput> {
        // Đặt `.outlined()` cho toàn bộ header action khi dùng `without_create_page`
        // vì Halogen 0.7.0 tách action có màu không outlined đầu tiên vào slot primary và bị ẩn khi `canCreate=false`.
        definition
            .label("Tạo chuyến không hàng")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .outlined()
            .modal_heading("Tạo chuyến không hàng")
            .modal_description("Tạo chuyến chạy rỗng không gắn đơn hàng")
            .modal_submit_action_label("Tạo")
            .schema((
                Select::new(CreateEmptyRunInput::VEHICLE_ID)
                    .label("Phương tiện")
                    .search_results_with(search_vehicles)
                    .option_label_with(label_vehicle)
                    .required(),
                Select::new(CreateEmptyRunInput::DRIVER_ID)
                    .label("Lái xe")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
                Select::new(CreateEmptyRunInput::START_LOCATION_ID)
                    .label("Điểm đi")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
                Select::new(CreateEmptyRunInput::END_LOCATION_ID)
                    .label("Điểm đến")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
                Textarea::new(CreateEmptyRunInput::NOTE).label("Ghi chú"),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(TripPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateEmptyRunInput) -> laravel::Result<ActionResult> {
        let trip = special_trips::create_special_trip(
            NewSpecialTrip {
                kind: SpecialTripKind::Empty,
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                note: input.note,
                start: input.start_location_id.map(|location_id| NewStop {
                    location_id: Some(location_id),
                    address: None,
                }),
                end: input.end_location_id.map(|location_id| NewStop {
                    location_id: Some(location_id),
                    address: None,
                }),
            },
            user,
        )
        .await?;
        Ok(ActionResult::success(format!(
            "Đã tạo chuyến không hàng {}.",
            trip.trip_code
        )))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CreateBdscTripInput {
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub destination_location_id: Option<u64>,
    #[serde(default)]
    pub planned_at: Option<Timestamp>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub maintenance_types: Vec<String>,
    #[serde(default = "default_bdsc_mode")]
    pub mode: String,
}

impl CreateBdscTripInput {
    const VEHICLE_ID: InputField<Self, u64> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const DESTINATION_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("destination_location_id");
    const PLANNED_AT: InputField<Self, Option<Timestamp>> = InputField::new("planned_at");
    const NOTE: InputField<Self, Option<String>> = InputField::new("note");
    const MAINTENANCE_TYPES: InputField<Self, Vec<String>> = InputField::new("maintenance_types");
    const MODE: InputField<Self, String> = InputField::new("mode");
}

#[derive(halogen::Action)]
pub struct CreateBdscTripAction;

impl ResourceAction<TripResource> for CreateBdscTripAction {
    type Input = CreateBdscTripInput;

    fn definition(definition: ActionDefinition<(), CreateBdscTripInput>) -> ActionDefinition<(), CreateBdscTripInput> {
        definition
            .label("Tạo chuyến đi sửa chữa")
            .icon(Icon::Wrench)
            .color(Color::Warning)
            .outlined()
            .modal_width(Width::FourExtraLarge)
            .modal_heading("Tạo chuyến đi sửa chữa")
            .modal_description("Tạo chuyến bảo dưỡng, sửa chữa hoặc đăng kiểm")
            .modal_submit_action_label("Tạo chuyến BDSC")
            .schema((Tabs::new()
                .tab(
                    Tab::new("Thông tin BDSC").columns(2).schema((
                        Select::new(CreateBdscTripInput::MAINTENANCE_TYPES)
                            .label("Loại hình BDSC")
                            .multiple()
                            .options([
                                ("maintenance", "Bảo dưỡng"),
                                ("repair", "Sửa chữa"),
                                ("inspection", "Đăng kiểm"),
                            ])
                            .column_span_full(),
                        Select::new(CreateBdscTripInput::DESTINATION_LOCATION_ID)
                            .label("Xưởng đích")
                            .search_results_with(search_locations)
                            .option_label_with(label_location),
                        DateTimePicker::new(CreateBdscTripInput::PLANNED_AT)
                            .label("Thời gian dự kiến")
                            .native()
                            .without_seconds(),
                        Textarea::new(CreateBdscTripInput::NOTE)
                            .label("Ghi chú")
                            .column_span_full(),
                    )),
                )
                .tab(
                    Tab::new("Phân xe và lái xe").columns(2).schema((
                        Select::new(CreateBdscTripInput::VEHICLE_ID)
                            .label("Phương tiện")
                            .search_results_with(search_vehicles)
                            .option_label_with(label_vehicle)
                            .required(),
                        Select::new(CreateBdscTripInput::DRIVER_ID)
                            .label("Lái xe")
                            .search_results_with(search_drivers)
                            .option_label_with(label_driver),
                        Select::new(CreateBdscTripInput::MODE)
                            .label("Chế độ")
                            .options([("send", "Gán và gửi lệnh"), ("plan", "Lưu kế hoạch")])
                            .default("send")
                            .required(),
                    )),
                ),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(TripPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateBdscTripInput) -> laravel::Result<ActionResult> {
        let maintenance_types = input
            .maintenance_types
            .iter()
            .filter_map(|value| match value.as_str() {
                "maintenance" => Some(MaintenanceType::Maintenance),
                "repair" => Some(MaintenanceType::Repair),
                "inspection" => Some(MaintenanceType::Inspection),
                _ => None,
            })
            .collect::<Vec<_>>();
        let vehicle = Vehicle::find_or_fail(input.vehicle_id).await?;
        let job_type = if maintenance_types.contains(&MaintenanceType::Repair) {
            MaintenanceJobType::Repair
        } else if maintenance_types.contains(&MaintenanceType::Inspection) {
            MaintenanceJobType::Inspection
        } else {
            MaintenanceJobType::PeriodicMaintenance
        };
        let planned_at = input.planned_at;
        let planned_date = planned_at
            .map(vietnam_date)
            .unwrap_or_else(|| vietnam_date(laravel::now().timestamp()));
        let mut trip = maintenance::create_job_with_trip(
            maintenance::NewMaintenanceJob {
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                job_type,
                priority: None,
                title: format!("Kế hoạch BDSC xe {}", vehicle.plate_number),
                description: None,
                planned_date,
                planned_at,
                remind_before_days: None,
                estimated_cost: None,
                garage: None,
                technician: None,
                notes: input.note,
                destination_location_id: input.destination_location_id,
                destination_address: None,
            },
            user,
        )
        .await?;

        let send_now = input.mode == "send";
        let trip_id = trip.id;
        let mut save = trip.update();
        let mut changed = false;
        if !maintenance_types.is_empty() {
            save = save.maintenance_types(Some(laravel::db::Json(maintenance_types)));
            changed = true;
        }
        if send_now {
            save = save.sent_at(laravel::now().timestamp());
            changed = true;
        }
        if changed {
            save.await?;
        }
        let trip = Trip::query().find_or_fail(trip_id).await?;

        let message = if send_now {
            format!("Đã tạo và gửi lệnh chuyến BDSC {}.", trip.trip_code)
        } else {
            format!("Đã lưu kế hoạch chuyến BDSC {}.", trip.trip_code)
        };
        Ok(ActionResult::success(message))
    }
}

#[derive(Clone, Debug, Default, halogen::Input, Serialize, Deserialize)]
pub struct EditTripInput {
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub external_driver_name: Option<String>,
    #[serde(default)]
    pub planned_at: Option<Timestamp>,
    #[serde(default)]
    pub start_km: Option<Decimal>,
    #[serde(default)]
    pub end_km: Option<Decimal>,
    #[serde(default)]
    pub started_at: Option<Timestamp>,
    #[serde(default)]
    pub ended_at: Option<Timestamp>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub checkpoints: Json<Vec<TripCheckpointRowInput>>,
}

impl EditTripInput {
    pub const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
    pub const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    pub const EXTERNAL_DRIVER_NAME: InputField<Self, Option<String>> = InputField::new("external_driver_name");
    pub const PLANNED_AT: InputField<Self, Option<Timestamp>> = InputField::new("planned_at");
    pub const START_KM: InputField<Self, Option<Decimal>> = InputField::new("start_km");
    pub const END_KM: InputField<Self, Option<Decimal>> = InputField::new("end_km");
    pub const STARTED_AT: InputField<Self, Option<Timestamp>> = InputField::new("started_at");
    pub const ENDED_AT: InputField<Self, Option<Timestamp>> = InputField::new("ended_at");
    pub const NOTE: InputField<Self, Option<String>> = InputField::new("note");
    pub const CHECKPOINTS: InputField<Self, Json<Vec<TripCheckpointRowInput>>> = InputField::new("checkpoints");
}

fn edit_trip_fill(trip: &Trip) -> EditTripInput {
    let mut legs = trip.legs.iter().collect::<Vec<_>>();
    legs.sort_by_key(|leg| (leg.sequence, leg.id));
    let first_leg = legs.first().copied();
    let last_leg = legs.last().copied();
    let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
    checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
    let started_km = checkpoints
        .iter()
        .find(|checkpoint| checkpoint.checkpoint_type == CheckpointType::Started)
        .and_then(|checkpoint| checkpoint.km_reading.clone());
    let last_checkpoint = checkpoints.last().copied();
    let start_km = first_leg
        .and_then(|leg| leg.start_km.clone())
        .or(started_km)
        .or_else(|| checkpoints.first().and_then(|checkpoint| checkpoint.km_reading.clone()));
    let end_km = last_leg
        .and_then(|leg| leg.end_km.clone())
        .or_else(|| last_checkpoint.and_then(|checkpoint| checkpoint.km_reading.clone()));
    let started_at = trip
        .started_at
        .or_else(|| first_leg.and_then(|leg| leg.started_at))
        .or_else(|| checkpoints.first().map(|checkpoint| checkpoint.occurred_at));
    let ended_at = last_leg
        .and_then(|leg| leg.ended_at)
        .or(trip.completed_at)
        .or_else(|| last_checkpoint.map(|checkpoint| checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at)));

    EditTripInput {
        vehicle_id: Some(trip.vehicle_id),
        driver_id: trip.driver_id,
        external_driver_name: trip.external_driver_name.clone(),
        planned_at: trip.planned_at,
        start_km,
        end_km,
        started_at,
        ended_at,
        note: trip.note.clone(),
        checkpoints: checkpoint_rows(trip),
    }
}

#[derive(halogen::Action)]
pub struct EditTripAction;

impl halogen::Action<TripResource> for EditTripAction {
    type Input = EditTripInput;

    fn definition(definition: ActionDefinition<Trip, EditTripInput>) -> ActionDefinition<Trip, EditTripInput> {
        definition
            .label("Sửa chuyến")
            .icon(Icon::Pencil)
            .color(Color::Primary)
            .modal_width(Width::FiveExtraLarge)
            .modal_heading("Sửa chuyến")
            .modal_submit_action_label("Lưu thay đổi")
            .fill_with(|trip, _: &User| edit_trip_fill(trip))
            .schema((Tabs::new()
                .tab(
                    Tab::new("Thông tin chuyến").icon(Icon::FileText).columns(4).schema((
                        Select::new(EditTripInput::VEHICLE_ID)
                            .label("Phương tiện")
                            .search_results_with(search_vehicles)
                            .option_label_with(label_vehicle),
                        Select::new(EditTripInput::DRIVER_ID)
                            .label("Lái xe")
                            .search_results_with(search_drivers)
                            .option_label_with(label_driver),
                        TextInput::new(EditTripInput::EXTERNAL_DRIVER_NAME)
                            .label("Lái xe thuê ngoài")
                            .max_length(255),
                        DateTimePicker::new(EditTripInput::PLANNED_AT)
                            .label("Giờ dự kiến")
                            .native()
                            .without_seconds(),
                        TextInput::new(EditTripInput::START_KM).label("Km bắt đầu").numeric(),
                        TextInput::new(EditTripInput::END_KM).label("Km kết thúc").numeric(),
                        DateTimePicker::new(EditTripInput::STARTED_AT)
                            .label("Bắt đầu")
                            .native()
                            .without_seconds(),
                        DateTimePicker::new(EditTripInput::ENDED_AT)
                            .label("Kết thúc")
                            .native()
                            .without_seconds(),
                        Textarea::new(EditTripInput::NOTE).label("Ghi chú").column_span_full(),
                    )),
                )
                .tab(
                    Tab::new("Mốc hành trình")
                        .columns(1)
                        .schema((checkpoint_repeater(EditTripInput::CHECKPOINTS),)),
                ),))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, input: EditTripInput) -> laravel::Result<ActionResult> {
        let trip_id = trip.id;
        let checkpoints = input.checkpoints.0.clone();
        Box::pin(db::transaction(async |_| {
            let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
            let mut save = trip.update();
            let mut changed = false;
            if let Some(vehicle_id) = input.vehicle_id {
                let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
                if !vehicle.is_active || vehicle.deleted_at.is_some() {
                    return Err(trips::ReassignError::VehicleUnavailable.into());
                }
                save = save.vehicle_id(vehicle_id);
                changed = true;
            }
            if let Some(driver_id) = input.driver_id {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(trips::ReassignError::DriverUnavailable.into());
                }
                save = save.driver_id(Some(driver_id));
                changed = true;
            }
            if let Some(name) = input.external_driver_name.clone() {
                save = save.external_driver_name(name);
                changed = true;
            }
            if let Some(planned_at) = input.planned_at {
                save = save.planned_at(planned_at);
                changed = true;
            }
            if let Some(started_at) = input.started_at {
                save = save.started_at(Some(started_at));
                changed = true;
            }
            if let Some(ended_at) = input.ended_at {
                save = save.completed_at(Some(ended_at));
                changed = true;
            }
            if let Some(note) = input.note.clone() {
                save = save.note(note);
                changed = true;
            }
            if changed {
                save.await?;
            }
            Ok(())
        }))
        .await?;

        sync_trip_checkpoints(trip_id, checkpoints).await?;

        Ok(ActionResult::success("Đã cập nhật chuyến đi."))
    }
}

async fn validate_checkpoint_stop_for_trip(
    trip: &Trip,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
) -> laravel::Result<()> {
    let needs_stop = matches!(
        checkpoint_type,
        CheckpointType::ArrivedPickup
            | CheckpointType::LeftPickup
            | CheckpointType::ArrivedDelivery
            | CheckpointType::Completed
    );
    match (needs_stop, stop_id) {
        (true, None) => {
            return Err(CheckpointEditError::InvalidChain {
                message: "Loại mốc này cần chọn điểm dừng.".to_owned(),
            }
            .into());
        }
        (false, Some(_)) => {
            return Err(CheckpointEditError::InvalidChain {
                message: "Loại mốc này không được gắn điểm dừng.".to_owned(),
            }
            .into());
        }
        _ => {}
    }
    if let Some(stop_id) = stop_id {
        let Some(order_id) = trip.order_id else {
            return Err(CheckpointEditError::InvalidChain {
                message: "Chuyến này không có đơn để gắn điểm dừng.".to_owned(),
            }
            .into());
        };
        let Some(stop) = RouteStop::find(stop_id).await? else {
            return Err(CheckpointEditError::InvalidChain {
                message: "Điểm dừng không tồn tại.".to_owned(),
            }
            .into());
        };
        let expected = if matches!(
            checkpoint_type,
            CheckpointType::ArrivedPickup | CheckpointType::LeftPickup
        ) {
            StopKind::Pickup
        } else {
            StopKind::Delivery
        };
        if stop.order_id != Some(order_id) || stop.kind != expected {
            return Err(CheckpointEditError::InvalidChain {
                message: "Điểm dừng không thuộc đơn của chuyến hoặc sai loại.".to_owned(),
            }
            .into());
        }
    }
    Ok(())
}

async fn sync_trip_checkpoints(trip_id: u64, rows: Vec<TripCheckpointRowInput>) -> laravel::Result<()> {
    db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let existing = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip_id))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .lock_for_update()
            .get()
            .await?;
        let existing_by_id: HashMap<u64, TripCheckpoint> = existing
            .iter()
            .map(|checkpoint| (checkpoint.id, checkpoint.clone()))
            .collect();
        let mut kept_ids: HashSet<u64> = HashSet::new();
        let mut resolved: Vec<(Option<TripCheckpoint>, CheckpointType, &TripCheckpointRowInput)> =
            Vec::with_capacity(rows.len());

        for row in &rows {
            let checkpoint_type =
                parse_checkpoint_type(&row.checkpoint_type).ok_or_else(|| CheckpointEditError::InvalidChain {
                    message: "Loại mốc không hợp lệ.".to_owned(),
                })?;
            if !is_checkpoint_allowed(trip.kind, checkpoint_type) {
                return Err(CheckpointEditError::InvalidChain {
                    message: "Loại mốc này không hợp lệ cho chuyến rỗng hoặc bảo dưỡng.".to_owned(),
                }
                .into());
            }
            if let Some(km) = &row.km_reading
                && *km < Decimal::from(0)
            {
                return Err(CheckpointEditError::NegativeKm.into());
            }
            validate_checkpoint_stop_for_trip(&trip, checkpoint_type, row.stop_id).await?;

            let matched = if let Some(id) = row.id {
                let Some(original) = existing_by_id.get(&id).cloned() else {
                    return Err(CheckpointEditError::CheckpointNotInTrip.into());
                };
                if !kept_ids.insert(id) {
                    return Err(CheckpointEditError::InvalidChain {
                        message: format!("Mốc #{id} bị trùng trong danh sách."),
                    }
                    .into());
                }
                Some(original)
            } else {
                existing
                    .iter()
                    .find(|checkpoint| {
                        !kept_ids.contains(&checkpoint.id)
                            && checkpoint.checkpoint_type == checkpoint_type
                            && checkpoint.stop_id == row.stop_id
                    })
                    .cloned()
                    .inspect(|checkpoint| {
                        kept_ids.insert(checkpoint.id);
                    })
            };

            resolved.push((matched, checkpoint_type, row));
        }

        for checkpoint in &existing {
            if !kept_ids.contains(&checkpoint.id) {
                checkpoint.clone().delete().await?;
            }
        }

        for (matched, checkpoint_type, row) in resolved {
            if let Some(mut original) = matched {
                let occurred_at = original.occurred_at;
                let adjusted_at = match row.occurred_at {
                    Some(time) if time != original.adjusted_at.unwrap_or(original.occurred_at) => {
                        if time == original.occurred_at { None } else { Some(time) }
                    }
                    _ => original.adjusted_at,
                };
                update!(original {
                    checkpoint_type,
                    stop_id: row.stop_id,
                    driver_id: row.driver_id,
                    km_reading: row.km_reading.clone(),
                    occurred_at,
                    adjusted_at,
                })
                .await?;
            } else {
                let occurred_at = row.occurred_at.unwrap_or_else(|| laravel::now().timestamp());
                create!(TripCheckpoint {
                    trip_id: trip.id,
                    stop_id: row.stop_id,
                    checkpoint_type,
                    occurred_at,
                    km_reading: row.km_reading.clone(),
                    driver_id: row.driver_id,
                    vehicle_id: Some(trip.vehicle_id),
                })
                .await?;
            }
        }

        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip_id))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .get()
            .await?;
        validate_checkpoint_time_order(&checkpoints)?;
        crate::actions::checkpoint_edits::validate_checkpoint_sequence(
            trip.kind,
            &checkpoints,
            laravel::now().timestamp(),
        )?;
        Box::pin(checkpoints::recompute_trip(&trip)).await?;
        Ok(())
    })
    .await
}

fn validate_checkpoint_time_order(checkpoints: &[TripCheckpoint]) -> laravel::Result<()> {
    let mut previous: Option<Timestamp> = None;
    for checkpoint in checkpoints {
        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
        if let Some(previous) = previous
            && at < previous
        {
            return Err(CheckpointEditError::TimeWentBackwards.into());
        }
        previous = Some(at);
    }
    Ok(())
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DriverSwapInput {
    #[serde(default)]
    pub from_driver_id: Option<u64>,
    pub to_driver_id: u64,
    pub handover_km: Decimal,
    pub reason: String,
    #[serde(default)]
    pub note: Option<String>,
}

impl DriverSwapInput {
    const FROM_DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("from_driver_id");
    const TO_DRIVER_ID: InputField<Self, u64> = InputField::new("to_driver_id");
    const HANDOVER_KM: InputField<Self, Decimal> = InputField::new("handover_km");
    const REASON: InputField<Self, String> = InputField::new("reason");
    const NOTE: InputField<Self, Option<String>> = InputField::new("note");
}

#[derive(halogen::Action)]
pub struct DriverSwapAction;

impl halogen::Action<TripResource> for DriverSwapAction {
    type Input = DriverSwapInput;

    fn definition(definition: ActionDefinition<Trip, DriverSwapInput>) -> ActionDefinition<Trip, DriverSwapInput> {
        definition
            .label("Đảo lái")
            .icon(Icon::Users)
            .color(Color::Warning)
            .modal_heading("Đảo lái")
            .modal_description("Chuyển chuyến cho tài xế mới kèm số km bàn giao")
            .visible_with(|trip| matches!(trip.status, TripStatus::Started | TripStatus::Delivering))
            .schema((
                Hidden::new(DriverSwapInput::FROM_DRIVER_ID),
                Select::new(DriverSwapInput::TO_DRIVER_ID)
                    .label("Tài xế mới")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver)
                    .required(),
                TextInput::new(DriverSwapInput::HANDOVER_KM)
                    .label("Km bàn giao")
                    .numeric()
                    .required(),
                TextInput::new(DriverSwapInput::REASON)
                    .label("Lý do đảo lái")
                    .required(),
                Textarea::new(DriverSwapInput::NOTE).label("Ghi chú"),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: DriverSwapInput) -> laravel::Result<ActionResult> {
        trips::driver_swap(
            ActionDriverSwapInput {
                trip_id: trip.id,
                from_driver_id: input.from_driver_id,
                to_driver_id: input.to_driver_id,
                handover_km: input.handover_km,
                reason: input.reason,
                note: input.note,
            },
            user,
        )
        .await?;
        Ok(ActionResult::success("Đảo lái thành công."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReassignDriverActionInput {
    pub new_driver_id: u64,
    #[serde(default)]
    pub handover_km: Option<Decimal>,
    pub reason: String,
    #[serde(default)]
    pub create_return_trip: bool,
    #[serde(default)]
    pub return_vehicle_id: Option<u64>,
    #[serde(default)]
    pub start_location_id: Option<u64>,
    #[serde(default)]
    pub end_location_id: Option<u64>,
}

impl ReassignDriverActionInput {
    const NEW_DRIVER_ID: InputField<Self, u64> = InputField::new("new_driver_id");
    const HANDOVER_KM: InputField<Self, Option<Decimal>> = InputField::new("handover_km");
    const REASON: InputField<Self, String> = InputField::new("reason");
    const CREATE_RETURN_TRIP: InputField<Self, bool> = InputField::new("create_return_trip");
    const RETURN_VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("return_vehicle_id");
    const START_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("start_location_id");
    const END_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("end_location_id");
}

#[derive(halogen::Action)]
pub struct ReassignDriverAction;

impl halogen::Action<TripResource> for ReassignDriverAction {
    type Input = ReassignDriverActionInput;

    fn definition(
        definition: ActionDefinition<Trip, ReassignDriverActionInput>,
    ) -> ActionDefinition<Trip, ReassignDriverActionInput> {
        definition
            .label("Gán lại tài xế")
            .icon(Icon::Users)
            .color(Color::Warning)
            .modal_heading("Gán lại tài xế")
            .modal_description("Chọn tài xế mới, km bàn giao và tùy chọn tạo chuyến không hàng quay đầu")
            .visible_with(|trip| trip.status == TripStatus::Handover)
            .fill_with(|trip, _: &User| {
                let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
                checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
                let mut legs = trip.legs.iter().collect::<Vec<_>>();
                legs.sort_by_key(|leg| (leg.sequence, leg.id));
                let handover_km = checkpoints
                    .last()
                    .and_then(|checkpoint| checkpoint.km_reading.clone())
                    .or_else(|| legs.last().and_then(|leg| leg.end_km.clone()));
                ReassignDriverActionInput {
                    new_driver_id: trip.driver_id.unwrap_or_default(),
                    handover_km,
                    reason: trip.note.clone().unwrap_or_default(),
                    create_return_trip: false,
                    return_vehicle_id: Some(trip.vehicle_id),
                    start_location_id: None,
                    end_location_id: None,
                }
            })
            .schema((
                Select::new(ReassignDriverActionInput::NEW_DRIVER_ID)
                    .label("Tài xế mới")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver)
                    .required(),
                TextInput::new(ReassignDriverActionInput::HANDOVER_KM)
                    .label("Km bàn giao")
                    .numeric(),
                TextInput::new(ReassignDriverActionInput::REASON)
                    .label("Lý do")
                    .required(),
                Toggle::new(ReassignDriverActionInput::CREATE_RETURN_TRIP)
                    .label("Tạo chuyến không hàng (quay đầu)")
                    .default(false),
                Select::new(ReassignDriverActionInput::RETURN_VEHICLE_ID)
                    .label("Xe cho chuyến quay đầu")
                    .search_results_with(search_vehicles)
                    .option_label_with(label_vehicle),
                Select::new(ReassignDriverActionInput::START_LOCATION_ID)
                    .label("Điểm bắt đầu")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
                Select::new(ReassignDriverActionInput::END_LOCATION_ID)
                    .label("Điểm kết thúc")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: ReassignDriverActionInput) -> laravel::Result<ActionResult> {
        let create_return_trip = input.create_return_trip;
        trips::reassign_driver(
            ReassignDriverInput {
                trip_id: trip.id,
                new_driver_id: input.new_driver_id,
                handover_km: input.handover_km,
                reason: input.reason,
                create_return_trip,
                return_vehicle_id: input.return_vehicle_id,
                start_location_id: input.start_location_id,
                end_location_id: input.end_location_id,
            },
            user,
        )
        .await?;
        let message = if create_return_trip {
            "Đã gán lại tài xế và tạo chuyến quay đầu."
        } else {
            "Đã gán lại tài xế."
        };
        Ok(ActionResult::success(message))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReassignTransportActionInput {
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
}

impl ReassignTransportActionInput {
    const VEHICLE_ID: InputField<Self, u64> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
}

#[derive(halogen::Action)]
pub struct ReassignTransportAction;

impl halogen::Action<TripResource> for ReassignTransportAction {
    type Input = ReassignTransportActionInput;

    fn definition(
        definition: ActionDefinition<Trip, ReassignTransportActionInput>,
    ) -> ActionDefinition<Trip, ReassignTransportActionInput> {
        definition
            .label("Gán lại xe & lái")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .modal_heading("Gán lại xe & lái")
            .modal_description("Đổi phương tiện và lái xe cho chuyến chưa kết thúc")
            .visible_with(|trip| trip.status == TripStatus::Pending)
            .fill_with(|trip, _: &User| ReassignTransportActionInput {
                vehicle_id: trip.vehicle_id,
                driver_id: trip.driver_id,
            })
            .schema((
                Select::new(ReassignTransportActionInput::VEHICLE_ID)
                    .label("Phương tiện")
                    .search_results_with(search_vehicles)
                    .option_label_with(label_vehicle)
                    .required(),
                Select::new(ReassignTransportActionInput::DRIVER_ID)
                    .label("Lái xe")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(
        trip: &mut Trip,
        user: &User,
        input: ReassignTransportActionInput,
    ) -> laravel::Result<ActionResult> {
        trips::reassign_transport(trip.id, input.vehicle_id, input.driver_id, user).await?;
        Ok(ActionResult::success("Đã gán lại xe và lái xe."))
    }
}

#[derive(halogen::Action)]
pub struct ViewTripTimelineAction;

impl halogen::Action<TripResource> for ViewTripTimelineAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition.label("Hành trình").icon(Icon::MapPin).color(Color::Gray)
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none().redirect(format!("/admin/trips/{}/timeline", trip.id)))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportTripsInput {
    #[serde(default)]
    pub date_from: Option<Date>,
    #[serde(default)]
    pub date_to: Option<Date>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub vehicle_owner_id: Option<u64>,
}

impl ExportTripsInput {
    const DATE_FROM: InputField<Self, Option<Date>> = InputField::new("date_from");
    const DATE_TO: InputField<Self, Option<Date>> = InputField::new("date_to");
    const STATUS: InputField<Self, Option<String>> = InputField::new("status");
    const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const VEHICLE_OWNER_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_owner_id");
}

async fn export_trips(input: &ExportTripsInput) -> laravel::Result<Vec<u8>> {
    let mut query = Trip::query();
    if let Some(from) = input.date_from {
        query = query.filter(Trip::started_at.ge(vn_day_start(from)));
    }
    if let Some(to) = input.date_to {
        query = query.filter(Trip::started_at.lt(vn_day_start(to.plus(1.day()))));
    }
    if let Some(statuses) = input.status.as_deref().and_then(parse_export_status) {
        query = query.filter(Trip::status.is_in(statuses));
    }
    if let Some(vehicle_id) = input.vehicle_id {
        query = query.filter(Trip::vehicle_id.eq(vehicle_id));
    }
    if let Some(driver_id) = input.driver_id {
        query = query.filter(Trip::driver_id.eq(driver_id));
    }
    if let Some(owner_id) = input.vehicle_owner_id {
        let condition: laravel::db::Condition = db::raw!(
            "EXISTS (SELECT 1 FROM vehicles WHERE vehicles.id = trips.vehicle_id AND vehicles.owner_id = {owner_id})"
        )
        .into();
        query = query.filter(condition);
    }
    let trips = query.order_by(Trip::id.asc()).get().await?;
    let ids = trips.into_iter().map(|trip| trip.id).collect::<Vec<_>>();
    export_trips_xlsx(&ids).await
}

pub(crate) fn trip_export_query(input: &ExportTripsInput) -> String {
    let mut pairs: Vec<String> = Vec::new();
    if let Some(value) = input.date_from {
        pairs.push(format!("date_from={value}"));
    }
    if let Some(value) = input.date_to {
        pairs.push(format!("date_to={value}"));
    }
    if let Some(value) = input.status.as_deref() {
        pairs.push(format!("status={}", encode_query_value(value)));
    }
    if let Some(value) = input.vehicle_id {
        pairs.push(format!("vehicle_id={value}"));
    }
    if let Some(value) = input.driver_id {
        pairs.push(format!("driver_id={value}"));
    }
    if let Some(value) = input.vehicle_owner_id {
        pairs.push(format!("vehicle_owner_id={value}"));
    }
    pairs.join("&")
}

#[derive(halogen::Action)]
pub struct ExportTripsExcelAction;

impl ResourceAction<TripResource> for ExportTripsExcelAction {
    type Input = ExportTripsInput;

    fn definition(definition: ActionDefinition<(), ExportTripsInput>) -> ActionDefinition<(), ExportTripsInput> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_width(Width::TwoExtraLarge)
            .modal_heading("Xuất Excel danh sách chuyến đi")
            .modal_description("Tùy chọn bộ lọc chuyến đi trước khi xuất file Excel.")
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                DatePicker::new(ExportTripsInput::DATE_FROM).label("Từ ngày"),
                DatePicker::new(ExportTripsInput::DATE_TO).label("Đến ngày"),
                Select::new(ExportTripsInput::STATUS).label("Trạng thái").options([
                    ("all", "Tất cả"),
                    ("pending", "Chờ chạy"),
                    ("running", "Đang chạy"),
                    ("completed", "Hoàn thành"),
                    ("cancelled", "Đã hủy"),
                ]),
                Select::new(ExportTripsInput::VEHICLE_ID)
                    .label("Xe")
                    .search_results_with(search_vehicles)
                    .option_label_with(label_vehicle),
                Select::new(ExportTripsInput::DRIVER_ID)
                    .label("Tài xế")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
                Select::new(ExportTripsInput::VEHICLE_OWNER_ID)
                    .label("Đơn vị xe")
                    .search_results_with(search_owners)
                    .option_label_with(label_owner),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view_any, Some(user), ()).await
    }

    async fn handle(_user: &User, input: ExportTripsInput) -> laravel::Result<ActionResult> {
        let query = trip_export_query(&input);
        let url = if query.is_empty() {
            "/admin/trips/export".to_owned()
        } else {
            format!("/admin/trips/export?{query}")
        };
        Ok(ActionResult::none().redirect(url))
    }
}

#[laravel::query]
#[derive(Clone, Debug, Default)]
pub struct TripExportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub vehicle_id: Option<u64>,
    pub driver_id: Option<u64>,
    pub vehicle_owner_id: Option<u64>,
}

/// Route xuất Excel danh sách chuyến đi theo bộ lọc query string.
pub async fn export_excel_route(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TripExportQuery>,
) -> laravel::Result<Download> {
    Ability::check(TripPolicy::view_any, Some(&user), ())
        .await?
        .authorize()?;
    let input = ExportTripsInput {
        date_from: query.date_from.as_deref().and_then(|value| value.parse().ok()),
        date_to: query.date_to.as_deref().and_then(|value| value.parse().ok()),
        status: query.status,
        vehicle_id: query.vehicle_id,
        driver_id: query.driver_id,
        vehicle_owner_id: query.vehicle_owner_id,
    };
    let bytes = export_trips(&input).await?;
    Ok(Download::new("chuyen-di.xlsx", bytes))
}

fn apply_trip_input_filters(
    mut query: Builder<Trip>,
    table_query: Option<&TableQuery>,
    user: Option<&User>,
) -> Builder<Trip> {
    if let Some(kind) = filter_single(table_query, "kind").and_then(|value| parse_trip_kind(&value)) {
        query = query.filter(Trip::kind.eq(kind));
    }
    let vehicle_ids = filter_list(table_query, "vehicle_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if !vehicle_ids.is_empty() {
        query = query.filter(Trip::vehicle_id.is_in(vehicle_ids));
    }
    let driver_ids = filter_list(table_query, "driver_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if !driver_ids.is_empty() {
        query = query.filter(Trip::driver_id.is_in(driver_ids));
    }
    let owner_ids = filter_list(table_query, "vehicle_owner_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if let Some(owner_id) = owner_ids.first() {
        let condition: laravel::db::Condition = db::raw!(
            "EXISTS (SELECT 1 FROM vehicles WHERE vehicles.id = trips.vehicle_id AND vehicles.owner_id = {owner_id})"
        )
        .into();
        query = query.filter(condition);
    }
    let area_ids = filter_list(table_query, "area_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if let Some(area_id) = area_ids.first() {
        let condition: laravel::db::Condition =
            db::raw!("EXISTS (SELECT 1 FROM orders WHERE orders.id = trips.order_id AND orders.area_id = {area_id})")
                .into();
        query = query.filter(condition);
    }
    if table_query
        .and_then(|query| query.filters.get("km_report"))
        .is_some_and(|value| value.is_on())
    {
        let condition: laravel::db::Condition = db::raw!(
            "EXISTS (SELECT 1 FROM trip_km_reports WHERE trip_km_reports.trip_id = trips.id AND trip_km_reports.status = 'pending')"
        )
        .into();
        query = query.filter(condition);
    }
    if let Some(range) = filter_single(table_query, "started_at") {
        let (from, to) = parse_date_range(&range);
        if let Some(from) = from {
            query = query.filter(Trip::started_at.ge(vn_day_start(from)));
        }
        if let Some(to) = to {
            query = query.filter(Trip::started_at.lt(vn_day_start(to.plus(1.day()))));
        }
    }
    if table_query
        .and_then(|query| query.filters.get("mine"))
        .is_some_and(|value| value.is_on())
        && let Some(user) = user
    {
        let user_id = user.id;
        let condition: laravel::db::Condition = db::raw!(
            "(trips.created_by = {user_id} OR EXISTS (SELECT 1 FROM orders WHERE orders.id = trips.order_id AND orders.created_by = {user_id}))"
        )
        .into();
        query = query.filter(condition);
    }
    query
}

#[derive(Widget)]
pub struct TripStatsOverviewWidget;

impl Widget for TripStatsOverviewWidget {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;
    const HEADING: Option<&'static str> = Some("Thống kê chuyến đi");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let query = apply_trip_input_filters(
            context.scope::<Trip>(Trip::query()),
            context.table_query(),
            Some(context.user()),
        );
        let total = query.clone().count().await?;
        let running = query
            .clone()
            .filter(Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Handover]))
            .count()
            .await?;
        let pending = query
            .clone()
            .filter(Trip::status.eq(TripStatus::Pending))
            .count()
            .await?;
        let completed = query
            .filter(Trip::status.is_in([TripStatus::Completed, TripStatus::Delivered]))
            .count()
            .await?;
        Ok(StatsOverviewWidget::new([
            Stat::new("Tổng chuyến", i64::try_from(total).unwrap_or(i64::MAX))
                .icon(Icon::Truck)
                .color(Color::Primary),
            Stat::new("Đang chạy", i64::try_from(running).unwrap_or(i64::MAX))
                .icon(Icon::Navigation)
                .color(Color::Info),
            Stat::new("Chờ chạy", i64::try_from(pending).unwrap_or(i64::MAX))
                .icon(Icon::Clock)
                .color(Color::Warning),
            Stat::new("Hoàn thành", i64::try_from(completed).unwrap_or(i64::MAX))
                .icon(Icon::Check)
                .color(Color::Success),
        ]))
    }
}

#[halogen::resource(
    model = Trip,
    policy = TripPolicy,
    simple,
    without_create_page,
    model_label = "Chuyến đi",
    plural_model_label = "Chuyến đi",
    navigation_group = AdminNavGroup::Operations,
    navigation_icon = Icon::Map,
    navigation_label = "Chuyến đi",
    navigation_sort = 2,
    record_title_attribute = Trip::trip_code
)]
impl halogen::ResourceHooks for TripResource {
    fn query(query: Builder<Trip>, _user: Option<&User>, _configuration: &()) -> Builder<Trip> {
        query.with((
            Trip::vehicle.with(Vehicle::position),
            Trip::driver.with(Driver::user),
            Trip::order.with((Order::stops.with(RouteStop::location), Order::customer)),
            Trip::stops.with(RouteStop::location),
            Trip::legs,
            Trip::km_reports,
            Trip::checkpoints.with(TripCheckpoint::photos),
        ))
    }

    fn form(form: Form<Trip>) -> Form<Trip> {
        form.components((Tabs::new()
            .tab(
                Tab::new("Thông tin chuyến").schema((
                    Select::new(Trip::kind)
                        .label("Loại chuyến")
                        .options([
                            (TripKind::Cargo, "Chở hàng"),
                            (TripKind::Empty, "Chạy rỗng"),
                            (TripKind::Maintenance, "BDSC"),
                        ])
                        .required(),
                    Select::new(Trip::status)
                        .label("Trạng thái")
                        .options([
                            (TripStatus::Pending, "Chờ chạy"),
                            (TripStatus::Started, "Đã bắt đầu"),
                            (TripStatus::Delivering, "Đang giao"),
                            (TripStatus::Delivered, "Đã giao"),
                            (TripStatus::Handover, "Chờ đổi lái"),
                            (TripStatus::Completed, "Hoàn thành"),
                            (TripStatus::Cancelled, "Đã hủy"),
                        ])
                        .required(),
                    Select::new(Trip::order_id)
                        .label("Đơn hàng")
                        .search_results_with(search_orders)
                        .option_label_with(label_order),
                    DateTimePicker::new(Trip::planned_at)
                        .label("Giờ dự kiến")
                        .native()
                        .without_seconds(),
                    Textarea::new(Trip::note).label("Ghi chú"),
                    TextInput::new(Trip::maintenance_job_id)
                        .label("Mã phiếu bảo dưỡng")
                        .integer(),
                )),
            )
            .tab(
                Tab::new("Phân xe và lái xe").schema((
                    Select::new(Trip::vehicle_id)
                        .label("Xe")
                        .search_results_with(search_vehicles)
                        .option_label_with(label_vehicle)
                        .required(),
                    Select::new(Trip::driver_id)
                        .label("Lái xe")
                        .search_results_with(search_drivers)
                        .option_label_with(label_driver),
                    TextInput::new(Trip::external_driver_name)
                        .label("Lái xe thuê ngoài")
                        .max_length(255),
                )),
            ),))
    }

    fn table(table: Table<Trip>) -> Table<Trip> {
        table
            .columns((
                TextColumn::new(Trip::sent_at)
                    .label("Giờ gửi lệnh")
                    .date_time()
                    .sortable(),
                TextColumn::computed("vehicle_plate", |trip: &Trip| trip.vehicle.plate_number.clone())
                    .label("BSX")
                    .searchable_by([Trip::trip_code])
                    .description_with(trip_vehicle_description),
                TextColumn::computed("status", |trip: &Trip| trip_status_label(trip.status))
                    .label("Trạng thái")
                    .badge()
                    .color_with(|trip: &Trip| Some(trip_status_color(trip.status))),
                TextColumn::computed("departure", |trip: &Trip| {
                    trip_stop_labels(trip, StopKind::Pickup, StopKind::Start)
                })
                .label("Điểm đi"),
                TextColumn::computed("destination", |trip: &Trip| {
                    trip_stop_labels(trip, StopKind::Delivery, StopKind::End)
                })
                .label("Điểm đến"),
                TextColumn::computed("order_code", trip_order_table_text)
                    .label("Đơn hàng")
                    .badge()
                    .color_with(|trip: &Trip| trip_is_bdsc(trip).then_some(Color::Warning)),
                TextColumn::computed("driver_name", trip_driver_name).label("Lái xe"),
                TextColumn::computed("driver_swap", trip_driver_swap_text)
                    .label("Đảo lái")
                    .badge()
                    .color_with(|trip: &Trip| {
                        Some(if trip.legs.len() > 1 {
                            Color::Warning
                        } else {
                            Color::Gray
                        })
                    }),
                TextColumn::computed("total_km", trip_total_km_text).label("KM"),
                TextColumn::computed("km_report", trip_km_report_text)
                    .label("Báo sai Km")
                    .badge()
                    .color_with(|trip: &Trip| {
                        Some(if pending_km_report(trip).is_some() {
                            Color::Warning
                        } else {
                            Color::Gray
                        })
                    }),
                TextColumn::computed("speed", trip_speed_text).label("Tốc độ"),
                TextColumn::computed("gps_location", trip_gps_text)
                    .label("Vị trí GPS")
                    .badge()
                    .color_with(|trip: &Trip| {
                        Some(
                            if !trip_is_finished(trip) && trip.vehicle.position.is_some() {
                                Color::Info
                            } else {
                                Color::Gray
                            },
                        )
                    }),
            ))
            .filters((
                SelectFilter::query("kind")
                    .label("Loại chuyến")
                    .placeholder("Tất cả")
                    .options([
                        ("cargo", "Chở hàng"),
                        ("empty", "Chạy rỗng"),
                        ("maintenance", "BDSC"),
                    ])
                    .query_with(|query: Builder<Trip>, _user: &User, values: &[String]| {
                        match values.first().and_then(|value| parse_trip_kind(value)) {
                            Some(kind) => query.filter(Trip::kind.eq(kind)),
                            None => query,
                        }
                    }),
                SelectFilter::query("vehicle_owner_id")
                    .label("Đơn vị xe")
                    .placeholder("Tất cả")
                    .search_results_with(search_owners)
                    .option_labels_with(label_owner_values)
                    .query_with(|query: Builder<Trip>, _user: &User, values: &[String]| {
                        let Some(owner_id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        let condition: laravel::db::Condition = db::raw!(
                            "EXISTS (SELECT 1 FROM vehicles WHERE vehicles.id = trips.vehicle_id AND vehicles.owner_id = {owner_id})"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("area_id")
                    .label("Khu vực")
                    .placeholder("Tất cả")
                    .search_results_with(search_areas)
                    .option_labels_with(label_area_values)
                    .query_with(|query: Builder<Trip>, _user: &User, values: &[String]| {
                        let Some(area_id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        let condition: laravel::db::Condition = db::raw!(
                            "EXISTS (SELECT 1 FROM orders WHERE orders.id = trips.order_id AND orders.area_id = {area_id})"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("vehicle_id")
                    .label("Xe")
                    .placeholder("Tất cả")
                    .search_results_with(search_vehicles)
                    .option_labels_with(label_vehicle_values)
                    .query_with(|query: Builder<Trip>, _user: &User, values: &[String]| {
                        let ids = values
                            .iter()
                            .filter_map(|value| value.parse::<u64>().ok())
                            .collect::<Vec<_>>();
                        if ids.is_empty() {
                            query
                        } else {
                            query.filter(Trip::vehicle_id.is_in(ids))
                        }
                    }),
                SelectFilter::query("driver_id")
                    .label("Tài xế")
                    .placeholder("Tất cả")
                    .search_results_with(search_drivers)
                    .option_labels_with(label_driver_values)
                    .query_with(|query: Builder<Trip>, _user: &User, values: &[String]| {
                        let ids = values
                            .iter()
                            .filter_map(|value| value.parse::<u64>().ok())
                            .collect::<Vec<_>>();
                        if ids.is_empty() {
                            query
                        } else {
                            query.filter(Trip::driver_id.is_in(ids))
                        }
                    }),
                QueryFilter::new("km_report")
                    .toggle()
                    .label("Báo sai km")
                    .query_with(|query: Builder<Trip>, _user: &User| {
                        let condition: laravel::db::Condition = db::raw!(
                            "EXISTS (SELECT 1 FROM trip_km_reports WHERE trip_km_reports.trip_id = trips.id AND trip_km_reports.status = 'pending')"
                        )
                        .into();
                        query.filter(condition)
                    }),
                DateFilter::new(Trip::started_at).label("Ngày bắt đầu"),
                QueryFilter::new("mine")
                    .toggle()
                    .label("Chỉ chuyến của tôi")
                    .query_with(|query: Builder<Trip>, user: &User| {
                        let user_id = user.id;
                        let condition: laravel::db::Condition = db::raw!(
                            "(trips.created_by = {user_id} OR EXISTS (SELECT 1 FROM orders WHERE orders.id = trips.order_id AND orders.created_by = {user_id}))"
                        )
                        .into();
                        query.filter(condition)
                    }),
            ))
            .tabs([
                TableTab::new("all").label("Tất cả").badge_count(),
                TableTab::new("pending")
                    .label("Chờ chạy")
                    .query_with(|query: Builder<Trip>, _user: &User| {
                        query.filter(Trip::status.eq(TripStatus::Pending))
                    })
                    .badge_count(),
                TableTab::new("running")
                    .label("Đang chạy")
                    .query_with(|query: Builder<Trip>, _user: &User| {
                        query.filter(Trip::status.is_in([
                            TripStatus::Started,
                            TripStatus::Delivering,
                            TripStatus::Handover,
                        ]))
                    })
                    .badge_count(),
                TableTab::new("completed")
                    .label("Hoàn thành")
                    .query_with(|query: Builder<Trip>, _user: &User| {
                        query.filter(Trip::status.is_in([TripStatus::Completed, TripStatus::Delivered]))
                    })
                    .badge_count(),
                TableTab::new("cancelled")
                    .label("Đã hủy")
                    .query_with(|query: Builder<Trip>, _user: &User| {
                        query.filter(Trip::status.eq(TripStatus::Cancelled))
                    })
                    .badge_count(),
            ])
            .default_sort(Trip::created_at, SortDirection::Desc)
    }

    fn infolist(infolist: Infolist<Trip>) -> Infolist<Trip> {
        infolist.components((
            TextEntry::new(Trip::trip_code).label("Mã chuyến"),
            TextEntry::computed("status", |trip: &Trip| trip_status_label(trip.status)).label("Trạng thái"),
            TextEntry::computed("kind", |trip: &Trip| trip_kind_label(trip.kind)).label("Loại chuyến"),
            TextEntry::computed("vehicle", |trip: &Trip| trip.vehicle.plate_number.clone()).label("BSX"),
            TextEntry::computed("driver", |trip: &Trip| trip_driver_name(trip)).label("Lái xe"),
            TextEntry::computed("order", |trip: &Trip| trip_order_text(trip)).label("Đơn hàng"),
            TextEntry::new(Trip::planned_at).label("Giờ dự kiến"),
            TextEntry::new(Trip::started_at).label("Bắt đầu"),
            TextEntry::new(Trip::completed_at).label("Kết thúc"),
            TextEntry::computed("legs", |trip: &Trip| trip_legs_text(trip)).label("Chặng lái"),
            TextEntry::computed("checkpoints", |trip: &Trip| trip_checkpoints_text(trip)).label("Mốc hành trình"),
            TextEntry::computed("photos", |trip: &Trip| trip_photos_text(trip)).label("Ảnh chuyến đi"),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<EditTripAction>()
            .add::<DriverSwapAction>()
            .add::<ReassignDriverAction>()
            .add::<ReassignTransportAction>()
            .add::<CancelRunningTrip>()
            .add::<ResolveTripKmReport>()
            .add::<RejectTripKmReport>()
            .add::<ViewTripPhotos>()
            .add::<DownloadTripPhotos>()
            .add::<CreateTrackingLink>()
            .add::<CopyTransportInfoAction>()
            .add::<ViewTripTimelineAction>()
            .add::<HandoverTrip>()
            .add::<AssignReceiver>()
            .add::<AddTripCheckpoint>()
            .add::<EditTripCheckpoint>()
            .add::<DeleteTripCheckpoint>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions
            .add_resource_action::<CreateEmptyRunAction>()
            .add_resource_action::<CreateBdscTripAction>()
            .add_resource_action::<ExportTripsExcelAction>()
    }

    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets.add::<TripStatsOverviewWidget>()
    }

    async fn navigation_badge(user: &User, _parent: &()) -> laravel::Result<Option<Badge>> {
        if !user.has_permission("ViewAny:Trip").await? {
            return Ok(None);
        }
        let count = TripKmReport::query()
            .filter(TripKmReport::status.eq(KmReportStatus::Pending))
            .count()
            .await?;
        if count == 0 {
            return Ok(None);
        }
        Ok(Some(
            Badge::new(count).color(Color::Danger).tooltip("Báo sai km chờ xử lý"),
        ))
    }
    fn created_notification(_record: &Trip) -> Option<Notification> {
        Some(Notification::new("Đã tạo chuyến đi").status(Status::Success))
    }

    fn saved_notification(_record: &Trip) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật chuyến đi").status(Status::Success))
    }
}
