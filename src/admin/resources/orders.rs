use std::collections::{HashMap, HashSet};

use laravel::auth::{Ability, Access, Authenticated};
use laravel::db::{self, Builder, Json};
use laravel::http::{Download, Query};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use halogen::action::{
    ActionDefinition, ActionResult, Actions, BulkCollectionAction, EditAction, InputField, ResourceAction,
};
use halogen::form::{
    DatePicker, DateTimePicker, FileUpload, Form, FormData, Hidden, Repeater, Select, Tab, TableColumn, Tabs,
    TextInput, Textarea, Toggle,
};
use halogen::table::{
    DateFilter, QueryFilter, SelectFilter, SortDirection, Tab as TableTab, Table, TableQuery, TextColumn,
};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{Badge, Color, HasLabel, Icon, Notification, Status, Width};

use crate::actions::orders::{self, Assignment, CreateBulkOrders, NewOrder, NewStop};
use crate::admin::AdminNavGroup;
use crate::models::{
    Area, CargoType, Customer, Driver, Location, Order, OrderPolicy, OrderStatus, OrderType, RouteStop, StopKind, Trip,
    User, Vehicle,
};
use crate::services::exports::export_simple_table_xlsx;
use crate::services::imports::import_order_packages;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

pub(crate) fn vn_day_start(day: Date) -> Timestamp {
    day.at(0, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}

fn default_cargo_type() -> String {
    "GCR".to_owned()
}

pub(crate) fn encode_query_value(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(*byte));
            }
            b' ' => encoded.push('+'),
            byte => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

pub(crate) fn order_export_query(input: &ExportOrdersInput) -> String {
    let mut pairs: Vec<String> = Vec::new();
    if let Some(value) = input.date_from {
        pairs.push(format!("date_from={value}"));
    }
    if let Some(value) = input.date_to {
        pairs.push(format!("date_to={value}"));
    }
    if let Some(value) = input.order_type.as_deref() {
        pairs.push(format!("order_type={}", encode_query_value(value)));
    }
    if let Some(value) = input.status.as_deref() {
        pairs.push(format!("status={}", encode_query_value(value)));
    }
    if let Some(value) = input.place.as_deref().filter(|value| !value.trim().is_empty()) {
        pairs.push(format!("place={}", encode_query_value(value.trim())));
    }
    if let Some(value) = input.customer_id {
        pairs.push(format!("customer_id={value}"));
    }
    if let Some(value) = input.search.as_deref().filter(|value| !value.trim().is_empty()) {
        pairs.push(format!("search={}", encode_query_value(value.trim())));
    }
    if input.show_mine_only {
        pairs.push("show_mine_only=true".to_owned());
    }
    pairs.join("&")
}

fn parse_cargo_type(raw: Option<&str>) -> CargoType {
    match raw {
        Some("DGR" | "dgr") => CargoType::Dgr,
        _ => CargoType::Gcr,
    }
}

