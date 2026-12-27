use std::cmp::Ordering;

use halogen::form::Form;
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{PageTable, Width};
use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde::Serialize;

use crate::admin::pages::reports::{
    apply_sorts, day_options, month_options, plate_matches, selected_date_bounds, selected_period, source_page,
    source_page_size, text_matches, year_options,
};
use crate::models::{AdminPolicy, CheckpointType, Driver, RouteStop, Trip, TripCheckpoint, TripPolicy, User};

#[derive(halogen::Row, Serialize, Clone)]
pub struct TripTimelineRow {
    #[row(key)]
    pub id: u64,
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub trip_id: u64,
    pub trip_code: String,
    pub plate_number: String,
    pub driver_name: String,
    pub status: String,
    pub checkpoint: String,
    pub occurred_at: String,
    pub km_reading: Option<f64>,
    pub stop_name: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub photo_count: usize,
}

fn checkpoint_label(kind: CheckpointType) -> &'static str {
    match kind {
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

fn status_label(status: crate::models::TripStatus) -> &'static str {
    match status {
        crate::models::TripStatus::Pending => "Chờ chạy",
        crate::models::TripStatus::Started => "Đã bắt đầu",
        crate::models::TripStatus::Delivering => "Đang giao",
        crate::models::TripStatus::Delivered => "Đã giao",
        crate::models::TripStatus::Handover => "Chờ đổi lái",
        crate::models::TripStatus::Completed => "Hoàn thành",
        crate::models::TripStatus::Cancelled => "Đã hủy",
    }
}

pub struct TripTimelineSource;

impl TableSource<User> for TripTimelineSource {
    type Row = TripTimelineRow;

    const SORTABLE: &'static [&'static str] = &[
        "id",
        "trip_id",
        "trip_code",
        "plate_number",
        "driver_name",
        "status",
        "checkpoint",
        "occurred_at",
        "km_reading",
        "photo_count",
    ];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["year", "month", "day"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Self::Row>> {
        let (year, month, day) = selected_period(&query.filters);
        let (from, to) = selected_date_bounds(year, month, day);
        let (from_ts, to_ts) = crate::services::reports::vn_date_bounds(from, to);
        let checkpoints = TripCheckpoint::query()
            .filter(TripCheckpoint::occurred_at.ge(from_ts) & TripCheckpoint::occurred_at.lt(to_ts))
            .with((
                TripCheckpoint::trip.with((Trip::vehicle, Trip::driver.with(Driver::user))),
                TripCheckpoint::driver.with(Driver::user),
                TripCheckpoint::stop.with(RouteStop::location),
                TripCheckpoint::photos,
            ))
            .oldest(TripCheckpoint::occurred_at)
            .order_by(TripCheckpoint::id.asc())
            .get()
            .await?;

        let mut rows: Vec<TripTimelineRow> = checkpoints
            .into_iter()
            .map(|checkpoint| {
                let trip = &checkpoint.trip;
                let plate_number = trip.vehicle.plate_number.clone();
                let driver_name = checkpoint
                    .driver
                    .as_ref()
                    .map(|driver| driver.user.name.clone())
                    .or_else(|| trip.driver.as_ref().map(|driver| driver.user.name.clone()))
                    .or_else(|| trip.external_driver_name.clone())
                    .unwrap_or_else(|| "—".to_owned());
                let stop_name = checkpoint.stop.as_ref().and_then(|stop| {
                    stop.location
                        .as_ref()
                        .map(crate::admin::resources::helpers::location_code_label)
                        .or_else(|| stop.address.clone())
                });
                TripTimelineRow {
                    id: checkpoint.id,
                    year,
                    month: i32::from(month),
                    day: i32::from(day.unwrap_or(0)),
                    trip_id: trip.id,
                    trip_code: trip.trip_code.clone(),
                    plate_number,
                    driver_name,
                    status: status_label(trip.status).to_owned(),
                    checkpoint: checkpoint_label(checkpoint.checkpoint_type).to_owned(),
                    occurred_at: checkpoint.occurred_at.to_string(),
                    km_reading: checkpoint.km_reading.and_then(|value| value.to_f64()),
                    stop_name,
                    lat: checkpoint.gps_lat.and_then(|value| value.to_f64()),
                    lng: checkpoint.gps_lng.and_then(|value| value.to_f64()),
                    photo_count: checkpoint.photos.len(),
                }
            })
            .collect();

        if let Some(search) = query.search.as_deref().filter(|value| !value.trim().is_empty()) {
            rows.retain(|row| {
                plate_matches(&row.plate_number, search)
                    || text_matches(&row.trip_code, search)
                    || text_matches(&row.driver_name, search)
                    || text_matches(&row.checkpoint, search)
                    || row.stop_name.as_deref().is_some_and(|name| text_matches(name, search))
            });
        }
        apply_sorts(&mut rows, &query.sort, compare_rows);
        let (offset, per_page) = source_page_size(query);
        Ok(source_page(rows, offset, per_page))
    }
}

