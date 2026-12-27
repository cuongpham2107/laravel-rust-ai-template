use std::cmp::Ordering;

use halogen::action::{ActionDefinition, ActionResult, PageAction, PageActions};
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Color, Icon, PageTable, Width};
use laravel::auth::{Ability, Access, Authenticated};
use laravel::http::{Download, Json, Response};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::pages::reports::{
    ReportQuery, apply_sorts, month_options, month_range, period, plate_matches, require_permission, selected_period,
    source_page, source_page_size, text_matches, year_options,
};
use crate::config::tms::TmsConfig;
use crate::jobs::exports::{
    ExportDriverMonthlyKmExcelJob, ExportDriverMonthlyKmRequest, driver_km_export_request_path,
};
use crate::models::{AdminPolicy, CheckpointType, Driver, RouteStop, Trip, TripCheckpoint, TripLeg, TripStatus, User};
use crate::services::exports::export_driver_monthly_km_xlsx_filtered;
use crate::services::reports::{driver_monthly_km_filtered, driver_monthly_trips_filtered, driver_monthly_trips_page};
use crate::support::tracking_url::sign_export_url;

const EXPORT_DIRECTORY: &str = "exports/trip-excel";

#[derive(Serialize)]
struct QueuedExportResponse {
    export_id: String,
    status: &'static str,
    status_url: String,
    message: &'static str,
}

#[derive(Serialize)]
pub struct ExportStatusResponse {
    export_id: String,
    status: &'static str,
    download_url: Option<String>,
    filename: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct ExportMetadata {
    user_id: u64,
    filename: String,
}

#[derive(halogen::Row, Serialize, Clone)]
pub struct DriverMonthlyKmRow {
    #[row(key)]
    pub driver_id: u64,
    pub year: i32,
    pub month: i32,
    pub driver_name: String,
    pub employee_code: Option<String>,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub total_km: f64,
    pub trip_count: usize,
    pub anomalous_trip_count: usize,
}

pub struct DriverMonthlyKmSource;

impl TableSource<User> for DriverMonthlyKmSource {
    type Row = DriverMonthlyKmRow;

    const SORTABLE: &'static [&'static str] = &[
        "driver_id",
        "driver_name",
        "employee_code",
        "loaded_km",
        "empty_km",
        "total_km",
        "trip_count",
        "anomalous_trip_count",
    ];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["year", "month"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Self::Row>> {
        let (year, month, _day) = selected_period(&query.filters);
        let (from, to) = month_range(year, month);
        let search = query.search.as_deref().filter(|value| !value.trim().is_empty());
        let plate_matches_trips = match search {
            Some(search) => driver_monthly_trips_filtered(from, to, None)
                .await?
                .iter()
                .any(|trip| plate_matches(&trip.plate_number, search)),
            None => false,
        };
        let plate_filter = if plate_matches_trips { search } else { None };
        let mut rows: Vec<DriverMonthlyKmRow> = driver_monthly_km_filtered(from, to, plate_filter)
            .await?
            .into_iter()
            .map(|row| {
                let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
                let empty = row.empty_km.to_f64().unwrap_or(0.0);
                DriverMonthlyKmRow {
                    driver_id: row.driver_id,
                    year,
                    month: i32::from(month),
                    driver_name: row.driver_name,
                    employee_code: row.employee_code,
                    loaded_km: loaded,
                    empty_km: empty,
                    total_km: loaded + empty,
                    trip_count: row.trip_count,
                    anomalous_trip_count: row.anomalous_trip_count,
                }
            })
            .collect();
        if let Some(search) = search
            && !plate_matches_trips
        {
            rows.retain(|row| {
                text_matches(&row.driver_name, search)
                    || row
                        .employee_code
                        .as_deref()
                        .is_some_and(|code| text_matches(code, search))
            });
        }
        apply_sorts(&mut rows, &query.sort, compare_rows);
        let (offset, per_page) = source_page_size(query);
        Ok(source_page(rows, offset, per_page))
    }
}

fn compare_rows(left: &DriverMonthlyKmRow, right: &DriverMonthlyKmRow, field: &str) -> Ordering {
    match field {
        "driver_id" => left.driver_id.cmp(&right.driver_id),
        "driver_name" => left.driver_name.to_lowercase().cmp(&right.driver_name.to_lowercase()),
        "employee_code" => left.employee_code.cmp(&right.employee_code),
        "loaded_km" => left.loaded_km.total_cmp(&right.loaded_km),
        "empty_km" => left.empty_km.total_cmp(&right.empty_km),
        "total_km" => left.total_km.total_cmp(&right.total_km),
        "trip_count" => left.trip_count.cmp(&right.trip_count),
        "anomalous_trip_count" => left.anomalous_trip_count.cmp(&right.anomalous_trip_count),
        _ => Ordering::Equal,
    }
}

fn driver_km_table() -> Table<DriverMonthlyKmRow> {
    Table::new()
        .columns((
            TextColumn::new(DriverMonthlyKmRow::driver_name)
                .label("Lái xe")
                .searchable()
                .sortable(),
            TextColumn::new(DriverMonthlyKmRow::employee_code).label("Mã NV"),
            TextColumn::new(DriverMonthlyKmRow::loaded_km)
                .label("Km có hàng")
                .numeric(1)
                .sortable(),
            TextColumn::new(DriverMonthlyKmRow::empty_km)
                .label("Km không hàng")
                .numeric(1)
                .sortable(),
            TextColumn::new(DriverMonthlyKmRow::total_km)
                .label("Tổng km")
                .numeric(1)
                .sortable(),
            TextColumn::new(DriverMonthlyKmRow::trip_count)
                .label("Số chuyến")
                .numeric(0)
                .sortable(),
            TextColumn::new(DriverMonthlyKmRow::anomalous_trip_count)
                .label("Chuyến bất thường")
                .numeric(0)
                .sortable(),
        ))
        .filters((
            SelectFilter::new(DriverMonthlyKmRow::year)
                .label("Năm")
                .options(year_options()),
            SelectFilter::new(DriverMonthlyKmRow::month)
                .label("Tháng")
                .options(month_options()),
        ))
        .default_sort(DriverMonthlyKmRow::total_km, SortDirection::Desc)
        .paginated([1, 10, 25, 50])
        .default_pagination_page_option(10)
}

fn page_table() -> PageTable<User> {
    PageTable::source(DriverMonthlyKmSource, driver_km_table())
}

#[halogen::page(
    policy = AdminPolicy::view_driver_monthly_km_report,
    slug = "driver-monthly-km-report",
    title = "Báo cáo km tháng lái xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for DriverMonthlyKmReport {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportDriverMonthlyKmAction>()
    }
}

