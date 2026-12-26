use laravel::auth::{Ability, Access};
use laravel::db::Builder;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction, InputField, ResourceAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{DateTimePicker, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon, Notification, Status};

use crate::actions::shifts::{self, OpenShift};
use crate::admin::AdminNavGroup;
use crate::models::{Driver, DriverShift, DriverShiftPolicy, ShiftType, User};

fn parse_shift_type(raw: &str) -> Option<ShiftType> {
    match raw {
        "full" => Some(ShiftType::Full),
        "morning_half" => Some(ShiftType::MorningHalf),
        "night_half" => Some(ShiftType::NightHalf),
        _ => None,
    }
}

fn shift_type_options() -> [(&'static str, &'static str); 3] {
    [
        ("full", "Cả ca"),
        ("morning_half", "Nửa ca sáng"),
        ("night_half", "Nửa ca đêm"),
    ]
}

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ca",
        ShiftType::MorningHalf => "Nửa ca sáng",
        ShiftType::NightHalf => "Nửa ca đêm",
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct BulkCreateShiftsInput {
    pub driver_ids: Vec<u64>,
    pub shift_type: String,
    #[serde(default)]
    pub vehicle_id: Option<u64>,
}

impl BulkCreateShiftsInput {
    const DRIVER_IDS: InputField<Self, Vec<u64>> = InputField::new("driver_ids");
    const SHIFT_TYPE: InputField<Self, String> = InputField::new("shift_type");
    const VEHICLE_ID: InputField<Self, Option<u64>> = InputField::new("vehicle_id");
}

#[derive(halogen::Action)]
pub struct BulkCreateShifts;

impl ResourceAction<DriverShiftResource> for BulkCreateShifts {
    type Input = BulkCreateShiftsInput;

