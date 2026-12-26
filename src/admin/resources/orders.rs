use laravel::auth::{Ability, Access};
use laravel::db::Builder;
use serde::{Deserialize, Serialize};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction, InputField, ResourceAction};
use halogen::form::{DateTimePicker, FileUpload, Form, Select, TextInput, Toggle};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, Icon, Notification, Status};

use crate::actions::orders;
use crate::admin::AdminNavGroup;
use crate::models::{CargoType, Customer, Order, OrderPolicy, OrderStatus, OrderType, User};
use crate::services::imports::import_order_packages;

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
            .visible_with(|order| order.trip.is_none() && order.cancelled_at.is_none())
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

pub fn status_options() -> Vec<(&'static str, &'static str)> {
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

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_group = AdminNavGroup::Operations,
    navigation_icon = Icon::FileText,
    navigation_label = "Đơn hàng",
    navigation_sort = 2,
    record_title_attribute = Order::order_code
)]
impl halogen::ResourceHooks for OrderResource {
    async fn navigation_badge(user: &User, _parent: &()) -> laravel::Result<Option<halogen::Badge>> {
        if !user.has_permission("ViewAny:Order").await? {
            return Ok(None);
        }
        let count = Order::apply_status_filter(Order::query(), OrderStatus::Draft)
            .count()
            .await?;
        Ok((count > 0).then(|| halogen::Badge::new(count)))
    }

    fn query(query: Builder<Order>, _user: Option<&User>, _configuration: &()) -> Builder<Order> {
        query.with(Order::trip)
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::order_type)
                .label("Loại đơn")
                .options([(OrderType::Hhhk, "HHHK"), (OrderType::External, "Hàng ngoài")])
                .required(),
            TextInput::new(Order::area_id).label("Khu vực").integer().required(),
            TextInput::new(Order::customer_id)
                .label("Khách hàng")
                .integer()
                .required(),
            DateTimePicker::new(Order::planned_loading_at)
                .label("Giờ đóng hàng dự kiến")
                .required(),
            TextInput::new(Order::cargo_name).label("Tên hàng").max_length(255),
            Select::new(Order::cargo_type)
                .label("Loại hàng")
                .options([(CargoType::Gcr, "Hàng thường"), (CargoType::Dgr, "Hàng nguy hiểm")]),
            TextInput::new(Order::total_packages).label("Số kiện").integer(),
            TextInput::new(Order::total_weight).label("Tổng trọng lượng"),
            TextInput::new(Order::chargeable_weight).label("Trọng lượng tính cước"),
            Toggle::new(Order::is_return_load).label("Hàng quay vòng"),
            TextInput::new(Order::rate_type).label("Loại giá").max_length(255),
            TextInput::new(Order::pallet_count).label("Số pallet").integer(),
            TextInput::new(Order::notes).label("Ghi chú").max_length(255),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::order_code)
                    .label("Mã đơn")
                    .searchable()
                    .sortable(),
                TextColumn::computed("status", |order: &Order| order.status().label_vi()).label("Trạng thái"),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Khách hàng")
                    .searchable(),
                TextColumn::new(Order::planned_loading_at)
                    .label("Giờ đóng hàng")
                    .date_time()
                    .sortable(),
                TextColumn::new(Order::total_packages).label("PCS").sortable(),
                TextColumn::new(Order::total_weight).label("GW").sortable(),
                TextColumn::new(Order::created_at)
                    .label("Ngày tạo")
                    .date_time()
                    .sortable(),
            ))
            .filters((SelectFilter::query("status")
                .label("Trạng thái")
                .placeholder("Tất cả")
                .options(status_options())
                .query_with(|query: Builder<Order>, _user: &User, values: &[String]| {
                    match values.first().and_then(|value| OrderStatus::parse_key(value)) {
                        Some(status) => Order::apply_status_filter(query, status),
                        None => query,
                    }
                }),))
            .default_sort(Order::created_at, halogen::table::SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<DeleteDraftOrder>()
            .add::<ReplicateOrder>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_action::<ImportOrderPackagesAction>()
    }

    fn created_notification(_record: &Order) -> Option<Notification> {
        Some(Notification::new("Đã tạo đơn hàng").status(Status::Success))
    }

    fn saved_notification(_record: &Order) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật đơn hàng").status(Status::Success))
    }
}