pub(crate) async fn search_areas(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let areas = Area::query().order_by(Area::sort_order.asc()).get().await?;
    Ok(areas
        .into_iter()
        .filter(|area| area.is_active)
        .map(|area| (area.id, format!("{} - {}", area.code, area.name)))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

pub(crate) async fn label_area(id: u64) -> laravel::Result<Option<String>> {
    Ok(Area::find(id)
        .await?
        .map(|area| format!("{} - {}", area.code, area.name)))
}

pub(crate) async fn label_area_values(values: Vec<String>) -> laravel::Result<Vec<(u64, String)>> {
    let ids = values
        .iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let areas = Area::query().filter(Area::id.is_in(ids)).get().await?;
    Ok(areas
        .into_iter()
        .map(|area| (area.id, format!("{} - {}", area.code, area.name)))
        .collect())
}

pub(crate) async fn search_customers(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let customers = Customer::query().filter(Customer::is_not_deleted()).get().await?;
    Ok(customers
        .into_iter()
        .map(|customer| (customer.id, format!("{} - {}", customer.code, customer.name)))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

pub(crate) async fn label_customer(id: u64) -> laravel::Result<Option<String>> {
    Ok(Customer::find(id)
        .await?
        .map(|customer| format!("{} - {}", customer.code, customer.name)))
}

pub(crate) async fn label_customer_values(values: Vec<String>) -> laravel::Result<Vec<(u64, String)>> {
    let ids = values
        .iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let customers = Customer::query().filter(Customer::id.is_in(ids)).get().await?;
    Ok(customers
        .into_iter()
        .map(|customer| (customer.id, format!("{} - {}", customer.code, customer.name)))
        .collect())
}

pub(crate) fn location_label(location: &Location) -> String {
    match location.code.as_deref() {
        Some(code) if !code.is_empty() => format!("{code} - {}", location.name),
        _ => location.name.clone(),
    }
}

pub(crate) async fn search_locations(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let locations = Location::query().get().await?;
    Ok(locations
        .into_iter()
        .filter(|location| location.is_active)
        .map(|location| (location.id, location_label(&location)))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

pub(crate) async fn label_location(id: u64) -> laravel::Result<Option<String>> {
    Ok(Location::find(id).await?.map(|location| location_label(&location)))
}

pub(crate) async fn search_vehicles(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let vehicles = Vehicle::query().filter(Vehicle::is_not_deleted()).get().await?;
    Ok(vehicles
        .into_iter()
        .filter(|vehicle| vehicle.is_active)
        .map(|vehicle| (vehicle.id, vehicle.plate_number))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

pub(crate) async fn label_vehicle(id: u64) -> laravel::Result<Option<String>> {
    Ok(Vehicle::find(id).await?.map(|vehicle| vehicle.plate_number))
}

pub(crate) async fn label_vehicle_values(values: Vec<String>) -> laravel::Result<Vec<(u64, String)>> {
    let ids = values
        .iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let vehicles = Vehicle::query().filter(Vehicle::id.is_in(ids)).get().await?;
    Ok(vehicles
        .into_iter()
        .map(|vehicle| (vehicle.id, vehicle.plate_number))
        .collect())
}

pub(crate) async fn search_drivers(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let keyword = search.trim().to_lowercase();
    let drivers = Driver::query().with(Driver::user).get().await?;
    Ok(drivers
        .into_iter()
        .filter(|driver| driver.user.is_active)
        .map(|driver| (driver.id, format!("{} (#{})", driver.user.name, driver.id)))
        .filter(|(_, label)| keyword.is_empty() || label.to_lowercase().contains(&keyword))
        .take(50)
        .collect())
}

pub(crate) async fn label_driver(id: u64) -> laravel::Result<Option<String>> {
    let Some(driver) = Driver::query().with(Driver::user).find(id).await? else {
        return Ok(None);
    };
    Ok(Some(format!("{} (#{})", driver.user.name, driver.id)))
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ImportOrderPackagesInput {
    pub file: String,
}

impl ImportOrderPackagesInput {
    const FILE: InputField<Self, String> = InputField::new("file");
}

#[derive(halogen::Action)]
pub struct DeleteDraftOrder;

impl halogen::Action<OrderResource> for DeleteDraftOrder {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Xóa đơn nháp")
            .icon(Icon::Delete)
            .color(Color::Danger)
            .requires_confirmation()
            .visible_with(|order| order.status() == OrderStatus::Draft)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::delete, Some(user), order).await
    }

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        orders::delete_draft(order.id).await?;
        Ok(ActionResult::success("Đã xóa đơn nháp."))
    }
}

#[derive(halogen::Action)]
pub struct ReplicateOrder;

impl halogen::Action<OrderResource> for ReplicateOrder {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition.label("Sao chép đơn").icon(Icon::Copy).color(Color::Gray)
    }

    async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(order: &mut Order, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let copy = orders::replicate(order.id, user).await?;
        Ok(ActionResult::success(format!(
            "Đã sao chép đơn thành {}",
            copy.order_code
        )))
    }
}

#[derive(halogen::Action)]
pub struct ImportOrderPackagesAction;

impl ResourceAction<OrderResource> for ImportOrderPackagesAction {
    type Input = ImportOrderPackagesInput;

    fn definition(
        definition: ActionDefinition<(), ImportOrderPackagesInput>,
    ) -> ActionDefinition<(), ImportOrderPackagesInput> {
        definition
            .label("Import cân kiện PCS/GW")
            .icon(Icon::Upload)
            .color(Color::Primary)
            .outlined()
            .schema((FileUpload::new(ImportOrderPackagesInput::FILE).label("Tệp Excel cân kiện"),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: ImportOrderPackagesInput) -> laravel::Result<ActionResult> {
        let _ = user;
        let disk = laravel::storage::default_disk()?;
        let bytes = disk.get(&input.file).await?;
        let report = import_order_packages(&bytes).await?;

        let message = if report.errors.is_empty() {
            format!("Đã nhập {} dòng cân kiện.", report.succeeded)
        } else {
            format!("Đã nhập {} dòng, {} dòng lỗi.", report.succeeded, report.errors.len())
        };

        Ok(ActionResult::success(message))
    }
}

#[derive(halogen::Input, Serialize, Deserialize, Clone)]
pub struct CreateOrderInput {
    pub area_id: u64,
    pub customer_id: u64,
    pub pickup_location_id: u64,
    pub planned_loading_at: Timestamp,
    #[serde(default)]
    pub cargo_name: Option<String>,
    #[serde(default = "default_cargo_type")]
    pub cargo_type: String,
    #[serde(default)]
    pub total_packages: Option<i32>,
    #[serde(default)]
    pub total_weight: Option<Decimal>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub is_return_load: bool,
    #[serde(default)]
    pub rate_type: Option<String>,
    #[serde(default)]
    pub pallet_count: Option<i32>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub delivery_location_ids: Vec<u64>,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
}

impl CreateOrderInput {
    const AREA_ID: InputField<Self, u64> = InputField::new("area_id");
    const CUSTOMER_ID: InputField<Self, u64> = InputField::new("customer_id");
    const PICKUP_LOCATION_ID: InputField<Self, u64> = InputField::new("pickup_location_id");
    const PLANNED_LOADING_AT: InputField<Self, Timestamp> = InputField::new("planned_loading_at");
    const CARGO_NAME: InputField<Self, Option<String>> = InputField::new("cargo_name");
    const CARGO_TYPE: InputField<Self, String> = InputField::new("cargo_type");
    const TOTAL_PACKAGES: InputField<Self, Option<i32>> = InputField::new("total_packages");
    const TOTAL_WEIGHT: InputField<Self, Option<Decimal>> = InputField::new("total_weight");
    const CHARGEABLE_WEIGHT: InputField<Self, Option<Decimal>> = InputField::new("chargeable_weight");
    const IS_RETURN_LOAD: InputField<Self, bool> = InputField::new("is_return_load");
    const RATE_TYPE: InputField<Self, Option<String>> = InputField::new("rate_type");
    const PALLET_COUNT: InputField<Self, Option<i32>> = InputField::new("pallet_count");
    const NOTES: InputField<Self, Option<String>> = InputField::new("notes");
    const DELIVERY_LOCATION_IDS: InputField<Self, Vec<u64>> = InputField::new("delivery_location_ids");
    const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
}

pub type CreateOrderHhhkInput = CreateOrderInput;
pub type CreateOrderHnInput = CreateOrderInput;

fn new_order_from_input(order_type: OrderType, input: &CreateOrderInput) -> NewOrder {
    NewOrder {
        order_type,
        area_id: input.area_id,
        customer_id: input.customer_id,
        planned_loading_at: input.planned_loading_at,
        cargo_name: input.cargo_name.clone(),
        cargo_type: parse_cargo_type(Some(&input.cargo_type)),
        total_packages: input.total_packages,
        total_weight: input.total_weight.clone(),
        chargeable_weight: input.chargeable_weight.clone(),
        is_return_load: input.is_return_load,
        rate_type: input.rate_type.clone(),
        pallet_count: input.pallet_count,
        notes: input.notes.clone(),
        pickups: vec![NewStop {
            location_id: Some(input.pickup_location_id),
            address: None,
        }],
        deliveries: input
            .delivery_location_ids
            .iter()
            .map(|location_id| NewStop {
                location_id: Some(*location_id),
                address: None,
            })
            .collect(),
    }
}

async fn create_order_for_action(
    order_type: OrderType,
    input: CreateOrderInput,
    user: &User,
) -> laravel::Result<Order> {
    let order = new_order_from_input(order_type, &input);
    let created = orders::create(order, user).await?;
    if let Some(vehicle_id) = input.vehicle_id {
        let assignment = Assignment {
            vehicle_id,
            driver_id: input.driver_id,
            chargeable_weight: None,
            pickup: None,
        };
        if let Err(error) = orders::assign(created.id, assignment, user).await {
            let _ = orders::delete_draft(created.id).await;
            return Err(error);
        }
    }
    Ok(created)
}

#[derive(halogen::Action)]
pub struct CreateOrderHhhkAction;

impl ResourceAction<OrderResource> for CreateOrderHhhkAction {
    type Input = CreateOrderHhhkInput;

    fn definition(definition: ActionDefinition<(), CreateOrderInput>) -> ActionDefinition<(), CreateOrderInput> {
        // Đặt `.outlined()` cho toàn bộ header action khi dùng `without_create_page`
        // vì Halogen 0.7.0 tách action có màu không outlined đầu tiên vào slot primary và bị ẩn khi `canCreate=false`.
        definition
            .label("Tạo đơn hàng không")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .outlined()
            .modal_width(Width::FourExtraLarge)
            .modal_heading("Tạo đơn hàng không")
            .modal_description("Tạo đơn hàng không cho khách hàng HHHK")
            .modal_submit_action_label("Tạo và Gửi")
            .schema((Tabs::new()
                .tab(
                    Tab::new("Thông tin đơn hàng").icon(Icon::FileText).columns(3).schema((
                        Select::new(CreateOrderInput::AREA_ID)
                            .label("Khu vực")
                            .search_results_with(search_areas)
                            .option_label_with(label_area)
                            .column_span_full()
                            .required(),
                        Select::new(CreateOrderInput::CUSTOMER_ID)
                            .label("Khách hàng")
                            .search_results_with(search_customers)
                            .option_label_with(label_customer)
                            .column_span_full()
                            .required(),
                        Select::new(CreateOrderInput::PICKUP_LOCATION_ID)
                            .label("Điểm nhận hàng")
                            .search_results_with(search_locations)
                            .option_label_with(label_location)
                            .required(),
                        DateTimePicker::new(CreateOrderInput::PLANNED_LOADING_AT)
                            .label("Thời gian dự kiến đóng hàng")
                            .native()
                            .without_seconds()
                            .required(),
                        Toggle::new(CreateOrderInput::IS_RETURN_LOAD)
                            .label("Chuyến quay đầu")
                            .default(false),
                        Select::new(CreateOrderInput::DELIVERY_LOCATION_IDS)
                            .label("Điểm giao hàng")
                            .multiple()
                            .search_results_with(search_locations)
                            .option_label_with(label_location)
                            .column_span_full()
                            .required(),
                        TextInput::new(CreateOrderInput::TOTAL_PACKAGES)
                            .label("Số kiện")
                            .integer(),
                        TextInput::new(CreateOrderInput::TOTAL_WEIGHT)
                            .label("Trọng lượng (tấn)")
                            .numeric(),
                        Textarea::new(CreateOrderInput::NOTES)
                            .label("Ghi chú")
                            .column_span_full(),
                    )),
                )
                .tab(
                    Tab::new("Phân xe và lái xe").icon(Icon::Truck).columns(2).schema((
                        Select::new(CreateOrderInput::VEHICLE_ID)
                            .label("Phương tiện")
                            .search_results_with(search_vehicles)
                            .option_label_with(label_vehicle),
                        Select::new(CreateOrderInput::DRIVER_ID)
                            .label("Lái xe")
                            .search_results_with(search_drivers)
                            .option_label_with(label_driver),
                    )),
                ),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateOrderHhhkInput) -> laravel::Result<ActionResult> {
        let created = create_order_for_action(OrderType::Hhhk, input, user).await?;
        Ok(ActionResult::success(format!(
            "Đơn hàng {} đã được tạo thành công.",
            created.order_code
        )))
    }
}

#[derive(halogen::Action)]
pub struct CreateOrderHnAction;

impl ResourceAction<OrderResource> for CreateOrderHnAction {
    type Input = CreateOrderHnInput;

    fn definition(definition: ActionDefinition<(), CreateOrderInput>) -> ActionDefinition<(), CreateOrderInput> {
        definition
            .label("Tạo đơn hàng ngoài")
            .icon(Icon::Upload)
            .color(Color::Success)
            .outlined()
            .modal_width(Width::FiveExtraLarge)
            .modal_heading("Tạo đơn hàng ngoài")
            .modal_description("Tạo đơn hàng ngoài cho khách hàng")
            .modal_submit_action_label("Tạo và Gửi")
            .schema((Tabs::new()
                .tab(
                    Tab::new("Thông tin đơn hàng").icon(Icon::FileText).columns(4).schema((
                        Select::new(CreateOrderInput::AREA_ID)
                            .label("Khu vực")
                            .search_results_with(search_areas)
                            .option_label_with(label_area)
                            .column_span_full()
                            .required(),
                        Select::new(CreateOrderInput::CUSTOMER_ID)
                            .label("Khách hàng")
                            .search_results_with(search_customers)
                            .option_label_with(label_customer)
                            .column_span_full()
                            .required(),
                        Select::new(CreateOrderInput::CARGO_TYPE)
                            .label("Loại hàng")
                            .options([("GCR", "Hàng thường (GCR)"), ("DGR", "Hàng nguy hiểm (DGR)")])
                            .default("GCR")
                            .column_span_full(),
                        Select::new(CreateOrderInput::PICKUP_LOCATION_ID)
                            .label("Điểm nhận hàng")
                            .search_results_with(search_locations)
                            .option_label_with(label_location)
                            .column_span(2)
                            .required(),
                        DateTimePicker::new(CreateOrderInput::PLANNED_LOADING_AT)
                            .label("Thời gian dự kiến đóng hàng")
                            .native()
                            .without_seconds()
                            .required(),
                        Toggle::new(CreateOrderInput::IS_RETURN_LOAD)
                            .label("Chuyến quay đầu")
                            .default(false),
                        Select::new(CreateOrderInput::DELIVERY_LOCATION_IDS)
                            .label("Điểm giao hàng")
                            .multiple()
                            .search_results_with(search_locations)
                            .option_label_with(label_location)
                            .column_span_full()
                            .required(),
                        TextInput::new(CreateOrderInput::CARGO_NAME)
                            .label("Tên hàng hoá")
                            .max_length(255),
                        TextInput::new(CreateOrderInput::TOTAL_PACKAGES)
                            .label("Số kiện")
                            .integer(),
                        TextInput::new(CreateOrderInput::TOTAL_WEIGHT)
                            .label("Trọng lượng (tấn)")
                            .numeric(),
                        Select::new(CreateOrderInput::CHARGEABLE_WEIGHT)
                            .label("Tải trọng tính cước")
                            .options([
                                ("1.25", "1.25"),
                                ("1.5", "1.5"),
                                ("2.5", "2.5"),
                                ("3.5", "3.5"),
                                ("5", "5"),
                                ("7", "7"),
                                ("8", "8"),
                                ("10", "10"),
                                ("14", "14"),
                            ]),
                        TextInput::new(CreateOrderInput::RATE_TYPE)
                            .label("Loại hình tính cước")
                            .max_length(255),
                        TextInput::new(CreateOrderInput::PALLET_COUNT)
                            .label("Số pallet")
                            .integer(),
                        Textarea::new(CreateOrderInput::NOTES)
                            .label("Ghi chú")
                            .column_span_full(),
                    )),
                )
                .tab(
                    Tab::new("Phân xe và lái xe").icon(Icon::Truck).columns(2).schema((
                        Select::new(CreateOrderInput::VEHICLE_ID)
                            .label("Phương tiện")
                            .search_results_with(search_vehicles)
                            .option_label_with(label_vehicle),
                        Select::new(CreateOrderInput::DRIVER_ID)
                            .label("Lái xe")
                            .search_results_with(search_drivers)
                            .option_label_with(label_driver),
                    )),
                ),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateOrderHnInput) -> laravel::Result<ActionResult> {
        let created = create_order_for_action(OrderType::External, input, user).await?;
        Ok(ActionResult::success(format!(
            "Đơn hàng ngoài {} đã được tạo thành công.",
            created.order_code
        )))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CreateBulkOrdersInput {
    pub count: u8,
    pub area_id: u64,
    pub customer_id: u64,
    pub pickup_location_id: u64,
    pub planned_loading_at: Timestamp,
    #[serde(default)]
    pub cargo_name: Option<String>,
    #[serde(default = "default_cargo_type")]
    pub cargo_type: String,
    #[serde(default)]
    pub total_packages: Option<i32>,
    #[serde(default)]
    pub total_weight: Option<Decimal>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub delivery_location_ids: Vec<u64>,
}

impl CreateBulkOrdersInput {
    const COUNT: InputField<Self, u8> = InputField::new("count");
    const AREA_ID: InputField<Self, u64> = InputField::new("area_id");
    const CUSTOMER_ID: InputField<Self, u64> = InputField::new("customer_id");
    const PICKUP_LOCATION_ID: InputField<Self, u64> = InputField::new("pickup_location_id");
    const PLANNED_LOADING_AT: InputField<Self, Timestamp> = InputField::new("planned_loading_at");
    const CARGO_NAME: InputField<Self, Option<String>> = InputField::new("cargo_name");
    const CARGO_TYPE: InputField<Self, String> = InputField::new("cargo_type");
    const TOTAL_PACKAGES: InputField<Self, Option<i32>> = InputField::new("total_packages");
    const TOTAL_WEIGHT: InputField<Self, Option<Decimal>> = InputField::new("total_weight");
    const CHARGEABLE_WEIGHT: InputField<Self, Option<Decimal>> = InputField::new("chargeable_weight");
    const NOTES: InputField<Self, Option<String>> = InputField::new("notes");
    const DELIVERY_LOCATION_IDS: InputField<Self, Vec<u64>> = InputField::new("delivery_location_ids");
}

#[derive(halogen::Action)]
pub struct CreateBulkOrdersAction;

impl ResourceAction<OrderResource> for CreateBulkOrdersAction {
    type Input = CreateBulkOrdersInput;

    fn definition(
        definition: ActionDefinition<(), CreateBulkOrdersInput>,
    ) -> ActionDefinition<(), CreateBulkOrdersInput> {
        definition
            .label("Tạo nhiều đơn hàng")
            .icon(Icon::Copy)
            .color(Color::Gray)
            .outlined()
            .modal_width(Width::FiveExtraLarge)
            .modal_heading("Tạo nhiều đơn hàng")
            .modal_description("Tạo nhiều đơn hàng cùng tuyến trong một lần xác nhận")
            .modal_submit_action_label("Tạo")
            .schema((Tabs::new().tab(
                Tab::new("Thông tin đơn hàng").columns(2).schema((
                    TextInput::new(CreateBulkOrdersInput::COUNT)
                        .label("Số bản ghi cần tạo")
                        .integer()
                        .required(),
                    Select::new(CreateBulkOrdersInput::AREA_ID)
                        .label("Khu vực")
                        .search_results_with(search_areas)
                        .option_label_with(label_area)
                        .required(),
                    Select::new(CreateBulkOrdersInput::CUSTOMER_ID)
                        .label("Khách hàng")
                        .search_results_with(search_customers)
                        .option_label_with(label_customer)
                        .required(),
                    Select::new(CreateBulkOrdersInput::PICKUP_LOCATION_ID)
                        .label("Điểm nhận hàng")
                        .search_results_with(search_locations)
                        .option_label_with(label_location)
                        .required(),
                    Select::new(CreateBulkOrdersInput::DELIVERY_LOCATION_IDS)
                        .label("Điểm giao hàng")
                        .multiple()
                        .search_results_with(search_locations)
                        .option_label_with(label_location)
                        .column_span_full(),
                    Select::new(CreateBulkOrdersInput::CARGO_TYPE)
                        .label("Loại hàng")
                        .options([("GCR", "Hàng thường (GCR)"), ("DGR", "Hàng nguy hiểm (DGR)")])
                        .default("GCR"),
                    DateTimePicker::new(CreateBulkOrdersInput::PLANNED_LOADING_AT)
                        .label("Thời gian dự kiến đóng hàng")
                        .native()
                        .without_seconds()
                        .required(),
                    TextInput::new(CreateBulkOrdersInput::CARGO_NAME)
                        .label("Tên hàng hoá")
                        .max_length(255),
                    TextInput::new(CreateBulkOrdersInput::TOTAL_PACKAGES)
                        .label("Số kiện")
                        .integer(),
                    TextInput::new(CreateBulkOrdersInput::TOTAL_WEIGHT)
                        .label("Trọng lượng (tấn)")
                        .numeric(),
                    TextInput::new(CreateBulkOrdersInput::CHARGEABLE_WEIGHT)
                        .label("Tải trọng tính cước")
                        .numeric(),
                    Textarea::new(CreateBulkOrdersInput::NOTES)
                        .label("Ghi chú")
                        .column_span_full(),
                )),
            ),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateBulkOrdersInput) -> laravel::Result<ActionResult> {
        let base = NewOrder {
            order_type: OrderType::Hhhk,
            area_id: input.area_id,
            customer_id: input.customer_id,
            planned_loading_at: input.planned_loading_at,
            cargo_name: input.cargo_name,
            cargo_type: parse_cargo_type(Some(&input.cargo_type)),
            total_packages: input.total_packages,
            total_weight: input.total_weight,
            chargeable_weight: input.chargeable_weight,
            is_return_load: false,
            rate_type: None,
            pallet_count: None,
            notes: input.notes,
            pickups: vec![NewStop {
                location_id: Some(input.pickup_location_id),
                address: None,
            }],
            deliveries: input
                .delivery_location_ids
                .iter()
                .map(|location_id| NewStop {
                    location_id: Some(*location_id),
                    address: None,
                })
                .collect(),
        };
        let created = orders::create_bulk(
            CreateBulkOrders {
                count: input.count,
                base,
            },
            user,
        )
        .await?;
        Ok(ActionResult::success(format!("Đã tạo {} đơn hàng.", created.len())))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct AssignTransportInput {
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub pickup_location_id: Option<u64>,
}

impl AssignTransportInput {
    const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const CHARGEABLE_WEIGHT: InputField<Self, Option<Decimal>> = InputField::new("chargeable_weight");
    const PICKUP_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("pickup_location_id");
}

#[derive(halogen::Action)]
pub struct AssignTransportAction;

impl halogen::Action<OrderResource> for AssignTransportAction {
    type Input = AssignTransportInput;

    fn definition(
        definition: ActionDefinition<Order, AssignTransportInput>,
    ) -> ActionDefinition<Order, AssignTransportInput> {
        definition
            .label("Gán lái, xe")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .modal_heading("Gán lái, xe")
            .modal_description("Gán phương tiện và lái xe cho đơn hàng")
            .modal_submit_action_label("Gán và Gửi")
            .visible_with(|order| order.status() == OrderStatus::Draft)
            .fill_with(|order, _: &User| {
                let trip = order.trip.try_loaded().and_then(Option::as_ref);
                AssignTransportInput {
                    vehicle_id: trip.map(|trip| trip.vehicle_id),
                    driver_id: trip.and_then(|trip| trip.driver_id),
                    chargeable_weight: order.chargeable_weight.clone(),
                    pickup_location_id: None,
                }
            })
            .schema((
                Select::new(AssignTransportInput::VEHICLE_ID)
                    .label("Phương tiện")
                    .search_results_with(search_vehicles)
                    .option_label_with(label_vehicle)
                    .required(),
                Select::new(AssignTransportInput::DRIVER_ID)
                    .label("Lái xe")
                    .search_results_with(search_drivers)
                    .option_label_with(label_driver),
                TextInput::new(AssignTransportInput::CHARGEABLE_WEIGHT)
                    .label("Tải trọng tính cước")
                    .numeric(),
                Select::new(AssignTransportInput::PICKUP_LOCATION_ID)
                    .label("Điểm nhận hàng bổ sung")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
            ))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::update, Some(user), order).await
    }

    async fn handle(order: &mut Order, user: &User, input: AssignTransportInput) -> laravel::Result<ActionResult> {
        let Some(vehicle_id) = input.vehicle_id else {
            return Ok(ActionResult::danger("Vui lòng chọn phương tiện."));
        };
        let pickup = input.pickup_location_id.map(|location_id| NewStop {
            location_id: Some(location_id),
            address: None,
        });
        orders::assign(
            order.id,
            Assignment {
                vehicle_id,
                driver_id: input.driver_id,
                chargeable_weight: input.chargeable_weight,
                pickup,
            },
            user,
        )
        .await?;
        orders::send(order.id).await?;
        Ok(ActionResult::success("Đã gán xe và gửi lệnh chuyến."))
    }
}

#[derive(halogen::Action)]
pub struct SendOrderAction;

impl halogen::Action<OrderResource> for SendOrderAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Gửi lệnh")
            .icon(Icon::Upload)
            .color(Color::Success)
            .requires_confirmation()
            .modal_heading("Xác nhận gửi lệnh")
            .modal_description("Bạn chắc chắn muốn gửi lệnh cho đơn hàng này không?")
            .modal_submit_action_label("Gửi")
            .visible_with(|order| order.status() == OrderStatus::Assigned)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::update, Some(user), order).await
    }

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        orders::send(order.id).await?;
        Ok(ActionResult::success("Đã gửi lệnh chuyến."))
    }
}

#[derive(halogen::Action)]
pub struct UnsendOrderAction;

impl halogen::Action<OrderResource> for UnsendOrderAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Thu hồi lệnh")
            .icon(Icon::Copy)
            .color(Color::Warning)
            .requires_confirmation()
            .visible_with(|order| {
                order.status() == OrderStatus::Sent
                    && order
                        .trip
                        .as_ref()
                        .is_some_and(|trip| trip.status == crate::models::TripStatus::Pending)
            })
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::update, Some(user), order).await
    }

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        orders::recall(order.id).await?;
        Ok(ActionResult::success("Đã thu hồi lệnh về trạng thái Nháp."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CancelOrderInput {
    pub reason: String,
}

impl CancelOrderInput {
    const REASON: InputField<Self, String> = InputField::new("reason");
}

#[derive(halogen::Action)]
pub struct CancelOrderAction;

impl halogen::Action<OrderResource> for CancelOrderAction {
    type Input = CancelOrderInput;

    fn definition(definition: ActionDefinition<Order, CancelOrderInput>) -> ActionDefinition<Order, CancelOrderInput> {
        definition
            .label("Huỷ đơn")
            .icon(Icon::X)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_heading("Huỷ đơn hàng")
            .modal_description("Nhập lý do trước khi huỷ đơn hàng")
            .modal_submit_action_label("Huỷ chuyến")
            .visible_with(|order| !matches!(order.status(), OrderStatus::Completed | OrderStatus::Cancelled))
            .schema((Textarea::new(CancelOrderInput::REASON).label("Lý do huỷ").required(),))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::update, Some(user), order).await
    }

    async fn handle(order: &mut Order, _user: &User, input: CancelOrderInput) -> laravel::Result<ActionResult> {
        orders::cancel(order.id, Some(input.reason)).await?;
        Ok(ActionResult::success("Đã hủy đơn hàng."))
    }
}

#[derive(halogen::Action)]
pub struct CreateReturnTripAction;

impl halogen::Action<OrderResource> for CreateReturnTripAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Tạo quay đầu")
            .icon(Icon::Copy)
            .color(Color::Warning)
            .requires_confirmation()
            .modal_heading("Xác nhận tạo chuyến quay đầu")
            .modal_description("Tạo đơn mới với điểm đi/đến đảo ngược, đánh dấu là chuyến quay đầu.")
            .visible_with(|order| order.status() == OrderStatus::Completed && !order.is_return_load)
    }

    async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::create, Some(user), ()).await
    }

    async fn handle(order: &mut Order, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let created = orders::create_return_from(order.id, user).await?;
        Ok(ActionResult::success(format!(
            "Đơn quay đầu {} đã được tạo.",
            created.order_code
        )))
    }
}

#[derive(halogen::Action)]
pub struct CopyOrderTransportInfoAction;

impl halogen::Action<OrderResource> for CopyOrderTransportInfoAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Copy thông tin xe+lái")
            .icon(Icon::Copy)
            .color(Color::Gray)
            .visible_with(|order| order.trip.is_some())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::view, Some(user), order).await
    }

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let info = orders::format_transport_info(order.id).await?;
        Ok(
            ActionResult::success(Notification::new("Đã copy thông tin").body(info.clone()))
                .data(serde_json::json!({ "text": info })),
        )
    }
}

#[derive(halogen::Action)]
pub struct BulkSendOrderAction;

impl BulkCollectionAction<OrderResource> for BulkSendOrderAction {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .label("Gửi lệnh hàng loạt")
            .icon(Icon::Upload)
            .color(Color::Warning)
            .requires_confirmation()
            .modal_heading("Xác nhận gửi lệnh hàng loạt")
            .modal_description("Bạn chắc chắn muốn gửi lệnh cho các đơn hàng đã chọn?")
            .modal_submit_action_label("Gửi")
            .deselect_records_after_completion()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::update, Some(user), order).await
    }

    async fn handle(records: &mut [Order], user: &User, _input: &()) -> laravel::Result<ActionResult> {
        let ids = records.iter().map(|order| order.id).collect::<Vec<_>>();
        let report = orders::bulk_send(&ids, user).await?;
        let message = if report.failed.is_empty() {
            format!("Đã gửi lệnh cho {} đơn hàng.", report.succeeded.len())
        } else {
            format!("Đã gửi lệnh cho {}/{} đơn hàng.", report.succeeded.len(), ids.len())
        };
        Ok(ActionResult::success(message))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportOrdersInput {
    #[serde(default)]
    pub date_from: Option<Date>,
    #[serde(default)]
    pub date_to: Option<Date>,
    #[serde(default)]
    pub order_type: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default)]
    pub customer_id: Option<u64>,
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub show_mine_only: bool,
}

impl ExportOrdersInput {
    const DATE_FROM: InputField<Self, Option<Date>> = InputField::new("date_from");
    const DATE_TO: InputField<Self, Option<Date>> = InputField::new("date_to");
    const ORDER_TYPE: InputField<Self, Option<String>> = InputField::new("order_type");
    const STATUS: InputField<Self, Option<String>> = InputField::new("status");
    const PLACE: InputField<Self, Option<String>> = InputField::new("place");
    const CUSTOMER_ID: InputField<Self, Option<u64>> = InputField::new("customer_id");
    const SEARCH: InputField<Self, Option<String>> = InputField::new("search");
    const SHOW_MINE_ONLY: InputField<Self, bool> = InputField::new("show_mine_only");
}

fn export_status_filter(status: &str) -> Option<Option<OrderStatus>> {
    match status {
        "" | "all" | "active" => Some(None),
        "draft" => Some(Some(OrderStatus::Draft)),
        "assigned" => Some(Some(OrderStatus::Assigned)),
        "sent" => Some(Some(OrderStatus::Sent)),
        "in_transit" => Some(Some(OrderStatus::InTransit)),
        "driver_swap" | "handover" => Some(Some(OrderStatus::Handover)),
        "completed" => Some(Some(OrderStatus::Completed)),
        "cancelled" => Some(Some(OrderStatus::Cancelled)),
        _ => None,
    }
}

async fn export_orders_xlsx(input: &ExportOrdersInput, user: &User) -> laravel::Result<Vec<u8>> {
    let mut query = Order::query().with((Order::trip, Order::customer, Order::area, Order::creator));

    if let Some(from) = input.date_from {
        query = query.filter(Order::planned_loading_at.ge(vn_day_start(from)));
    }
    if let Some(to) = input.date_to {
        let end = to.plus(1.day());
        query = query.filter(Order::planned_loading_at.lt(vn_day_start(end)));
    }
    if let Some(order_type) = input.order_type.as_deref() {
        match order_type {
            "HHHK" => query = query.filter(Order::order_type.eq(OrderType::Hhhk)),
            "external" => query = query.filter(Order::order_type.eq(OrderType::External)),
            _ => {}
        }
    }
    if let Some(status) = input.status.as_deref().and_then(export_status_filter).flatten() {
        query = Order::apply_status_filter(query, status);
    }
    if let Some(place) = input.place.as_deref().map(str::trim).filter(|value| !value.is_empty())
        && let Some(area) = Area::query().filter(Area::code.eq(place)).first().await?
    {
        query = query.filter(Order::area_id.eq(area.id));
    }
    if let Some(customer_id) = input.customer_id {
        query = query.filter(Order::customer_id.eq(customer_id));
    }
    if let Some(search) = input.search.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        let pattern = format!("%{}%", search.to_lowercase());
        let condition: laravel::db::Condition = db::raw!(
            "lower(orders.order_code) LIKE {pattern} OR lower(COALESCE(orders.cargo_name, '')) LIKE {pattern}"
        )
        .into();
        query = query.filter(condition);
    }
    if input.show_mine_only {
        query = query.filter(Order::created_by.eq(user.id));
    }

    let orders = query.order_by(Order::planned_loading_at.desc()).get().await?;
    let rows = orders
        .iter()
        .map(|order| {
            vec![
                order.order_code.clone(),
                match order.order_type {
                    OrderType::Hhhk => "HHHK".to_owned(),
                    OrderType::External => "Hàng ngoài".to_owned(),
                },
                order.customer.code.clone(),
                order.customer.name.clone(),
                order.area.code.clone(),
                order.status().label_vi().to_owned(),
                order.planned_loading_at.map(|at| at.to_string()).unwrap_or_default(),
                order.total_packages.map(|value| value.to_string()).unwrap_or_default(),
                order.total_weight.as_ref().map(ToString::to_string).unwrap_or_default(),
                order.notes.clone().unwrap_or_default(),
            ]
        })
        .collect::<Vec<_>>();
    let headers = [
        "Mã đơn",
        "Loại đơn",
        "Mã khách",
        "Khách hàng",
        "Khu vực",
        "Trạng thái",
        "Giờ đóng hàng",
        "Số kiện",
        "Trọng lượng",
        "Ghi chú",
    ];
    export_simple_table_xlsx(&headers, &rows)
}

