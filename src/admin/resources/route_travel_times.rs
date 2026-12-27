use halogen::action::{ActionDefinition, Actions, ResourceAction};
use halogen::form::{FileUpload, Form, FormData, Section, Select, TextInput, Textarea, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Action, ActionResult, Icon, Input, Notification, Status};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::pricing_admin::{self, SaveRouteTravelTime};
use crate::admin::{AdminNavGroup, db_errors};
use crate::models::{RouteTravelTime, RouteTravelTimePolicy, User};

#[derive(Action)]
pub struct ImportRouteTravelTimesAction;

#[derive(Input, Serialize, Deserialize)]
pub struct ImportRouteTravelTimesInput {
    #[serde(default)]
    pub file: Option<String>,
}

impl ResourceAction<RouteTravelTimeResource> for ImportRouteTravelTimesAction {
    type Input = ImportRouteTravelTimesInput;

    fn definition(
        definition: ActionDefinition<(), ImportRouteTravelTimesInput>,
    ) -> ActionDefinition<(), ImportRouteTravelTimesInput> {
        definition
            .label("Import Excel")
            .icon(Icon::Upload)
            .schema((FileUpload::new(ImportRouteTravelTimesInput::file)
                .label("Tệp Excel (.xlsx)")
                .accepted_file_types([
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    "xlsx",
                ]),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(RouteTravelTimePolicy::create(user).await?.into())
    }

    async fn handle(_user: &User, input: ImportRouteTravelTimesInput) -> laravel::Result<ActionResult> {
        let path = input
            .file
            .ok_or_else(|| InvalidInput::new().with("file", "Vui lòng chọn tệp Excel cần nhập."))?;
        let bytes = laravel::storage::get(&path).await?;
        let report = crate::services::imports::route_travel_times::import_route_travel_times(&bytes).await?;
        Ok(ActionResult::notify(super::import_notification(
            "Nhập định mức tuyến",
            report,
        )))
    }
}

#[halogen::resource(
    model = RouteTravelTime,
    policy = RouteTravelTimePolicy,
    simple,
    model_label = "Định mức TG di chuyển",
    plural_model_label = "Định mức TG di chuyển",
    slug = "route-travel-times",
    navigation_group = AdminNavGroup::FreightAndBilling,
    navigation_icon = Icon::Clock,
    navigation_label = "Định mức TG di chuyển",
    navigation_sort = 5,
    database_transactions = false
)]
impl halogen::ResourceHooks for RouteTravelTimeResource {
    fn query(query: Builder<RouteTravelTime>, _user: Option<&User>, _config: &()) -> Builder<RouteTravelTime> {
        query.with((RouteTravelTime::from_location, RouteTravelTime::to_location))
    }

    fn record_title(route_time: &RouteTravelTime) -> String {
        let from = route_time.from_location.try_loaded().map_or_else(
            || format!("#{}", route_time.from_location_id),
            super::helpers::location_code_label,
        );
        let to = route_time.to_location.try_loaded().map_or_else(
            || format!("#{}", route_time.to_location_id),
            super::helpers::location_code_label,
        );
        format!("{from} → {to}")
    }

    fn form(form: Form<RouteTravelTime>) -> Form<RouteTravelTime> {
        form.components((Section::new("Thông tin thời gian di chuyển").columns(2).schema((
            Select::new(RouteTravelTime::from_location_id)
                .label("Điểm đi")
                .required()
                .search_results_with(super::helpers::search_locations)
                .option_label_with(super::helpers::label_location),
            Select::new(RouteTravelTime::to_location_id)
                .label("Điểm đến")
                .required()
                .search_results_with(super::helpers::search_locations)
                .option_label_with(super::helpers::label_location),
            TextInput::new(RouteTravelTime::standard_minutes)
                .label("Thời gian định mức (phút)")
                .numeric()
                .min_value(1)
                .required(),
            Toggle::new(RouteTravelTime::is_active)
                .label("Đang hoạt động")
                .default(true),
            Textarea::new(RouteTravelTime::note).label("Ghi chú").column_span_full(),
        )),))
    }