#[halogen::page(
    policy = AdminPolicy::view_driver_monthly_km_report,
    slug = "driver-monthly-km-reports",
    title = "Báo cáo km tháng lái xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for DriverMonthlyKmReportsAlias {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportDriverMonthlyKmAction>()
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportDriverMonthlyKmInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
    #[serde(default)]
    pub plate: Option<String>,
}

#[derive(halogen::Action)]
pub struct ExportDriverMonthlyKmAction;

impl PageAction<DriverMonthlyKmReport> for ExportDriverMonthlyKmAction {
    type Input = ExportDriverMonthlyKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_heading("Xuất Excel báo cáo km tháng lái xe")
            .modal_description("Chọn kỳ báo cáo và biển số xe cần xuất (để trống để xuất tất cả).")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                TextInput::new(ExportDriverMonthlyKmInput::year).label("Năm").integer(),
                TextInput::new(ExportDriverMonthlyKmInput::month)
                    .label("Tháng")
                    .integer(),
                TextInput::new(ExportDriverMonthlyKmInput::plate)
                    .label("Biển số xe")
                    .placeholder("VD: 29H-12345"),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_driver_monthly_km_report, Some(user), ()).await
    }

    async fn handle(user: &User, input: ExportDriverMonthlyKmInput) -> laravel::Result<ActionResult> {
        let (year, month) = period(input.year, input.month);
        let (from, to) = month_range(year, month);
        let plate = input.plate.as_deref().map(str::trim).filter(|value| !value.is_empty());
        let threshold = laravel::config().section::<TmsConfig>().excel_export_sync_threshold;
        let total_trips = driver_monthly_trips_page(from, to, plate, 1, 25).await?.total;
        if total_trips > threshold {
            let queued = queue_export(user.id, from, to, plate, year, month).await?;
            let message = format!(
                "Đã xếp hàng xuất Excel: {} (theo dõi tại {}).",
                queued.export_id, queued.status_url
            );
            return Ok(ActionResult::success(message).data(queued));
        }
        let mut query = form_urlencoded::Serializer::new(String::new());
        query.append_pair("year", &year.to_string());
        query.append_pair("month", &month.to_string());
        if let Some(plate) = plate {
            query.append_pair("plate", plate);
        }
        query.append_pair("background", "0");
        Ok(ActionResult::none().redirect(format!("/admin/driver-monthly-km-reports/export?{}", query.finish())))
    }
}

impl PageAction<DriverMonthlyKmReportsAlias> for ExportDriverMonthlyKmAction {
    type Input = ExportDriverMonthlyKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<DriverMonthlyKmReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<DriverMonthlyKmReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<DriverMonthlyKmReport>>::handle(user, input).await
    }
}