#[derive(halogen::Action)]
pub struct ExportOrdersExcelAction;

impl ResourceAction<OrderResource> for ExportOrdersExcelAction {
    type Input = ExportOrdersInput;

    fn definition(definition: ActionDefinition<(), ExportOrdersInput>) -> ActionDefinition<(), ExportOrdersInput> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_width(Width::TwoExtraLarge)
            .modal_heading("Xuất Excel danh sách đơn hàng")
            .modal_description("Tùy chọn bộ lọc dữ liệu đơn hàng trước khi xuất file Excel.")
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                DatePicker::new(ExportOrdersInput::DATE_FROM).label("Từ ngày (ngày bốc hàng)"),
                DatePicker::new(ExportOrdersInput::DATE_TO).label("Đến ngày (ngày bốc hàng)"),
                Select::new(ExportOrdersInput::ORDER_TYPE)
                    .label("Loại đơn hàng")
                    .options([
                        ("all", "Tất cả loại đơn"),
                        ("HHHK", "Hàng hóa hàng không"),
                        ("external", "Hàng ngoài"),
                    ]),
                Select::new(ExportOrdersInput::STATUS).label("Trạng thái đơn").options([
                    ("all", "Tất cả (gồm hoàn thành & hủy)"),
                    ("active", "Đang xử lý (trừ hoàn thành & hủy)"),
                    ("draft", "Nháp"),
                    ("assigned", "Đã gán"),
                    ("sent", "Đã gửi"),
                    ("in_transit", "Đang vận chuyển"),
                    ("driver_swap", "Đảo lái"),
                    ("completed", "Hoàn thành"),
                    ("cancelled", "Hủy"),
                ]),
                TextInput::new(ExportOrdersInput::PLACE)
                    .label("Khu vực")
                    .max_length(64)
                    .placeholder("Mã khu vực, ví dụ NBA"),
                TextInput::new(ExportOrdersInput::CUSTOMER_ID)
                    .label("Mã khách hàng")
                    .integer(),
                TextInput::new(ExportOrdersInput::SEARCH)
                    .label("Từ khóa tìm kiếm")
                    .placeholder("Mã đơn, hàng hóa..."),
                Toggle::new(ExportOrdersInput::SHOW_MINE_ONLY)
                    .label("Chỉ xuất đơn của tôi")
                    .default(false),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(OrderPolicy::view_any, Some(user), ()).await
    }

    async fn handle(_user: &User, input: ExportOrdersInput) -> laravel::Result<ActionResult> {
        let query = order_export_query(&input);
        let url = if query.is_empty() {
            "/admin/orders/export".to_owned()
        } else {
            format!("/admin/orders/export?{query}")
        };
        Ok(ActionResult::none().redirect(url))
    }
}

