use laravel::auth::{Ability, Access};
use laravel::model::ModelNotFound;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction, InputField, ResourceAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{DatePicker, DateTimePicker, Form, FormData, Section, Select, TextInput, Textarea};
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{Color, HasOptions, Icon, Notification, Status};
use laravel::db::Builder;
use laravel::model::{Relation, update};

use crate::actions::maintenance::{self, CompleteMaintenanceJobDetails, NewMaintenanceJob, UpdateMaintenancePlan};
use crate::admin::AdminNavGroup;
use crate::models::{
    MaintenanceJobType, MaintenancePriority, MaintenanceStatus, StopKind, Trip, User, VehicleMaintenanceJob,
    VehicleMaintenanceJobPolicy,
};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

fn parse_job_type(raw: Option<&str>) -> Option<MaintenanceJobType> {
    match raw {
        Some("periodic_maintenance") => Some(MaintenanceJobType::PeriodicMaintenance),
        Some("repair") => Some(MaintenanceJobType::Repair),
        Some("inspection") => Some(MaintenanceJobType::Inspection),
        Some("registration") => Some(MaintenanceJobType::Registration),
        Some("insurance") => Some(MaintenanceJobType::Insurance),
        _ => None,
    }
}

fn parse_priority(raw: Option<&str>) -> Option<MaintenancePriority> {
    match raw {
        Some("urgent") => Some(MaintenancePriority::Urgent),
        Some("high") => Some(MaintenancePriority::High),
        Some("medium") => Some(MaintenancePriority::Medium),
        Some("low") => Some(MaintenancePriority::Low),
        _ => None,
    }
}

fn priority_key(priority: MaintenancePriority) -> &'static str {
    match priority {
        MaintenancePriority::Urgent => "urgent",
        MaintenancePriority::High => "high",
        MaintenancePriority::Medium => "medium",
        MaintenancePriority::Low => "low",
    }
}

fn job_type_label(job_type: MaintenanceJobType) -> &'static str {
    match job_type {
        MaintenanceJobType::PeriodicMaintenance => "Bảo dưỡng định kỳ",
        MaintenanceJobType::Repair => "Sửa chữa",
        MaintenanceJobType::Inspection => "Kiểm tra",
        MaintenanceJobType::Registration => "Đăng kiểm",
        MaintenanceJobType::Insurance => "Bảo hiểm",
    }
}

fn priority_label(priority: MaintenancePriority) -> &'static str {
    match priority {
        MaintenancePriority::Urgent => "Khẩn cấp",
        MaintenancePriority::High => "Cao",
        MaintenancePriority::Medium => "Trung bình",
        MaintenancePriority::Low => "Thấp",
    }
}