fn compare_rows(left: &TripTimelineRow, right: &TripTimelineRow, field: &str) -> Ordering {
    match field {
        "id" => left.id.cmp(&right.id),
        "trip_id" => left.trip_id.cmp(&right.trip_id),
        "trip_code" => left.trip_code.cmp(&right.trip_code),
        "plate_number" => left.plate_number.to_lowercase().cmp(&right.plate_number.to_lowercase()),
        "driver_name" => left.driver_name.to_lowercase().cmp(&right.driver_name.to_lowercase()),
        "status" => left.status.cmp(&right.status),
        "checkpoint" => left.checkpoint.cmp(&right.checkpoint),
        "occurred_at" => left.occurred_at.cmp(&right.occurred_at),
        "km_reading" => left
            .km_reading
            .unwrap_or(0.0)
            .total_cmp(&right.km_reading.unwrap_or(0.0)),
        "photo_count" => left.photo_count.cmp(&right.photo_count),
        _ => Ordering::Equal,
    }
}

fn timeline_table() -> Table<TripTimelineRow> {
    Table::new()
        .columns((
            TextColumn::new(TripTimelineRow::occurred_at)
                .label("Thời điểm")
                .sortable(),
            TextColumn::new(TripTimelineRow::trip_code)
                .label("Mã chuyến")
                .searchable()
                .sortable(),
            TextColumn::new(TripTimelineRow::plate_number)
                .label("Biển số")
                .searchable()
                .sortable(),
            TextColumn::new(TripTimelineRow::driver_name)
                .label("Lái xe")
                .searchable()
                .sortable(),
            TextColumn::new(TripTimelineRow::status).label("Trạng thái"),
            TextColumn::new(TripTimelineRow::checkpoint).label("Mốc").sortable(),
            TextColumn::new(TripTimelineRow::km_reading).label("Km").sortable(),
            TextColumn::new(TripTimelineRow::stop_name).label("Điểm dừng"),
            TextColumn::new(TripTimelineRow::photo_count)
                .label("Ảnh")
                .numeric(0)
                .sortable(),
        ))
        .filters((
            SelectFilter::new(TripTimelineRow::year)
                .label("Năm")
                .options(year_options()),
            SelectFilter::new(TripTimelineRow::month)
                .label("Tháng")
                .options(month_options()),
            SelectFilter::new(TripTimelineRow::day)
                .label("Ngày")
                .options(day_options()),
        ))
        .default_sort(TripTimelineRow::occurred_at, SortDirection::Asc)
        .paginated([1, 10, 25, 50])
        .default_pagination_page_option(10)
}

#[halogen::page(
    policy = AdminPolicy::view_driver_monthly_km_report,
    slug = "trip-timeline",
    title = "Dòng thời gian chuyến",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for TripTimeline {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::source(TripTimelineSource, timeline_table()))
    }
}

/// Chuyển route cũ `/admin/trips/{trip}/timeline` sang trang bảng gốc Halogen đã lọc theo mã chuyến.
pub async fn show(Authenticated(user): Authenticated<User>, trip: Trip) -> laravel::Result<Redirect> {
    user.authorize(TripPolicy::view, &trip).await?;
    Ok(Redirect::to(format!(
        "/admin/trip-timeline?search={}",
        encode_query_value(&trip.trip_code)
    )))
}

fn encode_query_value(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(char::from(byte)),
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}