#[laravel::query]
#[derive(Clone, Debug, Default)]
pub struct OrderExportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub order_type: Option<String>,
    pub status: Option<String>,
    pub place: Option<String>,
    pub customer_id: Option<u64>,
    pub search: Option<String>,
    pub show_mine_only: Option<bool>,
}

/// Route xuất Excel danh sách đơn hàng theo bộ lọc query string.
pub async fn export_excel_route(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<OrderExportQuery>,
) -> laravel::Result<Download> {
    Ability::check(OrderPolicy::view_any, Some(&user), ())
        .await?
        .authorize()?;
    let input = ExportOrdersInput {
        date_from: query.date_from.as_deref().and_then(|value| value.parse().ok()),
        date_to: query.date_to.as_deref().and_then(|value| value.parse().ok()),
        order_type: query.order_type,
        status: query.status,
        place: query.place,
        customer_id: query.customer_id,
        search: query.search,
        show_mine_only: query.show_mine_only.unwrap_or(false),
    };
    let bytes = export_orders_xlsx(&input, &user).await?;
    Ok(Download::new("don-hang.xlsx", bytes))
}

pub(crate) async fn label_driver_values(values: Vec<String>) -> laravel::Result<Vec<(u64, String)>> {
    let ids = values
        .iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let drivers = Driver::query()
        .filter(Driver::id.is_in(ids))
        .with(Driver::user)
        .get()
        .await?;
    Ok(drivers
        .into_iter()
        .map(|driver| (driver.id, format!("{} (#{})", driver.user.name, driver.id)))
        .collect())
}

