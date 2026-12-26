use std::collections::HashMap;

use laravel::auth::{Ability, Access};
use laravel::db::Builder;
use laravel::http::Download;
use laravel::model::ModelNotFound;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use halogen::action::{ActionDefinition, ActionResult, Actions, EditAction, InputField};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{DateTimePicker, Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon, Notification, Status, Width};

use crate::actions::checkpoint_edits::{CheckpointEdit, CheckpointEdits, apply_checkpoint_edits};
use crate::actions::km_reports::{ResolveKmReport, reject as reject_km_report, resolve as resolve_km_report};
use crate::actions::trips;
use crate::actions::{checkpoints, handovers};
use crate::admin::AdminNavGroup;
use crate::models::{KmReportStatus, Trip, TripKmReport, TripPolicy, TripStatus, User};

fn trip_status_label(status: TripStatus) -> &'static str {
    match status {
        TripStatus::Pending => "Chờ chạy",
        TripStatus::Started => "Đã bắt đầu",
        TripStatus::Delivering => "Đang giao",
        TripStatus::Delivered => "Đã giao",
        TripStatus::Handover => "Chờ đổi lái",
        TripStatus::Completed => "Hoàn thành",
        TripStatus::Cancelled => "Đã hủy",
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct HandoverTripInput {
    pub km: Decimal,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub receiver_id: Option<u64>,
}

impl HandoverTripInput {
    const KM: InputField<Self, Decimal> = InputField::new("km");
    const REASON: InputField<Self, Option<String>> = InputField::new("reason");
    const NOTE: InputField<Self, Option<String>> = InputField::new("note");
    const RECEIVER_ID: InputField<Self, Option<u64>> = InputField::new("receiver_id");
}

#[derive(halogen::Action)]
pub struct HandoverTrip;

impl halogen::Action<TripResource> for HandoverTrip {
    type Input = HandoverTripInput;

    fn definition(definition: ActionDefinition<Trip, HandoverTripInput>) -> ActionDefinition<Trip, HandoverTripInput> {
        definition
            .label("Bàn giao chuyến")
            .icon(Icon::Truck)
            .color(Color::Primary)
            .requires_confirmation()
            .visible_with(|trip| matches!(trip.status, TripStatus::Started | TripStatus::Delivering))
            .schema((
                TextInput::new(HandoverTripInput::KM).label("Km bàn giao").required(),
                halogen::form::Select::new(HandoverTripInput::REASON)
                    .label("Lý do")
                    .options([
                        ("shift_handover", "Bàn giao ca"),
                        ("cargo_not_unloaded", "Chưa dỡ hàng"),
                        ("other", "Khác"),
                    ]),
                Textarea::new(HandoverTripInput::NOTE).label("Ghi chú"),
                TextInput::new(HandoverTripInput::RECEIVER_ID)
                    .label("Mã lái xe nhận")
                    .integer(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, input: HandoverTripInput) -> laravel::Result<ActionResult> {
        let reason = match input.reason.as_deref() {
            Some("cargo_not_unloaded") => crate::models::HandoverReason::CargoNotUnloaded,
            Some("other") => crate::models::HandoverReason::Other,
            _ => crate::models::HandoverReason::ShiftHandover,
        };
        Box::pin(handovers::hand_over(handovers::HandOver {
            trip_id: trip.id,
            km: input.km,
            reason,
            note: input.note,
            receiver_id: input.receiver_id,
            occurred_at: None,
            photo_paths: Vec::new(),
        }))
        .await?;
        Ok(ActionResult::success("Đã bàn giao chuyến."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct AssignReceiverInput {
    pub receiver_id: u64,
}

impl AssignReceiverInput {
    const RECEIVER_ID: InputField<Self, u64> = InputField::new("receiver_id");
}

#[derive(halogen::Action)]
pub struct AssignReceiver;

impl halogen::Action<TripResource> for AssignReceiver {
    type Input = AssignReceiverInput;

    fn definition(
        definition: ActionDefinition<Trip, AssignReceiverInput>,
    ) -> ActionDefinition<Trip, AssignReceiverInput> {
        definition
            .label("Đổi người nhận")
            .icon(Icon::Users)
            .visible_with(|trip| trip.status == TripStatus::Handover)
            .schema((TextInput::new(AssignReceiverInput::RECEIVER_ID)
                .label("Mã lái xe nhận")
                .integer()
                .required(),))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, input: AssignReceiverInput) -> laravel::Result<ActionResult> {
        handovers::assign_receiver(trip.id, input.receiver_id).await?;
        Ok(ActionResult::success("Đã đổi người nhận chuyến."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct EditTripCheckpointInput {
    pub checkpoint_id: u64,
    #[serde(default)]
    pub km_reading: Option<Decimal>,
    #[serde(default)]
    pub adjusted_at: Option<Timestamp>,
}

impl EditTripCheckpointInput {
    const CHECKPOINT_ID: InputField<Self, u64> = InputField::new("checkpoint_id");
    const KM_READING: InputField<Self, Option<Decimal>> = InputField::new("km_reading");
    const ADJUSTED_AT: InputField<Self, Option<Timestamp>> = InputField::new("adjusted_at");
}

#[derive(halogen::Action)]
pub struct EditTripCheckpoint;

impl halogen::Action<TripResource> for EditTripCheckpoint {
    type Input = EditTripCheckpointInput;

    fn definition(
        definition: ActionDefinition<Trip, EditTripCheckpointInput>,
    ) -> ActionDefinition<Trip, EditTripCheckpointInput> {
        definition.label("Sửa mốc lịch sử").icon(Icon::Pencil).schema((
            TextInput::new(EditTripCheckpointInput::CHECKPOINT_ID)
                .label("Mã mốc")
                .integer()
                .required(),
            TextInput::new(EditTripCheckpointInput::KM_READING).label("Số km"),
            DateTimePicker::new(EditTripCheckpointInput::ADJUSTED_AT).label("Giờ điều chỉnh"),
        ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: EditTripCheckpointInput) -> laravel::Result<ActionResult> {
        apply_checkpoint_edits(
            trip.id,
            CheckpointEdits {
                edits: vec![CheckpointEdit {
                    checkpoint_id: input.checkpoint_id,
                    adjusted_at: input.adjusted_at,
                    km_reading: input.km_reading,
                }],
                deletes: Vec::new(),
            },
            user,
        )
        .await?;
        Ok(ActionResult::success("Đã sửa mốc lịch sử."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DeleteTripCheckpointInput {
    pub checkpoint_id: u64,
}

impl DeleteTripCheckpointInput {
    const CHECKPOINT_ID: InputField<Self, u64> = InputField::new("checkpoint_id");
}

#[derive(halogen::Action)]
pub struct DeleteTripCheckpoint;

impl halogen::Action<TripResource> for DeleteTripCheckpoint {
    type Input = DeleteTripCheckpointInput;

    fn definition(
        definition: ActionDefinition<Trip, DeleteTripCheckpointInput>,
    ) -> ActionDefinition<Trip, DeleteTripCheckpointInput> {
        definition
            .label("Xóa mốc ghi nhầm")
            .icon(Icon::Delete)
            .color(Color::Danger)
            .requires_confirmation()
            .schema((TextInput::new(DeleteTripCheckpointInput::CHECKPOINT_ID)
                .label("Mã mốc")
                .integer()
                .required(),))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: DeleteTripCheckpointInput) -> laravel::Result<ActionResult> {
        apply_checkpoint_edits(
            trip.id,
            CheckpointEdits {
                edits: Vec::new(),
                deletes: vec![input.checkpoint_id],
            },
            user,
        )
        .await?;
        Ok(ActionResult::success("Đã xóa mốc ghi nhầm."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CancelRunningTripInput {
    pub km: Decimal,
    pub reason: String,
}

impl CancelRunningTripInput {
    const KM: InputField<Self, Decimal> = InputField::new("km");
    const REASON: InputField<Self, String> = InputField::new("reason");
}

#[derive(halogen::Action)]
pub struct CancelRunningTrip;

impl halogen::Action<TripResource> for CancelRunningTrip {
    type Input = CancelRunningTripInput;

    fn definition(
        definition: ActionDefinition<Trip, CancelRunningTripInput>,
    ) -> ActionDefinition<Trip, CancelRunningTripInput> {
        definition
            .label("Hủy chuyến đang chạy")
            .icon(Icon::X)
            .color(Color::Danger)
            .requires_confirmation()
            .visible_with(|trip| {
                matches!(
                    trip.status,
                    TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered | TripStatus::Handover
                )
            })
            .schema((
                TextInput::new(CancelRunningTripInput::KM).label("Km hủy").required(),
                Textarea::new(CancelRunningTripInput::REASON)
                    .label("Lý do hủy")
                    .required(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: CancelRunningTripInput) -> laravel::Result<ActionResult> {
        Box::pin(checkpoints::cancel_running(trip.id, input.km, input.reason, user)).await?;
        Ok(ActionResult::success("Đã hủy chuyến đang chạy."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ResolveKmReportActionInput {
    #[serde(default)]
    pub report_id: Option<u64>,
    #[serde(default)]
    pub checkpoint_id: Option<u64>,
    #[serde(default)]
    pub new_km: Option<Decimal>,
    #[serde(default)]
    pub pending_start_km: Option<Decimal>,
    #[serde(default)]
    pub previous_checkpoint_id: Option<u64>,
    #[serde(default)]
    pub previous_new_km: Option<Decimal>,
    #[serde(default)]
    pub admin_note: Option<String>,
}

impl ResolveKmReportActionInput {
    const REPORT_ID: InputField<Self, Option<u64>> = InputField::new("report_id");
    const CHECKPOINT_ID: InputField<Self, Option<u64>> = InputField::new("checkpoint_id");
    const NEW_KM: InputField<Self, Option<Decimal>> = InputField::new("new_km");
    const PENDING_START_KM: InputField<Self, Option<Decimal>> = InputField::new("pending_start_km");
    const PREVIOUS_CHECKPOINT_ID: InputField<Self, Option<u64>> = InputField::new("previous_checkpoint_id");
    const PREVIOUS_NEW_KM: InputField<Self, Option<Decimal>> = InputField::new("previous_new_km");
    const ADMIN_NOTE: InputField<Self, Option<String>> = InputField::new("admin_note");
}

#[derive(halogen::Action)]
pub struct ResolveTripKmReport;

impl halogen::Action<TripResource> for ResolveTripKmReport {
    type Input = ResolveKmReportActionInput;

    fn definition(
        definition: ActionDefinition<Trip, ResolveKmReportActionInput>,
    ) -> ActionDefinition<Trip, ResolveKmReportActionInput> {
        definition
            .label("Xử lý báo sai km")
            .icon(Icon::Gauge)
            .color(Color::Warning)
            .schema((
                TextInput::new(ResolveKmReportActionInput::REPORT_ID)
                    .label("Mã báo cáo")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::CHECKPOINT_ID)
                    .label("Mã mốc cần sửa")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::NEW_KM).label("Km đúng"),
                TextInput::new(ResolveKmReportActionInput::PENDING_START_KM).label("Km bắt đầu đúng"),
                TextInput::new(ResolveKmReportActionInput::PREVIOUS_CHECKPOINT_ID)
                    .label("Mã mốc cuối chuyến trước")
                    .integer(),
                TextInput::new(ResolveKmReportActionInput::PREVIOUS_NEW_KM).label("Km mốc cuối chuyến trước"),
                Textarea::new(ResolveKmReportActionInput::ADMIN_NOTE).label("Ghi chú xử lý"),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: ResolveKmReportActionInput) -> laravel::Result<ActionResult> {
        let report_id = match input.report_id {
            Some(report_id) => report_id,
            None => {
                TripKmReport::query()
                    .filter(TripKmReport::trip_id.eq(trip.id))
                    .filter(TripKmReport::status.eq(KmReportStatus::Pending))
                    .first()
                    .await?
                    .ok_or(ModelNotFound {
                        model: "TripKmReport",
                        key: None,
                    })?
                    .id
            }
        };

        let corrections = match (input.checkpoint_id, input.new_km) {
            (Some(checkpoint_id), Some(new_km)) => {
                vec![crate::actions::km_reports::CheckpointCorrection { checkpoint_id, new_km }]
            }
            _ => Vec::new(),
        };
        let previous_trip_correction = match (input.previous_checkpoint_id, input.previous_new_km) {
            (Some(checkpoint_id), Some(new_km)) => {
                Some(crate::actions::km_reports::CheckpointCorrection { checkpoint_id, new_km })
            }
            _ => None,
        };

        resolve_km_report(
            report_id,
            ResolveKmReport {
                corrections,
                pending_start_km: input.pending_start_km,
                previous_trip_correction,
                admin_note: input.admin_note,
            },
            user,
        )
        .await?;

        Ok(ActionResult::success("Đã xử lý báo sai km."))
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct RejectKmReportActionInput {
    #[serde(default)]
    pub report_id: Option<u64>,
    pub admin_note: String,
}

impl RejectKmReportActionInput {
    const REPORT_ID: InputField<Self, Option<u64>> = InputField::new("report_id");
    const ADMIN_NOTE: InputField<Self, String> = InputField::new("admin_note");
}

#[derive(halogen::Action)]
pub struct RejectTripKmReport;

impl halogen::Action<TripResource> for RejectTripKmReport {
    type Input = RejectKmReportActionInput;

    fn definition(
        definition: ActionDefinition<Trip, RejectKmReportActionInput>,
    ) -> ActionDefinition<Trip, RejectKmReportActionInput> {
        definition
            .label("Từ chối báo sai km")
            .icon(Icon::X)
            .color(Color::Danger)
            .schema((
                TextInput::new(RejectKmReportActionInput::REPORT_ID)
                    .label("Mã báo cáo")
                    .integer(),
                Textarea::new(RejectKmReportActionInput::ADMIN_NOTE)
                    .label("Lý do từ chối")
                    .required(),
            ))
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::update, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, user: &User, input: RejectKmReportActionInput) -> laravel::Result<ActionResult> {
        let report_id = match input.report_id {
            Some(report_id) => report_id,
            None => {
                TripKmReport::query()
                    .filter(TripKmReport::trip_id.eq(trip.id))
                    .filter(TripKmReport::status.eq(KmReportStatus::Pending))
                    .first()
                    .await?
                    .ok_or(ModelNotFound {
                        model: "TripKmReport",
                        key: None,
                    })?
                    .id
            }
        };

        reject_km_report(report_id, input.admin_note, user).await?;
        Ok(ActionResult::success("Đã từ chối báo sai km."))
    }
}

#[derive(halogen::Action)]
pub struct CreateTrackingLink;

impl halogen::Action<TripResource> for CreateTrackingLink {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Tạo link theo dõi")
            .icon(Icon::Link)
            .color(Color::Gray)
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let url = trips::public_tracking_url(trip.id)?;
        Ok(ActionResult::success(
            Notification::new("Đã tạo link theo dõi").body(format!("Link có hiệu lực 3 ngày: {url}")),
        )
        .data(serde_json::json!({ "url": url })))
    }
}

#[derive(halogen::Action)]
pub struct ViewTripPhotos;

impl halogen::Action<TripResource> for ViewTripPhotos {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Ảnh chuyến đi")
            .icon(Icon::Camera)
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Đóng")
            .content(
                Infolist::new().components((TextEntry::loaded(
                    "photos",
                    |trip: &Trip| trip.id,
                    |trip_ids: Vec<u64>| async move {
                        let mut values = HashMap::new();
                        for trip_id in trip_ids {
                            let photos = trips::trip_photos(trip_id).await?;
                            let lines = photos
                                .iter()
                                .map(|photo| photo.photo_path.clone())
                                .collect::<Vec<_>>()
                                .join("\n");
                            values.insert(trip_id, lines);
                        }
                        Ok(values)
                    },
                )
                .label("Danh sách ảnh"),)),
            )
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(_trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[derive(halogen::Action)]
pub struct DownloadTripPhotos;

impl halogen::Action<TripResource> for DownloadTripPhotos {
    type Input = ();

    fn definition(definition: ActionDefinition<Trip, ()>) -> ActionDefinition<Trip, ()> {
        definition
            .label("Tải tất cả ảnh (.zip)")
            .icon(Icon::Download)
            .color(Color::Primary)
            .downloads()
    }

    async fn authorize(user: &User, trip: &Trip) -> laravel::Result<Access> {
        Ability::check(TripPolicy::view, Some(user), trip).await
    }

    async fn handle(trip: &mut Trip, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let bytes = trips::trip_photos_zip(trip.id).await?;
        Ok(ActionResult::download(Download::new(
            format!("{}-photos.zip", trip.trip_code),
            bytes,
        )))
    }
}

#[halogen::resource(
    model = Trip,
    policy = TripPolicy,
    navigation_group = AdminNavGroup::Operations,
    navigation_icon = Icon::Map,
    navigation_label = "Chuyến đi",
    navigation_sort = 2,
    record_title_attribute = Trip::trip_code
)]
impl halogen::ResourceHooks for TripResource {
    async fn navigation_badge(user: &User, _parent: &()) -> laravel::Result<Option<halogen::Badge>> {
        if !user.has_permission("ViewAny:Trip").await? {
            return Ok(None);
        }
        let count = TripKmReport::query()
            .filter(TripKmReport::status.eq(KmReportStatus::Pending))
            .count()
            .await?;
        Ok((count > 0).then(|| halogen::Badge::new(count)))
    }

    fn query(query: Builder<Trip>, _user: Option<&User>, _configuration: &()) -> Builder<Trip> {
        query.with((Trip::legs, Trip::checkpoints))
    }

    fn form(form: Form<Trip>) -> Form<Trip> {
        form.components((
            TextInput::new(Trip::external_driver_name)
                .label("Lái xe thuê ngoài")
                .max_length(255),
            TextInput::new(Trip::vehicle_id).label("Xe").integer().required(),
            TextInput::new(Trip::driver_id).label("Lái xe").integer(),
            DateTimePicker::new(Trip::planned_at).label("Giờ dự kiến"),
            TextInput::new(Trip::note).label("Ghi chú").max_length(255),
        ))
    }

    fn table(table: Table<Trip>) -> Table<Trip> {
        table.columns((
            TextColumn::new(Trip::trip_code)
                .label("Mã chuyến")
                .searchable()
                .sortable(),
            TextColumn::computed("status", |trip: &Trip| trip_status_label(trip.status)).label("Trạng thái"),
            TextColumn::new(Trip::vehicle_id).label("Xe").sortable(),
            TextColumn::new(Trip::driver_id).label("Lái xe"),
            TextColumn::new(Trip::planned_at)
                .label("Dự kiến")
                .date_time()
                .sortable(),
            TextColumn::new(Trip::started_at).label("Bắt đầu").date_time(),
            TextColumn::new(Trip::completed_at).label("Hoàn thành").date_time(),
            TextColumn::new(Trip::created_at)
                .label("Ngày tạo")
                .date_time()
                .sortable(),
        ))
    }

    fn infolist(infolist: Infolist<Trip>) -> Infolist<Trip> {
        infolist.components((
            TextEntry::new(Trip::trip_code).label("Mã chuyến"),
            TextEntry::computed("status", |trip: &Trip| trip_status_label(trip.status)).label("Trạng thái"),
            TextEntry::computed("legs", |trip: &Trip| {
                trip.legs
                    .iter()
                    .map(|leg| {
                        format!(
                            "#{} {} → {} km (có hàng {}, rỗng {})",
                            leg.sequence,
                            leg.start_km
                                .as_ref()
                                .map_or_else(|| "-".to_owned(), ToString::to_string),
                            leg.end_km.as_ref().map_or_else(|| "-".to_owned(), ToString::to_string),
                            leg.loaded_km,
                            leg.empty_km
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .label("Chặng lái"),
            TextEntry::computed("checkpoints", |trip: &Trip| {
                trip.checkpoints
                    .iter()
                    .map(|checkpoint| {
                        format!(
                            "{:?} lúc {} km {}",
                            checkpoint.checkpoint_type,
                            checkpoint.occurred_at,
                            checkpoint
                                .km_reading
                                .as_ref()
                                .map_or_else(|| "-".to_owned(), ToString::to_string)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .label("Mốc hành trình"),
            TextEntry::loaded(
                "photos",
                |trip: &Trip| trip.id,
                |trip_ids: Vec<u64>| async move {
                    let mut values = HashMap::new();
                    for trip_id in trip_ids {
                        let photos = trips::trip_photos(trip_id).await?;
                        let text = photos
                            .iter()
                            .map(|photo| photo.photo_path.clone())
                            .collect::<Vec<_>>()
                            .join("\n");
                        values.insert(trip_id, text);
                    }
                    Ok(values)
                },
            )
            .label("Ảnh chuyến đi"),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<HandoverTrip>()
            .add::<AssignReceiver>()
            .add::<EditTripCheckpoint>()
            .add::<DeleteTripCheckpoint>()
            .add::<CancelRunningTrip>()
            .add::<ResolveTripKmReport>()
            .add::<RejectTripKmReport>()
            .add::<CreateTrackingLink>()
            .add::<ViewTripPhotos>()
            .add::<DownloadTripPhotos>()
    }

    fn created_notification(_record: &Trip) -> Option<Notification> {
        Some(Notification::new("Đã tạo chuyến đi").status(Status::Success))
    }

    fn saved_notification(_record: &Trip) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật chuyến đi").status(Status::Success))
    }
}