async fn queue_export(
    user_id: u64,
    from: laravel::time::civil::Date,
    to: laravel::time::civil::Date,
    plate: Option<&str>,
    year: i32,
    month: u8,
) -> laravel::Result<QueuedExportResponse> {
    let export_id = format!(
        "driver-km-{}-{}",
        laravel::now().timestamp().as_second(),
        laravel::str::random(16)
    );
    let output_path = format!("{EXPORT_DIRECTORY}/{export_id}.xlsx");
    let filename = format!("km-lai-xe-{year}-{month}.xlsx");
    let request = ExportDriverMonthlyKmRequest {
        plate: plate.map(str::to_owned),
    };
    storage::put(
        &driver_km_export_request_path(&output_path),
        serde_json::to_vec(&request)?,
    )
    .await?;
    storage::put(
        &metadata_path(&export_id),
        serde_json::to_vec(&ExportMetadata { user_id, filename })?,
    )
    .await?;
    ExportDriverMonthlyKmExcelJob { from, to, output_path }
        .dispatch()
        .await?;
    Ok(QueuedExportResponse {
        status_url: format!("/admin/driver-monthly-km-reports/export/{export_id}/status"),
        export_id,
        status: "processing",
        message: "Tệp Excel lớn đang được tạo trong nền, vui lòng chờ.",
    })
}

#[derive(Serialize)]
pub struct TimelineCheckpointRow {
    pub id: u64,
    pub checkpoint_type: CheckpointType,
    pub label: &'static str,
    pub occurred_at: Timestamp,
    pub adjusted_at: Option<Timestamp>,
    pub km_reading: Option<f64>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub stop_name: Option<String>,
    pub photos: Vec<String>,
}

#[derive(Serialize)]
pub struct TimelineLegRow {
    pub sequence: i16,
    pub driver_name: String,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct TripTimeline {
    pub trip_id: u64,
    pub trip_code: String,
    pub status: TripStatus,
    pub plate_number: String,
    pub driver_name: String,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub total_km: f64,
    pub checkpoints: Vec<TimelineCheckpointRow>,
    pub legs: Vec<TimelineLegRow>,
}

fn checkpoint_label(checkpoint_type: CheckpointType) -> &'static str {
    match checkpoint_type {
        CheckpointType::Started => "Bắt đầu",
        CheckpointType::ArrivedPickup => "Đến điểm lấy",
        CheckpointType::LeftPickup => "Rời điểm lấy",
        CheckpointType::ArrivedDelivery => "Đến điểm giao",
        CheckpointType::Completed => "Hoàn thành",
        CheckpointType::DriverSwap => "Đổi lái",
        CheckpointType::End => "Kết thúc",
        CheckpointType::Cancelled => "Hủy",
    }
}