fn status_options() -> Vec<(&'static str, &'static str)> {
    [
        OrderStatus::Draft,
        OrderStatus::Assigned,
        OrderStatus::Sent,
        OrderStatus::InTransit,
        OrderStatus::Handover,
        OrderStatus::Completed,
        OrderStatus::Cancelled,
    ]
    .into_iter()
    .map(|status| (status.key(), status.label_vi()))
    .collect()
}

pub(crate) fn filter_single(table_query: Option<&TableQuery>, name: &str) -> Option<String> {
    table_query
        .and_then(|query| query.filters.get(name))
        .and_then(|value| value.as_str())
        .map(str::to_owned)
}

pub(crate) fn filter_list(table_query: Option<&TableQuery>, name: &str) -> Vec<String> {
    table_query
        .and_then(|query| query.filters.get(name))
        .map(|value| value.values().to_vec())
        .unwrap_or_default()
}

pub(crate) fn parse_date_range(raw: &str) -> (Option<Date>, Option<Date>) {
    let Some((from, until)) = raw.split_once("..") else {
        return (None, None);
    };
    (from.trim().parse::<Date>().ok(), until.trim().parse::<Date>().ok())
}

fn apply_order_input_filters(
    mut query: Builder<Order>,
    table_query: Option<&TableQuery>,
    user: Option<&User>,
) -> Builder<Order> {
    if let Some(order_type) = filter_single(table_query, "order_type") {
        match order_type.as_str() {
            "HHHK" => query = query.filter(Order::order_type.eq(OrderType::Hhhk)),
            "external" => query = query.filter(Order::order_type.eq(OrderType::External)),
            _ => {}
        }
    }
    let area_ids = filter_list(table_query, "area_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if !area_ids.is_empty() {
        query = query.filter(Order::area_id.is_in(area_ids));
    }
    let customer_ids = filter_list(table_query, "customer_id")
        .into_iter()
        .filter_map(|value| value.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if !customer_ids.is_empty() {
        query = query.filter(Order::customer_id.is_in(customer_ids));
    }
    if let Some(range) = filter_single(table_query, "planned_loading_at") {
        let (from, to) = parse_date_range(&range);
        if let Some(from) = from {
            query = query.filter(Order::planned_loading_at.ge(vn_day_start(from)));
        }
        if let Some(to) = to {
            query = query.filter(Order::planned_loading_at.lt(vn_day_start(to.plus(1.day()))));
        }
    }
    let mine = table_query
        .and_then(|query| query.filters.get("mine"))
        .is_some_and(|value| value.is_on());
    if mine && let Some(user) = user {
        query = query.filter(Order::created_by.eq(user.id));
    }
    query
}

fn order_status_color(status: OrderStatus) -> Color {
    match status {
        OrderStatus::Draft => Color::Gray,
        OrderStatus::Assigned => Color::Info,
        OrderStatus::Sent => Color::Primary,
        OrderStatus::InTransit => Color::Warning,
        OrderStatus::Handover => Color::Warning,
        OrderStatus::Completed => Color::Success,
        OrderStatus::Cancelled => Color::Danger,
    }
}

fn order_vehicle_driver_text(order: &Order) -> String {
    let Some(trip) = order.trip.as_ref() else {
        return "—".to_owned();
    };
    let driver = trip
        .driver
        .as_ref()
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
        .unwrap_or_else(|| "—".to_owned());
    format!("{} / {driver}", trip.vehicle.plate_number)
}

fn order_route_text(order: &Order) -> String {
    let mut stops = order.stops.iter().collect::<Vec<_>>();
    stops.sort_by_key(|stop| (stop.sequence, stop.id));
    let stop_label = |stop: &RouteStop| {
        stop.location
            .as_ref()
            .map(location_label)
            .or_else(|| stop.address.clone())
            .unwrap_or_else(|| "—".to_owned())
    };
    let pickups = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .map(|stop| stop_label(stop))
        .collect::<Vec<_>>();
    let deliveries = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .map(|stop| stop_label(stop))
        .collect::<Vec<_>>();
    match (pickups.is_empty(), deliveries.is_empty()) {
        (true, true) => "—".to_owned(),
        (true, false) => deliveries.join(", "),
        (false, true) => pickups.join(", "),
        (false, false) => format!("{} → {}", pickups.join(", "), deliveries.join(", ")),
    }
}

fn order_packages_weight_text(order: &Order) -> String {
    let packages = order
        .total_packages
        .map_or_else(|| "—".to_owned(), |count| format!("{count} kiện"));
    let weight = order
        .total_weight
        .as_ref()
        .map_or_else(|| "—".to_owned(), |weight| format!("{weight} t"));
    format!("{packages} / {weight}")
}

fn order_chargeable_weight_text(order: &Order) -> String {
    match &order.chargeable_weight {
        Some(weight) => weight.to_string(),
        None if order.order_type == OrderType::External => "Chưa nhập".to_owned(),
        None => "—".to_owned(),
    }
}

#[derive(Widget)]
pub struct OrderStatsOverviewWidget;

impl Widget for OrderStatsOverviewWidget {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;
    const HEADING: Option<&'static str> = Some("Thống kê đơn hàng");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let query = apply_order_input_filters(
            context.scope::<Order>(Order::query()),
            context.table_query(),
            Some(context.user()),
        );
        let total = query.clone().count().await?;
        let pending = Order::apply_status_filter(query.clone(), OrderStatus::Draft)
            .count()
            .await?;
        let sent = Order::apply_status_filter(query.clone(), OrderStatus::Sent)
            .count()
            .await?;
        let in_transit = Order::apply_status_filter(query.clone(), OrderStatus::InTransit)
            .count()
            .await?;
        let completed = Order::apply_status_filter(query, OrderStatus::Completed)
            .count()
            .await?;
        let transporting = sent + in_transit;
        Ok(StatsOverviewWidget::new([
            Stat::new("Tổng đơn", i64::try_from(total).unwrap_or(i64::MAX))
                .icon(Icon::FileText)
                .color(Color::Primary)
                .description("7 ngày gần nhất"),
            Stat::new("Chờ điều phối", i64::try_from(pending).unwrap_or(i64::MAX))
                .icon(Icon::Clock)
                .color(Color::Warning)
                .description("Đơn chưa hoàn tất phân xe"),
            Stat::new("Đang vận chuyển", i64::try_from(transporting).unwrap_or(i64::MAX))
                .icon(Icon::Truck)
                .color(Color::Info)
                .description("Đơn đang trên đường"),
            Stat::new("Hoàn thành", i64::try_from(completed).unwrap_or(i64::MAX))
                .icon(Icon::Check)
                .color(Color::Success)
                .description("Đơn đã chốt xong"),
        ]))
    }
}

