use halogen::action::{Actions, ResourceUrlAction};
use halogen::form::{Form, FormData, Section, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon, Notification, Status};
use laravel::db::Builder;
use laravel::model::{create, update};

use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{FeeType, FeeTypePolicy, User};

#[halogen::resource(
    model = FeeType,
    policy = FeeTypePolicy,
    simple,
    model_label = "Danh mục phí",
    plural_model_label = "Danh mục phí",
    slug = "fee-types",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::List,
    navigation_label = "Danh mục phí",
    navigation_sort = 4,
    record_title_attribute = FeeType::name
)]
impl halogen::ResourceHooks for FeeTypeResource {
    fn query(query: Builder<FeeType>, _user: Option<&User>, _configuration: &()) -> Builder<FeeType> {
        query.with_count(FeeType::rates)
    }

    fn form(form: Form<FeeType>) -> Form<FeeType> {
        form.components((Section::new("Thông tin loại phí").columns(2).schema((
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
            Textarea::new(FeeType::description).label("Mô tả").column_span_full(),
        )),))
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
                TextColumn::count(FeeType::rates).label("Số đơn giá"),
                IconColumn::new(FeeType::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::query("search")
                    .label("Tìm kiếm")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<FeeType>, _user: &User, values: &[String]| {
                        let Some(term) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let pattern = format!("%{}%", term.to_lowercase());
                        let condition: laravel::db::Condition = laravel::db::raw!(
                            "lower(fee_types.code) LIKE {pattern} OR lower(fee_types.name) LIKE {pattern}"
                        )
                        .into();
                        query.filter(condition)
                    }),
                TernaryFilter::new(FeeType::is_active).label("Hoạt động"),
                halogen::table::QueryFilter::new("has_rates")
                    .label("Có đơn giá")
                    .toggle()
                    .query_with(|query: Builder<FeeType>, _user: &User| {
                        let condition: laravel::db::Condition = laravel::db::raw!(
                            "EXISTS (SELECT 1 FROM fee_rates fr WHERE fr.fee_type_id = fee_types.id)"
                        )
                        .into();
                        query.filter(condition)
                    }),
            ))
            .search_with(|query: Builder<FeeType>, _user: &User, search: &str| {
                let term = search.trim();
                if term.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", term.to_lowercase());
                let condition: laravel::db::Condition =
                    laravel::db::raw!("lower(fee_types.code) LIKE {pattern} OR lower(fee_types.name) LIKE {pattern}")
                        .into();
                query.filter(condition)
            })
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_url(
            ResourceUrlAction::new("Tải file mẫu")
                .icon(Icon::Download)
                .color(Color::Gray)
                .url_with(|_user: &User| Ok("/admin/fee-types/template".to_owned())),
        )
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
