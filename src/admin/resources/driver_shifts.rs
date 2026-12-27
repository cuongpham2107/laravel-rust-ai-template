use laravel::auth::{Ability, Access};
use laravel::db::Builder;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use halogen::action::{
    ActionDefinition, ActionResult, Actions, EditAction, InputField, ResourceAction, ResourceUrlAction,
};
use halogen::entries::{Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::form::{DateTimePicker, Form, Section, Select, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, Icon, Notification, Status};

use laravel::model::Relation;

use crate::actions::shifts::{self, OpenShift};
use crate::admin::AdminNavGroup;
use crate::models::{Driver, DriverShift, DriverShiftPolicy, ShiftType, ShiftVehicle, Trip, TripLeg, User};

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

#[derive(halogen::Action)]
pub struct EndShiftAction;

impl halogen::Action<DriverShiftResource> for EndShiftAction {
    type Input = EndShiftOnBehalfInput;

    fn definition(
        definition: ActionDefinition<DriverShift, EndShiftOnBehalfInput>,
    ) -> ActionDefinition<DriverShift, EndShiftOnBehalfInput> {
        definition
            .label("Kết thúc ca")
            .icon(Icon::Square)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_heading("Kết thúc ca trực")
            .modal_description(
                "Xác nhận kết thúc ca làm việc này? Hệ thống sẽ tự động tính toán km dựa trên dữ liệu đã ghi nhận.",
            )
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
        Ok(ActionResult::success("Đã kết thúc ca."))
    }
}

#[halogen::resource(
    model = DriverShift,
    policy = DriverShiftPolicy,
    simple,
    model_label = "Ca trực lái xe",
    plural_model_label = "Ca trực lái xe",
    navigation_group = AdminNavGroup::Activities,
    navigation_icon = Icon::Clock,
    navigation_label = "Ca trực",
    navigation_sort = 1
)]
impl halogen::ResourceHooks for DriverShiftResource {
    fn query(query: Builder<DriverShift>, _user: Option<&User>, _configuration: &()) -> Builder<DriverShift> {
        query.with((
            DriverShift::legs.with(TripLeg::trip.with(Trip::vehicle)),
            DriverShift::driver.with(Driver::user),
            DriverShift::vehicles.with(ShiftVehicle::vehicle),
        ))
    }

    fn form(form: Form<DriverShift>) -> Form<DriverShift> {
        form.components((Section::new("Thông tin ca trực").columns(2).schema((
            Select::new(DriverShift::driver_id)
                .label("Lái xe")
                .search_results_with(super::helpers::search_drivers)
                .option_label_with(|id: u64| async move { super::helpers::option_label_driver(id).await })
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
                .native()
                .without_seconds()
                .required(),
            DateTimePicker::new(DriverShift::ended_at)
                .label("Kết thúc ca")
                .native()
                .without_seconds(),
        )),))
    }