#[derive(Clone, Debug, Default, halogen::Input, Serialize, Deserialize)]
pub struct OrderDeliveryStopRow {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub location_id: Option<u64>,
    #[serde(default)]
    pub address: Option<String>,
}

impl OrderDeliveryStopRow {
    pub const ID: InputField<Self, Option<u64>> = InputField::new("id");
    pub const LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("location_id");
    pub const ADDRESS: InputField<Self, Option<String>> = InputField::new("address");
}

#[derive(Clone, Debug, Default, halogen::Input, Serialize, Deserialize)]
pub struct OrderInput {
    #[serde(default)]
    pub delivery_stops: Json<Vec<OrderDeliveryStopRow>>,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub extra_pickup_location_id: Option<u64>,
    #[serde(default)]
    pub bill_of_lading_no: Option<String>,
}

impl OrderInput {
    pub const DELIVERY_STOPS: InputField<Self, Json<Vec<OrderDeliveryStopRow>>> = InputField::new("delivery_stops");
    pub const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
    pub const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    pub const EXTRA_PICKUP_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("extra_pickup_location_id");
    pub const BILL_OF_LADING_NO: InputField<Self, Option<String>> = InputField::new("bill_of_lading_no");
}

fn order_delivery_stops_repeater() -> Repeater<Order, OrderDeliveryStopRow> {
    Repeater::new(OrderInput::DELIVERY_STOPS)
        .label("Điểm giao hàng")
        .add_action_label("Thêm điểm giao hàng")
        .without_reordering()
        .compact()
        .column_span_full()
        .table([
            TableColumn::new("Mã").hidden_header_label(),
            TableColumn::new("Điểm giao hàng"),
            TableColumn::new("Địa chỉ"),
        ])
        .schema(|item: Form<OrderDeliveryStopRow>| {
            item.columns(3).components((
                Hidden::new(OrderDeliveryStopRow::ID),
                Select::new(OrderDeliveryStopRow::LOCATION_ID)
                    .label("Điểm giao hàng")
                    .search_results_with(search_locations)
                    .option_label_with(label_location),
                TextInput::new(OrderDeliveryStopRow::ADDRESS)
                    .label("Địa chỉ")
                    .max_length(255),
            ))
        })
}

