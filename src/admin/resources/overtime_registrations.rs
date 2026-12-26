use laravel::auth::{Ability, Access};
use laravel::db::Builder;
use laravel::model::Relation;

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction};
use halogen::form::{DatePicker, Form, Section, Select, Textarea};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, Icon, Notification, Status};

use crate::actions::overtime;
use crate::admin::AdminNavGroup;
use crate::models::{Driver, OvertimeRegistration, OvertimeRegistrationPolicy, OvertimeStatus, ShiftType, User};

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ca",
        ShiftType::MorningHalf => "Nửa ca sáng",
        ShiftType::NightHalf => "Nửa ca đêm",
    }
}

fn overtime_status_label(status: OvertimeStatus) -> &'static str {
    match status {
        OvertimeStatus::Pending => "Chờ duyệt",
        OvertimeStatus::Confirmed => "Đã duyệt",
        OvertimeStatus::Rejected => "Đã từ chối",
    }
}

#[derive(halogen::Action)]
pub struct ConfirmOvertime;

impl halogen::Action<OvertimeRegistrationResource> for ConfirmOvertime {
    type Input = ();

    fn definition(
        definition: ActionDefinition<OvertimeRegistration, ()>,
    ) -> ActionDefinition<OvertimeRegistration, ()> {
        definition
            .label("Xác nhận")
            .icon(Icon::Check)
            .color(Color::Primary)
            .requires_confirmation()
            .modal_heading("Xác nhận ca tăng cường")
            .modal_description("Bạn có chắc chắn muốn xác nhận ca tăng cường cho tài xế này?")
            .visible_with(|registration| registration.status == OvertimeStatus::Pending)
    }

    async fn authorize(user: &User, registration: &OvertimeRegistration) -> laravel::Result<Access> {
        Ability::check(OvertimeRegistrationPolicy::update, Some(user), registration).await
    }

    async fn handle(registration: &mut OvertimeRegistration, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        overtime::review(registration.id, true, user).await?;
        Ok(ActionResult::success("Đã duyệt đơn tăng ca."))
    }
}

#[derive(halogen::Action)]
pub struct RejectOvertime;

impl halogen::Action<OvertimeRegistrationResource> for RejectOvertime {
    type Input = ();

    fn definition(
        definition: ActionDefinition<OvertimeRegistration, ()>,
    ) -> ActionDefinition<OvertimeRegistration, ()> {
        definition
            .label("Từ chối")
            .icon(Icon::X)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_heading("Từ chối đăng ký tăng cường")
            .modal_description("Bạn có chắc chắn muốn từ chối đăng ký tăng cường của tài xế này?")
            .visible_with(|registration| registration.status == OvertimeStatus::Pending)
    }

    async fn authorize(user: &User, registration: &OvertimeRegistration) -> laravel::Result<Access> {
        Ability::check(OvertimeRegistrationPolicy::update, Some(user), registration).await
    }

    async fn handle(registration: &mut OvertimeRegistration, user: &User, _input: ()) -> laravel::Result<ActionResult> {
        overtime::review(registration.id, false, user).await?;
        Ok(ActionResult::success("Đã từ chối đơn tăng ca."))
    }
}

#[halogen::resource(
    model = OvertimeRegistration,
    policy = OvertimeRegistrationPolicy,
    simple,
    model_label = "Đăng ký tăng cường",
    plural_model_label = "Đăng ký tăng cường",
    navigation_group = AdminNavGroup::Activities,
    navigation_icon = Icon::CalendarDays,
    navigation_label = "Đăng ký tăng cường",
    navigation_sort = 2
)]
impl halogen::ResourceHooks for OvertimeRegistrationResource {
    async fn navigation_badge(user: &User, _parent: &()) -> laravel::Result<Option<halogen::Badge>> {
        if !user.has_permission("ViewAny:OvertimeRegistration").await? {
            return Ok(None);
        }
        let count = OvertimeRegistration::query()
            .filter(OvertimeRegistration::status.eq(OvertimeStatus::Pending))
            .count()
            .await?;
        Ok((count > 0).then(|| halogen::Badge::new(count)))
    }

    fn query(
        query: Builder<OvertimeRegistration>,
        _user: Option<&User>,
        _config: &(),
    ) -> Builder<OvertimeRegistration> {
        query.with((
            OvertimeRegistration::driver.with(Driver::user),
            OvertimeRegistration::confirmer,
        ))
    }

    fn form(form: Form<OvertimeRegistration>) -> Form<OvertimeRegistration> {
        form.components((Section::new("Thông tin đăng ký tăng cường").columns(2).schema((
            Select::new(OvertimeRegistration::driver_id)
                .label("Tài xế")
                .search_results_with(super::helpers::search_drivers)
                .option_label_with(|id: u64| async move { super::helpers::option_label_driver(id).await })
                .required(),
            Select::new(OvertimeRegistration::shift_type)
                .label("Ca tăng cường")
                .options([
                    (ShiftType::Full, "Cả ca"),
                    (ShiftType::MorningHalf, "Nửa ca sáng"),
                    (ShiftType::NightHalf, "Nửa ca đêm"),
                ])
                .required(),
            DatePicker::new(OvertimeRegistration::overtime_date)
                .label("Ngày tăng cường")
                .required(),
            Textarea::new(OvertimeRegistration::notes)
                .label("Ghi chú")
                .column_span_full(),
        )),))
    }

