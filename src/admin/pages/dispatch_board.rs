use std::collections::{HashMap, HashSet};
use std::future::Future;

use laravel::Result;
use laravel::auth::{Ability, Access};
use laravel::http::Query;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::{Icon, PanelPage};

use crate::actions::checkpoint_edits::{self, CheckpointEdit, CheckpointEdits};
use crate::actions::orders::{self, Assignment, NewOrder, NewStop};
use crate::actions::special_trips::{self, NewSpecialTrip};
use crate::actions::trips::{self, DispatchTripFields};
use crate::actions::{handovers, maintenance};
use crate::admin::AdminNavGroup;
use crate::models::{
    AdminPolicy, CargoType, CheckpointType, Driver, DriverShift, KmReportStatus, Location, MaintenanceJobType,
    MaintenancePriority, MaintenanceType, Order, OrderStatus, OrderType, RouteStop, ShiftType, ShiftVehicle, StopKind,
    Trip, TripCheckpoint, TripKind, TripKmReport, TripStatus, User, Vehicle, VehicleAvailability, VehicleOwnership,
    VehiclePosition, VehicleType,
};
use crate::services::public_tracking::GPS_STALE_MINUTES;
use crate::support::km::vietnam_timestamp;
use crate::support::pricing::vietnam_date;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

pub struct VehicleDispatchBoard;

impl PanelPage for VehicleDispatchBoard {
    type User = User;
    const SLUG: &'static str = "vehicle-dispatch-board";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Table);
    const NAVIGATION_SORT: Option<i32> = Some(1);

    fn title() -> Label {
        "Bảng điều phối vận hành".into()
    }

    fn navigation_label() -> Label {
        "Kiểm soát".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(AdminNavGroup::Operations.into())
    }
}

#[laravel::query]
pub struct DispatchBoardQuery {
    pub date: Option<Date>,
    pub status: Option<String>,
    pub area_id: Option<u64>,
    pub vehicle_status: Option<String>,
    pub vehicle_type: Option<String>,
    pub ownership: Option<String>,
    pub order_type: Option<String>,
    pub customer_id: Option<u64>,
    pub shift: Option<String>,
    pub search: Option<String>,
}

impl CustomPage for VehicleDispatchBoard {
    type Props = DispatchBoardProps;
    type Query = Query<DispatchBoardQuery>;