async fn sync_order_delivery_stops(order_id: u64, rows: &[OrderDeliveryStopRow]) -> laravel::Result<()> {
    let existing = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id) & RouteStop::kind.eq(StopKind::Delivery))
        .order_by(RouteStop::sequence.asc())
        .order_by(RouteStop::id.asc())
        .get()
        .await?;
    let existing_by_id: HashMap<u64, RouteStop> = existing.iter().map(|stop| (stop.id, stop.clone())).collect();
    let mut kept_ids = HashSet::new();
    for row in rows.iter() {
        if let Some(id) = row.id {
            if !existing_by_id.contains_key(&id) {
                return Err(InvalidInput::new()
                    .with("delivery_stops", "Điểm giao hàng không thuộc đơn này.")
                    .into());
            }
            kept_ids.insert(id);
        }
    }
    for (index, stop) in existing.iter().enumerate() {
        if !kept_ids.contains(&stop.id) {
            stop.clone().delete().await?;
        } else {
            let mut stop = stop.clone();
            let temp_sequence = i16::try_from(index + 1).map_err(|_| laravel::Error::msg("too many route stops"))?;
            update!(stop {
                sequence: -temp_sequence,
            })
            .await?;
        }
    }
    for (index, row) in rows.iter().enumerate() {
        let sequence = i16::try_from(index + 1).map_err(|_| laravel::Error::msg("too many route stops"))?;
        let address = row
            .address
            .as_deref()
            .map(str::trim)
            .filter(|address| !address.is_empty())
            .map(str::to_owned);
        if row.location_id.is_none() && address.is_none() {
            return Err(InvalidInput::new()
                .with("delivery_stops", "Mỗi điểm giao hàng phải có địa điểm hoặc địa chỉ.")
                .into());
        }
        if let Some(id) = row.id {
            let mut stop = existing_by_id
                .get(&id)
                .cloned()
                .ok_or_else(|| InvalidInput::new().with("delivery_stops", "Điểm giao hàng không thuộc đơn này."))?;
            update!(stop {
                location_id: row.location_id,
                address: address.clone(),
                sequence,
            })
            .await?;
        } else {
            create!(RouteStop {
                order_id: Some(order_id),
                kind: StopKind::Delivery,
                sequence,
                location_id: row.location_id,
                address: address.clone(),
                is_driver_added: false,
            })
            .await?;
        }
    }
    Ok(())
}

async fn sync_order_pickup_stop(order_id: u64, pickup_location_id: Option<u64>) -> laravel::Result<()> {
    let Some(location_id) = pickup_location_id else {
        return Ok(());
    };
    let existing = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id) & RouteStop::kind.eq(StopKind::Pickup))
        .order_by(RouteStop::sequence.asc())
        .order_by(RouteStop::id.asc())
        .first()
        .await?;
    if let Some(mut stop) = existing {
        if stop.location_id != Some(location_id) {
            update!(stop {
                location_id: Some(location_id),
            })
            .await?;
        }
    } else {
        create!(RouteStop {
            order_id: Some(order_id),
            kind: StopKind::Pickup,
            sequence: 1_i16,
            location_id: Some(location_id),
            address: None,
            is_driver_added: false,
        })
        .await?;
    }
    Ok(())
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    simple,
    without_create_page,
    input = OrderInput,
    model_label = "Đơn hàng",
    plural_model_label = "Đơn hàng",
    navigation_group = AdminNavGroup::Operations,
    navigation_icon = Icon::FileText,
    navigation_label = "Đơn hàng",
    navigation_sort = 2,
    record_title_attribute = Order::order_code
)]
impl halogen::ResourceHooks for OrderResource {
    fn query(query: Builder<Order>, _user: Option<&User>, _configuration: &()) -> Builder<Order> {
        query.with((
            Order::trip.with((Trip::vehicle, Trip::driver.with(Driver::user))),
            Order::stops.with(RouteStop::location),
            Order::customer,
            Order::creator,
        ))
    }

    async fn mutate_before_fill(data: &mut FormData<Order>, order: &Order, _user: &User) -> laravel::Result<()> {
        let stops = RouteStop::query()
            .filter(RouteStop::order_id.eq(order.id))
            .order_by(RouteStop::sequence.asc())
            .order_by(RouteStop::id.asc())
            .get()
            .await?;
        let pickup_location_id = stops
            .iter()
            .find(|stop| stop.kind == StopKind::Pickup)
            .and_then(|stop| stop.location_id);
        let delivery_stops = stops
            .iter()
            .filter(|stop| stop.kind == StopKind::Delivery)
            .map(|stop| OrderDeliveryStopRow {
                id: Some(stop.id),
                location_id: stop.location_id,
                address: stop.address.clone(),
            })
            .collect::<Vec<_>>();
        let trip = Trip::query().filter(Trip::order_id.eq(order.id)).first().await?;
        data.insert(OrderInput::DELIVERY_STOPS, delivery_stops);
        data.insert(OrderInput::VEHICLE_ID, trip.as_ref().map(|trip| trip.vehicle_id));
        data.insert(OrderInput::DRIVER_ID, trip.as_ref().and_then(|trip| trip.driver_id));
        data.insert(OrderInput::EXTRA_PICKUP_LOCATION_ID, pickup_location_id);
        data.insert(OrderInput::BILL_OF_LADING_NO, order.bill_number.clone());
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<Order>,
        _record: &Order,
        input: &OrderInput,
        _user: &User,
    ) -> laravel::Result<()> {
        data.insert(OrderInput::DELIVERY_STOPS, input.delivery_stops.clone());
        data.insert(OrderInput::VEHICLE_ID, input.vehicle_id);
        data.insert(OrderInput::DRIVER_ID, input.driver_id);
        data.insert(OrderInput::EXTRA_PICKUP_LOCATION_ID, input.extra_pickup_location_id);
        data.insert(OrderInput::BILL_OF_LADING_NO, input.bill_of_lading_no.clone());
        Ok(())
    }