fn status_label(status: MaintenanceStatus) -> &'static str {
    match status {
        MaintenanceStatus::Pending => "Chờ thực hiện",
        MaintenanceStatus::InProgress => "Đang thực hiện",
        MaintenanceStatus::Completed => "Hoàn thành",
        MaintenanceStatus::Cancelled => "Đã hủy",
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CreateMaintenanceJobInput {
    pub vehicle_id: u64,
    pub title: String,
    pub planned_date: Date,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub job_type: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub remind_before_days: Option<i16>,
    #[serde(default)]
    pub estimated_cost: Option<Decimal>,
    #[serde(default)]
    pub garage: Option<String>,
    #[serde(default)]
    pub technician: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub destination_location_id: Option<u64>,
    #[serde(default)]
    pub destination_address: Option<String>,
}

impl CreateMaintenanceJobInput {
    const VEHICLE_ID: InputField<Self, u64> = InputField::new("vehicle_id");
    const TITLE: InputField<Self, String> = InputField::new("title");
    const PLANNED_DATE: InputField<Self, Date> = InputField::new("planned_date");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const JOB_TYPE: InputField<Self, Option<String>> = InputField::new("job_type");
    const PRIORITY: InputField<Self, Option<String>> = InputField::new("priority");
    const DESCRIPTION: InputField<Self, Option<String>> = InputField::new("description");
    const REMIND_BEFORE_DAYS: InputField<Self, Option<i16>> = InputField::new("remind_before_days");
    const ESTIMATED_COST: InputField<Self, Option<Decimal>> = InputField::new("estimated_cost");
    const GARAGE: InputField<Self, Option<String>> = InputField::new("garage");
    const TECHNICIAN: InputField<Self, Option<String>> = InputField::new("technician");
    const NOTES: InputField<Self, Option<String>> = InputField::new("notes");
    const DESTINATION_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("destination_location_id");
    const DESTINATION_ADDRESS: InputField<Self, Option<String>> = InputField::new("destination_address");
}

#[derive(halogen::Action)]
pub struct CreateMaintenanceJobWithTrip;

impl ResourceAction<VehicleMaintenanceJobResource> for CreateMaintenanceJobWithTrip {
    type Input = CreateMaintenanceJobInput;

    fn definition(
        definition: ActionDefinition<(), CreateMaintenanceJobInput>,
    ) -> ActionDefinition<(), CreateMaintenanceJobInput> {
        definition
            .label("Tạo phiếu bảo dưỡng")
            .icon(Icon::Wrench)
            .color(Color::Primary)
            .schema((
                TextInput::new(CreateMaintenanceJobInput::VEHICLE_ID)
                    .label("Xe")
                    .integer()
                    .required(),
                TextInput::new(CreateMaintenanceJobInput::TITLE)
                    .label("Tiêu đề")
                    .required()
                    .max_length(255),
                DatePicker::new(CreateMaintenanceJobInput::PLANNED_DATE)
                    .label("Ngày dự kiến")
                    .required(),
                TextInput::new(CreateMaintenanceJobInput::DRIVER_ID)
                    .label("Lái xe")
                    .integer(),
                Select::new(CreateMaintenanceJobInput::JOB_TYPE)
                    .label("Loại phiếu")
                    .options([
                        ("periodic_maintenance", "Bảo dưỡng định kỳ"),
                        ("repair", "Sửa chữa"),
                        ("inspection", "Kiểm tra"),
                        ("registration", "Đăng kiểm"),
                        ("insurance", "Bảo hiểm"),
                    ]),
                Select::new(CreateMaintenanceJobInput::PRIORITY)
                    .label("Ưu tiên")
                    .options([
                        ("urgent", "Khẩn cấp"),
                        ("high", "Cao"),
                        ("medium", "Trung bình"),
                        ("low", "Thấp"),
                    ]),
                Textarea::new(CreateMaintenanceJobInput::DESCRIPTION).label("Mô tả"),
                TextInput::new(CreateMaintenanceJobInput::REMIND_BEFORE_DAYS)
                    .label("Nhắc trước (ngày)")
                    .integer(),
                TextInput::new(CreateMaintenanceJobInput::ESTIMATED_COST).label("Chi phí dự kiến"),
                TextInput::new(CreateMaintenanceJobInput::GARAGE).label("Gara"),
                TextInput::new(CreateMaintenanceJobInput::TECHNICIAN).label("Kỹ thuật viên"),
                Textarea::new(CreateMaintenanceJobInput::NOTES).label("Ghi chú"),
                TextInput::new(CreateMaintenanceJobInput::DESTINATION_LOCATION_ID)
                    .label("Mã điểm đến")
                    .integer(),
                TextInput::new(CreateMaintenanceJobInput::DESTINATION_ADDRESS)
                    .label("Địa chỉ điểm đến")
                    .max_length(255),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(VehicleMaintenanceJobPolicy::create, Some(user), ()).await
    }

    async fn handle(user: &User, input: CreateMaintenanceJobInput) -> laravel::Result<ActionResult> {
        let trip = maintenance::create_job_with_trip(
            NewMaintenanceJob {
                vehicle_id: input.vehicle_id,
                driver_id: input.driver_id,
                job_type: parse_job_type(input.job_type.as_deref()).unwrap_or(MaintenanceJobType::PeriodicMaintenance),
                priority: parse_priority(input.priority.as_deref()),
                title: input.title,
                description: input.description,
                planned_date: input.planned_date,
                planned_at: None,
                remind_before_days: input.remind_before_days,
                estimated_cost: input.estimated_cost,
                garage: input.garage,
                technician: input.technician,
                notes: input.notes,
                destination_location_id: input.destination_location_id,
                destination_address: input.destination_address,
            },
            user,
        )
        .await?;
        Ok(ActionResult::success(format!(
            "Đã tạo phiếu bảo dưỡng kèm chuyến {}.",
            trip.trip_code
        )))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct UpdateMaintenancePlanInput {
    #[serde(default)]
    pub planned_date: Option<Date>,
    #[serde(default)]
    pub planned_at: Option<Timestamp>,
    #[serde(default)]
    pub garage: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub driver_id: Option<u64>,
    #[serde(default)]
    pub workshop_location_id: Option<u64>,
    #[serde(default)]
    pub destination_location_id: Option<u64>,
    #[serde(default)]
    pub destination_address: Option<String>,
}

impl UpdateMaintenancePlanInput {
    const PLANNED_DATE: InputField<Self, Option<Date>> = InputField::new("planned_date");
    const PLANNED_AT: InputField<Self, Option<Timestamp>> = InputField::new("planned_at");
    const GARAGE: InputField<Self, Option<String>> = InputField::new("garage");
    const PRIORITY: InputField<Self, Option<String>> = InputField::new("priority");
    const DESCRIPTION: InputField<Self, Option<String>> = InputField::new("description");
    const NOTES: InputField<Self, Option<String>> = InputField::new("notes");
    const DRIVER_ID: InputField<Self, Option<u64>> = InputField::new("driver_id");
    const WORKSHOP_LOCATION_ID: InputField<Self, Option<u64>> = InputField::new("workshop_location_id");
    const DESTINATION_ADDRESS: InputField<Self, Option<String>> = InputField::new("destination_address");
}

#[derive(halogen::Action)]
pub struct UpdateMaintenancePlanAction;

impl halogen::Action<VehicleMaintenanceJobResource> for UpdateMaintenancePlanAction {
    type Input = UpdateMaintenancePlanInput;

    fn definition(
        definition: ActionDefinition<VehicleMaintenanceJob, UpdateMaintenancePlanInput>,
    ) -> ActionDefinition<VehicleMaintenanceJob, UpdateMaintenancePlanInput> {
        definition
            .label("Sửa kế hoạch")
            .icon(Icon::Pencil)
            .visible_with(|job| matches!(job.status, MaintenanceStatus::Pending | MaintenanceStatus::InProgress))
            .fill_with(|job, _: &User| {
                let trip = job.trip.try_loaded().and_then(Option::as_ref);
                let end_stop = trip.and_then(|trip| trip.stops.iter().find(|stop| stop.kind == StopKind::End));
                let location_id = end_stop.and_then(|stop| stop.location_id);
                UpdateMaintenancePlanInput {
                    planned_date: Some(job.planned_date),
                    planned_at: trip.and_then(|trip| trip.planned_at),
                    garage: job.garage.clone(),
                    priority: Some(priority_key(job.priority).to_owned()),
                    description: job.description.clone(),
                    notes: job.notes.clone(),
                    driver_id: trip.and_then(|trip| trip.driver_id),
                    workshop_location_id: location_id,
                    destination_location_id: location_id,
                    destination_address: end_stop.and_then(|stop| stop.address.clone()),
                }
            })
            .schema((
                DatePicker::new(UpdateMaintenancePlanInput::PLANNED_DATE).label("Ngày dự kiến"),
                DateTimePicker::new(UpdateMaintenancePlanInput::PLANNED_AT)
                    .label("Giờ dự kiến")
                    .native()
                    .without_seconds(),
                TextInput::new(UpdateMaintenancePlanInput::GARAGE).label("Gara"),
                Select::new(UpdateMaintenancePlanInput::PRIORITY)
                    .label("Ưu tiên")
                    .options([
                        ("urgent", "Khẩn cấp"),
                        ("high", "Cao"),
                        ("medium", "Trung bình"),
                        ("low", "Thấp"),
                    ]),
                TextInput::new(UpdateMaintenancePlanInput::DRIVER_ID)
                    .label("Lái xe")
                    .integer(),
                Select::new(UpdateMaintenancePlanInput::WORKSHOP_LOCATION_ID)
                    .label("Xưởng sửa chữa")
                    .search_results_with(super::orders::search_locations)
                    .option_label_with(super::orders::label_location),
                TextInput::new(UpdateMaintenancePlanInput::DESTINATION_ADDRESS)
                    .label("Địa chỉ điểm đến")
                    .max_length(255),
                Textarea::new(UpdateMaintenancePlanInput::DESCRIPTION)
                    .label("Mô tả")
                    .column_span_full(),
                Textarea::new(UpdateMaintenancePlanInput::NOTES)
                    .label("Ghi chú")
                    .column_span_full(),
            ))
    }

    async fn authorize(user: &User, job: &VehicleMaintenanceJob) -> laravel::Result<Access> {
        Ability::check(VehicleMaintenanceJobPolicy::update, Some(user), job).await
    }

    async fn handle(
        job: &mut VehicleMaintenanceJob,
        _user: &User,
        input: UpdateMaintenancePlanInput,
    ) -> laravel::Result<ActionResult> {
        let trip = maintenance_trip_for(job).await?;
        maintenance::update_planned_trip(
            trip.id,
            UpdateMaintenancePlan {
                planned_date: input.planned_date,
                planned_at: input.planned_at,
                garage: input.garage.clone(),
                driver_id: input.driver_id,
                destination_location_id: input.workshop_location_id.or(input.destination_location_id),
                destination_address: input.destination_address,
            },
        )
        .await?;
        let mut updated_job = VehicleMaintenanceJob::find_or_fail(job.id).await?;
        let priority = parse_priority(input.priority.as_deref());
        update!(updated_job {
            priority: priority.unwrap_or(updated_job.priority),
            description: input.description.or_else(|| updated_job.description.clone()),
            notes: input.notes.or_else(|| updated_job.notes.clone()),
        })
        .await?;
        Ok(ActionResult::success("Đã cập nhật kế hoạch bảo dưỡng."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CompleteMaintenanceJobInput {
    #[serde(default)]
    pub completed_at: Option<Date>,
    #[serde(default)]
    pub km_at_service: Option<Decimal>,
    #[serde(default)]
    pub actual_cost: Option<Decimal>,
    #[serde(default)]
    pub garage: Option<String>,
    #[serde(default)]
    pub technician: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

impl CompleteMaintenanceJobInput {
    const COMPLETED_AT: InputField<Self, Option<Date>> = InputField::new("completed_at");
    const KM_AT_SERVICE: InputField<Self, Option<Decimal>> = InputField::new("km_at_service");
    const ACTUAL_COST: InputField<Self, Option<Decimal>> = InputField::new("actual_cost");
    const GARAGE: InputField<Self, Option<String>> = InputField::new("garage");
    const TECHNICIAN: InputField<Self, Option<String>> = InputField::new("technician");
    const NOTES: InputField<Self, Option<String>> = InputField::new("notes");
}

#[derive(halogen::Action)]
pub struct CompleteMaintenanceJobAction;

impl halogen::Action<VehicleMaintenanceJobResource> for CompleteMaintenanceJobAction {
    type Input = CompleteMaintenanceJobInput;

    fn definition(
        definition: ActionDefinition<VehicleMaintenanceJob, CompleteMaintenanceJobInput>,
    ) -> ActionDefinition<VehicleMaintenanceJob, CompleteMaintenanceJobInput> {
        definition
            .label("Hoàn thành BDSC")
            .icon(Icon::Check)
            .color(Color::Success)
            .requires_confirmation()
            .modal_heading("Hoàn thành công việc bảo dưỡng")
            .modal_submit_action_label("Xác nhận hoàn thành")
            .visible_with(|job| matches!(job.status, MaintenanceStatus::Pending | MaintenanceStatus::InProgress))
            .schema((
                DatePicker::new(CompleteMaintenanceJobInput::COMPLETED_AT)
                    .label("Ngày hoàn thành")
                    .required(),
                TextInput::new(CompleteMaintenanceJobInput::KM_AT_SERVICE)
                    .label("Km lúc làm")
                    .numeric()
                    .required(),
                TextInput::new(CompleteMaintenanceJobInput::ACTUAL_COST)
                    .label("Chi phí thực tế")
                    .numeric(),
                TextInput::new(CompleteMaintenanceJobInput::GARAGE).label("Garage"),
                TextInput::new(CompleteMaintenanceJobInput::TECHNICIAN).label("Kỹ thuật viên"),
                Textarea::new(CompleteMaintenanceJobInput::NOTES).label("Ghi chú"),
            ))
    }

    async fn authorize(user: &User, job: &VehicleMaintenanceJob) -> laravel::Result<Access> {
        Ability::check(VehicleMaintenanceJobPolicy::update, Some(user), job).await
    }

    async fn handle(
        job: &mut VehicleMaintenanceJob,
        _user: &User,
        input: CompleteMaintenanceJobInput,
    ) -> laravel::Result<ActionResult> {
        let completed_at = input.completed_at.map(|date| {
            date.at(0, 0, 0, 0)
                .in_tz(VIETNAM_TZ)
                .expect("Asia/Ho_Chi_Minh is a valid timezone")
                .timestamp()
        });
        maintenance::complete_job_detailed(
            job.id,
            CompleteMaintenanceJobDetails {
                actual_cost: input.actual_cost,
                km_at_service: input.km_at_service,
                next_service_date: None,
                notes: input.notes,
                garage: input.garage,
                technician: input.technician,
                completed_at,
            },
        )
        .await?;
        Ok(ActionResult::success("Đã hoàn thành phiếu bảo dưỡng."))
    }
}

async fn maintenance_trip_for(job: &VehicleMaintenanceJob) -> laravel::Result<Trip> {
    Trip::query()
        .filter(Trip::maintenance_job_id.eq(job.id))
        .first()
        .await?
        .ok_or_else(|| {
            ModelNotFound {
                model: "Trip",
                key: None,
            }
            .into()
        })
}

#[halogen::resource(
    model = VehicleMaintenanceJob,
    policy = VehicleMaintenanceJobPolicy,
    simple,
    without_create_page,
    model_label = "Công việc bảo dưỡng",
    plural_model_label = "Công việc bảo dưỡng",
    navigation_group = AdminNavGroup::Maintenance,
    navigation_icon = Icon::Wrench,
    navigation_label = "Công việc bảo dưỡng",
    navigation_sort = 1,
    record_title_attribute = VehicleMaintenanceJob::title
)]
impl halogen::ResourceHooks for VehicleMaintenanceJobResource {
    fn query(
        query: Builder<VehicleMaintenanceJob>,
        _user: Option<&User>,
        _configuration: &(),
    ) -> Builder<VehicleMaintenanceJob> {
        query.with(VehicleMaintenanceJob::trip.with(Trip::stops))
    }

    fn form(form: Form<VehicleMaintenanceJob>) -> Form<VehicleMaintenanceJob> {
        form.components((
            Section::new("Thông tin công việc").columns(2).schema((
                TextInput::new(VehicleMaintenanceJob::vehicle_id)
                    .label("Xe")
                    .integer()
                    .required(),
                Select::new(VehicleMaintenanceJob::job_type)
                    .label("Loại phiếu")
                    .options([
                        (MaintenanceJobType::PeriodicMaintenance, "Bảo dưỡng định kỳ"),
                        (MaintenanceJobType::Repair, "Sửa chữa"),
                        (MaintenanceJobType::Inspection, "Kiểm tra"),
                        (MaintenanceJobType::Registration, "Đăng kiểm"),
                        (MaintenanceJobType::Insurance, "Bảo hiểm"),
                    ])
                    .required(),
                Select::new(VehicleMaintenanceJob::priority).label("Ưu tiên").options([
                    (MaintenancePriority::Urgent, "Khẩn cấp"),
                    (MaintenancePriority::High, "Cao"),
                    (MaintenancePriority::Medium, "Trung bình"),
                    (MaintenancePriority::Low, "Thấp"),
                ]),
                TextInput::new(VehicleMaintenanceJob::title)
                    .label("Tiêu đề")
                    .required()
                    .max_length(255),
                Textarea::new(VehicleMaintenanceJob::description)
                    .label("Mô tả")
                    .column_span_full(),
            )),
            Section::new("Kế hoạch & thực hiện").columns(2).schema((
                DatePicker::new(VehicleMaintenanceJob::planned_date)
                    .label("Ngày dự kiến")
                    .required(),
                TextInput::new(VehicleMaintenanceJob::remind_before_days)
                    .label("Nhắc trước (ngày)")
                    .integer(),
                TextInput::new(VehicleMaintenanceJob::garage).label("Gara"),
                TextInput::new(VehicleMaintenanceJob::technician).label("Kỹ thuật viên"),
                TextInput::new(VehicleMaintenanceJob::km_at_service)
                    .label("Km lúc bảo dưỡng")
                    .numeric(),
                DatePicker::new(VehicleMaintenanceJob::next_service_date).label("Bảo dưỡng tiếp theo"),
                DateTimePicker::new(VehicleMaintenanceJob::completed_at)
                    .label("Hoàn thành lúc")
                    .native()
                    .without_seconds(),
            )),
            Section::new("Chi phí & ghi chú").columns(2).schema((
                TextInput::new(VehicleMaintenanceJob::estimated_cost)
                    .label("Chi phí dự kiến")
                    .numeric(),
                TextInput::new(VehicleMaintenanceJob::actual_cost)
                    .label("Chi phí thực tế")
                    .numeric(),
                Textarea::new(VehicleMaintenanceJob::notes)
                    .label("Ghi chú")
                    .column_span_full(),
            )),
        ))
    }

    fn infolist(infolist: Infolist<VehicleMaintenanceJob>) -> Infolist<VehicleMaintenanceJob> {
        infolist.components((
            TextEntry::new(VehicleMaintenanceJob::vehicle_id).label("Biển số xe"),
            TextEntry::new(VehicleMaintenanceJob::title).label("Tên công việc"),
            TextEntry::new(VehicleMaintenanceJob::job_type)
                .label("Loại bảo dưỡng")
                .badge()
                .labels(MaintenanceJobType::options()),
            TextEntry::new(VehicleMaintenanceJob::priority)
                .label("Mức ưu tiên")
                .badge()
                .labels(MaintenancePriority::options()),
            TextEntry::new(VehicleMaintenanceJob::status)
                .label("Trạng thái")
                .badge()
                .labels([
                    (MaintenanceStatus::Pending, "Chờ thực hiện"),
                    (MaintenanceStatus::InProgress, "Đang thực hiện"),
                    (MaintenanceStatus::Completed, "Hoàn thành"),
                    (MaintenanceStatus::Cancelled, "Hủy"),
                ]),
            TextEntry::new(VehicleMaintenanceJob::description).label("Mô tả"),
            TextEntry::new(VehicleMaintenanceJob::planned_date)
                .label("Ngày dự kiến")
                .date(),
            TextEntry::new(VehicleMaintenanceJob::completed_at)
                .label("Hoàn thành lúc")
                .date_time(),
            TextEntry::new(VehicleMaintenanceJob::estimated_cost).label("Chi phí dự kiến"),
            TextEntry::new(VehicleMaintenanceJob::actual_cost).label("Chi phí thực tế"),
            TextEntry::new(VehicleMaintenanceJob::garage).label("Xưởng sửa chữa"),
            TextEntry::new(VehicleMaintenanceJob::technician).label("Thợ sửa chữa"),
            TextEntry::new(VehicleMaintenanceJob::km_at_service).label("Km tại sửa chữa"),
            TextEntry::new(VehicleMaintenanceJob::next_service_date)
                .label("Lần bảo dưỡng tiếp theo")
                .date(),
            TextEntry::new(VehicleMaintenanceJob::notes).label("Ghi chú"),
        ))
    }

    fn table(table: Table<VehicleMaintenanceJob>) -> Table<VehicleMaintenanceJob> {
        table
            .columns((
                TextColumn::new(VehicleMaintenanceJob::id).label("Mã phiếu").sortable(),
                TextColumn::computed("bdsc_trip_code", |job: &VehicleMaintenanceJob| {
                    job.trip
                        .as_ref()
                        .map_or_else(|| "—".to_owned(), |trip| trip.trip_code.clone())
                })
                .label("Chuyến BDSC"),
                TextColumn::new(VehicleMaintenanceJob::vehicle_id)
                    .label("Xe")
                    .sortable(),
                TextColumn::computed("job_type_label", |job: &VehicleMaintenanceJob| {
                    job_type_label(job.job_type)
                })
                .label("Loại phiếu"),
                TextColumn::new(VehicleMaintenanceJob::title)
                    .label("Tiêu đề")
                    .searchable()
                    .sortable(),
                TextColumn::computed("priority_label", |job: &VehicleMaintenanceJob| {
                    priority_label(job.priority)
                })
                .label("Ưu tiên"),
                TextColumn::new(VehicleMaintenanceJob::planned_date)
                    .label("Ngày dự kiến")
                    .date()
                    .sortable(),
                TextColumn::new(VehicleMaintenanceJob::estimated_cost).label("Chi phí dự kiến"),
                TextColumn::new(VehicleMaintenanceJob::actual_cost).label("Chi phí thực tế"),
                TextColumn::new(VehicleMaintenanceJob::km_at_service).label("Km bảo dưỡng"),
                TextColumn::new(VehicleMaintenanceJob::next_service_date)
                    .label("Ngày bảo dưỡng tiếp")
                    .date(),
                TextColumn::computed("status_label", |job: &VehicleMaintenanceJob| status_label(job.status))
                    .label("Trạng thái")
                    .badge(),
                TextColumn::new(VehicleMaintenanceJob::completed_at)
                    .label("Hoàn tất lúc")
                    .date_time(),
                TextColumn::new(VehicleMaintenanceJob::garage).label("Gara"),
                TextColumn::new(VehicleMaintenanceJob::technician).label("Kỹ thuật viên"),
            ))
            .filters((
                SelectFilter::query("search")
                    .label("Tìm kiếm")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| {
                            let Some(term) = values.first().filter(|value| !value.is_empty()) else {
                                return query;
                            };
                            let pattern = format!("%{}%", term.to_lowercase());
                            let condition: laravel::db::Condition = laravel::db::raw!(
                                "lower(vehicle_maintenance_jobs.title) LIKE {pattern}
                             OR lower(COALESCE(vehicle_maintenance_jobs.garage, '')) LIKE {pattern}
                             OR lower(COALESCE(vehicle_maintenance_jobs.technician, '')) LIKE {pattern}
                             OR lower(COALESCE(vehicle_maintenance_jobs.notes, '')) LIKE {pattern}"
                            )
                            .into();
                            query.filter(condition)
                        },
                    ),
                SelectFilter::query("status")
                    .label("Trạng thái")
                    .placeholder("Tất cả")
                    .options([
                        ("pending", "Chờ thực hiện"),
                        ("in_progress", "Đang thực hiện"),
                        ("completed", "Hoàn thành"),
                        ("cancelled", "Đã hủy"),
                    ])
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| match values
                            .first()
                            .map(String::as_str)
                        {
                            Some("pending") => {
                                query.filter(VehicleMaintenanceJob::status.eq(MaintenanceStatus::Pending))
                            }
                            Some("in_progress") => {
                                query.filter(VehicleMaintenanceJob::status.eq(MaintenanceStatus::InProgress))
                            }
                            Some("completed") => {
                                query.filter(VehicleMaintenanceJob::status.eq(MaintenanceStatus::Completed))
                            }
                            Some("cancelled") => {
                                query.filter(VehicleMaintenanceJob::status.eq(MaintenanceStatus::Cancelled))
                            }
                            _ => query,
                        },
                    ),
                SelectFilter::query("job_type")
                    .label("Loại phiếu")
                    .options([
                        ("periodic_maintenance", "Bảo dưỡng định kỳ"),
                        ("repair", "Sửa chữa"),
                        ("inspection", "Kiểm tra"),
                        ("registration", "Đăng ký"),
                        ("insurance", "Bảo hiểm"),
                    ])
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| {
                            let Some(job_type) = values.first().and_then(|value| parse_job_type(Some(value.as_str())))
                            else {
                                return query;
                            };
                            query.filter(VehicleMaintenanceJob::job_type.eq(job_type))
                        },
                    ),
                SelectFilter::query("priority")
                    .label("Ưu tiên")
                    .options([
                        ("urgent", "Khẩn cấp"),
                        ("high", "Ưu tiên cao"),
                        ("medium", "Trung bình"),
                        ("low", "Thấp"),
                    ])
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| {
                            let Some(priority) = values.first().and_then(|value| parse_priority(Some(value.as_str())))
                            else {
                                return query;
                            };
                            query.filter(VehicleMaintenanceJob::priority.eq(priority))
                        },
                    ),
                SelectFilter::query("planned_from")
                    .label("Dự kiến từ ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| {
                            let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                                return query;
                            };
                            query.filter(VehicleMaintenanceJob::planned_date.ge(date))
                        },
                    ),
                SelectFilter::query("planned_to")
                    .label("Dự kiến đến ngày")
                    .search_results_with(super::helpers::search_term_options)
                    .option_labels_with(super::helpers::label_terms)
                    .query_with(
                        |query: Builder<VehicleMaintenanceJob>, _user: &User, values: &[String]| {
                            let Some(date) = values.first().and_then(|value| super::helpers::parse_date(value)) else {
                                return query;
                            };
                            query.filter(VehicleMaintenanceJob::planned_date.le(date))
                        },
                    ),
            ))
            .search_with(|query: Builder<VehicleMaintenanceJob>, _user: &User, search: &str| {
                let term = search.trim();
                if term.is_empty() {
                    return query;
                }
                let pattern = format!("%{}%", term.to_lowercase());
                let condition: laravel::db::Condition = laravel::db::raw!(
                    "lower(vehicle_maintenance_jobs.title) LIKE {pattern}
                     OR lower(COALESCE(vehicle_maintenance_jobs.garage, '')) LIKE {pattern}
                     OR lower(COALESCE(vehicle_maintenance_jobs.technician, '')) LIKE {pattern}
                     OR lower(COALESCE(vehicle_maintenance_jobs.notes, '')) LIKE {pattern}"
                )
                .into();
                query.filter(condition)
            })
            .default_sort(VehicleMaintenanceJob::created_at, halogen::table::SortDirection::Desc)
    }

    async fn create_record(
        data: FormData<VehicleMaintenanceJob>,
        user: &User,
    ) -> laravel::Result<VehicleMaintenanceJob> {
        create_job_from_form(data, user).await
    }

    async fn save_record(
        mut record: VehicleMaintenanceJob,
        data: FormData<VehicleMaintenanceJob>,
        _user: &User,
    ) -> laravel::Result<VehicleMaintenanceJob> {
        update!(record {
            vehicle_id: data.get(VehicleMaintenanceJob::vehicle_id).unwrap_or(record.vehicle_id),
            job_type: data.get(VehicleMaintenanceJob::job_type).unwrap_or(record.job_type),
            priority: data.get(VehicleMaintenanceJob::priority).unwrap_or(record.priority),
            title: data
                .get(VehicleMaintenanceJob::title)
                .unwrap_or_else(|| record.title.clone()),
            description: data
                .get(VehicleMaintenanceJob::description)
                .unwrap_or_else(|| record.description.clone()),
            planned_date: data
                .get(VehicleMaintenanceJob::planned_date)
                .unwrap_or(record.planned_date),
            remind_before_days: data
                .get(VehicleMaintenanceJob::remind_before_days)
                .unwrap_or(record.remind_before_days),
            estimated_cost: data
                .get(VehicleMaintenanceJob::estimated_cost)
                .unwrap_or_else(|| record.estimated_cost.clone()),
            actual_cost: data
                .get(VehicleMaintenanceJob::actual_cost)
                .unwrap_or_else(|| record.actual_cost.clone()),
            garage: data
                .get(VehicleMaintenanceJob::garage)
                .unwrap_or_else(|| record.garage.clone()),
            technician: data
                .get(VehicleMaintenanceJob::technician)
                .unwrap_or_else(|| record.technician.clone()),
            km_at_service: data
                .get(VehicleMaintenanceJob::km_at_service)
                .unwrap_or_else(|| record.km_at_service.clone()),
            next_service_date: data
                .get(VehicleMaintenanceJob::next_service_date)
                .unwrap_or(record.next_service_date),
            notes: data
                .get(VehicleMaintenanceJob::notes)
                .unwrap_or_else(|| record.notes.clone()),
            completed_at: data
                .get(VehicleMaintenanceJob::completed_at)
                .unwrap_or(record.completed_at),
        })
        .await?;

        Ok(record)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<UpdateMaintenancePlanAction>()
            .add::<CompleteMaintenanceJobAction>()
    }

    fn index_header_actions(actions: Actions<Self>, _configuration: &()) -> Actions<Self> {
        actions
    }

    fn created_notification(_record: &VehicleMaintenanceJob) -> Option<Notification> {
        Some(Notification::new("Đã tạo phiếu bảo dưỡng").status(Status::Success))
    }

    fn saved_notification(_record: &VehicleMaintenanceJob) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật phiếu bảo dưỡng").status(Status::Success))
    }
}

async fn create_job_from_form(
    data: FormData<VehicleMaintenanceJob>,
    user: &User,
) -> laravel::Result<VehicleMaintenanceJob> {
    let Some(vehicle_id) = data.get(VehicleMaintenanceJob::vehicle_id) else {
        return Err(InvalidInput::new().with("vehicle_id", "Vui lòng chọn xe.").into());
    };
    let Some(planned_date) = data.get(VehicleMaintenanceJob::planned_date) else {
        return Err(InvalidInput::new()
            .with("planned_date", "Vui lòng chọn ngày dự kiến.")
            .into());
    };
    let title = data.get(VehicleMaintenanceJob::title).unwrap_or_default();
    let description = data.get(VehicleMaintenanceJob::description).flatten();
    let job_type = data
        .get(VehicleMaintenanceJob::job_type)
        .unwrap_or(MaintenanceJobType::PeriodicMaintenance);
    let priority = data.get(VehicleMaintenanceJob::priority);
    let remind_before_days = data.get(VehicleMaintenanceJob::remind_before_days);
    let estimated_cost = data.get(VehicleMaintenanceJob::estimated_cost).flatten();
    let garage = data.get(VehicleMaintenanceJob::garage).flatten();
    let technician = data.get(VehicleMaintenanceJob::technician).flatten();
    let notes = data.get(VehicleMaintenanceJob::notes).flatten();

    let trip = maintenance::create_job_with_trip(
        NewMaintenanceJob {
            vehicle_id,
            driver_id: None,
            job_type,
            priority,
            title,
            description,
            planned_date,
            planned_at: None,
            remind_before_days,
            estimated_cost,
            garage,
            technician,
            notes,
            destination_location_id: None,
            destination_address: None,
        },
        user,
    )
    .await?;

    let job_id = trip
        .maintenance_job_id
        .ok_or_else(|| laravel::Error::msg("missing maintenance job"))?;
    let mut job = VehicleMaintenanceJob::find_or_fail(job_id).await?;
    update!(job {
        actual_cost: data.get(VehicleMaintenanceJob::actual_cost).flatten(),
        km_at_service: data.get(VehicleMaintenanceJob::km_at_service).flatten(),
        next_service_date: data.get(VehicleMaintenanceJob::next_service_date).flatten(),
        completed_at: data.get(VehicleMaintenanceJob::completed_at).flatten(),
    })
    .await?;

    Ok(job)
}
