use halogen::form::{Form, FormData, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, Table, TernaryFilter, TextColumn};
use halogen::{Icon, Notification, Status};
use laravel::model::{create, update};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{FeeType, FeeTypePolicy, User};

#[halogen::resource(
    model = FeeType,
    policy = FeeTypePolicy,
    slug = "fee-types",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::List,
    navigation_label = "Danh mục phí",
    navigation_sort = 4,
    record_title_attribute = FeeType::name
)]
impl halogen::ResourceHooks for FeeTypeResource {
    fn form(form: Form<FeeType>) -> Form<FeeType> {
        form.components((
            TextInput::new(FeeType::code)
                .label("Mã loại phí")
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(FeeType::name)
                .label("Tên loại phí")
                .required()
                .max_length(255),
            TextInput::new(FeeType::sort_order)
                .label("Thứ tự hiển thị")
                .numeric()
                .default(0),
            Toggle::new(FeeType::is_active).label("Đang hoạt động").default(true),
            Textarea::new(FeeType::description).label("Mô tả"),
        ))
    }

    fn table(table: Table<FeeType>) -> Table<FeeType> {
        table
            .columns((
                TextColumn::new(FeeType::code)
                    .label("Mã loại phí")
                    .searchable()
                    .sortable(),
                TextColumn::new(FeeType::name)
                    .label("Tên loại phí")
                    .searchable()
                    .sortable(),
                TextColumn::new(FeeType::sort_order).label("Thứ tự").sortable(),
                IconColumn::new(FeeType::is_active).label("Hoạt động").boolean(),
            ))
            .filters((TernaryFilter::new(FeeType::is_active).label("Hoạt động"),))
    }

    async fn create_record(data: FormData<FeeType>, _user: &User) -> laravel::Result<FeeType> {
        create!(FeeType {
            code: data.get(FeeType::code).unwrap_or_default(),
            name: data.get(FeeType::name).unwrap_or_default(),
            sort_order: data.get(FeeType::sort_order).unwrap_or(0),
            is_active: data.get(FeeType::is_active).unwrap_or(true),
            description: data.get(FeeType::description).flatten(),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))
    }

    async fn save_record(mut record: FeeType, data: FormData<FeeType>, _user: &User) -> laravel::Result<FeeType> {
        update!(record {
            code: data.get(FeeType::code).unwrap_or_else(|| record.code.clone()),
            name: data.get(FeeType::name).unwrap_or_else(|| record.name.clone()),
            sort_order: data.get(FeeType::sort_order).unwrap_or(record.sort_order),
            is_active: data.get(FeeType::is_active).unwrap_or(record.is_active),
            description: data
                .get(FeeType::description)
                .unwrap_or_else(|| record.description.clone()),
        })
        .await
        .map_err(|error| db_errors::to_validation_error(error, "code"))?;

        Ok(record)
    }

    async fn delete_record(record: FeeType, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)
    }

    fn created_notification(_record: &FeeType) -> Option<Notification> {
        Some(Notification::new("Đã tạo loại phí").status(Status::Success))
    }

    fn saved_notification(_record: &FeeType) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật loại phí").status(Status::Success))
    }
}