/// API trả dữ liệu dòng thời gian của một chuyến để modal `openTripTimeline` hiển thị.
pub async fn timeline(Authenticated(user): Authenticated<User>, trip: Trip) -> laravel::Result<Json<TripTimeline>> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let trip = Trip::query()
        .with((Trip::vehicle, Trip::driver.with(Driver::user)))
        .find_or_fail(trip.id)
        .await?;

    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .with((TripCheckpoint::photos, TripCheckpoint::stop.with(RouteStop::location)))
        .oldest(TripCheckpoint::occurred_at)
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;
    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .with(TripLeg::driver.with(Driver::user))
        .oldest(TripLeg::sequence)
        .get()
        .await?;

    let mut loaded = Decimal::from(0);
    let mut empty = Decimal::from(0);
    let leg_rows: Vec<TimelineLegRow> = legs
        .iter()
        .map(|leg| {
            loaded += &leg.loaded_km;
            empty += &leg.empty_km;
            TimelineLegRow {
                sequence: leg.sequence,
                driver_name: leg
                    .driver
                    .as_ref()
                    .map(|driver| driver.user.name.clone())
                    .unwrap_or_default(),
                loaded_km: leg.loaded_km.to_f64().unwrap_or(0.0),
                empty_km: leg.empty_km.to_f64().unwrap_or(0.0),
                started_at: leg.started_at,
                ended_at: leg.ended_at,
            }
        })
        .collect();

    let checkpoint_rows: Vec<TimelineCheckpointRow> = checkpoints
        .into_iter()
        .map(|checkpoint| {
            let stop_name = checkpoint.stop.as_ref().and_then(|stop| {
                stop.location
                    .as_ref()
                    .map(crate::admin::resources::helpers::location_code_label)
                    .or_else(|| stop.address.clone())
            });
            TimelineCheckpointRow {
                id: checkpoint.id,
                checkpoint_type: checkpoint.checkpoint_type,
                label: checkpoint_label(checkpoint.checkpoint_type),
                occurred_at: checkpoint.occurred_at,
                adjusted_at: checkpoint.adjusted_at,
                km_reading: checkpoint.km_reading.and_then(|km| km.to_f64()),
                lat: checkpoint.gps_lat.and_then(|value| value.to_f64()),
                lng: checkpoint.gps_lng.and_then(|value| value.to_f64()),
                stop_name,
                photos: checkpoint
                    .photos
                    .into_iter()
                    .map(|photo| photo.photo_path.clone())
                    .collect(),
            }
        })
        .collect();

    let loaded_km = loaded.to_f64().unwrap_or(0.0);
    let empty_km = empty.to_f64().unwrap_or(0.0);
    let plate_number = trip
        .vehicle
        .try_loaded()
        .map(|vehicle| vehicle.plate_number.clone())
        .unwrap_or_default();
    let driver_name = trip
        .driver
        .as_ref()
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
        .unwrap_or_default();

    Ok(Json(TripTimeline {
        trip_id: trip.id,
        trip_code: trip.trip_code,
        status: trip.status,
        plate_number,
        driver_name,
        started_at: trip.started_at,
        completed_at: trip.completed_at,
        loaded_km,
        empty_km,
        total_km: loaded_km + empty_km,
        checkpoints: checkpoint_rows,
        legs: leg_rows,
    }))
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Response> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);
    let plate = query.plate.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let force_queue = matches!(query.background.as_deref(), Some("1" | "true" | "async" | "queue"));
    let force_sync = matches!(query.background.as_deref(), Some("0" | "false" | "sync"));
    let threshold = laravel::config().section::<TmsConfig>().excel_export_sync_threshold;
    let total_trips = if force_sync {
        0
    } else if force_queue {
        threshold.saturating_add(1)
    } else {
        driver_monthly_trips_page(from, to, plate, 1, 25).await?.total
    };

    if total_trips > threshold {
        let queued = queue_export(user.id, from, to, plate, year, month).await?;
        return Ok(Response::new(Json(queued)));
    }

    let bytes = export_driver_monthly_km_xlsx_filtered(from, to, plate).await?;
    Ok(Response::new(Download::new(
        format!("km-lai-xe-{year}-{month}.xlsx"),
        bytes,
    )))
}

pub async fn export_status(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<Json<ExportStatusResponse>> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    if !valid_export_id(&export_id) {
        return Err(laravel::abort(404));
    }

    let output_path = export_output_path(&export_id);
    let completed = storage::exists(&output_path).await?;
    let metadata = read_metadata(&export_id).await?;
    if let Some(metadata) = &metadata
        && metadata.user_id != user.id
    {
        return Err(laravel::abort_with(403, "Bạn không có quyền xem tiến độ xuất này."));
    }

    if !completed {
        return Ok(Json(ExportStatusResponse {
            export_id,
            status: "processing",
            download_url: None,
            filename: None,
        }));
    }

    let filename = metadata
        .map(|metadata| metadata.filename)
        .unwrap_or_else(|| "km-lai-xe.xlsx".to_owned());
    let expires_at = laravel::now().timestamp().as_second() + 86_400;
    Ok(Json(ExportStatusResponse {
        download_url: Some(sign_export_url(&export_id, user.id, expires_at)),
        export_id,
        status: "completed",
        filename: Some(filename),
    }))
}

pub async fn export_download(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<FileResponse> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    if !valid_export_id(&export_id) {
        return Err(laravel::abort(404));
    }
    let metadata = read_metadata(&export_id).await?;
    if let Some(metadata) = &metadata
        && metadata.user_id != user.id
    {
        return Err(laravel::abort_with(403, "Bạn không có quyền tải file xuất này."));
    }
    let filename = metadata
        .map(|metadata| metadata.filename)
        .unwrap_or_else(|| format!("{export_id}.xlsx"));
    let file = storage::download(&export_output_path(&export_id))?.name(filename);
    Ok(file)
}

fn valid_export_id(export_id: &str) -> bool {
    !export_id.is_empty()
        && export_id.len() <= 128
        && export_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
}

fn export_output_path(export_id: &str) -> String {
    format!("{EXPORT_DIRECTORY}/{export_id}.xlsx")
}

fn metadata_path(export_id: &str) -> String {
    format!("{EXPORT_DIRECTORY}/{export_id}.meta.json")
}

async fn read_metadata(export_id: &str) -> laravel::Result<Option<ExportMetadata>> {
    let path = metadata_path(export_id);
    if !storage::exists(&path).await? {
        return Ok(None);
    }
    let bytes = storage::get(&path).await?;
    Ok(Some(serde_json::from_slice(&bytes)?))
}