    async fn save_record(record: Order, data: FormData<Order>, user: &User) -> laravel::Result<Order> {
        let delivery_stops = data
            .get(OrderInput::DELIVERY_STOPS)
            .map(|json| json.0)
            .unwrap_or_default();
        let vehicle_id = data.get(OrderInput::VEHICLE_ID).flatten();
        let driver_id = data.get(OrderInput::DRIVER_ID).flatten();
        let pickup_location_id = data.get(OrderInput::EXTRA_PICKUP_LOCATION_ID).flatten();
        let bill_of_lading_no = data
            .get(OrderInput::BILL_OF_LADING_NO)
            .flatten()
            .or_else(|| data.get(Order::bill_number).flatten());
        let order_id = record.id;
        db::transaction(async |_| {
            let mut record = Order::query().lock_for_update().find_or_fail(order_id).await?;
            if record.cancelled_at.is_some() {
                return Err(orders::DispatchError::OrderCancelled.into());
            }
            let existing_trip = Trip::query()
                .lock_for_update()
                .filter(Trip::order_id.eq(record.id))
                .first()
                .await?;
            if existing_trip.as_ref().is_some_and(|trip| {
                matches!(
                    trip.status,
                    crate::models::TripStatus::Completed | crate::models::TripStatus::Cancelled
                )
            }) {
                return Err(orders::DispatchError::TripClosed.into());
            }

            update!(record {
                order_type: data.get(Order::order_type).unwrap_or(record.order_type),
                area_id: data.get(Order::area_id).unwrap_or(record.area_id),
                customer_id: data.get(Order::customer_id).unwrap_or(record.customer_id),
                planned_loading_at: data.get(Order::planned_loading_at).unwrap_or(record.planned_loading_at),
                cargo_name: data.get(Order::cargo_name).unwrap_or_else(|| record.cargo_name.clone()),
                cargo_type: data.get(Order::cargo_type).unwrap_or(record.cargo_type),
                total_packages: data.get(Order::total_packages).unwrap_or(record.total_packages),
                total_weight: data
                    .get(Order::total_weight)
                    .unwrap_or_else(|| record.total_weight.clone()),
                chargeable_weight: data
                    .get(Order::chargeable_weight)
                    .unwrap_or_else(|| record.chargeable_weight.clone()),
                is_return_load: data.get(Order::is_return_load).unwrap_or(record.is_return_load),
                rate_type: data.get(Order::rate_type).unwrap_or_else(|| record.rate_type.clone()),
                bill_number: bill_of_lading_no.or_else(|| record.bill_number.clone()),
                pallet_count: data.get(Order::pallet_count).unwrap_or(record.pallet_count),
                notes: data.get(Order::notes).unwrap_or_else(|| record.notes.clone()),
            })
            .await?;

            sync_order_delivery_stops(record.id, &delivery_stops).await?;
            sync_order_pickup_stop(record.id, pickup_location_id).await?;

            if let Some(vehicle_id) = vehicle_id {
                if let Some(trip) = existing_trip.as_ref() {
                    if trip.vehicle_id != vehicle_id || trip.driver_id != driver_id {
                        orders::reassign(
                            record.id,
                            Assignment {
                                vehicle_id,
                                driver_id,
                                chargeable_weight: None,
                                pickup: None,
                            },
                        )
                        .await?;
                    }
                } else {
                    orders::assign(
                        record.id,
                        Assignment {
                            vehicle_id,
                            driver_id,
                            chargeable_weight: record.chargeable_weight.clone(),
                            pickup: None,
                        },
                        user,
                    )
                    .await?;
                }
            }

            Order::query()
                .with((
                    Order::trip.with((Trip::vehicle, Trip::driver.with(Driver::user))),
                    Order::stops.with(RouteStop::location),
                    Order::customer,
                    Order::creator,
                ))
                .find_or_fail(record.id)
                .await
        })
        .await
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Tabs::new()
            .tab(
                Tab::new("Thông tin đơn hàng").icon(Icon::FileText).columns(2).schema((
                    Select::new(Order::order_type)
                        .label("Loại đơn")
                        .options([(OrderType::Hhhk, "HHHK"), (OrderType::External, "Hàng ngoài")])
                        .required(),
                    Select::new(Order::area_id)
                        .label("Khu vực")
                        .search_results_with(search_areas)
                        .option_label_with(label_area)
                        .required(),
                    Select::new(Order::customer_id)
                        .label("Khách hàng")
                        .search_results_with(search_customers)
                        .option_label_with(label_customer)
                        .required(),
                    DateTimePicker::new(Order::planned_loading_at)
                        .label("Giờ đóng hàng dự kiến")
                        .native()
                        .without_seconds()
                        .required(),
                    TextInput::new(Order::cargo_name).label("Tên hàng").max_length(255),
                    Select::new(Order::cargo_type)
                        .label("Loại hàng")
                        .options([(CargoType::Gcr, "Hàng thường"), (CargoType::Dgr, "Hàng nguy hiểm")])
                        .required(),
                    TextInput::new(Order::total_packages).label("Số kiện").integer(),
                    TextInput::new(Order::total_weight).label("Trọng lượng (tấn)").numeric(),
                    TextInput::new(Order::pallet_count).label("Số pallet").integer(),
                    TextInput::new(Order::rate_type).label("Loại giá").max_length(255),
                    Toggle::new(Order::is_return_load)
                        .label("Chuyến quay đầu")
                        .default(false),
                    order_delivery_stops_repeater(),
                    Textarea::new(Order::notes).label("Ghi chú").column_span_full(),
                )),
            )
            .tab(
                Tab::new("Phân xe").icon(Icon::Truck).columns(2).schema((
                    Select::new(OrderInput::VEHICLE_ID)
                        .label("Phương tiện")
                        .search_results_with(search_vehicles)
                        .option_label_with(label_vehicle),
                    Select::new(OrderInput::DRIVER_ID)
                        .label("Lái xe")
                        .search_results_with(search_drivers)
                        .option_label_with(label_driver),
                    TextInput::new(Order::chargeable_weight)
                        .label("Tải trọng tính cước")
                        .numeric(),
                    Select::new(OrderInput::EXTRA_PICKUP_LOCATION_ID)
                        .label("Điểm nhận hàng bổ sung")
                        .search_results_with(search_locations)
                        .option_label_with(label_location),
                    TextInput::new(OrderInput::BILL_OF_LADING_NO)
                        .label("Số vận đơn / Bill of Lading")
                        .max_length(255),
                )),
            ),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::order_code)
                    .label("Đơn hàng")
                    .searchable()
                    .sortable()
                    .description_with(|order: &Order| Some(order.order_type.label().text())),
                TextColumn::computed("status", |order: &Order| order.status().label_vi())
                    .label("Trạng thái")
                    .badge()
                    .color_with(|order: &Order| Some(order_status_color(order.status()))),
                TextColumn::computed("vehicle_driver", order_vehicle_driver_text).label("Phương tiện / Lái xe"),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Khách hàng")
                    .searchable()
                    .description_with(|order: &Order| order.cargo_name.clone()),
                TextColumn::computed("route", order_route_text).label("Hành trình"),
                TextColumn::new(Order::planned_loading_at)
                    .label("Giờ đóng hàng")
                    .date_time()
                    .sortable(),
                TextColumn::computed("packages_weight", order_packages_weight_text).label("Số kiện / Trọng lượng"),
                TextColumn::computed("chargeable_weight", order_chargeable_weight_text)
                    .label("Trọng tải tính cước")
                    .badge()
                    .color_with(|order: &Order| {
                        (order.order_type == OrderType::External && order.chargeable_weight.is_none())
                            .then_some(Color::Danger)
                    }),
                TextColumn::new(Order::notes).label("Ghi chú"),
                TextColumn::new(Order::is_return_load).label("Quay đầu"),
                TextColumn::new(Order::created_at)
                    .label("Ngày tạo")
                    .date_time()
                    .sortable(),
                TextColumn::relationship(Order::creator, User::name).label("Người tạo"),
            ))
            .filters((
                SelectFilter::query("status")
                    .label("Trạng thái")
                    .placeholder("Tất cả")
                    .options(status_options())
                    .query_with(|query: Builder<Order>, _user: &User, values: &[String]| {
                        match values.first().and_then(|value| OrderStatus::parse_key(value)) {
                            Some(status) => Order::apply_status_filter(query, status),
                            None => query,
                        }
                    }),
                SelectFilter::new(Order::order_type)
                    .label("Loại đơn")
                    .placeholder("Tất cả")
                    .enum_options(),
                SelectFilter::query("area_id")
                    .label("Khu vực")
                    .placeholder("Tất cả")
                    .search_results_with(search_areas)
                    .option_labels_with(label_area_values)
                    .query_with(|query: Builder<Order>, _user: &User, values: &[String]| {
                        let ids = values
                            .iter()
                            .filter_map(|value| value.parse::<u64>().ok())
                            .collect::<Vec<_>>();
                        if ids.is_empty() {
                            query
                        } else {
                            query.filter(Order::area_id.is_in(ids))
                        }
                    }),
                SelectFilter::query("customer_id")
                    .label("Khách hàng")
                    .placeholder("Tất cả")
                    .search_results_with(search_customers)
                    .option_labels_with(label_customer_values)
                    .query_with(|query: Builder<Order>, _user: &User, values: &[String]| {
                        let ids = values
                            .iter()
                            .filter_map(|value| value.parse::<u64>().ok())
                            .collect::<Vec<_>>();
                        if ids.is_empty() {
                            query
                        } else {
                            query.filter(Order::customer_id.is_in(ids))
                        }
                    }),
                DateFilter::new(Order::planned_loading_at).label("Ngày bốc hàng"),
                QueryFilter::new("mine")
                    .toggle()
                    .label("Chỉ đơn của tôi")
                    .query_with(|query: Builder<Order>, user: &User| query.filter(Order::created_by.eq(user.id))),
            ))
            .tabs([
                TableTab::new("all").label("Tất cả").badge_count(),
                TableTab::new("draft")
                    .label("Nháp")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Draft))
                    .badge_count(),
                TableTab::new("assigned")
                    .label("Đã gán")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Assigned))
                    .badge_count(),
                TableTab::new("sent")
                    .label("Đã gửi")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Sent))
                    .badge_count(),
                TableTab::new("in_transit")
                    .label("Đang vận chuyển")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::InTransit))
                    .badge_count(),
                TableTab::new("handover")
                    .label("Chờ đổi lái")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Handover))
                    .badge_count(),
                TableTab::new("completed")
                    .label("Hoàn thành")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Completed))
                    .badge_count(),
                TableTab::new("cancelled")
                    .label("Đã hủy")
                    .query_with(|query, _user: &User| Order::apply_status_filter(query, OrderStatus::Cancelled))
                    .badge_count(),
            ])
            .default_sort(Order::created_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<AssignTransportAction>()
            .add::<SendOrderAction>()
            .add::<UnsendOrderAction>()
            .add::<CancelOrderAction>()
            .add::<CreateReturnTripAction>()
            .add::<CopyOrderTransportInfoAction>()
            .add::<DeleteDraftOrder>()
            .add::<ReplicateOrder>()
    }

    fn toolbar_actions(actions: halogen::action::BulkActions<Self>) -> halogen::action::BulkActions<Self> {
        actions.add_collection::<BulkSendOrderAction>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions
            .add_resource_action::<CreateOrderHhhkAction>()
            .add_resource_action::<CreateOrderHnAction>()
            .add_resource_action::<CreateBulkOrdersAction>()
            .add_resource_action::<ExportOrdersExcelAction>()
            .add_resource_action::<ImportOrderPackagesAction>()
    }

    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets.add::<OrderStatsOverviewWidget>()
    }

    async fn navigation_badge(user: &User, _parent: &()) -> laravel::Result<Option<Badge>> {
        if !user.has_permission("ViewAny:Order").await? {
            return Ok(None);
        }
        let count = Order::apply_status_filter(Order::query(), OrderStatus::Draft)
            .count()
            .await?;
        if count == 0 {
            return Ok(None);
        }
        Ok(Some(
            Badge::new(count)
                .color(Color::Warning)
                .tooltip("Đơn hàng chờ điều phối"),
        ))
    }
    fn created_notification(_record: &Order) -> Option<Notification> {
        Some(Notification::new("Đã tạo đơn hàng").status(Status::Success))
    }

    fn saved_notification(_record: &Order) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật đơn hàng").status(Status::Success))
    }
}