    fn table(table: Table<DriverShift>) -> Table<DriverShift> {
        table
            .columns((
                TextColumn::computed("driver_name", |shift: &DriverShift| {
                    shift
                        .driver
                        .try_loaded()
                        .and_then(|driver| driver.user.try_loaded())
                        .map_or_else(|| format!("Lái xe #{}", shift.driver_id), |user| user.name.clone())
                })
                .label("Tài xế"),
                TextColumn::computed("shift_type_label", |shift: &DriverShift| {
                    shift_type_label(shift.shift_type)
                })
                .label("Loại ca")
                .badge(),
                TextColumn::new(DriverShift::started_at)
                    .label("Giờ vào ca")
                    .date_time()
                    .sortable(),
                TextColumn::new(DriverShift::ended_at)
                    .label("Giờ kết thúc ca")
                    .date_time()
                    .sortable(),
                TextColumn::computed("total_km", |shift: &DriverShift| shift_km(shift).0).label("Tổng km"),
                TextColumn::computed("loaded_km", |shift: &DriverShift| shift_km(shift).1).label("Km có hàng"),
                TextColumn::computed("empty_km", |shift: &DriverShift| shift_km(shift).2).label("Km rỗng"),
                TextColumn::new(DriverShift::work_date)
                    .label("Ngày làm việc")
                    .sortable(),
            ))
            .filters((
                SelectFilter::query("search")
                    .label("Tìm kiếm")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<DriverShift>, _user: &User, values: &[String]| {
                        let Some(term) = values.first().filter(|value| !value.is_empty()) else {
                            return query;
                        };
                        let pattern = format!("%{}%", term.to_lowercase());
                        let condition: laravel::db::Condition = laravel::db::raw!(
                            "driver_shifts.driver_id IN (
                                SELECT d.id FROM drivers d INNER JOIN users u ON u.id = d.user_id
                                WHERE lower(u.name) LIKE {pattern}
                            )
                            OR EXISTS (
                                SELECT 1 FROM trip_legs tl
                                INNER JOIN trips t ON t.id = tl.trip_id
                                INNER JOIN vehicles v ON v.id = t.vehicle_id
                                WHERE tl.shift_id = driver_shifts.id
                                  AND lower(v.plate_number) LIKE {pattern}
                            )"
                        )
                        .into();
                        query.filter(condition)
                    }),
                SelectFilter::query("driver_id")
                    .label("Tài xế")
                    .search_results_with(super::helpers::search_drivers)
                    .option_labels_with(super::helpers::label_drivers)
                    .query_with(|query: Builder<DriverShift>, _user: &User, values: &[String]| {
                        let Some(id) = values.first().and_then(|value| value.parse::<u64>().ok()) else {
                            return query;
                        };
                        query.filter(DriverShift::driver_id.eq(id))
                    }),
                SelectFilter::new(DriverShift::shift_type)
                    .label("Loại ca")
                    .enum_options(),
                SelectFilter::query("status")
                    .label("Trạng thái")
                    .options([("running", "Đang chạy"), ("ended", "Đã kết thúc")])
                    .query_with(|query: Builder<DriverShift>, _user: &User, values: &[String]| {
                        match values.first().map(String::as_str) {
                            Some("running") => query.filter(DriverShift::ended_at.is_null()),
                            Some("ended") => query.filter(DriverShift::ended_at.is_not_null()),
                            _ => query,
                        }
                    }),
                SelectFilter::query("start_date")
                    .label("Từ ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<DriverShift>, _user: &User, values: &[String]| {
                        let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                            return query;
                        };
                        let start = super::helpers::day_start(date);
                        query.filter(DriverShift::started_at.ge(start))
                    }),
                SelectFilter::query("end_date")
                    .label("Đến ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(|query: Builder<DriverShift>, _user: &User, values: &[String]| {
                        let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                            return query;
                        };
                        let end = super::helpers::next_day_start(date);
                        query.filter(DriverShift::started_at.lt(end))
                    }),
            ))
            .search_with(|query: Builder<DriverShift>, _user: &User, search: &str| {
                let term = search.trim();
                if term.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", term.to_lowercase());
                let condition: laravel::db::Condition = laravel::db::raw!(
                    "driver_shifts.driver_id IN (
                        SELECT d.id FROM drivers d INNER JOIN users u ON u.id = d.user_id
                        WHERE lower(u.name) LIKE {pattern}
                    )
                    OR EXISTS (
                        SELECT 1 FROM trip_legs tl
                        INNER JOIN trips t ON t.id = tl.trip_id
                        INNER JOIN vehicles v ON v.id = t.vehicle_id
                        WHERE tl.shift_id = driver_shifts.id
                          AND lower(v.plate_number) LIKE {pattern}
                    )"
                )
                .into();
                query.filter(condition)
            })
            .default_sort(DriverShift::started_at, halogen::table::SortDirection::Desc)
    }

    fn infolist(infolist: Infolist<DriverShift>) -> Infolist<DriverShift> {
        infolist.components((
            TextEntry::computed("driver_name", |shift: &DriverShift| {
                shift
                    .driver
                    .try_loaded()
                    .and_then(|driver| driver.user.try_loaded())
                    .map_or_else(|| format!("Lái xe #{}", shift.driver_id), |user| user.name.clone())
            })
            .label("Lái xe"),
            TextEntry::computed("vehicle_plate", |shift: &DriverShift| {
                let plates: Vec<String> = shift
                    .vehicles
                    .iter()
                    .filter_map(|item| item.vehicle.try_loaded().map(|vehicle| vehicle.plate_number.clone()))
                    .collect();
                if plates.is_empty() {
                    "-".to_owned()
                } else {
                    plates.join(", ")
                }
            })
            .label("Phương tiện"),
            TextEntry::computed("shift_type_label", |shift: &DriverShift| {
                shift_type_label(shift.shift_type)
            })
            .label("Loại ca")
            .badge(),
            TextEntry::new(DriverShift::started_at).label("Giờ vào ca"),
            TextEntry::new(DriverShift::ended_at).label("Giờ kết thúc ca"),
            TextEntry::computed("start_gps", gps_text).label("GPS vào ca"),
            TextEntry::computed("end_gps", |shift: &DriverShift| {
                match (&shift.end_lat, &shift.end_lng) {
                    (Some(lat), Some(lng)) => format!("{lat}, {lng}"),
                    _ => "-".to_owned(),
                }
            })
            .label("GPS kết thúc ca"),
            TextEntry::computed("total_km", |shift: &DriverShift| shift_km(shift).0).label("Tổng km"),
            TextEntry::computed("loaded_km", |shift: &DriverShift| shift_km(shift).1).label("Km có tải"),
            TextEntry::computed("empty_km", |shift: &DriverShift| shift_km(shift).2).label("Km rỗng"),
            TextEntry::computed("kpi", |shift: &DriverShift| {
                let (total, loaded, empty) = shift_km(shift);
                format!(
                    "Tổng {total} km · Có tải {loaded} km · Rỗng {empty} km · {} chuyến",
                    shift.legs.len()
                )
            })
            .label("KPI ca"),
            Section::new("Các chuyến đi trong ca").schema((RepeatableEntry::relationship(DriverShift::legs)
                .label("Danh sách chuyến đi")
                .table([
                    TableColumn::new("Xe"),
                    TableColumn::new("Mã chuyến"),
                    TableColumn::new("Bắt đầu"),
                    TableColumn::new("Kết thúc"),
                    TableColumn::new("Km đầu"),
                    TableColumn::new("Km cuối"),
                    TableColumn::new("Km có tải"),
                    TableColumn::new("Km rỗng"),
                ])
                .schema((
                    TextEntry::computed("vehicle_plate", |leg: &TripLeg| {
                        leg.trip
                            .try_loaded()
                            .and_then(|trip| trip.vehicle.try_loaded())
                            .map_or_else(
                                || format!("Xe #{}", leg.trip_id),
                                |vehicle| vehicle.plate_number.clone(),
                            )
                    })
                    .label("Xe"),
                    TextEntry::computed("trip_code", |leg: &TripLeg| {
                        leg.trip
                            .try_loaded()
                            .map_or_else(|| format!("Chuyến #{}", leg.trip_id), |trip| trip.trip_code.clone())
                    })
                    .label("Mã chuyến"),
                    TextEntry::new(TripLeg::started_at).label("Bắt đầu").date_time(),
                    TextEntry::new(TripLeg::ended_at).label("Kết thúc").date_time(),
                    TextEntry::new(TripLeg::start_km).label("Km đầu"),
                    TextEntry::new(TripLeg::end_km).label("Km cuối"),
                    TextEntry::new(TripLeg::loaded_km).label("Km có tải"),
                    TextEntry::new(TripLeg::empty_km).label("Km rỗng"),
                )),)),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<EndShiftOnBehalf>()
            .add::<EndShiftAction>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions.add_resource_action::<BulkCreateShifts>().add_resource_url(
            ResourceUrlAction::new("Xem dạng lịch")
                .icon(Icon::CalendarDays)
                .color(Color::Gray)
                .url_with(|_user: &User| Ok("/admin/driver-shifts/calendar".to_owned())),
        )
    }

    fn created_notification(_record: &DriverShift) -> Option<Notification> {
        Some(Notification::new("Đã tạo ca trực").status(Status::Success))
    }

    fn saved_notification(_record: &DriverShift) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật ca trực").status(Status::Success))
    }
}

fn gps_text(shift: &DriverShift) -> String {
    match (&shift.start_lat, &shift.start_lng) {
        (Some(lat), Some(lng)) => format!("{lat}, {lng}"),
        _ => "-".to_owned(),
    }
}

fn shift_km(shift: &DriverShift) -> (Decimal, Decimal, Decimal) {
    let mut total = Decimal::from(0);
    let mut loaded = Decimal::from(0);
    let mut empty = Decimal::from(0);
    for leg in shift.legs.iter() {
        total += leg.total_km.clone();
        loaded += leg.loaded_km.clone();
        empty += leg.empty_km.clone();
    }
    (total, loaded, empty)
}