    fn table(table: Table<RouteTravelTime>) -> Table<RouteTravelTime> {
        table
            .columns((
                TextColumn::computed("from_location_display", |route_time: &RouteTravelTime| {
                    route_time
                        .from_location
                        .try_loaded()
                        .map_or_else(String::new, super::helpers::location_code_label)
                })
                .label("Điểm đi"),
                TextColumn::computed("to_location_display", |route_time: &RouteTravelTime| {
                    route_time
                        .to_location
                        .try_loaded()
                        .map_or_else(String::new, super::helpers::location_code_label)
                })
                .label("Điểm đến"),
                TextColumn::new(RouteTravelTime::standard_minutes)
                    .label("Định mức (phút)")
                    .sortable(),
                IconColumn::new(RouteTravelTime::is_active).label("Hoạt động").boolean(),
            ))
            .filters((
                SelectFilter::query("from_location_id")
                    .label("Điểm đi")
                    .search_results_with(super::helpers::search_locations)
                    .option_labels_with(super::helpers::label_locations)
                    .query_with(
                        |query: laravel::db::Builder<RouteTravelTime>, _user: &User, values: &[String]| {
                            let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                                return query;
                            };
                            query.filter(RouteTravelTime::from_location_id.eq(id))
                        },
                    ),
                SelectFilter::query("to_location_id")
                    .label("Điểm đến")
                    .search_results_with(super::helpers::search_locations)
                    .option_labels_with(super::helpers::label_locations)
                    .query_with(
                        |query: laravel::db::Builder<RouteTravelTime>, _user: &User, values: &[String]| {
                            let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                                return query;
                            };
                            query.filter(RouteTravelTime::to_location_id.eq(id))
                        },
                    ),
                TernaryFilter::new(RouteTravelTime::is_active)
                    .label("Trạng thái áp dụng")
                    .true_label("Đang áp dụng")
                    .false_label("Ngừng áp dụng"),
            ))
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions
            .add_resource_action::<ImportRouteTravelTimesAction>()
            .add_resource_url(
                halogen::action::ResourceUrlAction::new("Tải file mẫu")
                    .icon(Icon::Download)
                    .color(halogen::Color::Gray)
                    .url_with(|_user: &User| Ok("/admin/route-travel-times/template".to_owned())),
            )
    }

    async fn create_record(data: FormData<RouteTravelTime>, _user: &User) -> laravel::Result<RouteTravelTime> {
        let save_input = SaveRouteTravelTime {
            id: None,
            from_location_id: data.get(RouteTravelTime::from_location_id).unwrap_or_default(),
            to_location_id: data.get(RouteTravelTime::to_location_id).unwrap_or_default(),
            standard_minutes: data.get(RouteTravelTime::standard_minutes).unwrap_or(0),
            is_active: data.get(RouteTravelTime::is_active).unwrap_or(true),
            note: data.get(RouteTravelTime::note).flatten(),
        };

        pricing_admin::save_route_travel_time(save_input).await
    }

    async fn save_record(
        record: RouteTravelTime,
        data: FormData<RouteTravelTime>,
        _user: &User,
    ) -> laravel::Result<RouteTravelTime> {
        let save_input = SaveRouteTravelTime {
            id: Some(record.id),
            from_location_id: data
                .get(RouteTravelTime::from_location_id)
                .unwrap_or(record.from_location_id),
            to_location_id: data
                .get(RouteTravelTime::to_location_id)
                .unwrap_or(record.to_location_id),
            standard_minutes: data
                .get(RouteTravelTime::standard_minutes)
                .unwrap_or(record.standard_minutes),
            is_active: data.get(RouteTravelTime::is_active).unwrap_or(record.is_active),
            note: data.get(RouteTravelTime::note).unwrap_or_else(|| record.note.clone()),
        };

        pricing_admin::save_route_travel_time(save_input).await
    }

    async fn delete_record(record: RouteTravelTime, _user: &User) -> laravel::Result<()> {
        db_errors::map_delete(record.delete().await)?;
        crate::jobs::charges::RecalculateWaitingAfterBenchmarkChange
            .dispatch()
            .await?;
        Ok(())
    }

    fn created_notification(_record: &RouteTravelTime) -> Option<Notification> {
        Some(Notification::new("Đã tạo định mức tuyến").status(Status::Success))
    }

    fn saved_notification(_record: &RouteTravelTime) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật định mức tuyến").status(Status::Success))
    }
}
