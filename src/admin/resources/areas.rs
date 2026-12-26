use halogen::form::{ColorPicker, Form, FormData, Section, Select, TextInput, Toggle};
use halogen::table::{IconColumn, Table, TernaryFilter, TextColumn};
use halogen::{HasOptions, Icon, Notification, Status};
use laravel::db::Builder;
use laravel::model::{create, update};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{Area, AreaPolicy, OrderType, User};

#[halogen::resource(
    model = Area,
    policy = AreaPolicy,
    simple,
    model_label = "Khu vực",
    plural_model_label = "Khu vực",
    slug = "areas",
    navigation_group = AdminNavGroup::Management,
    navigation_icon = Icon::Map,
    navigation_label = "Khu vực",
    navigation_sort = 2,
    record_title_attribute = Area::name
)]
impl halogen::ResourceHooks for AreaResource {
    fn query(query: Builder<Area>, _user: Option<&User>, _configuration: &()) -> Builder<Area> {
        query.with_count(Area::zones)
    }

    fn form(form: Form<Area>) -> Form<Area> {
        form.components((Section::new("Thông tin khu vực").columns(2).schema((
            TextInput::new(Area::code)
                .label("Mã khu vực")
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(Area::name)
                .label("Tên khu vực")
                .required()
                .max_length(255),
            Select::new(Area::order_type).label("Loại đơn").enum_options(),
            ColorPicker::new(Area::color).label("Màu sắc"),
            TextInput::new(Area::sort_order)
                .label("Thứ tự hiển thị")
                .integer()
                .default(0),
            Toggle::new(Area::is_active).label("Đang hoạt động").default(true),
            Toggle::new(Area::excess_travel_as_loading)
                .label("Tính di chuyển thừa vào chờ bốc")
                .default(false),
        )),))
    }

    fn table(table: Table<Area>) -> Table<Area> {
        table
            .columns((
                TextColumn::new(Area::code).label("Mã khu vực").searchable().sortable(),
                TextColumn::new(Area::name).label("Tên khu vực").searchable().sortable(),
                TextColumn::new(Area::order_type)
                    .label("Loại đơn")
                    .badge()
                    .labels(OrderType::options()),
                TextColumn::new(Area::sort_order).label("Thứ tự").sortable(),
                TextColumn::new(Area::color).label("Màu"),
                TextColumn::count(Area::zones).label("Số vùng"),
                IconColumn::new(Area::is_active).label("Hoạt động").boolean(),
            ))
            .filters((TernaryFilter::new(Area::is_active).label("Hoạt động"),))
    }

    async fn create_record(data: FormData<Area>, _user: &User) -> laravel::Result<Area> {
        create!(Area {
            code: data.get(Area::code).unwrap_or_default(),
            name: data.get(Area::name).unwrap_or_default(),
            order_type: data.get(Area::order_type).flatten(),
            color: data.get(Area::color).flatten(),
            sort_order: data.get(Area::sort_order).unwrap_or(0),
            is_active: data.get(Area::is_active).unwrap_or(true),
            excess_travel_as_loading: data.get(Area::excess_travel_as_loading).unwrap_or(false),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))
    }

    async fn save_record(mut record: Area, data: FormData<Area>, _user: &User) -> laravel::Result<Area> {
        update!(record {
            code: data.get(Area::code).unwrap_or_else(|| record.code.clone()),
            name: data.get(Area::name).unwrap_or_else(|| record.name.clone()),
            order_type: data.get(Area::order_type).unwrap_or(record.order_type),
            color: data.get(Area::color).unwrap_or_else(|| record.color.clone()),
            sort_order: data.get(Area::sort_order).unwrap_or(record.sort_order),
            is_active: data.get(Area::is_active).unwrap_or(record.is_active),
            excess_travel_as_loading: data
                .get(Area::excess_travel_as_loading)
                .unwrap_or(record.excess_travel_as_loading),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))?;

        Ok(record)
    }

    async fn delete_record(record: Area, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &Area) -> Option<Notification> {
        Some(Notification::new("Đã tạo khu vực").status(Status::Success))
    }

    fn saved_notification(_record: &Area) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật khu vực").status(Status::Success))
    }
}