    fn definition(
        definition: ActionDefinition<(), BulkCreateShiftsInput>,
    ) -> ActionDefinition<(), BulkCreateShiftsInput> {
        definition
            .label("Tạo ca hàng loạt")
            .icon(Icon::CalendarPlus)
            .color(Color::Primary)
            .schema((
                Select::new(BulkCreateShiftsInput::DRIVER_IDS)
                    .label("Lái xe")
                    .multiple()
                    .required()
                    .search_results_with(|search: String| async move {
                        let drivers = Driver::query().with(Driver::user).get().await?;
                        let keyword = search.to_lowercase();
                        let options = drivers
                            .into_iter()
                            .filter(|driver| {
                                driver.user.is_active
                                    && (keyword.is_empty()
                                        || driver.user.name.to_lowercase().contains(&keyword)
                                        || driver.id.to_string().contains(&keyword))
                            })
                            .take(50)
                            .map(|driver| (driver.id, format!("{} (#{})", driver.user.name, driver.id)))
                            .collect::<Vec<_>>();
                        Ok(options)
                    })
                    .option_label_with(|driver_id: u64| async move {
                        let Some(driver) = Driver::query().with(Driver::user).find(driver_id).await? else {
                            return Ok(None);
                        };
                        Ok(Some(format!("{} (#{})", driver.user.name, driver.id)))
                    }),
                Select::new(BulkCreateShiftsInput::SHIFT_TYPE)
                    .label("Loại ca")
                    .options(shift_type_options())
                    .required(),
                TextInput::new(BulkCreateShiftsInput::VEHICLE_ID)
                    .label("Mã xe (nếu chọn xe khác)")
                    .integer(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(DriverShiftPolicy::create, Some(user), ()).await
    }

    async fn handle(_user: &User, input: BulkCreateShiftsInput) -> laravel::Result<ActionResult> {
        let shift_type =
            parse_shift_type(&input.shift_type).ok_or_else(|| laravel::Error::msg("invalid shift type"))?;
        let inputs = input
            .driver_ids
            .into_iter()
            .map(|driver_id| OpenShift {
                driver_id,
                shift_type,
                vehicle_id: input.vehicle_id,
                lat: None,
                lng: None,
            })
            .collect::<Vec<_>>();
        let created = shifts::bulk_open(inputs).await?;
        Ok(ActionResult::success(format!("Đã tạo {} ca.", created.len())))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct EndShiftOnBehalfInput {
    pub end_km: Decimal,
}

impl EndShiftOnBehalfInput {
    const END_KM: InputField<Self, Decimal> = InputField::new("end_km");
}

#[derive(halogen::Action)]
pub struct EndShiftOnBehalf;

impl halogen::Action<DriverShiftResource> for EndShiftOnBehalf {
    type Input = EndShiftOnBehalfInput;

    fn definition(
        definition: ActionDefinition<DriverShift, EndShiftOnBehalfInput>,
    ) -> ActionDefinition<DriverShift, EndShiftOnBehalfInput> {
        definition
            .label("Kết thúc ca hộ")
            .icon(Icon::Square)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("Hệ thống sẽ bàn giao chuyến đang chạy và đóng ca này.")
            .visible_with(|shift| shift.ended_at.is_none())
            .schema((TextInput::new(EndShiftOnBehalfInput::END_KM)
                .label("Km kết thúc")
                .required(),))
    }

    async fn authorize(user: &User, shift: &DriverShift) -> laravel::Result<Access> {
        Ability::check(DriverShiftPolicy::update, Some(user), shift).await
    }

    async fn handle(
        shift: &mut DriverShift,
        user: &User,
        input: EndShiftOnBehalfInput,
    ) -> laravel::Result<ActionResult> {
        shifts::end_on_behalf(shift.id, input.end_km, user).await?;
        Ok(ActionResult::success("Đã kết thúc ca hộ."))
    }
}

#[halogen::resource(
    model = DriverShift,
    policy = DriverShiftPolicy,
    navigation_group = AdminNavGroup::Activities,
    navigation_icon = Icon::Clock,
    navigation_label = "Ca trực",
    navigation_sort = 1
)]
impl halogen::ResourceHooks for DriverShiftResource {
    fn query(query: Builder<DriverShift>, _user: Option<&User>, _configuration: &()) -> Builder<DriverShift> {
        query.with(DriverShift::legs)
    }

    fn form(form: Form<DriverShift>) -> Form<DriverShift> {
        form.components((
            TextInput::new(DriverShift::driver_id)
                .label("Lái xe")
                .integer()
                .required(),
            Select::new(DriverShift::shift_type)
                .label("Loại ca")
                .options([
                    (ShiftType::Full, "Cả ca"),
                    (ShiftType::MorningHalf, "Nửa ca sáng"),
                    (ShiftType::NightHalf, "Nửa ca đêm"),
                ])
                .required(),
            DateTimePicker::new(DriverShift::started_at)
                .label("Bắt đầu ca")
                .required(),
            DateTimePicker::new(DriverShift::ended_at).label("Kết thúc ca"),
        ))
    }

    fn table(table: Table<DriverShift>) -> Table<DriverShift> {
        table
            .columns((
                TextColumn::new(DriverShift::id).label("Mã ca").sortable(),
                TextColumn::new(DriverShift::driver_id).label("Lái xe").sortable(),
                TextColumn::computed("shift_type_label", |shift: &DriverShift| {
                    shift_type_label(shift.shift_type)
                })
                .label("Loại ca"),
                TextColumn::new(DriverShift::started_at)
                    .label("Bắt đầu")
                    .date_time()
                    .sortable(),
                TextColumn::new(DriverShift::ended_at).label("Kết thúc").date_time(),
                TextColumn::new(DriverShift::work_date)
                    .label("Ngày làm việc")
                    .sortable(),
            ))
            .default_sort(DriverShift::started_at, halogen::table::SortDirection::Desc)
    }

    fn infolist(infolist: Infolist<DriverShift>) -> Infolist<DriverShift> {
        infolist.components((
            TextEntry::new(DriverShift::id).label("Mã ca"),
            TextEntry::new(DriverShift::driver_id).label("Lái xe"),
            TextEntry::computed("shift_type_label", |shift: &DriverShift| {
                shift_type_label(shift.shift_type)
            })
            .label("Loại ca"),
            TextEntry::new(DriverShift::started_at).label("Bắt đầu"),
            TextEntry::new(DriverShift::ended_at).label("Kết thúc"),
            TextEntry::computed("kpi", |shift: &DriverShift| {
                let mut total = Decimal::from(0);
                let mut loaded = Decimal::from(0);
                let mut empty = Decimal::from(0);
                for leg in shift.legs.iter() {
                    total += leg.total_km.clone();
                    loaded += leg.loaded_km.clone();
                    empty += leg.empty_km.clone();
                }
                format!(
                    "Tổng {total} km · Có tải {loaded} km · Rỗng {empty} km · {} chuyến",
                    shift.legs.len()
                )
            })
            .label("KPI ca"),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<EndShiftOnBehalf>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_action::<BulkCreateShifts>()
    }

    fn created_notification(_record: &DriverShift) -> Option<Notification> {
        Some(Notification::new("Đã tạo ca trực").status(Status::Success))
    }

    fn saved_notification(_record: &DriverShift) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật ca trực").status(Status::Success))
    }
}