    fn table(table: Table<OvertimeRegistration>) -> Table<OvertimeRegistration> {
        table
            .columns((
                TextColumn::computed("driver_name", |registration: &OvertimeRegistration| {
                    registration
                        .driver
                        .try_loaded()
                        .and_then(|driver| driver.user.try_loaded())
                        .map_or_else(String::new, |user| user.name.clone())
                })
                .label("Tài xế"),
                TextColumn::computed("shift_type_label", |registration: &OvertimeRegistration| {
                    shift_type_label(registration.shift_type)
                })
                .label("Ca tăng cường"),
                TextColumn::new(OvertimeRegistration::overtime_date)
                    .label("Ngày tăng cường")
                    .date()
                    .sortable(),
                TextColumn::computed("status", |registration: &OvertimeRegistration| {
                    overtime_status_label(registration.status)
                })
                .label("Trạng thái")
                .badge(),
                TextColumn::new(OvertimeRegistration::notes).label("Ghi chú"),
                TextColumn::computed("confirmed_by_name", |registration: &OvertimeRegistration| {
                    registration
                        .confirmer
                        .try_loaded()
                        .and_then(Option::as_ref)
                        .map_or_else(String::new, |user| user.name.clone())
                })
                .label("Người duyệt"),
                TextColumn::new(OvertimeRegistration::confirmed_at)
                    .label("Thời gian duyệt")
                    .date_time(),
                TextColumn::new(OvertimeRegistration::created_at)
                    .label("Ngày đăng ký")
                    .date_time()
                    .sortable(),
            ))
            .filters((
                SelectFilter::query("search")
                    .label("Tìm kiếm")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<OvertimeRegistration>, _user: &User, values: &[String]| {
                            let Some(term) = values.first().filter(|value| !value.is_empty()) else {
                                return query;
                            };
                            let pattern = format!("%{}%", term.to_lowercase());
                            let condition: laravel::db::Condition = laravel::db::raw!(
                                "overtime_registrations.driver_id IN (
                                SELECT d.id FROM drivers d INNER JOIN users u ON u.id = d.user_id
                                WHERE lower(u.name) LIKE {pattern}
                            ) OR lower(COALESCE(overtime_registrations.notes, '')) LIKE {pattern}"
                            )
                            .into();
                            query.filter(condition)
                        },
                    ),
                SelectFilter::query("driver_id")
                    .label("Tài xế")
                    .search_results_with(super::helpers::search_drivers)
                    .option_labels_with(super::helpers::label_drivers)
                    .query_with(
                        |query: Builder<OvertimeRegistration>, _user: &User, values: &[String]| {
                            let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                                return query;
                            };
                            query.filter(OvertimeRegistration::driver_id.eq(id))
                        },
                    ),
                SelectFilter::new(OvertimeRegistration::shift_type)
                    .label("Loại ca")
                    .enum_options(),
                SelectFilter::query("status")
                    .label("Trạng thái")
                    .placeholder("Tất cả")
                    .options([
                        ("pending", "Chờ xác nhận"),
                        ("confirmed", "Đã xác nhận"),
                        ("rejected", "Từ chối"),
                    ])
                    .query_with(
                        |query: Builder<OvertimeRegistration>, _user: &User, values: &[String]| match values
                            .first()
                            .map(String::as_str)
                        {
                            Some("pending") => query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Pending)),
                            Some("confirmed") => {
                                query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Confirmed))
                            }
                            Some("rejected") => query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Rejected)),
                            _ => query,
                        },
                    ),
                SelectFilter::query("start_date")
                    .label("Từ ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<OvertimeRegistration>, _user: &User, values: &[String]| {
                            let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                                return query;
                            };
                            query.filter(OvertimeRegistration::overtime_date.ge(date))
                        },
                    ),
                SelectFilter::query("end_date")
                    .label("Đến ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<OvertimeRegistration>, _user: &User, values: &[String]| {
                            let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                                return query;
                            };
                            query.filter(OvertimeRegistration::overtime_date.le(date))
                        },
                    ),
            ))
            .search_with(|query: Builder<OvertimeRegistration>, _user: &User, search: &str| {
                let term = search.trim();
                if term.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", term.to_lowercase());
                let condition: laravel::db::Condition = laravel::db::raw!(
                    "overtime_registrations.driver_id IN (
                        SELECT d.id FROM drivers d INNER JOIN users u ON u.id = d.user_id
                        WHERE lower(u.name) LIKE {pattern}
                    ) OR lower(COALESCE(overtime_registrations.notes, '')) LIKE {pattern}"
                )
                .into();
                query.filter(condition)
            })
            .default_sort(OvertimeRegistration::created_at, halogen::table::SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<ConfirmOvertime>()
            .add::<RejectOvertime>()
    }

    fn created_notification(_record: &OvertimeRegistration) -> Option<Notification> {
        Some(Notification::new("Đã tạo đăng ký tăng ca").status(Status::Success))
    }

    fn saved_notification(_record: &OvertimeRegistration) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật đăng ký tăng ca").status(Status::Success))
    }
}
