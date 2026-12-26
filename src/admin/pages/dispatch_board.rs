use std::collections::{HashMap, HashSet};
use std::future::Future;

use laravel::Result;
use laravel::auth::{Access, Ability};
use laravel::http::Query;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::{Icon, PanelPage};

use crate::actions::orders::{self, Assignment, NewOrder, NewStop};
use crate::actions::special_trips::{self, NewSpecialTrip};
use crate::admin::AdminNavGroup;
use crate::models::{
    AdminPolicy, CargoType, Driver, KmReportStatus, Location, Order, OrderStatus, OrderType, StopKind, Trip,
    TripKmReport, TripStatus, User, Vehicle, VehicleAvailability, VehicleOwnership,
};
use crate::support::km::vietnam_timestamp;
use crate::support::pricing::vietnam_date;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

pub struct VehicleDispatchBoard;

impl PanelPage for VehicleDispatchBoard {
    type User = User;
    const SLUG: &'static str = "vehicle-dispatch-board";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Truck);

    fn title() -> Label {
        "Bảng điều phối vận hành".into()
    }

    fn navigation_label() -> Label {
        "Điều phối xe".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(AdminNavGroup::Operations.into())
    }
}

#[laravel::query]
pub struct DispatchBoardQuery {
    pub date: Option<Date>,
    pub status: Option<String>,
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
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchBoardProps {
    pub date: String,
    pub date_label: String,
    pub today: String,
    pub status_filter: Option<String>,
    pub orders: Vec<DispatchOrderRow>,
    pub vehicle_groups: Vec<VehicleCardGroup>,
    pub action_required: ActionRequired,
    pub options: BoardOptions,
    pub handlers: BoardHandlers,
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
    if let Some(status) = query
        .status
        .as_deref()
        .and_then(OrderStatus::parse_key)
    {
        order_query = Order::apply_status_filter(order_query, status);
    }
    let orders = order_query
        .order_by(Order::planned_loading_at.asc())
        .order_by(Order::id.asc())
        .get()
        .await?;

    let vehicles = Vehicle::query()
        .order_by(Vehicle::plate_number.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;
    let vehicles_by_id: HashMap<u64, &Vehicle> = vehicles.iter().map(|vehicle| (vehicle.id, vehicle)).collect();

    let drivers = Driver::query().with(Driver::user).get().await?;
    let drivers_by_id: HashMap<u64, &Driver> = drivers.iter().map(|driver| (driver.id, driver)).collect();

    let stop_location_ids: Vec<u64> = orders
        .iter()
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
    let locations_by_id: HashMap<u64, &Location> = locations.iter().map(|location| (location.id, location)).collect();

    let order_rows = orders
        .iter()
        .map(|order| build_order_row(order, &vehicles_by_id, &drivers_by_id, &locations_by_id))
        .collect::<Vec<_>>();

    let open_trips = Trip::query()
        .filter(Trip::status.is_in([
            TripStatus::Started,
            TripStatus::Delivering,
            TripStatus::Delivered,
        ]))
        .order_by(Trip::id.asc())
        .get()
        .await?;
    let mut open_trip_by_vehicle: HashMap<u64, Trip> = HashMap::new();
    for trip in open_trips {
        open_trip_by_vehicle.insert(trip.vehicle_id, trip);
    }
    let open_order_ids: Vec<u64> = open_trip_by_vehicle
        .values()
        .filter_map(|trip| trip.order_id)
        .collect();
    let open_orders = if open_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .filter(Order::id.is_in(open_order_ids))
            .get()
            .await?
    };
    let order_codes: HashMap<u64, String> = open_orders
        .into_iter()
        .map(|order| (order.id, order.order_code))
        .collect();

    let driver_for_vehicle: HashMap<u64, String> = drivers
        .iter()
        .filter_map(|driver| {
            driver
                .vehicle_id
                .map(|vehicle_id| (vehicle_id, driver.user.name.clone()))
        })
        .collect();

    let mut running = Vec::new();
    let mut idle = Vec::new();
    let mut maintenance = Vec::new();
    for vehicle in &vehicles {
        if !vehicle.is_active || vehicle.deleted_at.is_some() {
            continue;
        }
        let open_trip = open_trip_by_vehicle.get(&vehicle.id);
        let card = build_vehicle_card(vehicle, open_trip, &drivers_by_id, &order_codes, &driver_for_vehicle);
        if open_trip.is_some() {
            running.push(card);
        } else if vehicle.availability != VehicleAvailability::Available {
            maintenance.push(card);
        } else {
            idle.push(card);
        }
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

    let handover_trips = Trip::query()
        .filter(Trip::status.eq(TripStatus::Handover))
        .order_by(Trip::id.asc())
        .get()
        .await?;
    let handover_order_ids: Vec<u64> = handover_trips
        .iter()
        .filter_map(|trip| trip.order_id)
        .collect();
    let handover_orders = if handover_order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query()
            .filter(Order::id.is_in(handover_order_ids))
            .get()
            .await?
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
        Trip::query()
            .filter(Trip::id.is_in(report_trip_ids))
            .get()
            .await?
    };
    let report_trips_by_id: HashMap<u64, Trip> = report_trips
        .into_iter()
        .map(|trip| (trip.id, trip))
        .collect();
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

    let areas = crate::models::Area::query()
        .order_by(crate::models::Area::sort_order.asc())
        .order_by(crate::models::Area::id.asc())
        .get()
        .await?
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
    };

    Ok(DispatchBoardProps {
        date: date.to_string(),
        date_label,
        today: today.to_string(),
        status_filter: query.status.filter(|status| OrderStatus::parse_key(status).is_some()),
        orders: order_rows,
        vehicle_groups,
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
        },
        handlers,
    })
}

fn build_order_row(
    order: &Order,
    vehicles: &HashMap<u64, &Vehicle>,
    drivers: &HashMap<u64, &Driver>,
    locations: &HashMap<u64, &Location>,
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
            location_name: location.map(|location| location.name.clone()),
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
        customer_name: Some(order.customer.name.clone()),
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
        let existing_stops = existing
            .as_ref()
            .map(|order| order.stops.to_vec())
            .unwrap_or_default();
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
        let date: Date = raw.parse().map_err(|_| {
            laravel::Error::msg("invalid planned_loading_at")
        })?;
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
        let order = Order::query()
            .with(Order::trip)
            .find_or_fail(input.order_id)
            .await?;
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
        let order = Order::query()
            .with(Order::trip)
            .find_or_fail(input.order_id)
            .await?;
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
        let order = Order::query()
            .with(Order::trip)
            .find_or_fail(input.order_id)
            .await?;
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
                start: (input.start_location_id.is_some() || input.start_address.is_some()).then(|| NewStop {
                    location_id: input.start_location_id,
                    address: input.start_address,
                }),
                end: (input.end_location_id.is_some() || input.end_address.is_some()).then(|| NewStop {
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
