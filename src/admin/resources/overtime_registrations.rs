use laravel::auth::{Ability, Access};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction};
use halogen::form::{DatePicker, Form, Select, TextInput, Textarea};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, Icon, Notification, Status};

use crate::actions::overtime;
use crate::admin::AdminNavGroup;
use crate::models::{OvertimeRegistration, OvertimeRegistrationPolicy, OvertimeStatus, ShiftType, User};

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
            .label("Duyệt")
            .icon(Icon::Check)
            .color(Color::Primary)
            .requires_confirmation()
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

    fn form(form: Form<OvertimeRegistration>) -> Form<OvertimeRegistration> {
        form.components((
            TextInput::new(OvertimeRegistration::driver_id)
                .label("Lái xe")
                .integer()
                .required(),
            Select::new(OvertimeRegistration::shift_type)
                .label("Loại ca")
                .options([
                    (ShiftType::Full, "Cả ca"),
                    (ShiftType::MorningHalf, "Nửa ca sáng"),
                    (ShiftType::NightHalf, "Nửa ca đêm"),
                ])
                .required(),
            DatePicker::new(OvertimeRegistration::overtime_date)
                .label("Ngày tăng ca")
                .required(),
            Textarea::new(OvertimeRegistration::notes).label("Ghi chú"),
        ))
    }

    fn table(table: Table<OvertimeRegistration>) -> Table<OvertimeRegistration> {
        table
            .columns((
                TextColumn::new(OvertimeRegistration::id).label("Mã").sortable(),
                TextColumn::new(OvertimeRegistration::driver_id)
                    .label("Lái xe")
                    .sortable(),
                TextColumn::computed("shift_type_label", |registration: &OvertimeRegistration| {
                    shift_type_label(registration.shift_type)
                })
                .label("Loại ca"),
                TextColumn::new(OvertimeRegistration::overtime_date)
                    .label("Ngày tăng ca")
                    .date()
                    .sortable(),
                TextColumn::computed("status", |registration: &OvertimeRegistration| {
                    overtime_status_label(registration.status)
                })
                .label("Trạng thái"),
                TextColumn::new(OvertimeRegistration::notes).label("Ghi chú"),
                TextColumn::new(OvertimeRegistration::confirmed_at)
                    .label("Thời gian duyệt")
                    .date_time(),
                TextColumn::new(OvertimeRegistration::created_at)
                    .label("Ngày đăng ký")
                    .date_time()
                    .sortable(),
            ))
            .filters((SelectFilter::query("status")
                .label("Trạng thái")
                .placeholder("Tất cả")
                .options([
                    ("pending", "Chờ duyệt"),
                    ("confirmed", "Đã duyệt"),
                    ("rejected", "Đã từ chối"),
                ])
                .query_with(
                    |query: laravel::db::Builder<OvertimeRegistration>, _user: &User, values: &[String]| match values
                        .first()
                        .map(String::as_str)
                    {
                        Some("pending") => query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Pending)),
                        Some("confirmed") => query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Confirmed)),
                        Some("rejected") => query.filter(OvertimeRegistration::status.eq(OvertimeStatus::Rejected)),
                        _ => query,
                    },
                ),))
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