    const COMPONENT: &'static str = "DispatchBoard";

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        Ability::check(AdminPolicy::view_dispatch_board, Some(user), ())
    }

    async fn props(user: &User, Query(query): Query<DispatchBoardQuery>) -> Result<DispatchBoardProps> {
        build_props(user, query).await
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers
            .add::<CreateOrderHandler>()
            .add::<AssignOrderHandler>()
            .add::<SendOrderHandler>()
            .add::<RecallOrderHandler>()
            .add::<CancelOrderHandler>()
            .add::<UpdateOrderHandler>()
            .add::<DeleteDraftOrderHandler>()
            .add::<ReplicateOrderHandler>()
            .add::<ReassignOrderHandler>()
            .add::<CreateEmptyTripHandler>()
            .add::<VehicleTripModalHandler>()
            .add::<VehicleGpsModalHandler>()
            .add::<TripTimelineModalHandler>()
            .add::<EditTripModalHandler>()
            .add::<DriverSwapModalHandler>()
            .add::<AssignTransportModalHandler>()
            .add::<BdscTripModalHandler>()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchBoardProps {
    pub date: String,
    pub date_label: String,
    pub today: String,
    pub status_filter: Option<String>,
    pub filters: DispatchBoardFilters,
    pub orders: Vec<DispatchOrderRow>,
    pub plans: Vec<DispatchPlanRow>,
    pub vehicles: Vec<VehicleBoardRow>,
    pub vehicle_groups: Vec<VehicleCardGroup>,
    pub station_groups: Vec<StationGroup>,
    pub rented_vehicles: Vec<VehicleBoardRow>,
    pub shift_summary: ShiftSummary,
    pub tab_counts: BoardTabCounts,
    pub gps_stale_minutes: i64,
    pub action_required: ActionRequired,
    pub options: BoardOptions,
    pub handlers: BoardHandlers,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchBoardFilters {
    pub area_id: Option<u64>,
    pub vehicle_status: Option<String>,
    pub vehicle_type: Option<String>,
    pub ownership: Option<String>,
    pub order_type: Option<String>,
    pub customer_id: Option<u64>,
    pub shift: Option<String>,
    pub search: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleBoardRow {
    pub id: u64,
    pub plate_number: String,
    pub vehicle_type: String,
    pub vehicle_type_label: String,
    pub ownership: String,
    pub ownership_label: String,
    pub availability: String,
    pub availability_label: String,
    pub status: String,
    pub status_label: String,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub trip_id: Option<u64>,
    pub trip_code: Option<String>,
    pub trip_status: Option<String>,
    pub trip_status_label: Option<String>,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
    pub area_id: Option<u64>,
    pub area_name: Option<String>,
    pub gps_lat: Option<f64>,
    pub gps_lng: Option<f64>,
    pub gps_speed: Option<f64>,
    pub gps_recorded_at: Option<String>,
    pub is_gps_stale: bool,
    pub load_capacity: Option<Decimal>,
    pub door_count: Option<i16>,
    pub station_code: Option<String>,
    pub station_label: Option<String>,
    pub driver_station: Option<String>,
    pub on_duty: bool,
    pub board_status: String,
    pub board_status_label: String,
    pub total_minutes: Option<i64>,
    pub total_time_label: Option<String>,
    pub waiting_minutes: Option<i64>,
    pub waiting_label: Option<String>,
    pub waiting_alert: bool,
    pub elapsed_minutes: Option<i64>,
    pub driver_wait_minutes: Option<i64>,
    pub driver_wait_label: Option<String>,
    pub row_key: String,
    pub note: Option<String>,
    pub planned_loading_at: Option<Timestamp>,
    pub is_completed: bool,
    pub pickup_name: Option<String>,
    pub delivery_name: Option<String>,
    pub customer_name: Option<String>,
    pub order_type: Option<String>,
    pub order_type_label: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StationGroup {
    pub key: String,
    pub label: String,
    pub station_code: Option<String>,
    pub vehicles: Vec<VehicleBoardRow>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftSummary {
    pub total_shifts: usize,
    pub active_shifts: usize,
    pub rows: Vec<ShiftRow>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftRow {
    pub id: u64,
    pub driver_id: u64,
    pub driver_name: String,
    pub station: Option<String>,
    pub shift_type: String,
    pub shift_type_label: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub work_date: String,
    pub vehicle_plate: Option<String>,
    pub trip_count: usize,
    pub is_active: bool,
    pub driver_wait_minutes: Option<i64>,
    pub driver_wait_label: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardTabCounts {
    pub control: usize,
    pub rented: usize,
    pub shifts: usize,
    pub plan: usize,
    pub maintenance: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchPlanRow {
    pub id: u64,
    pub kind: String,
    pub kind_label: String,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
    pub order_type: Option<String>,
    pub order_type_label: Option<String>,
    pub status: String,
    pub status_label: String,
    pub area_id: Option<u64>,
    pub area_name: Option<String>,
    pub customer_id: Option<u64>,
    pub customer_name: Option<String>,
    pub cargo_name: Option<String>,
    pub cargo_type: Option<String>,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub planned_loading_at: Option<Timestamp>,
    pub trip_id: Option<u64>,
    pub trip_code: Option<String>,
    pub vehicle_id: Option<u64>,
    pub vehicle_plate: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub maintenance_types: Vec<String>,
    pub note: Option<String>,
}

/// Dữ liệu hiển thị trong modal GPS của một phương tiện trên bảng Kiểm soát.
#[derive(Clone, Debug, Serialize)]
pub struct VehicleGpsPayload {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub speed_kmh: Option<f64>,
    pub recorded_at: Option<String>,
    pub is_stale: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchOrderRow {
    pub id: u64,
    pub order_code: String,
    pub status: String,
    pub status_label: String,
    pub order_type: String,
    pub order_type_label: String,
    pub area_id: u64,
    pub area_name: Option<String>,
    pub customer_id: u64,
    pub customer_name: Option<String>,
    pub cargo_name: Option<String>,
    pub cargo_type: String,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub planned_loading_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub pickups: Vec<StopSummary>,
    pub deliveries: Vec<StopSummary>,
    pub trip_id: Option<u64>,
    pub trip_code: Option<String>,
    pub trip_status: Option<String>,
    pub trip_status_label: Option<String>,
    pub vehicle_id: Option<u64>,
    pub vehicle_plate: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub sent: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopSummary {
    pub location_id: Option<u64>,
    pub location_name: Option<String>,
    pub address: Option<String>,
    pub sequence: i16,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleCardGroup {
    pub key: String,
    pub label: String,
    pub vehicles: Vec<VehicleCard>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleCard {
    pub id: u64,
    pub plate_number: String,
    pub availability: String,
    pub availability_label: String,
    pub ownership: String,
    pub driver_name: Option<String>,
    pub trip_id: Option<u64>,
    pub trip_code: Option<String>,
    pub trip_status: Option<String>,
    pub trip_status_label: Option<String>,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequired {
    pub handover_trips: Vec<ActionTrip>,
    pub pending_km_reports: Vec<PendingKmReport>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionTrip {
    pub id: u64,
    pub trip_code: String,
    pub status: String,
    pub status_label: String,
    pub vehicle_id: u64,
    pub vehicle_plate: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingKmReport {
    pub id: u64,
    pub trip_id: u64,
    pub trip_code: Option<String>,
    pub vehicle_plate: Option<String>,
    pub reported_km: Decimal,
    pub system_km: Option<Decimal>,
    pub note: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardOptions {
    pub areas: Vec<IdCodeName>,
    pub customers: Vec<IdCodeName>,
    pub vehicles: Vec<VehicleOption>,
    pub drivers: Vec<DriverOption>,
    pub locations: Vec<LocationOption>,
    pub order_statuses: Vec<StatusOption>,
    pub vehicle_types: Vec<StatusOption>,
    pub vehicle_statuses: Vec<StatusOption>,
    pub ownerships: Vec<StatusOption>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdCodeName {
    pub id: u64,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleOption {
    pub id: u64,
    pub plate_number: String,
    pub availability: String,
    pub ownership: String,
    pub external_driver_name: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverOption {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub vehicle_id: Option<u64>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationOption {
    pub id: u64,
    pub code: Option<String>,
    pub name: String,
    pub address: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusOption {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardHandlers {
    pub create_order: String,
    pub assign_order: String,
    pub send_order: String,
    pub recall_order: String,
    pub cancel_order: String,
    pub update_order: String,
    pub delete_draft: String,
    pub replicate_order: String,
    pub reassign_order: String,
    pub create_empty_trip: String,
    pub vehicle_trip_modal: String,
    pub vehicle_gps_modal: String,
    pub trip_timeline_modal: String,
    pub edit_trip_modal: String,
    pub driver_swap_modal: String,
    pub assign_transport_modal: String,
    pub bdsc_trip_modal: String,
}

fn stop_kind_order(kind: StopKind) -> u8 {
    match kind {
        StopKind::Pickup => 0,
        StopKind::Delivery => 1,
        StopKind::Start => 2,
        StopKind::End => 3,
    }
}

fn vehicle_availability_label(availability: VehicleAvailability) -> &'static str {
    match availability {
        VehicleAvailability::Available => "Sẵn sàng",
        VehicleAvailability::Off => "Nghỉ",
        VehicleAvailability::Maintenance => "Bảo dưỡng",
    }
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

fn order_type_label(order_type: OrderType) -> &'static str {
    match order_type {
        OrderType::Hhhk => "HHHK",
        OrderType::External => "Hàng ngoài",
    }
}

async fn build_props(_user: &User, query: DispatchBoardQuery) -> Result<DispatchBoardProps> {
    let today = vietnam_date(laravel::now().timestamp());
    let date = query.date.unwrap_or(today);
    let date_label = if query.date.is_none() {
        "Hôm nay".to_owned()
    } else {
        date.to_string()
    };

    let from = vietnam_timestamp(date, 0);
    let to = date
        .tomorrow()
        .map_or(Timestamp::MAX, |next| vietnam_timestamp(next, 0));

    let mut order_query = Order::query()
        .with((Order::trip, Order::stops, Order::customer, Order::area))
        .filter(Order::planned_loading_at.ge(from) & Order::planned_loading_at.lt(to));
    if let Some(status) = query.status.as_deref().and_then(OrderStatus::parse_key) {
        order_query = Order::apply_status_filter(order_query, status);
    }
    let orders = order_query
        .order_by(Order::planned_loading_at.asc())
        .order_by(Order::id.asc())
        .get()
        .await?;

    let areas_rows = crate::models::Area::query()
        .order_by(crate::models::Area::sort_order.asc())
        .order_by(crate::models::Area::id.asc())
        .get()
        .await?;
    let areas_by_id: HashMap<u64, crate::models::Area> =
        areas_rows.iter().map(|area| (area.id, area.clone())).collect();

    let vehicles = Vehicle::query()
        .order_by(Vehicle::plate_number.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;
    let vehicles_by_id: HashMap<u64, &Vehicle> = vehicles.iter().map(|vehicle| (vehicle.id, vehicle)).collect();

    let drivers = Driver::query().with(Driver::user).get().await?;
    let drivers_by_id: HashMap<u64, &Driver> = drivers.iter().map(|driver| (driver.id, driver)).collect();

    let open_trips = Trip::query()
        .filter(Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]))
        .order_by(Trip::id.asc())
        .get()
        .await?;
    let mut open_trip_by_vehicle: HashMap<u64, Trip> = HashMap::new();
    for trip in &open_trips {
        open_trip_by_vehicle.insert(trip.vehicle_id, trip.clone());
    }
    let open_order_ids: Vec<u64> = open_trip_by_vehicle.values().filter_map(|trip| trip.order_id).collect();
    let open_orders = if open_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .with((Order::stops, Order::customer))
            .filter(Order::id.is_in(open_order_ids))
            .get()
            .await?
    };
    let open_orders_by_id: HashMap<u64, Order> = open_orders.into_iter().map(|order| (order.id, order)).collect();
    let order_codes: HashMap<u64, String> = open_orders_by_id
        .iter()
        .map(|(id, order)| (*id, order.order_code.clone()))
        .collect();

    let vehicle_ids: Vec<u64> = vehicles.iter().map(|vehicle| vehicle.id).collect();
    let positions_by_vehicle: HashMap<u64, VehiclePosition> = if vehicle_ids.is_empty() {
        HashMap::new()
    } else {
        VehiclePosition::query()
            .filter(VehiclePosition::vehicle_id.is_in(&vehicle_ids))
            .get()
            .await?
            .into_iter()
            .map(|position| (position.vehicle_id, position))
            .collect()
    };
    let pending_trips = if vehicle_ids.is_empty() {
        Vec::new()
    } else {
        Trip::query()
            .filter(Trip::vehicle_id.is_in(&vehicle_ids) & Trip::status.eq(TripStatus::Pending))
            .order_by(Trip::id.asc())
            .get()
            .await?
    };
    let pending_order_ids: Vec<u64> = pending_trips
        .iter()
        .filter_map(|trip| trip.order_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .filter(|order_id| !open_orders_by_id.contains_key(order_id))
        .collect();
    let pending_orders = if pending_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .with((Order::stops, Order::customer))
            .filter(Order::id.is_in(pending_order_ids))
            .get()
            .await?
    };
    let pending_orders_by_id: HashMap<u64, Order> = pending_orders.into_iter().map(|order| (order.id, order)).collect();
    let mut pending_trip_by_vehicle: HashMap<u64, Trip> = HashMap::new();
    for trip in &pending_trips {
        pending_trip_by_vehicle
            .entry(trip.vehicle_id)
            .or_insert_with(|| trip.clone());
    }

    let rent_vehicle_ids: Vec<u64> = vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.ownership == VehicleOwnership::Rent && vehicle.is_active && vehicle.deleted_at.is_none()
        })
        .map(|vehicle| vehicle.id)
        .collect();
    let rent_trips = if rent_vehicle_ids.is_empty() {
        Vec::new()
    } else {
        Trip::query()
            .filter(Trip::vehicle_id.is_in(&rent_vehicle_ids) & Trip::status.ne(TripStatus::Cancelled))
            .order_by(Trip::id.asc())
            .get()
            .await?
    };
    let rent_order_ids: Vec<u64> = rent_trips
        .iter()
        .filter_map(|trip| trip.order_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .filter(|order_id| !open_orders_by_id.contains_key(order_id) && !pending_orders_by_id.contains_key(order_id))
        .collect();
    let rent_orders = if rent_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .with((Order::stops, Order::customer))
            .filter(Order::id.is_in(rent_order_ids))
            .get()
            .await?
    };
    let mut all_rent_orders: HashMap<u64, Order> = rent_orders.into_iter().map(|order| (order.id, order)).collect();
    for trip in &rent_trips {
        if let Some(order_id) = trip.order_id
            && let std::collections::hash_map::Entry::Vacant(entry) = all_rent_orders.entry(order_id)
            && let Some(order) = open_orders_by_id
                .get(&order_id)
                .or_else(|| pending_orders_by_id.get(&order_id))
        {
            entry.insert(order.clone());
        }
    }
    let mut rent_trips_by_vehicle: HashMap<u64, Vec<Trip>> = HashMap::new();
    for trip in &rent_trips {
        rent_trips_by_vehicle
            .entry(trip.vehicle_id)
            .or_default()
            .push(trip.clone());
    }

    let stop_location_ids: Vec<u64> = orders
        .iter()
        .chain(open_orders_by_id.values())
        .chain(pending_orders_by_id.values())
        .chain(all_rent_orders.values())
        .flat_map(|order| order.stops.iter())
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let locations = if stop_location_ids.is_empty() {
        Vec::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(stop_location_ids))
            .get()
            .await?
    };
    let locations_by_id: HashMap<u64, Location> =
        locations.into_iter().map(|location| (location.id, location)).collect();
    let order_rows = orders
        .iter()
        .map(|order| build_order_row(order, &vehicles_by_id, &drivers_by_id, &locations_by_id))
        .collect::<Vec<_>>();

    let active_trip_ids: Vec<u64> = open_trips.iter().map(|trip| trip.id).collect();
    let mut checkpoints_by_trip: HashMap<u64, Vec<TripCheckpoint>> = HashMap::new();
    if !active_trip_ids.is_empty() {
        for checkpoint in TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.is_in(&active_trip_ids))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .get()
            .await?
        {
            checkpoints_by_trip
                .entry(checkpoint.trip_id)
                .or_default()
                .push(checkpoint);
        }
    }

    let shifts = DriverShift::query()
        .filter(DriverShift::work_date.eq(date) | DriverShift::ended_at.is_null())
        .order_by(DriverShift::started_at.desc())
        .order_by(DriverShift::id.desc())
        .get()
        .await?;
    let active_driver_ids: HashSet<u64> = shifts
        .iter()
        .filter(|shift| shift.ended_at.is_none())
        .map(|shift| shift.driver_id)
        .collect();
    let shift_driver_ids: Vec<u64> = shifts
        .iter()
        .map(|shift| shift.driver_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let day_trips = if shift_driver_ids.is_empty() {
        Vec::new()
    } else {
        Trip::query()
            .filter(Trip::driver_id.is_in(&shift_driver_ids) & Trip::started_at.ge(from) & Trip::started_at.lt(to))
            .get()
            .await?
    };
    let mut trip_count_by_driver: HashMap<u64, usize> = HashMap::new();
    for trip in &day_trips {
        if let Some(driver_id) = trip.driver_id {
            *trip_count_by_driver.entry(driver_id).or_insert(0) += 1;
        }
    }
    let now_ts = laravel::now().timestamp().as_second();
    let shift_ids: Vec<u64> = shifts.iter().map(|shift| shift.id).collect();
    let shift_vehicles = if shift_ids.is_empty() {
        Vec::new()
    } else {
        ShiftVehicle::query()
            .filter(ShiftVehicle::shift_id.is_in(&shift_ids))
            .order_by(ShiftVehicle::started_at.asc())
            .order_by(ShiftVehicle::id.asc())
            .get()
            .await?
    };
    let mut latest_shift_vehicle_by_shift: HashMap<u64, &ShiftVehicle> = HashMap::new();
    let mut open_shift_vehicle_by_shift: HashMap<u64, &ShiftVehicle> = HashMap::new();
    for shift_vehicle in &shift_vehicles {
        let replace_latest = latest_shift_vehicle_by_shift
            .get(&shift_vehicle.shift_id)
            .is_none_or(|current| (shift_vehicle.started_at, shift_vehicle.id) > (current.started_at, current.id));
        if replace_latest {
            latest_shift_vehicle_by_shift.insert(shift_vehicle.shift_id, shift_vehicle);
        }
        if shift_vehicle.ended_at.is_none() {
            let replace_open = open_shift_vehicle_by_shift
                .get(&shift_vehicle.shift_id)
                .is_none_or(|current| (shift_vehicle.started_at, shift_vehicle.id) > (current.started_at, current.id));
            if replace_open {
                open_shift_vehicle_by_shift.insert(shift_vehicle.shift_id, shift_vehicle);
            }
        }
    }
    let mut shift_holder_by_vehicle: HashMap<u64, (u64, Timestamp)> = HashMap::new();
    for shift in shifts.iter().filter(|shift| shift.ended_at.is_none()) {
        let active_vehicle = open_shift_vehicle_by_shift.get(&shift.id).map(|row| row.vehicle_id);
        let vehicle_id = active_vehicle.or_else(|| {
            if latest_shift_vehicle_by_shift.contains_key(&shift.id) {
                None
            } else {
                drivers_by_id.get(&shift.driver_id).and_then(|driver| driver.vehicle_id)
            }
        });
        let Some(vehicle_id) = vehicle_id else {
            continue;
        };
        let activity = open_shift_vehicle_by_shift
            .get(&shift.id)
            .map_or(shift.started_at, |row| row.started_at);
        let replace = shift_holder_by_vehicle
            .get(&vehicle_id)
            .is_none_or(|&(_, current)| activity > current);
        if replace {
            shift_holder_by_vehicle.insert(vehicle_id, (shift.driver_id, activity));
        }
    }
    let mut driver_candidates: HashMap<u64, (u64, u8, i64)> = HashMap::new();
    for vehicle in &vehicles {
        if !vehicle.is_active || vehicle.deleted_at.is_some() {
            continue;
        }
        if let Some(trip) = open_trip_by_vehicle.get(&vehicle.id)
            && let Some(driver_id) = trip.driver_id
        {
            let activity = trip.started_at.unwrap_or(trip.created_at).as_second();
            driver_candidates.insert(vehicle.id, (driver_id, 2, activity));
            continue;
        }
        if let Some(trip) = pending_trip_by_vehicle.get(&vehicle.id)
            && let Some(driver_id) = trip.driver_id
        {
            let activity = trip.planned_at.unwrap_or(trip.created_at).as_second();
            driver_candidates.insert(vehicle.id, (driver_id, 1, activity));
            continue;
        }
        if let Some(&(driver_id, activity)) = shift_holder_by_vehicle.get(&vehicle.id) {
            driver_candidates.insert(vehicle.id, (driver_id, 0, activity.as_second()));
        }
    }
    let mut winner_for_driver: HashMap<u64, (u64, u8, i64)> = HashMap::new();
    for (vehicle_id, &(driver_id, rank, activity)) in &driver_candidates {
        let replace = winner_for_driver
            .get(&driver_id)
            .is_none_or(|&(best_vehicle, best_rank, best_activity)| {
                (rank, activity, u64::MAX - *vehicle_id) > (best_rank, best_activity, u64::MAX - best_vehicle)
            });
        if replace {
            winner_for_driver.insert(driver_id, (*vehicle_id, rank, activity));
        }
    }
    let resolved_driver_by_vehicle: HashMap<u64, u64> = winner_for_driver
        .into_iter()
        .map(|(driver_id, (vehicle_id, _, _))| (vehicle_id, driver_id))
        .collect();
    let driver_name_by_vehicle: HashMap<u64, String> = resolved_driver_by_vehicle
        .iter()
        .filter_map(|(&vehicle_id, &driver_id)| {
            drivers_by_id
                .get(&driver_id)
                .map(|driver| (vehicle_id, driver.user.name.clone()))
        })
        .collect();

    let all_driver_ids: Vec<u64> = drivers.iter().map(|driver| driver.id).collect();
    let mut latest_press_by_driver: HashMap<u64, Timestamp> = HashMap::new();
    if !all_driver_ids.is_empty() {
        for checkpoint in TripCheckpoint::query()
            .filter(
                TripCheckpoint::driver_id.is_in(&all_driver_ids)
                    & TripCheckpoint::checkpoint_type.ne(CheckpointType::End),
            )
            .get()
            .await?
        {
            if let Some(driver_id) = checkpoint.driver_id {
                let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
                let replace = latest_press_by_driver
                    .get(&driver_id)
                    .is_none_or(|current| at > *current);
                if replace {
                    latest_press_by_driver.insert(driver_id, at);
                }
            }
        }
    }
    let driver_wait_minutes = |driver_id: u64, shift_start: Option<Timestamp>| -> Option<i64> {
        let latest = latest_press_by_driver.get(&driver_id).copied();
        let anchor = match (shift_start, latest) {
            (Some(shift_start), Some(latest)) => Some(shift_start.max(latest)),
            (Some(shift_start), None) => Some(shift_start),
            (None, Some(latest)) => Some(latest),
            (None, None) => None,
        }?;
        Some(((now_ts - anchor.as_second()) / 60).max(0))
    };

    let shift_rows: Vec<ShiftRow> = shifts
        .iter()
        .map(|shift| {
            let driver = drivers_by_id.get(&shift.driver_id).copied();
            let driver_name = driver
                .map(|driver| driver.user.name.clone())
                .unwrap_or_else(|| format!("Lái xe #{}", shift.driver_id));
            let station = driver
                .and_then(|driver| driver.station.clone())
                .filter(|value| !value.trim().is_empty());
            let vehicle_plate = latest_shift_vehicle_by_shift
                .get(&shift.id)
                .and_then(|row| vehicles_by_id.get(&row.vehicle_id))
                .map(|vehicle| vehicle.plate_number.clone())
                .or_else(|| {
                    driver
                        .and_then(|driver| driver.vehicle_id)
                        .and_then(|vehicle_id| vehicles_by_id.get(&vehicle_id))
                        .map(|vehicle| vehicle.plate_number.clone())
                });
            let wait_minutes = driver_wait_minutes(shift.driver_id, Some(shift.started_at));
            ShiftRow {
                id: shift.id,
                driver_id: shift.driver_id,
                driver_name,
                station,
                shift_type: shift_type_key(shift.shift_type).to_owned(),
                shift_type_label: shift_type_label(shift.shift_type).to_owned(),
                started_at: shift.started_at.to_string(),
                ended_at: shift.ended_at.map(|ts| ts.to_string()),
                work_date: shift.work_date.to_string(),
                vehicle_plate,
                trip_count: trip_count_by_driver.get(&shift.driver_id).copied().unwrap_or(0),
                is_active: shift.ended_at.is_none(),
                driver_wait_minutes: wait_minutes,
                driver_wait_label: wait_minutes.map(format_duration_minutes),
            }
        })
        .collect();
    let shift_summary = ShiftSummary {
        total_shifts: shift_rows.len(),
        active_shifts: shift_rows.iter().filter(|row| row.is_active).count(),
        rows: shift_rows,
    };

    let search_lower = query.search.as_deref().map(str::trim).unwrap_or("").to_lowercase();
    let vehicle_type_filter = query
        .vehicle_type
        .as_deref()
        .map(parse_vehicle_type_filter)
        .filter(|value| value != "all");
    let ownership_filter = query
        .ownership
        .as_deref()
        .map(parse_ownership_filter)
        .filter(|value| value != "all");
    let vehicle_status_filter = query
        .vehicle_status
        .as_deref()
        .map(parse_vehicle_status_filter)
        .filter(|value| value != "all");
    let order_type_filter = query
        .order_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("all"))
        .map(|value| match value.to_lowercase().as_str() {
            "hhhk" | "hàng không" | "hang khong" => "HHHK".to_owned(),
            "external" | "hàng ngoài" | "hang ngoai" => "external".to_owned(),
            other => other.to_owned(),
        });
    let shift_filter = query
        .shift
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("all"))
        .map(|value| match value.to_lowercase().as_str() {
            "on" | "active" | "duty" | "truc" => "on".to_owned(),
            "off" | "inactive" | "none" => "off".to_owned(),
            other => other.to_owned(),
        });
    let mut running = Vec::new();
    let mut idle = Vec::new();
    let mut maintenance = Vec::new();
    let mut vehicle_rows = Vec::new();
    let mut rented_vehicles = Vec::new();
    let mut station_map: HashMap<String, StationGroup> = HashMap::new();
    for vehicle in &vehicles {
        if !vehicle.is_active || vehicle.deleted_at.is_some() {
            continue;
        }
        let is_rent = vehicle.ownership == VehicleOwnership::Rent;
        let open_trip = open_trip_by_vehicle.get(&vehicle.id);
        let pending_trip = pending_trip_by_vehicle.get(&vehicle.id);
        let resolved_driver_id = resolved_driver_by_vehicle.get(&vehicle.id).copied();
        let company_display_trip = open_trip.or(pending_trip);
        let row_trips: Vec<Option<Trip>> = if is_rent {
            match rent_trips_by_vehicle.get(&vehicle.id) {
                Some(trips) if !trips.is_empty() => trips.iter().cloned().map(Some).collect(),
                _ => vec![None],
            }
        } else {
            vec![company_display_trip.cloned()]
        };
        let mut matched_any = false;

        for display_trip_owned in row_trips {
            let display_trip = display_trip_owned.as_ref();
            let row_trip_status = display_trip.map(|trip| trip.status);
            let open_for_row = if is_rent {
                display_trip.filter(|trip| {
                    matches!(
                        trip.status,
                        TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered
                    )
                })
            } else {
                open_trip
            };
            let pending_for_row = if is_rent {
                display_trip.filter(|trip| trip.status == TripStatus::Pending)
            } else {
                pending_trip
            };
            let display_order_id = display_trip.and_then(|trip| trip.order_id);
            let display_order = display_order_id.and_then(|order_id| {
                all_rent_orders
                    .get(&order_id)
                    .or_else(|| open_orders_by_id.get(&order_id))
                    .or_else(|| pending_orders_by_id.get(&order_id))
            });
            let status_key = if open_for_row.is_some() {
                "running"
            } else {
                availability_key(vehicle.availability)
            };
            let status_label = if open_for_row.is_some() {
                "Đang chạy"
            } else {
                vehicle_availability_label(vehicle.availability)
            };
            let area_id = display_order.map(|order| order.area_id);
            let display_driver_id = if is_rent {
                display_trip.and_then(|trip| trip.driver_id)
            } else {
                resolved_driver_id
            };
            let display_driver = display_driver_id.and_then(|driver_id| drivers_by_id.get(&driver_id).copied());
            let driver_name = if is_rent {
                display_trip.and_then(|trip| driver_name_for_trip(trip, &drivers_by_id))
            } else if let Some(driver_id) = display_driver_id {
                drivers_by_id.get(&driver_id).map(|driver| driver.user.name.clone())
            } else {
                display_trip.and_then(|trip| trip.external_driver_name.clone())
            };
            let driver_station = display_driver
                .and_then(|driver| driver.station.clone())
                .filter(|value| !value.trim().is_empty());
            let on_duty = display_driver_id.is_some_and(|driver_id| active_driver_ids.contains(&driver_id));
            let trip_checkpoints = open_for_row
                .or(display_trip)
                .and_then(|trip| checkpoints_by_trip.get(&trip.id))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let (board_status, board_status_label) = compute_board_status(
                open_for_row,
                pending_for_row,
                row_trip_status,
                trip_checkpoints,
                vehicle.availability,
                on_duty,
            );
            let elapsed_minutes = if is_rent {
                None
            } else if open_for_row.is_some_and(|trip| {
                trip.kind == TripKind::Cargo
                    && !matches!(
                        trip.status,
                        TripStatus::Delivered | TripStatus::Completed | TripStatus::Cancelled
                    )
            }) {
                trip_checkpoints
                    .iter()
                    .find(|checkpoint| checkpoint.checkpoint_type == CheckpointType::ArrivedPickup)
                    .map(|checkpoint| {
                        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
                        ((now_ts - at.as_second()) / 60).max(0)
                    })
            } else {
                None
            };
            let waiting_minutes =
                if row_trip_status == Some(TripStatus::Completed) || row_trip_status == Some(TripStatus::Cancelled) {
                    None
                } else {
                    open_for_row
                        .or(display_trip.filter(|trip| trip.status == TripStatus::Pending))
                        .map(|trip| {
                            let latest = trip_checkpoints
                                .last()
                                .map(|checkpoint| checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at))
                                .or(trip.started_at)
                                .unwrap_or(trip.created_at);
                            ((now_ts - latest.as_second()) / 60).max(0)
                        })
                };
            let waiting_alert = waiting_minutes.is_some_and(|minutes| minutes > 60);
            let driver_wait = display_driver_id.and_then(|driver_id| {
                let open_shift_start = shifts
                    .iter()
                    .find(|shift| shift.ended_at.is_none() && shift.driver_id == driver_id)
                    .map(|shift| shift.started_at);
                driver_wait_minutes(driver_id, open_shift_start)
            });
            let pickup_name = display_order.and_then(|order| {
                let mut stops = order
                    .stops
                    .iter()
                    .filter(|stop| stop.kind == StopKind::Pickup)
                    .collect::<Vec<_>>();
                stops.sort_by_key(|stop| (stop.sequence, stop.id));
                stops.first().and_then(|stop| stop_place_name(stop, &locations_by_id))
            });
            let delivery_name = display_order.and_then(|order| {
                let mut stops = order
                    .stops
                    .iter()
                    .filter(|stop| stop.kind == StopKind::Delivery)
                    .collect::<Vec<_>>();
                stops.sort_by_key(|stop| (stop.sequence, stop.id));
                let names = stops
                    .iter()
                    .filter_map(|stop| stop_place_name(stop, &locations_by_id))
                    .collect::<Vec<_>>();
                (!names.is_empty()).then(|| names.join(" → "))
            });
            let (station_key, station_code, station_label) =
                if let Some(area) = area_id.and_then(|id| areas_by_id.get(&id)) {
                    let label = if area.code.trim().is_empty() {
                        area.name.clone()
                    } else {
                        format!("{} ({})", area.name, area.code)
                    };
                    (format!("area-{}", area.id), Some(area.code.clone()), label)
                } else if let Some(station) = driver_station.as_deref() {
                    (
                        format!("station-{}", station.to_lowercase()),
                        Some(station.to_owned()),
                        station.to_owned(),
                    )
                } else {
                    ("unassigned".to_owned(), None, "Chưa phân ga".to_owned())
                };
            let show_gps = !is_rent
                && row_trip_status != Some(TripStatus::Completed)
                && row_trip_status != Some(TripStatus::Cancelled);
            let row = VehicleBoardRow {
                id: vehicle.id,
                plate_number: vehicle.plate_number.clone(),
                vehicle_type: vehicle_type_key(vehicle.vehicle_type).to_owned(),
                vehicle_type_label: vehicle_type_label(vehicle.vehicle_type).to_owned(),
                ownership: ownership_key(vehicle.ownership).to_owned(),
                ownership_label: ownership_label(vehicle.ownership).to_owned(),
                availability: availability_key(vehicle.availability).to_owned(),
                availability_label: vehicle_availability_label(vehicle.availability).to_owned(),
                status: status_key.to_owned(),
                status_label: status_label.to_owned(),
                driver_id: display_driver_id,
                driver_name,
                trip_id: display_trip.map(|trip| trip.id),
                trip_code: display_trip.map(|trip| trip.trip_code.clone()),
                trip_status: display_trip.map(|trip| trip_status_key(trip.status).to_owned()),
                trip_status_label: display_trip.map(|trip| trip_status_label(trip.status).to_owned()),
                order_id: display_order_id,
                order_code: display_order.map(|order| order.order_code.clone()),
                area_id,
                area_name: area_id.and_then(|id| areas_by_id.get(&id).map(|area| area.name.clone())),
                gps_lat: show_gps
                    .then(|| {
                        positions_by_vehicle
                            .get(&vehicle.id)
                            .and_then(|position| decimal_to_f64(&position.lat))
                    })
                    .flatten(),
                gps_lng: show_gps
                    .then(|| {
                        positions_by_vehicle
                            .get(&vehicle.id)
                            .and_then(|position| decimal_to_f64(&position.lng))
                    })
                    .flatten(),
                gps_speed: show_gps
                    .then(|| {
                        positions_by_vehicle
                            .get(&vehicle.id)
                            .and_then(|position| position.speed.as_ref())
                            .and_then(decimal_to_f64)
                    })
                    .flatten(),
                gps_recorded_at: if show_gps {
                    positions_by_vehicle
                        .get(&vehicle.id)
                        .map(|position| position.recorded_at.to_string())
                } else {
                    None
                },
                is_gps_stale: show_gps
                    && positions_by_vehicle
                        .get(&vehicle.id)
                        .is_some_and(|position| now_ts - position.recorded_at.as_second() > GPS_STALE_MINUTES * 60),
                load_capacity: vehicle.load_capacity.clone(),
                door_count: vehicle.door_count,
                station_code: station_code.clone(),
                station_label: Some(station_label.clone()),
                driver_station,
                on_duty,
                board_status: board_status.to_owned(),
                board_status_label: board_status_label.to_owned(),
                total_minutes: elapsed_minutes,
                total_time_label: elapsed_minutes.map(format_duration_minutes),
                waiting_minutes,
                waiting_label: waiting_minutes.map(format_duration_minutes),
                waiting_alert,
                elapsed_minutes,
                driver_wait_minutes: driver_wait,
                driver_wait_label: driver_wait.map(format_duration_minutes),
                row_key: if is_rent {
                    display_trip
                        .map(|trip| format!("trip-{}", trip.id))
                        .unwrap_or_else(|| format!("vehicle-{}", vehicle.id))
                } else {
                    format!("vehicle-{}", vehicle.id)
                },
                note: display_trip.and_then(|trip| trip.note.clone()),
                planned_loading_at: display_order
                    .and_then(|order| order.planned_loading_at)
                    .or_else(|| display_trip.and_then(|trip| trip.planned_at)),
                is_completed: row_trip_status == Some(TripStatus::Completed),
                pickup_name,
                delivery_name,
                customer_name: display_order
                    .map(|order| crate::admin::resources::helpers::customer_code_label(&order.customer)),
                order_type: display_order.map(|order| order_type_key(order.order_type).to_owned()),
                order_type_label: display_order.map(|order| order_type_label(order.order_type).to_owned()),
            };

            let matches = (query.area_id.is_none() || query.area_id == row.area_id)
                && vehicle_type_filter
                    .as_deref()
                    .is_none_or(|value| value == row.vehicle_type)
                && vehicle_status_filter.as_deref().is_none_or(|filter| match filter {
                    "available" => row.status == "available",
                    "running" => row.status == "running",
                    other => row.availability == other,
                })
                && order_type_filter
                    .as_deref()
                    .is_none_or(|value| row.order_type.as_deref() == Some(value))
                && query
                    .customer_id
                    .is_none_or(|customer_id| display_order.is_some_and(|order| order.customer_id == customer_id))
                && shift_filter.as_deref().is_none_or(|value| match value {
                    "on" => row.on_duty,
                    "off" => !row.on_duty,
                    _ => true,
                })
                && (search_lower.is_empty()
                    || [
                        row.plate_number.clone(),
                        row.driver_name.clone().unwrap_or_default(),
                        row.trip_code.clone().unwrap_or_default(),
                        row.order_code.clone().unwrap_or_default(),
                        row.customer_name.clone().unwrap_or_default(),
                        display_order
                            .map(|order| order.customer.name.clone())
                            .unwrap_or_default(),
                        row.pickup_name.clone().unwrap_or_default(),
                        row.delivery_name.clone().unwrap_or_default(),
                        row.station_label.clone().unwrap_or_default(),
                    ]
                    .iter()
                    .any(|value| value.to_lowercase().contains(&search_lower)));
            if !matches {
                continue;
            }
            matched_any = true;

            if vehicle.ownership == VehicleOwnership::Company {
                let entry = station_map.entry(station_key.clone()).or_insert_with(|| StationGroup {
                    key: station_key.clone(),
                    label: station_label.clone(),
                    station_code: station_code.clone(),
                    vehicles: Vec::new(),
                });
                entry.vehicles.push(row.clone());
            } else if ownership_filter.as_deref().is_none_or(|value| value == row.ownership) {
                rented_vehicles.push(row.clone());
            }

            if ownership_filter.as_deref().is_some_and(|value| value != row.ownership) {
                continue;
            }
            vehicle_rows.push(row);
        }

        if !matched_any
            || ownership_filter
                .as_deref()
                .is_some_and(|value| value != ownership_key(vehicle.ownership))
        {
            continue;
        }
        let card = build_vehicle_card(
            vehicle,
            open_trip,
            &drivers_by_id,
            &order_codes,
            &driver_name_by_vehicle,
        );
        if open_trip.is_some() {
            running.push(card);
        } else if vehicle.availability != VehicleAvailability::Available {
            maintenance.push(card);
        } else {
            idle.push(card);
        }
    }
    rented_vehicles.sort_by(|left, right| {
        left.station_label
            .cmp(&right.station_label)
            .then_with(|| left.is_completed.cmp(&right.is_completed))
            .then_with(|| match (left.planned_loading_at, right.planned_loading_at) {
                (Some(lhs), Some(rhs)) => lhs.cmp(&rhs),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then_with(|| left.plate_number.cmp(&right.plate_number))
            .then_with(|| left.row_key.cmp(&right.row_key))
    });
    let mut station_groups: Vec<StationGroup> = station_map.into_values().collect();
    station_groups.sort_by(|left, right| left.label.cmp(&right.label).then_with(|| left.key.cmp(&right.key)));
    for group in &mut station_groups {
        group
            .vehicles
            .sort_by(|left, right| left.plate_number.cmp(&right.plate_number));
    }
    let vehicle_groups = vec![
        VehicleCardGroup {
            key: "running".to_owned(),
            label: "Đang chạy".to_owned(),
            vehicles: running,
        },
        VehicleCardGroup {
            key: "idle".to_owned(),
            label: "Đang rảnh".to_owned(),
            vehicles: idle,
        },
        VehicleCardGroup {
            key: "maintenance".to_owned(),
            label: "Bảo dưỡng / nghỉ".to_owned(),
            vehicles: maintenance,
        },
    ];

    let plans = build_plan_rows(&vehicles_by_id, &drivers_by_id, &areas_by_id).await?;

    let handover_trips = Trip::query()
        .filter(Trip::status.eq(TripStatus::Handover))
        .order_by(Trip::id.asc())
        .get()
        .await?;
    let handover_order_ids: Vec<u64> = handover_trips.iter().filter_map(|trip| trip.order_id).collect();
    let handover_orders = if handover_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query().filter(Order::id.is_in(handover_order_ids)).get().await?
    };
    let handover_order_codes: HashMap<u64, String> = handover_orders
        .into_iter()
        .map(|order| (order.id, order.order_code))
        .collect();
    let handover_rows = handover_trips
        .into_iter()
        .map(|trip| ActionTrip {
            id: trip.id,
            trip_code: trip.trip_code.clone(),
            status: trip_status_key(trip.status).to_owned(),
            status_label: trip_status_label(trip.status).to_owned(),
            vehicle_id: trip.vehicle_id,
            vehicle_plate: vehicles_by_id
                .get(&trip.vehicle_id)
                .map(|vehicle| vehicle.plate_number.clone()),
            driver_id: trip.driver_id,
            driver_name: driver_name_for_trip(&trip, &drivers_by_id),
            order_id: trip.order_id,
            order_code: trip
                .order_id
                .and_then(|order_id| handover_order_codes.get(&order_id).cloned()),
        })
        .collect::<Vec<_>>();

    let km_reports = TripKmReport::query()
        .filter(TripKmReport::status.eq(KmReportStatus::Pending))
        .order_by(TripKmReport::id.asc())
        .get()
        .await?;
    let report_trip_ids: Vec<u64> = km_reports
        .iter()
        .map(|report| report.trip_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let report_trips = if report_trip_ids.is_empty() {
        Vec::new()
    } else {
        Trip::query().filter(Trip::id.is_in(report_trip_ids)).get().await?
    };
    let report_trips_by_id: HashMap<u64, Trip> = report_trips.into_iter().map(|trip| (trip.id, trip)).collect();
    let pending_km_reports = km_reports
        .into_iter()
        .map(|report| {
            let trip = report_trips_by_id.get(&report.trip_id);
            PendingKmReport {
                id: report.id,
                trip_id: report.trip_id,
                trip_code: trip.map(|trip| trip.trip_code.clone()),
                vehicle_plate: trip
                    .and_then(|trip| vehicles_by_id.get(&trip.vehicle_id))
                    .map(|vehicle| vehicle.plate_number.clone()),
                reported_km: report.reported_km,
                system_km: report.system_km,
                note: report.note,
                created_at: report.created_at,
            }
        })
        .collect::<Vec<_>>();

    let areas = areas_rows
        .into_iter()
        .filter(|area| area.is_active)
        .map(|area| IdCodeName {
            id: area.id,
            code: area.code,
            name: area.name,
        })
        .collect();
    let customers = crate::models::Customer::query()
        .filter(crate::models::Customer::deleted_at.is_null())
        .order_by(crate::models::Customer::code.asc())
        .order_by(crate::models::Customer::name.asc())
        .get()
        .await?
        .into_iter()
        .filter(|customer| customer.is_active)
        .map(|customer| IdCodeName {
            id: customer.id,
            code: customer.code,
            name: customer.name,
        })
        .collect();
    let vehicle_options = vehicles
        .iter()
        .map(|vehicle| VehicleOption {
            id: vehicle.id,
            plate_number: vehicle.plate_number.clone(),
            availability: availability_key(vehicle.availability).to_owned(),
            ownership: ownership_key(vehicle.ownership).to_owned(),
            external_driver_name: vehicle.external_driver_name.clone(),
            is_active: vehicle.is_active && vehicle.deleted_at.is_none(),
        })
        .collect();
    let driver_options = drivers
        .iter()
        .map(|driver| DriverOption {
            id: driver.id,
            user_id: driver.user_id,
            name: driver.user.name.clone(),
            vehicle_id: driver.vehicle_id,
            is_active: driver.user.is_active,
        })
        .collect();
    let location_options = Location::query()
        .order_by(Location::code.asc())
        .order_by(Location::name.asc())
        .get()
        .await?
        .into_iter()
        .filter(|location| location.is_active)
        .map(|location| LocationOption {
            id: location.id,
            code: location.code,
            name: location.name,
            address: location.address,
        })
        .collect();

    let status_options = [
        OrderStatus::Draft,
        OrderStatus::Assigned,
        OrderStatus::Sent,
        OrderStatus::InTransit,
        OrderStatus::Handover,
        OrderStatus::Completed,
        OrderStatus::Cancelled,
    ]
    .into_iter()
    .map(|status| StatusOption {
        key: status.key().to_owned(),
        label: status.label_vi().to_owned(),
    })
    .collect();

    let vehicle_type_options = [
        VehicleType::Normal,
        VehicleType::Cold,
        VehicleType::AntiVibration,
        VehicleType::Container,
        VehicleType::Flatbed,
        VehicleType::BatWing,
        VehicleType::AviationSecurity,
        VehicleType::Other,
    ]
    .into_iter()
    .map(|vehicle_type| StatusOption {
        key: vehicle_type_key(vehicle_type).to_owned(),
        label: vehicle_type_label(vehicle_type).to_owned(),
    })
    .collect();
    let vehicle_status_options = [
        ("available", "Sẵn sàng"),
        ("running", "Đang chạy"),
        ("maintenance", "Bảo dưỡng"),
        ("off", "Nghỉ"),
    ]
    .into_iter()
    .map(|(key, label)| StatusOption {
        key: key.to_owned(),
        label: label.to_owned(),
    })
    .collect();
    let ownership_options = [("company", "Công ty"), ("rent", "Thuê ngoài")]
        .into_iter()
        .map(|(key, label)| StatusOption {
            key: key.to_owned(),
            label: label.to_owned(),
        })
        .collect();

    let handlers = BoardHandlers {
        create_order: CreateOrderHandler::url()?,
        assign_order: AssignOrderHandler::url()?,
        send_order: SendOrderHandler::url()?,
        recall_order: RecallOrderHandler::url()?,
        cancel_order: CancelOrderHandler::url()?,
        update_order: UpdateOrderHandler::url()?,
        delete_draft: DeleteDraftOrderHandler::url()?,
        replicate_order: ReplicateOrderHandler::url()?,
        reassign_order: ReassignOrderHandler::url()?,
        create_empty_trip: CreateEmptyTripHandler::url()?,
        vehicle_trip_modal: VehicleTripModalHandler::url()?,
        vehicle_gps_modal: VehicleGpsModalHandler::url()?,
        trip_timeline_modal: TripTimelineModalHandler::url()?,
        edit_trip_modal: EditTripModalHandler::url()?,
        driver_swap_modal: DriverSwapModalHandler::url()?,
        assign_transport_modal: AssignTransportModalHandler::url()?,
        bdsc_trip_modal: BdscTripModalHandler::url()?,
    };

    let maintenance_count = plans.iter().filter(|plan| plan.kind == "bdsc_no_driver").count();
    let tab_counts = BoardTabCounts {
        control: station_groups.iter().map(|group| group.vehicles.len()).sum(),
        rented: rented_vehicles.len(),
        shifts: shift_summary.total_shifts,
        plan: order_rows.len() + plans.len(),
        maintenance: maintenance_count,
    };

    Ok(DispatchBoardProps {
        date: date.to_string(),
        date_label,
        today: today.to_string(),
        status_filter: query.status.filter(|status| OrderStatus::parse_key(status).is_some()),
        filters: DispatchBoardFilters {
            area_id: query.area_id,
            vehicle_status: vehicle_status_filter,
            vehicle_type: vehicle_type_filter,
            ownership: ownership_filter,
            order_type: order_type_filter,
            customer_id: query.customer_id,
            shift: shift_filter,
            search: search_lower,
        },
        orders: order_rows,
        plans,
        vehicles: vehicle_rows,
        vehicle_groups,
        station_groups,
        rented_vehicles,
        shift_summary,
        tab_counts,
        gps_stale_minutes: GPS_STALE_MINUTES,
        action_required: ActionRequired {
            handover_trips: handover_rows,
            pending_km_reports,
        },
        options: BoardOptions {
            areas,
            customers,
            vehicles: vehicle_options,
            drivers: driver_options,
            locations: location_options,
            order_statuses: status_options,
            vehicle_types: vehicle_type_options,
            vehicle_statuses: vehicle_status_options,
            ownerships: ownership_options,
        },
        handlers,
    })
}

fn stop_place_name(stop: &RouteStop, locations: &HashMap<u64, Location>) -> Option<String> {
    stop.location_id
        .and_then(|location_id| locations.get(&location_id))
        .map(crate::admin::resources::helpers::location_code_label)
        .or_else(|| {
            stop.address
                .clone()
                .map(|address| address.trim().to_owned())
                .filter(|v| !v.is_empty())
        })
}

fn format_duration_minutes(minutes: i64) -> String {
    if minutes <= 0 {
        return "0p".to_owned();
    }
    let hours = minutes / 60;
    let mins = minutes % 60;
    if hours > 0 {
        format!("{hours}h{mins:02}p")
    } else {
        format!("{mins}p")
    }
}

fn compute_board_status(
    open_trip: Option<&Trip>,
    pending_trip: Option<&Trip>,
    trip_status: Option<TripStatus>,
    checkpoints: &[TripCheckpoint],
    availability: VehicleAvailability,
    shift_selected: bool,
) -> (&'static str, &'static str) {
    let has = |kind: CheckpointType| checkpoints.iter().any(|checkpoint| checkpoint.checkpoint_type == kind);
    if let Some(trip) = open_trip {
        return match trip.status {
            TripStatus::Started => {
                if has(CheckpointType::ArrivedPickup) {
                    ("arrived_pickup", "Đến lấy hàng")
                } else {
                    ("started", "Đã bắt đầu")
                }
            }
            TripStatus::Delivering => {
                if has(CheckpointType::ArrivedDelivery) {
                    ("arrived_delivery", "Đến giao hàng")
                } else if has(CheckpointType::LeftPickup) {
                    ("delivering", "Đi giao hàng")
                } else if has(CheckpointType::ArrivedPickup) {
                    ("arrived_pickup", "Đến lấy hàng")
                } else {
                    ("started", "Đã bắt đầu")
                }
            }
            TripStatus::Delivered => ("delivered", "Đã giao hàng"),
            TripStatus::Handover => ("handover", "Chờ đổi lái"),
            _ => (trip_status_key(trip.status), trip_status_label(trip.status)),
        };
    }
    if pending_trip.is_some() {
        return ("planned", "Kế hoạch");
    }
    if let Some(status) = trip_status {
        match status {
            TripStatus::Completed => return ("completed", "Hoàn thành"),
            TripStatus::Cancelled => return ("cancelled", "Đã hủy"),
            TripStatus::Handover => return ("handover", "Chờ đổi lái"),
            _ => {}
        }
    }
    match availability {
        VehicleAvailability::Maintenance => ("maintenance", "Bảo dưỡng"),
        VehicleAvailability::Off => ("off", "Nghỉ"),
        VehicleAvailability::Available if shift_selected => ("ready", "Sẵn sàng"),
        VehicleAvailability::Available => ("waiting", "Chờ chạy"),
    }
}

fn shift_type_key(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "full",
        ShiftType::MorningHalf => "morning_half",
        ShiftType::NightHalf => "night_half",
    }
}

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ca",
        ShiftType::MorningHalf => "Nửa ca sáng",
        ShiftType::NightHalf => "Nửa ca đêm",
    }
}

fn build_order_row(
    order: &Order,
    vehicles: &HashMap<u64, &Vehicle>,
    drivers: &HashMap<u64, &Driver>,
    locations: &HashMap<u64, Location>,
) -> DispatchOrderRow {
    let status = order.status();
    let trip = order.trip.as_ref();
    let mut pickups = Vec::new();
    let mut deliveries = Vec::new();
    let mut stops = order.stops.iter().collect::<Vec<_>>();
    stops.sort_by_key(|stop| (stop_kind_order(stop.kind), stop.sequence, stop.id));
    for stop in stops {
        let location = stop.location_id.and_then(|id| locations.get(&id));
        let summary = StopSummary {
            location_id: stop.location_id,
            location_name: location.map(crate::admin::resources::helpers::location_code_label),
            address: stop
                .address
                .clone()
                .or_else(|| location.and_then(|location| location.address.clone())),
            sequence: stop.sequence,
        };
        if stop.kind == StopKind::Pickup {
            pickups.push(summary);
        } else if stop.kind == StopKind::Delivery {
            deliveries.push(summary);
        }
    }
    DispatchOrderRow {
        id: order.id,
        order_code: order.order_code.clone(),
        status: status.key().to_owned(),
        status_label: status.label_vi().to_owned(),
        order_type: order_type_key(order.order_type).to_owned(),
        order_type_label: order_type_label(order.order_type).to_owned(),
        area_id: order.area_id,
        area_name: Some(order.area.name.clone()),
        customer_id: order.customer_id,
        customer_name: Some(crate::admin::resources::helpers::customer_code_label(&order.customer)),
        cargo_name: order.cargo_name.clone(),
        cargo_type: match order.cargo_type {
            CargoType::Gcr => "GCR".to_owned(),
            CargoType::Dgr => "DGR".to_owned(),
        },
        total_packages: order.total_packages,
        total_weight: order.total_weight.clone(),
        chargeable_weight: order.chargeable_weight.clone(),
        planned_loading_at: order.planned_loading_at,
        notes: order.notes.clone(),
        pickups,
        deliveries,
        trip_id: trip.map(|trip| trip.id),
        trip_code: trip.map(|trip| trip.trip_code.clone()),
        trip_status: trip.map(|trip| trip_status_key(trip.status).to_owned()),
        trip_status_label: trip.map(|trip| trip_status_label(trip.status).to_owned()),
        vehicle_id: trip.map(|trip| trip.vehicle_id),
        vehicle_plate: trip.and_then(|trip| vehicles.get(&trip.vehicle_id).map(|v| v.plate_number.clone())),
        driver_id: trip.and_then(|trip| trip.driver_id),
        driver_name: trip.and_then(|trip| driver_name_for_trip(trip, drivers)),
        sent: trip.is_some_and(|trip| trip.sent_at.is_some()),
    }
}

fn build_vehicle_card(
    vehicle: &Vehicle,
    trip: Option<&Trip>,
    drivers: &HashMap<u64, &Driver>,
    order_codes: &HashMap<u64, String>,
    driver_for_vehicle: &HashMap<u64, String>,
) -> VehicleCard {
    VehicleCard {
        id: vehicle.id,
        plate_number: vehicle.plate_number.clone(),
        availability: availability_key(vehicle.availability).to_owned(),
        availability_label: vehicle_availability_label(vehicle.availability).to_owned(),
        ownership: ownership_key(vehicle.ownership).to_owned(),
        driver_name: trip
            .and_then(|trip| driver_name_for_trip(trip, drivers))
            .or_else(|| driver_for_vehicle.get(&vehicle.id).cloned()),
        trip_id: trip.map(|trip| trip.id),
        trip_code: trip.map(|trip| trip.trip_code.clone()),
        trip_status: trip.map(|trip| trip_status_key(trip.status).to_owned()),
        trip_status_label: trip.map(|trip| trip_status_label(trip.status).to_owned()),
        order_id: trip.and_then(|trip| trip.order_id),
        order_code: trip
            .and_then(|trip| trip.order_id)
            .and_then(|order_id| order_codes.get(&order_id).cloned()),
    }
}

fn driver_name_for_trip(trip: &Trip, drivers: &HashMap<u64, &Driver>) -> Option<String> {
    trip.driver_id
        .and_then(|driver_id| drivers.get(&driver_id))
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
}

async fn build_plan_rows(
    vehicles_by_id: &HashMap<u64, &Vehicle>,
    drivers_by_id: &HashMap<u64, &Driver>,
    areas_by_id: &HashMap<u64, crate::models::Area>,
) -> Result<Vec<DispatchPlanRow>> {
    let draft_orders = Order::query()
        .with((Order::trip, Order::customer, Order::area))
        .filter(Order::cancelled_at.is_null())
        .order_by(Order::planned_loading_at.asc())
        .order_by(Order::id.asc())
        .get()
        .await?;
    let pending_trips = Trip::query()
        .filter(Trip::kind.eq(TripKind::Cargo) & Trip::status.eq(TripStatus::Pending))
        .order_by(Trip::id.asc())
        .get()
        .await?;
    let bdsc_trips = Trip::query()
        .filter(Trip::kind.eq(TripKind::Maintenance) & Trip::status.eq(TripStatus::Pending) & Trip::driver_id.is_null())
        .order_by(Trip::planned_at.asc())
        .order_by(Trip::id.asc())
        .get()
        .await?;

    let mut plans = Vec::new();
    for order in draft_orders {
        if order.trip.is_some() {
            continue;
        }
        plans.push(plan_row_from_order(
            &order,
            "draft_order",
            "Chờ gán xe",
            None,
            vehicles_by_id,
            drivers_by_id,
            areas_by_id,
        ));
    }
    let pending_orders = pending_trips
        .iter()
        .filter_map(|trip| trip.order_id)
        .collect::<HashSet<_>>();
    let mut loaded_orders = if pending_orders.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .with((Order::trip, Order::customer, Order::area))
            .filter(Order::id.is_in(pending_orders))
            .get()
            .await?
    };
    loaded_orders.sort_by_key(|order| (order.planned_loading_at, order.id));
    let orders_by_id: HashMap<u64, Order> = loaded_orders.into_iter().map(|order| (order.id, order)).collect();
    for trip in pending_trips {
        let Some(order) = trip.order_id.and_then(|order_id| orders_by_id.get(&order_id)) else {
            continue;
        };
        let kind_label = if trip.sent_at.is_some() {
            "Đã gán · chờ chạy"
        } else {
            "Chờ gửi lệnh"
        };
        plans.push(plan_row_from_order(
            order,
            "waiting_send",
            kind_label,
            Some(&trip),
            vehicles_by_id,
            drivers_by_id,
            areas_by_id,
        ));
    }
    for trip in bdsc_trips {
        let maintenance_types = trip
            .maintenance_types
            .as_ref()
            .map(|json| {
                json.0
                    .iter()
                    .map(|kind| maintenance_type_key(*kind).to_owned())
                    .collect()
            })
            .unwrap_or_default();
        plans.push(DispatchPlanRow {
            id: trip.id,
            kind: "bdsc_no_driver".to_owned(),
            kind_label: "BDSC chưa gán lái".to_owned(),
            order_id: None,
            order_code: None,
            order_type: None,
            order_type_label: None,
            status: trip_status_key(trip.status).to_owned(),
            status_label: trip_status_label(trip.status).to_owned(),
            area_id: None,
            area_name: None,
            customer_id: None,
            customer_name: None,
            cargo_name: None,
            cargo_type: None,
            total_packages: None,
            total_weight: None,
            chargeable_weight: None,
            planned_loading_at: trip.planned_at,
            trip_id: Some(trip.id),
            trip_code: Some(trip.trip_code.clone()),
            vehicle_id: Some(trip.vehicle_id),
            vehicle_plate: vehicles_by_id
                .get(&trip.vehicle_id)
                .map(|vehicle| vehicle.plate_number.clone()),
            driver_id: trip.driver_id,
            driver_name: driver_name_for_trip(&trip, drivers_by_id),
            maintenance_types,
            note: trip.note.clone(),
        });
    }

    Ok(plans)
}

fn plan_row_from_order(
    order: &Order,
    kind: &str,
    kind_label: &str,
    trip: Option<&Trip>,
    vehicles_by_id: &HashMap<u64, &Vehicle>,
    drivers_by_id: &HashMap<u64, &Driver>,
    areas_by_id: &HashMap<u64, crate::models::Area>,
) -> DispatchPlanRow {
    let status = order.status();
    DispatchPlanRow {
        id: order.id,
        kind: kind.to_owned(),
        kind_label: kind_label.to_owned(),
        order_id: Some(order.id),
        order_code: Some(order.order_code.clone()),
        order_type: Some(order_type_key(order.order_type).to_owned()),
        order_type_label: Some(order_type_label(order.order_type).to_owned()),
        status: status.key().to_owned(),
        status_label: status.label_vi().to_owned(),
        area_id: Some(order.area_id),
        area_name: areas_by_id.get(&order.area_id).map(|area| area.name.clone()),
        customer_id: Some(order.customer_id),
        customer_name: Some(crate::admin::resources::helpers::customer_code_label(&order.customer)),
        cargo_name: order.cargo_name.clone(),
        cargo_type: Some(match order.cargo_type {
            CargoType::Gcr => "GCR".to_owned(),
            CargoType::Dgr => "DGR".to_owned(),
        }),
        total_packages: order.total_packages,
        total_weight: order.total_weight.clone(),
        chargeable_weight: order.chargeable_weight.clone(),
        planned_loading_at: order.planned_loading_at,
        trip_id: trip.map(|trip| trip.id),
        trip_code: trip.map(|trip| trip.trip_code.clone()),
        vehicle_id: trip.map(|trip| trip.vehicle_id),
        vehicle_plate: trip.and_then(|trip| vehicles_by_id.get(&trip.vehicle_id).map(|v| v.plate_number.clone())),
        driver_id: trip.and_then(|trip| trip.driver_id),
        driver_name: trip.and_then(|trip| driver_name_for_trip(trip, drivers_by_id)),
        maintenance_types: Vec::new(),
        note: order.notes.clone(),
    }
}

fn vehicle_type_key(vehicle_type: VehicleType) -> &'static str {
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

fn vehicle_type_label(vehicle_type: VehicleType) -> &'static str {
    match vehicle_type {
        VehicleType::Normal => "Xe thường",
        VehicleType::Cold => "Xe lạnh",
        VehicleType::AntiVibration => "Chống rung",
        VehicleType::Container => "Container",
        VehicleType::Flatbed => "Xe sàn",
        VehicleType::BatWing => "Cánh dơi",
        VehicleType::AviationSecurity => "An ninh hàng không",
        VehicleType::Other => "Khác",
    }
}

fn ownership_label(ownership: VehicleOwnership) -> &'static str {
    match ownership {
        VehicleOwnership::Company => "Công ty",
        VehicleOwnership::Rent => "Thuê ngoài",
    }
}

fn parse_vehicle_type_filter(raw: &str) -> String {
    let value = raw.trim().to_ascii_lowercase();
    match value.as_str() {
        "xe thường" | "xe_thường" => "normal".to_owned(),
        "xe lạnh" | "xe_lạnh" => "cold".to_owned(),
        "chống rung" | "chống_rung" | "anti-vibration" => "anti_vibration".to_owned(),
        "xe sàn" | "xe_sàn" => "flatbed".to_owned(),
        "cánh dơi" | "canh_doi" => "bat_wing".to_owned(),
        "an ninh hàng không" => "aviation_security".to_owned(),
        other => other.replace(' ', "_"),
    }
}

fn parse_ownership_filter(raw: &str) -> String {
    let value = raw.trim().to_ascii_lowercase();
    match value.as_str() {
        "công ty" | "cong_ty" | "company" | "xe công ty" => "company".to_owned(),
        "thuê ngoài" | "thuê" | "rent" => "rent".to_owned(),
        other => other.to_owned(),
    }
}

fn parse_vehicle_status_filter(raw: &str) -> String {
    let value = raw.trim().to_ascii_lowercase();
    match value.as_str() {
        "sẵn sàng" | "sẵn_sàng" | "ready" => "available".to_owned(),
        "đang chạy" | "đang_chạy" | "active" | "running" => "running".to_owned(),
        "bảo dưỡng" | "bao_duong" | "maintenance" => "maintenance".to_owned(),
        "nghỉ" | "off" => "off".to_owned(),
        other => other.to_owned(),
    }
}

fn maintenance_type_key(kind: MaintenanceType) -> &'static str {
    match kind {
        MaintenanceType::Maintenance => "maintenance",
        MaintenanceType::Repair => "repair",
        MaintenanceType::Inspection => "inspection",
    }
}

fn decimal_to_f64(value: &Decimal) -> Option<f64> {
    value.to_string().parse::<f64>().ok()
}

fn availability_key(availability: VehicleAvailability) -> &'static str {
    match availability {
        VehicleAvailability::Available => "available",
        VehicleAvailability::Off => "off",
        VehicleAvailability::Maintenance => "maintenance",
    }
}

fn ownership_key(ownership: VehicleOwnership) -> &'static str {
    match ownership {
        VehicleOwnership::Company => "company",
        VehicleOwnership::Rent => "rent",
    }
}

fn order_type_key(order_type: OrderType) -> &'static str {
    match order_type {
        OrderType::Hhhk => "HHHK",
        OrderType::External => "external",
    }
}

fn trip_status_key(status: TripStatus) -> &'static str {
    match status {
        TripStatus::Pending => "pending",
        TripStatus::Started => "started",
        TripStatus::Delivering => "delivering",
        TripStatus::Delivered => "delivered",
        TripStatus::Handover => "handover",
        TripStatus::Completed => "completed",
        TripStatus::Cancelled => "cancelled",
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct BoardStopInput {
    #[serde(default)]
    pub location_id: Option<u64>,
    #[serde(default)]
    pub address: Option<String>,
}

impl BoardStopInput {
    fn into_new_stop(self) -> NewStop {
        NewStop {
            location_id: self.location_id,
            address: self.address,
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateOrderInput {
    #[serde(default)]
    pub order_type: Option<String>,
    pub area_id: u64,
    pub customer_id: u64,
    #[serde(default)]
    pub planned_loading_at: Option<String>,
    #[serde(default)]
    pub cargo_name: Option<String>,
    #[serde(default)]
    pub cargo_type: Option<String>,
    #[serde(default)]
    pub total_packages: Option<i32>,
    #[serde(default)]
    pub total_weight: Option<Decimal>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub is_return_load: Option<bool>,
    #[serde(default)]
    pub rate_type: Option<String>,
    #[serde(default)]
    pub pallet_count: Option<i32>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub pickups: Vec<BoardStopInput>,
    #[serde(default)]
    pub deliveries: Vec<BoardStopInput>,
    #[serde(default)]
    pub pickup_location_id: Option<u64>,
    #[serde(default)]
    pub delivery_location_id: Option<u64>,
}

impl CreateOrderInput {
    fn into_new_order(self) -> Result<NewOrder> {
        let planned_loading_at = parse_planned_at(self.planned_loading_at.as_deref())?;
        let mut pickups = self
            .pickups
            .into_iter()
            .map(BoardStopInput::into_new_stop)
            .collect::<Vec<_>>();
        if pickups.is_empty()
            && let Some(location_id) = self.pickup_location_id
        {
            pickups.push(NewStop {
                location_id: Some(location_id),
                address: None,
            });
        }
        let mut deliveries = self
            .deliveries
            .into_iter()
            .map(BoardStopInput::into_new_stop)
            .collect::<Vec<_>>();
        if deliveries.is_empty()
            && let Some(location_id) = self.delivery_location_id
        {
            deliveries.push(NewStop {
                location_id: Some(location_id),
                address: None,
            });
        }

        Ok(NewOrder {
            order_type: parse_order_type(self.order_type.as_deref()),
            area_id: self.area_id,
            customer_id: self.customer_id,
            planned_loading_at,
            cargo_name: self.cargo_name,
            cargo_type: match self.cargo_type.as_deref() {
                Some("DGR" | "dgr") => CargoType::Dgr,
                _ => CargoType::Gcr,
            },
            total_packages: self.total_packages,
            total_weight: self.total_weight,
            chargeable_weight: self.chargeable_weight,
            is_return_load: self.is_return_load.unwrap_or(false),
            rate_type: self.rate_type,
            pallet_count: self.pallet_count,
            notes: self.notes,
            pickups,
            deliveries,
        })
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateOrderInput {
    pub order_id: u64,
    #[serde(default)]
    pub order_type: Option<String>,
    pub area_id: u64,
    pub customer_id: u64,
    #[serde(default)]
    pub planned_loading_at: Option<String>,
    #[serde(default)]
    pub cargo_name: Option<String>,
    #[serde(default)]
    pub cargo_type: Option<String>,
    #[serde(default)]
    pub total_packages: Option<i32>,
    #[serde(default)]
    pub total_weight: Option<Decimal>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub is_return_load: Option<bool>,
    #[serde(default)]
    pub rate_type: Option<String>,
    #[serde(default)]
    pub pallet_count: Option<i32>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub pickups: Vec<BoardStopInput>,
    #[serde(default)]
    pub deliveries: Vec<BoardStopInput>,
    #[serde(default)]
    pub pickup_location_id: Option<u64>,
    #[serde(default)]
    pub delivery_location_id: Option<u64>,
}

impl UpdateOrderInput {
    async fn into_new_order(self) -> Result<NewOrder> {
        let existing = Order::query().with(Order::stops).find(self.order_id).await?;
        let existing_stops = existing.as_ref().map(|order| order.stops.to_vec()).unwrap_or_default();
        let planned_loading_at = match self.planned_loading_at.as_deref() {
            Some(raw) => parse_planned_at(Some(raw))?,
            None => existing
                .as_ref()
                .and_then(|order| order.planned_loading_at)
                .unwrap_or_else(|| laravel::now().timestamp()),
        };
        let mut pickups = self
            .pickups
            .into_iter()
            .map(BoardStopInput::into_new_stop)
            .collect::<Vec<_>>();
        if pickups.is_empty()
            && let Some(location_id) = self.pickup_location_id
        {
            pickups.push(NewStop {
                location_id: Some(location_id),
                address: None,
            });
        }
        if pickups.is_empty() {
            pickups = existing_stops
                .iter()
                .filter(|stop| stop.kind == StopKind::Pickup)
                .map(|stop| NewStop {
                    location_id: stop.location_id,
                    address: stop.address.clone(),
                })
                .collect();
        }
        let mut deliveries = self
            .deliveries
            .into_iter()
            .map(BoardStopInput::into_new_stop)
            .collect::<Vec<_>>();
        if deliveries.is_empty()
            && let Some(location_id) = self.delivery_location_id
        {
            deliveries.push(NewStop {
                location_id: Some(location_id),
                address: None,
            });
        }
        if deliveries.is_empty() {
            deliveries = existing_stops
                .iter()
                .filter(|stop| stop.kind == StopKind::Delivery)
                .map(|stop| NewStop {
                    location_id: stop.location_id,
                    address: stop.address.clone(),
                })
                .collect();
        }

        Ok(NewOrder {
            order_type: parse_order_type(self.order_type.as_deref()),
            area_id: self.area_id,
            customer_id: self.customer_id,
            planned_loading_at,
            cargo_name: self.cargo_name,
            cargo_type: match self.cargo_type.as_deref() {
                Some("DGR" | "dgr") => CargoType::Dgr,
                _ => CargoType::Gcr,
            },
            total_packages: self.total_packages,
            total_weight: self.total_weight,
            chargeable_weight: self.chargeable_weight,
            is_return_load: self.is_return_load.unwrap_or(false),
            rate_type: self.rate_type,
            pallet_count: self.pallet_count,
            notes: self.notes,
            pickups,
            deliveries,
        })
    }
}

fn parse_order_type(raw: Option<&str>) -> OrderType {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("external") => OrderType::External,
        _ => OrderType::Hhhk,
    }
}

fn parse_planned_at(raw: Option<&str>) -> Result<Timestamp> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(laravel::now().timestamp());
    };
    raw.parse::<Timestamp>().or_else(|_| {
        let date: Date = raw
            .parse()
            .map_err(|_| laravel::Error::msg("invalid planned_loading_at"))?;
        Ok(date.at(0, 0, 0, 0).in_tz(VIETNAM_TZ)?.timestamp())
    })
}

async fn authorize_permission(user: &User, permission: &'static str) -> Result<Access> {
    Ok(if user.has_permission(permission).await? {
        Access::allow()
    } else {
        Access::deny("Bạn không có quyền điều phối thao tác này.")
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderActionOutput {
    pub id: u64,
    pub order_code: String,
    pub status: String,
    pub trip_code: Option<String>,
}

fn order_output(order: &Order) -> OrderActionOutput {
    OrderActionOutput {
        id: order.id,
        order_code: order.order_code.clone(),
        status: order.status().key().to_owned(),
        trip_code: order.trip.as_ref().map(|trip| trip.trip_code.clone()),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct OrderIdInput {
    pub order_id: u64,
}

#[laravel::input]
#[validate(anyone)]
pub struct OrderReasonInput {
    pub order_id: u64,
    #[serde(default)]
    pub reason: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AssignOrderInput {
    pub order_id: u64,
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub pickup: Option<BoardStopInput>,
}

pub struct CreateOrderHandler;

impl PageHandler<VehicleDispatchBoard> for CreateOrderHandler {
    const NAME: &'static str = "create-order";
    type Input = CreateOrderInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Create:Order").await }
    }

    async fn handle(user: &User, input: CreateOrderInput) -> Result<OrderActionOutput> {
        let order = orders::create(input.into_new_order()?, user).await?;
        Ok(order_output(&order))
    }
}

pub struct UpdateOrderHandler;

impl PageHandler<VehicleDispatchBoard> for UpdateOrderHandler {
    const NAME: &'static str = "update-order";
    type Input = UpdateOrderInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(_user: &User, input: UpdateOrderInput) -> Result<OrderActionOutput> {
        let order_id = input.order_id;
        let new_order = input.into_new_order().await?;
        let order = orders::update(order_id, new_order).await?;
        Ok(order_output(&order))
    }
}

pub struct AssignOrderHandler;

impl PageHandler<VehicleDispatchBoard> for AssignOrderHandler {
    const NAME: &'static str = "assign-order";
    type Input = AssignOrderInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(user: &User, input: AssignOrderInput) -> Result<OrderActionOutput> {
        let order = Order::query().with(Order::trip).find_or_fail(input.order_id).await?;
        let mut output = order_output(&order);
        let trip = orders::assign(
            input.order_id,
            Assignment {
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                chargeable_weight: input.chargeable_weight,
                pickup: input.pickup.map(BoardStopInput::into_new_stop),
            },
            user,
        )
        .await?;
        output.trip_code = Some(trip.trip_code);
        Ok(output)
    }
}

pub struct SendOrderHandler;

impl PageHandler<VehicleDispatchBoard> for SendOrderHandler {
    const NAME: &'static str = "send-order";
    type Input = OrderIdInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(_user: &User, input: OrderIdInput) -> Result<OrderActionOutput> {
        let trip = orders::send(input.order_id).await?;
        let order = Order::query().with(Order::trip).find_or_fail(input.order_id).await?;
        let mut output = order_output(&order);
        output.trip_code = Some(trip.trip_code);
        Ok(output)
    }
}

pub struct RecallOrderHandler;

impl PageHandler<VehicleDispatchBoard> for RecallOrderHandler {
    const NAME: &'static str = "recall-order";
    type Input = OrderIdInput;
    type Output = Value;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(_user: &User, input: OrderIdInput) -> Result<Value> {
        orders::recall(input.order_id).await?;
        Ok(json!({ "ok": true }))
    }
}

pub struct CancelOrderHandler;

impl PageHandler<VehicleDispatchBoard> for CancelOrderHandler {
    const NAME: &'static str = "cancel-order";
    type Input = OrderReasonInput;
    type Output = Value;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(_user: &User, input: OrderReasonInput) -> Result<Value> {
        orders::cancel(input.order_id, input.reason).await?;
        Ok(json!({ "ok": true }))
    }
}

pub struct DeleteDraftOrderHandler;

impl PageHandler<VehicleDispatchBoard> for DeleteDraftOrderHandler {
    const NAME: &'static str = "delete-draft";
    type Input = OrderIdInput;
    type Output = Value;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Delete:Order").await }
    }

    async fn handle(_user: &User, input: OrderIdInput) -> Result<Value> {
        orders::delete_draft(input.order_id).await?;
        Ok(json!({ "ok": true }))
    }
}

pub struct ReplicateOrderHandler;

impl PageHandler<VehicleDispatchBoard> for ReplicateOrderHandler {
    const NAME: &'static str = "replicate-order";
    type Input = OrderIdInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Create:Order").await }
    }

    async fn handle(user: &User, input: OrderIdInput) -> Result<OrderActionOutput> {
        let order = orders::replicate(input.order_id, user).await?;
        Ok(order_output(&order))
    }
}

pub struct ReassignOrderHandler;

impl PageHandler<VehicleDispatchBoard> for ReassignOrderHandler {
    const NAME: &'static str = "reassign-order";
    type Input = AssignOrderInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(_user: &User, input: AssignOrderInput) -> Result<OrderActionOutput> {
        let order = Order::query().with(Order::trip).find_or_fail(input.order_id).await?;
        let mut output = order_output(&order);
        let trip = orders::reassign(
            input.order_id,
            Assignment {
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                chargeable_weight: input.chargeable_weight,
                pickup: input.pickup.map(BoardStopInput::into_new_stop),
            },
        )
        .await?;
        output.trip_code = Some(trip.trip_code);
        Ok(output)
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateEmptyTripInput {
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub start_location_id: Option<u64>,
    #[serde(default)]
    pub start_address: Option<String>,
    #[serde(default)]
    pub end_location_id: Option<u64>,
    #[serde(default)]
    pub end_address: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

pub struct CreateEmptyTripHandler;

impl PageHandler<VehicleDispatchBoard> for CreateEmptyTripHandler {
    const NAME: &'static str = "create-empty-trip";
    type Input = CreateEmptyTripInput;
    type Output = Value;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Create:Trip").await }
    }

    async fn handle(user: &User, input: CreateEmptyTripInput) -> Result<Value> {
        let trip = special_trips::create_special_trip(
            NewSpecialTrip {
                kind: special_trips::SpecialTripKind::Empty,
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                start: (input.start_location_id.is_some() || input.start_address.is_some()).then_some(NewStop {
                    location_id: input.start_location_id,
                    address: input.start_address,
                }),
                end: (input.end_location_id.is_some() || input.end_address.is_some()).then_some(NewStop {
                    location_id: input.end_location_id,
                    address: input.end_address,
                }),
                note: input.note,
            },
            user,
        )
        .await?;
        Ok(json!({ "id": trip.id, "tripCode": trip.trip_code }))
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct VehicleIdModalInput {
    pub vehicle_id: u64,
}

#[laravel::input]
#[validate(anyone)]
pub struct TripIdModalInput {
    pub trip_id: u64,
}

#[laravel::input]
#[validate(anyone)]
pub struct CheckpointAdjustInput {
    pub checkpoint_id: u64,
    #[serde(default)]
    pub adjusted_at: Option<String>,
    #[serde(default)]
    pub km_reading: Option<Decimal>,
}

#[laravel::input]
#[validate(anyone)]
pub struct EditTripModalInput {
    pub trip_id: u64,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub planned_at: Option<String>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub external_driver_name: Option<String>,
    #[serde(default)]
    pub checkpoints: Vec<CheckpointAdjustInput>,
    #[serde(default, alias = "deletions")]
    pub deletes: Vec<u64>,
}

#[laravel::input]
#[validate(anyone)]
pub struct DriverSwapInput {
    pub trip_id: u64,
    #[serde(default)]
    pub new_driver_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub receiver_id: Option<u64>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AssignTransportInput {
    pub order_id: u64,
    pub vehicle_id: u64,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub pickup: Option<BoardStopInput>,
    #[serde(default)]
    pub send: Option<bool>,
}

#[laravel::input]
#[validate(anyone)]
pub struct BdscTripInput {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub trip_id: Option<u64>,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub maintenance_types: Vec<String>,
    #[serde(default)]
    pub job_type: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub planned_date: Option<String>,
    #[serde(default)]
    pub planned_at: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub garage: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub start_location_id: Option<u64>,
    #[serde(default)]
    pub start_address: Option<String>,
    #[serde(default, alias = "destination_location_id")]
    pub end_location_id: Option<u64>,
    #[serde(default, alias = "destination_address")]
    pub end_address: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleTripModalPayload {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub trips: Vec<TripModalRow>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripModalRow {
    pub id: u64,
    pub trip_code: String,
    pub kind: String,
    pub status: String,
    pub status_label: String,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
    pub customer_name: Option<String>,
    pub planned_at: Option<Timestamp>,
    pub started_at: Option<Timestamp>,
    pub delivered_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripTimelinePayload {
    pub trip_id: u64,
    pub trip_code: String,
    pub kind: String,
    pub status: String,
    pub status_label: String,
    pub vehicle_id: u64,
    pub vehicle_plate: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
    pub note: Option<String>,
    pub planned_at: Option<Timestamp>,
    pub checkpoints: Vec<TimelineCheckpointRow>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineCheckpointRow {
    pub id: u64,
    pub checkpoint_type: String,
    pub checkpoint_type_label: String,
    pub occurred_at: String,
    pub adjusted_at: Option<String>,
    pub effective_at: String,
    pub km_reading: Option<String>,
    pub stop_id: Option<u64>,
    pub stop_label: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BdscTripOutput {
    pub trip_id: u64,
    pub trip_code: String,
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub status: String,
    pub status_label: String,
    pub planned_at: Option<Timestamp>,
    pub maintenance_types: Vec<String>,
}

fn authorize_read_dispatch(user: &User) -> impl Future<Output = Result<Access>> + Send + 'static {
    let user = user.clone();
    async move {
        Ok(if AdminPolicy::view_dispatch_board(&user).await? {
            Access::allow()
        } else {
            Access::deny("Bạn không có quyền xem bảng điều phối.")
        })
    }
}

pub struct VehicleTripModalHandler;

impl PageHandler<VehicleDispatchBoard> for VehicleTripModalHandler {
    const NAME: &'static str = "vehicle-trip-modal";
    type Input = VehicleIdModalInput;
    type Output = VehicleTripModalPayload;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        authorize_read_dispatch(user)
    }

    async fn handle(_user: &User, input: VehicleIdModalInput) -> Result<VehicleTripModalPayload> {
        build_vehicle_trip_payload(input.vehicle_id).await
    }
}

pub struct VehicleGpsModalHandler;

impl PageHandler<VehicleDispatchBoard> for VehicleGpsModalHandler {
    const NAME: &'static str = "vehicle-gps-modal";
    type Input = VehicleIdModalInput;
    type Output = VehicleGpsPayload;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        authorize_read_dispatch(user)
    }

    async fn handle(_user: &User, input: VehicleIdModalInput) -> Result<VehicleGpsPayload> {
        build_gps_payload(input.vehicle_id).await
    }
}

pub struct TripTimelineModalHandler;

impl PageHandler<VehicleDispatchBoard> for TripTimelineModalHandler {
    const NAME: &'static str = "trip-timeline-modal";
    type Input = TripIdModalInput;
    type Output = TripTimelinePayload;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        authorize_read_dispatch(user)
    }

    async fn handle(_user: &User, input: TripIdModalInput) -> Result<TripTimelinePayload> {
        build_timeline_payload(input.trip_id).await
    }
}

pub struct EditTripModalHandler;

impl PageHandler<VehicleDispatchBoard> for EditTripModalHandler {
    const NAME: &'static str = "edit-trip-modal";
    type Input = EditTripModalInput;
    type Output = TripTimelinePayload;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Trip").await }
    }

    async fn handle(user: &User, input: EditTripModalInput) -> Result<TripTimelinePayload> {
        let trip_id = input.trip_id;

        let mut checkpoint_edits = CheckpointEdits::new();
        for item in input.checkpoints {
            checkpoint_edits = checkpoint_edits.edit(CheckpointEdit {
                checkpoint_id: item.checkpoint_id,
                adjusted_at: parse_optional_timestamp(item.adjusted_at.as_deref())?,
                km_reading: item.km_reading,
            });
        }
        checkpoint_edits.deletes = input.deletes;
        let has_checkpoint_edits = !checkpoint_edits.edits.is_empty() || !checkpoint_edits.deletes.is_empty();

        let trip_fields = DispatchTripFields {
            note: input.note,
            planned_at: parse_optional_timestamp(input.planned_at.as_deref())?,
            driver_id: input.driver_id,
            vehicle_id: input.vehicle_id,
            external_driver_name: input.external_driver_name,
        };
        let has_trip_fields = trip_fields.note.is_some()
            || trip_fields.planned_at.is_some()
            || trip_fields.driver_id.is_some()
            || trip_fields.vehicle_id.is_some()
            || trip_fields.external_driver_name.is_some();

        if has_trip_fields {
            trips::update_dispatch_trip(trip_id, trip_fields).await?;
        }
        if has_checkpoint_edits {
            checkpoint_edits::apply_edits(trip_id, checkpoint_edits, user).await?;
        }

        build_timeline_payload(trip_id).await
    }
}

pub struct DriverSwapModalHandler;

impl PageHandler<VehicleDispatchBoard> for DriverSwapModalHandler {
    const NAME: &'static str = "driver-swap-modal";
    type Input = DriverSwapInput;
    type Output = TripTimelinePayload;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Trip").await }
    }

    async fn handle(_user: &User, input: DriverSwapInput) -> Result<TripTimelinePayload> {
        let new_driver_id = input
            .new_driver_id
            .or(input.driver_id)
            .or(input.receiver_id)
            .ok_or_else(|| laravel::abort_with(422, "Vui lòng chọn tài xế mới."))?;
        let trip = Trip::find_or_fail(input.trip_id).await?;

        match trip.status {
            TripStatus::Handover => {
                handovers::assign_receiver(trip.id, new_driver_id).await?;
            }
            TripStatus::Pending => {
                trips::update_dispatch_trip(
                    trip.id,
                    DispatchTripFields {
                        note: None,
                        planned_at: None,
                        driver_id: Some(new_driver_id),
                        vehicle_id: None,
                        external_driver_name: None,
                    },
                )
                .await?;
            }
            _ => {
                return Err(laravel::abort_with(
                    409,
                    "Chỉ đảo lái được chuyến đang chờ đổi lái hoặc chờ chạy.",
                ));
            }
        }

        build_timeline_payload(trip.id).await
    }
}

pub struct AssignTransportModalHandler;

impl PageHandler<VehicleDispatchBoard> for AssignTransportModalHandler {
    const NAME: &'static str = "assign-transport-modal";
    type Input = AssignTransportInput;
    type Output = OrderActionOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Order").await }
    }

    async fn handle(user: &User, input: AssignTransportInput) -> Result<OrderActionOutput> {
        let order_id = input.order_id;
        let trip = orders::assign(
            order_id,
            Assignment {
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                chargeable_weight: input.chargeable_weight,
                pickup: input.pickup.map(BoardStopInput::into_new_stop),
            },
            user,
        )
        .await?;
        let trip = if input.send.unwrap_or(true) {
            orders::send(order_id).await?
        } else {
            trip
        };
        let order = Order::query().with(Order::trip).find_or_fail(order_id).await?;
        let mut output = order_output(&order);
        output.trip_code = Some(trip.trip_code);
        Ok(output)
    }
}

pub struct BdscTripModalHandler;

impl PageHandler<VehicleDispatchBoard> for BdscTripModalHandler {
    const NAME: &'static str = "bdsc-trip-modal";
    type Input = BdscTripInput;
    type Output = BdscTripOutput;

    fn authorize(user: &User) -> impl Future<Output = Result<Access>> + Send {
        let user = user.clone();
        async move { authorize_permission(&user, "Update:Trip").await }
    }

    async fn handle(user: &User, input: BdscTripInput) -> Result<BdscTripOutput> {
        let raw_mode = input
            .mode
            .as_deref()
            .or(input.action.as_deref())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let mode = match raw_mode.as_str() {
            "create" | "new" => "create",
            "edit" | "update" | "edit-bdsc-trip" | "edit_bdsc_trip" => "edit",
            "assign_driver" | "assign-driver" | "assign" | "assign_bdsc_driver" => "assign_driver",
            "" if input.trip_id.is_some()
                && input.driver_id.is_some()
                && input.vehicle_id.is_none()
                && input.planned_date.is_none()
                && input.planned_at.is_none()
                && input.maintenance_types.is_empty() =>
            {
                "assign_driver"
            }
            "" if input.trip_id.is_some() => "edit",
            "" => "create",
            _ => return Err(laravel::abort_with(422, "Thao tác BDSC không hợp lệ.")),
        };
        let maintenance_types = parse_maintenance_types(&input.maintenance_types)?;

        let trip_id = match mode {
            "create" => {
                if !user.has_permission("Create:Trip").await?
                    || !user.has_permission("Create:VehicleMaintenanceJob").await?
                {
                    return Err(laravel::abort_with(403, "Bạn không có quyền tạo kế hoạch BDSC."));
                }
                let vehicle_id = input
                    .vehicle_id
                    .ok_or_else(|| laravel::abort_with(422, "Vui lòng chọn xe cho chuyến BDSC."))?;
                let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
                let planned_at = parse_optional_timestamp(input.planned_at.as_deref())?;
                let planned_date = match parse_optional_date(input.planned_date.as_deref())? {
                    Some(date) => date,
                    None => planned_at
                        .map(vietnam_date)
                        .unwrap_or_else(|| vietnam_date(laravel::now().timestamp())),
                };
                let job_type = parse_bdsc_job_type(input.job_type.as_deref(), &maintenance_types);
                let title = input
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|title| !title.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("Kế hoạch BDSC xe {}", vehicle.plate_number));

                let trip = maintenance::create_job_with_trip(
                    maintenance::NewMaintenanceJob {
                        vehicle_id,
                        driver_id: input.driver_id,
                        job_type,
                        priority: parse_maintenance_priority(input.priority.as_deref()),
                        title,
                        description: None,
                        planned_date,
                        planned_at,
                        remind_before_days: None,
                        estimated_cost: None,
                        garage: input.garage.clone(),
                        technician: None,
                        notes: input.note.clone(),
                        destination_location_id: input.end_location_id,
                        destination_address: input.end_address.clone(),
                    },
                    user,
                )
                .await?;

                let needs_details = !maintenance_types.is_empty()
                    || input.start_location_id.is_some()
                    || input.start_address.is_some()
                    || input.note.is_some();
                if needs_details {
                    maintenance::update_bdsc_plan(
                        trip.id,
                        maintenance::UpdateBdscPlan {
                            vehicle_id: None,
                            driver_id: None,
                            maintenance_types: (!maintenance_types.is_empty()).then(|| maintenance_types.clone()),
                            planned_date: None,
                            planned_at: None,
                            note: input.note.clone(),
                            garage: None,
                            title: None,
                            start_location_id: input.start_location_id,
                            start_address: input.start_address.clone(),
                            destination_location_id: None,
                            destination_address: None,
                        },
                    )
                    .await?;
                }
                trip.id
            }
            "edit" => {
                let trip_id = input
                    .trip_id
                    .ok_or_else(|| laravel::abort_with(422, "Thiếu mã chuyến BDSC."))?;
                let trip = Trip::find_or_fail(trip_id).await?;
                maintenance::update_bdsc_plan(
                    trip.id,
                    maintenance::UpdateBdscPlan {
                        vehicle_id: input.vehicle_id,
                        driver_id: input.driver_id,
                        maintenance_types: (!maintenance_types.is_empty()).then(|| maintenance_types.clone()),
                        planned_date: parse_optional_date(input.planned_date.as_deref())?,
                        planned_at: parse_optional_timestamp(input.planned_at.as_deref())?,
                        note: input.note.clone(),
                        garage: input.garage.clone(),
                        title: input.title.clone(),
                        start_location_id: input.start_location_id,
                        start_address: input.start_address.clone(),
                        destination_location_id: input.end_location_id,
                        destination_address: input.end_address.clone(),
                    },
                )
                .await?;
                trip.id
            }
            _ => {
                let trip_id = input
                    .trip_id
                    .ok_or_else(|| laravel::abort_with(422, "Thiếu mã chuyến BDSC."))?;
                let driver_id = input
                    .driver_id
                    .ok_or_else(|| laravel::abort_with(422, "Vui lòng chọn lái xe cho chuyến BDSC."))?;
                maintenance::update_bdsc_plan(
                    trip_id,
                    maintenance::UpdateBdscPlan {
                        vehicle_id: None,
                        driver_id: Some(driver_id),
                        maintenance_types: None,
                        planned_date: None,
                        planned_at: None,
                        note: None,
                        garage: None,
                        title: None,
                        start_location_id: None,
                        start_address: None,
                        destination_location_id: None,
                        destination_address: None,
                    },
                )
                .await?;
                trip_id
            }
        };

        let trip = Trip::find_or_fail(trip_id).await?;
        Ok(bdsc_trip_output(&trip))
    }
}

async fn build_vehicle_trip_payload(vehicle_id: u64) -> Result<VehicleTripModalPayload> {
    let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
    let mut trips = Trip::query()
        .filter(Trip::vehicle_id.eq(vehicle.id) & Trip::status.ne(TripStatus::Cancelled))
        .get()
        .await?;
    trips.sort_by(|left, right| {
        let pending_left = left.status == TripStatus::Pending;
        let pending_right = right.status == TripStatus::Pending;
        pending_left
            .cmp(&pending_right)
            .then_with(|| {
                let left_time = left
                    .started_at
                    .or(left.completed_at)
                    .unwrap_or(left.created_at)
                    .as_second();
                let right_time = right
                    .started_at
                    .or(right.completed_at)
                    .unwrap_or(right.created_at)
                    .as_second();
                left_time.cmp(&right_time)
            })
            .then_with(|| {
                let rank = |trip: &Trip| match trip.status {
                    TripStatus::Completed => 1_u8,
                    TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered => 2,
                    _ => 3,
                };
                rank(left).cmp(&rank(right))
            })
            .then_with(|| left.id.cmp(&right.id))
    });
    let order_ids: Vec<u64> = trips.iter().filter_map(|trip| trip.order_id).collect();
    let orders = if order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .with(Order::customer)
            .filter(Order::id.is_in(order_ids))
            .get()
            .await?
    };
    let orders_by_id: HashMap<u64, Order> = orders.into_iter().map(|order| (order.id, order)).collect();
    let driver_ids: Vec<u64> = trips.iter().filter_map(|trip| trip.driver_id).collect();
    let drivers = if driver_ids.is_empty() {
        Vec::new()
    } else {
        Driver::query()
            .with(Driver::user)
            .filter(Driver::id.is_in(driver_ids))
            .get()
            .await?
    };
    let drivers_by_id: HashMap<u64, Driver> = drivers.into_iter().map(|driver| (driver.id, driver)).collect();

    Ok(VehicleTripModalPayload {
        vehicle_id: vehicle.id,
        plate_number: vehicle.plate_number,
        trips: trips
            .into_iter()
            .map(|trip| {
                let order = trip.order_id.and_then(|id| orders_by_id.get(&id));
                let driver_name = trip
                    .driver_id
                    .and_then(|id| drivers_by_id.get(&id))
                    .map(|driver| driver.user.name.clone())
                    .or_else(|| trip.external_driver_name.clone());
                TripModalRow {
                    id: trip.id,
                    trip_code: trip.trip_code,
                    kind: trip_kind_key(trip.kind).to_owned(),
                    status: trip_status_key(trip.status).to_owned(),
                    status_label: trip_status_label(trip.status).to_owned(),
                    driver_id: trip.driver_id,
                    driver_name,
                    order_id: trip.order_id,
                    order_code: order.map(|order| order.order_code.clone()),
                    customer_name: order
                        .map(|order| crate::admin::resources::helpers::customer_code_label(&order.customer)),
                    planned_at: trip.planned_at,
                    started_at: trip.started_at,
                    delivered_at: trip.delivered_at,
                    completed_at: trip.completed_at,
                    note: trip.note,
                }
            })
            .collect(),
    })
}

async fn build_gps_payload(vehicle_id: u64) -> Result<VehicleGpsPayload> {
    let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .first()
        .await?;
    let now = laravel::now().timestamp();
    let is_stale = position
        .as_ref()
        .is_some_and(|position| now.as_second() - position.recorded_at.as_second() > GPS_STALE_MINUTES * 60);

    Ok(VehicleGpsPayload {
        vehicle_id: vehicle.id,
        plate_number: vehicle.plate_number,
        lat: position.as_ref().and_then(|position| decimal_to_f64(&position.lat)),
        lng: position.as_ref().and_then(|position| decimal_to_f64(&position.lng)),
        speed_kmh: position
            .as_ref()
            .and_then(|position| position.speed.as_ref())
            .and_then(decimal_to_f64),
        recorded_at: position.map(|position| position.recorded_at.to_string()),
        is_stale,
    })
}

async fn build_timeline_payload(trip_id: u64) -> Result<TripTimelinePayload> {
    let trip = Trip::find_or_fail(trip_id).await?;
    let vehicle = Vehicle::find(trip.vehicle_id).await?;
    let order = match trip.order_id {
        Some(order_id) => Order::find(order_id).await?,
        None => None,
    };
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;
    let driver_ids: Vec<u64> = checkpoints
        .iter()
        .filter_map(|checkpoint| checkpoint.driver_id)
        .chain(trip.driver_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let drivers = if driver_ids.is_empty() {
        Vec::new()
    } else {
        Driver::query()
            .with(Driver::user)
            .filter(Driver::id.is_in(driver_ids))
            .get()
            .await?
    };
    let drivers_by_id: HashMap<u64, Driver> = drivers.into_iter().map(|driver| (driver.id, driver)).collect();
    let stop_ids: Vec<u64> = checkpoints
        .iter()
        .filter_map(|checkpoint| checkpoint.stop_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let stops = if stop_ids.is_empty() {
        Vec::new()
    } else {
        RouteStop::query()
            .with(RouteStop::location)
            .filter(RouteStop::id.is_in(stop_ids))
            .get()
            .await?
    };
    let stops_by_id: HashMap<u64, RouteStop> = stops.into_iter().map(|stop| (stop.id, stop)).collect();
    let driver_name = trip
        .driver_id
        .and_then(|id| drivers_by_id.get(&id))
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone());

    Ok(TripTimelinePayload {
        trip_id: trip.id,
        trip_code: trip.trip_code,
        kind: trip_kind_key(trip.kind).to_owned(),
        status: trip_status_key(trip.status).to_owned(),
        status_label: trip_status_label(trip.status).to_owned(),
        vehicle_id: trip.vehicle_id,
        vehicle_plate: vehicle.map(|vehicle| vehicle.plate_number),
        driver_id: trip.driver_id,
        driver_name,
        order_id: trip.order_id,
        order_code: order.map(|order| order.order_code),
        note: trip.note,
        planned_at: trip.planned_at,
        checkpoints: checkpoints
            .into_iter()
            .map(|checkpoint| {
                let effective_at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
                let stop_label = checkpoint
                    .stop_id
                    .and_then(|stop_id| stops_by_id.get(&stop_id))
                    .map(|stop| {
                        stop.location
                            .as_ref()
                            .map(crate::admin::resources::helpers::location_code_label)
                            .or_else(|| stop.address.clone())
                            .unwrap_or_else(|| format!("Điểm #{}", stop.id))
                    });
                TimelineCheckpointRow {
                    id: checkpoint.id,
                    checkpoint_type: checkpoint_type_key(checkpoint.checkpoint_type).to_owned(),
                    checkpoint_type_label: checkpoint_type_label(checkpoint.checkpoint_type).to_owned(),
                    occurred_at: checkpoint.occurred_at.to_string(),
                    adjusted_at: checkpoint.adjusted_at.map(|ts| ts.to_string()),
                    effective_at: effective_at.to_string(),
                    km_reading: checkpoint.km_reading.map(|value| value.to_string()),
                    stop_id: checkpoint.stop_id,
                    stop_label,
                    driver_id: checkpoint.driver_id,
                    driver_name: checkpoint
                        .driver_id
                        .and_then(|id| drivers_by_id.get(&id))
                        .map(|driver| driver.user.name.clone()),
                    note: checkpoint.voice_note,
                }
            })
            .collect(),
    })
}

fn bdsc_trip_output(trip: &Trip) -> BdscTripOutput {
    BdscTripOutput {
        trip_id: trip.id,
        trip_code: trip.trip_code.clone(),
        vehicle_id: trip.vehicle_id,
        driver_id: trip.driver_id,
        status: trip_status_key(trip.status).to_owned(),
        status_label: trip_status_label(trip.status).to_owned(),
        planned_at: trip.planned_at,
        maintenance_types: trip
            .maintenance_types
            .as_ref()
            .map(|json| {
                json.0
                    .iter()
                    .map(|kind| maintenance_type_key(*kind).to_owned())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn parse_optional_timestamp(raw: Option<&str>) -> Result<Option<Timestamp>> {
    let Some(text) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    match text.parse::<Timestamp>() {
        Ok(timestamp) => Ok(Some(timestamp)),
        Err(_) => {
            let date: Date = text
                .parse()
                .map_err(|_| laravel::abort_with(422, "Thời gian không đúng định dạng."))?;
            Ok(Some(
                date.at(0, 0, 0, 0)
                    .in_tz(VIETNAM_TZ)
                    .map_err(|_| laravel::abort_with(422, "Thời gian không đúng định dạng."))?
                    .timestamp(),
            ))
        }
    }
}

fn parse_optional_date(raw: Option<&str>) -> Result<Option<Date>> {
    let Some(text) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    text.parse::<Date>()
        .map(Some)
        .map_err(|_| laravel::abort_with(422, "Ngày không đúng định dạng."))
}

fn parse_maintenance_types(raw: &[String]) -> Result<Vec<MaintenanceType>> {
    let mut parsed = Vec::new();
    for value in raw {
        let kind = match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "maintenance" | "periodic_maintenance" | "bảo dưỡng" | "bao duong" => MaintenanceType::Maintenance,
            "repair" | "sửa chữa" | "sua chua" => MaintenanceType::Repair,
            "inspection" | "kiểm tra" | "kiem tra" => MaintenanceType::Inspection,
            "registration" | "đăng kiểm" | "dang kiem" => MaintenanceType::Maintenance,
            "insurance" | "bảo hiểm" | "bao hiem" => MaintenanceType::Maintenance,
            _ => return Err(laravel::abort_with(422, "Loại bảo dưỡng không hợp lệ.")),
        };
        if !parsed.contains(&kind) {
            parsed.push(kind);
        }
    }
    Ok(parsed)
}

fn parse_maintenance_priority(raw: Option<&str>) -> Option<MaintenancePriority> {
    match raw?.trim().to_ascii_lowercase().as_str() {
        "urgent" | "khẩn cấp" | "khan cap" => Some(MaintenancePriority::Urgent),
        "high" | "cao" => Some(MaintenancePriority::High),
        "medium" | "trung bình" | "trung binh" => Some(MaintenancePriority::Medium),
        "low" | "thấp" | "thap" => Some(MaintenancePriority::Low),
        _ => None,
    }
}

fn parse_bdsc_job_type(raw: Option<&str>, maintenance_types: &[MaintenanceType]) -> MaintenanceJobType {
    if let Some(raw) = raw {
        match raw.trim().to_ascii_lowercase().as_str() {
            "periodic_maintenance" | "periodic-maintenance" | "maintenance" | "bảo dưỡng" | "bao duong" => {
                return MaintenanceJobType::PeriodicMaintenance;
            }
            "repair" | "sửa chữa" | "sua chua" => return MaintenanceJobType::Repair,
            "inspection" | "kiểm tra" | "kiem tra" => return MaintenanceJobType::Inspection,
            "registration" | "đăng kiểm" | "dang kiem" => return MaintenanceJobType::Registration,
            "insurance" | "bảo hiểm" | "bao hiem" => return MaintenanceJobType::Insurance,
            _ => {}
        }
    }
    if maintenance_types.contains(&MaintenanceType::Repair) {
        MaintenanceJobType::Repair
    } else if maintenance_types.contains(&MaintenanceType::Inspection) {
        MaintenanceJobType::Inspection
    } else {
        MaintenanceJobType::PeriodicMaintenance
    }
}

fn trip_kind_key(kind: TripKind) -> &'static str {
    match kind {
        TripKind::Cargo => "cargo",
        TripKind::Empty => "empty",
        TripKind::Maintenance => "maintenance",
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

fn checkpoint_type_label(kind: CheckpointType) -> &'static str {
    match kind {
        CheckpointType::Started => "Bắt đầu chuyến",
        CheckpointType::ArrivedPickup => "Đến điểm lấy",
        CheckpointType::LeftPickup => "Rời điểm lấy",
        CheckpointType::ArrivedDelivery => "Đến điểm trả",
        CheckpointType::Completed => "Hoàn thành giao",
        CheckpointType::DriverSwap => "Đổi lái",
        CheckpointType::End => "Kết thúc chuyến",
        CheckpointType::Cancelled => "Hủy chuyến",
    }
}
