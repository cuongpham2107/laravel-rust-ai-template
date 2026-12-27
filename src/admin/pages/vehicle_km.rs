use std::cmp::Ordering;
use std::collections::HashMap;

use halogen::action::{ActionDefinition, ActionResult, PageAction, PageActions};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{Color, Icon, PageTable, Width};
use laravel::auth::{Ability, Access, Authenticated};
use laravel::http::Download;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::admin::pages::reports::{
    apply_sorts, filter_text, month_options, plate_matches, selected_date_bounds, selected_period, source_page,
    source_page_size, text_matches, year_options,
};
use crate::models::{AdminPolicy, User, Vehicle};
use crate::services::exports::export_simple_table_xlsx;
use crate::services::reports::km_audit::KmAuditKind;
use crate::services::reports::{KmEntrySource, audit_trip_km, vehicle_km_summary};

#[derive(halogen::Row, Serialize, Clone)]
pub struct VehicleKmReportRow {
    #[row(key)]
    pub row_key: String,
    pub year: i32,
    pub month: i32,
    pub mode: String,
    pub vehicle_id: u64,
    pub plate_number: String,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub total_km: f64,
    pub trip_count: usize,
    pub trip_id: u64,
    pub source: String,
    pub kind: String,
    pub km: Option<f64>,
    pub minutes: Option<u32>,
    pub km_per_hour: Option<f64>,
}

pub struct VehicleKmReportSource;

impl TableSource<User> for VehicleKmReportSource {
    type Row = VehicleKmReportRow;

    const SORTABLE: &'static [&'static str] = &[
        "row_key",
        "vehicle_id",
        "plate_number",
        "loaded_km",
        "empty_km",
        "total_km",
        "trip_count",
        "trip_id",
        "source",
        "kind",
        "km",
        "minutes",
        "km_per_hour",
    ];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["year", "month", "mode"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Self::Row>> {
        let (year, month, day) = selected_period(&query.filters);
        let mode = filter_text(&query.filters, "mode").unwrap_or("km");
        let mut rows = collect_rows(year, month, day, mode, query.search.as_deref()).await?;

        apply_sorts(&mut rows, &query.sort, compare_rows);
        let (offset, per_page) = source_page_size(query);
        Ok(source_page(rows, offset, per_page))
    }
}

async fn collect_rows(
    year: i32,
    month: u8,
    day: Option<u8>,
    mode: &str,
    search: Option<&str>,
) -> laravel::Result<Vec<VehicleKmReportRow>> {
    let (from, to) = selected_date_bounds(year, month, day);
    if mode == "audit" {
        let mut rows: Vec<VehicleKmReportRow> = audit_trip_km(from, to, None)
            .await?
            .into_iter()
            .enumerate()
            .map(|(index, finding)| {
                let source = match finding.source {
                    KmEntrySource::Driver => "Lái xe".to_owned(),
                    KmEntrySource::Staff => "Điều hành".to_owned(),
                };
                let (kind, km, minutes, km_per_hour) = match finding.kind {
                    KmAuditKind::TripDistanceDangerous { km } => (
                        "Quãng đường chuyến nguy hiểm".to_owned(),
                        Some(km.to_f64().unwrap_or(0.0)),
                        None,
                        None,
                    ),
                    KmAuditKind::TripDistanceWarning { km } => (
                        "Quãng đường chuyến cảnh báo".to_owned(),
                        Some(km.to_f64().unwrap_or(0.0)),
                        None,
                        None,
                    ),
                    KmAuditKind::GapBetweenTrips { km, minutes } => (
                        "Khoảng cách giữa hai chuyến".to_owned(),
                        Some(km.to_f64().unwrap_or(0.0)),
                        Some(minutes),
                        None,
                    ),
                    KmAuditKind::ExcessiveSpeed { km_per_hour } => (
                        "Tốc độ bất thường".to_owned(),
                        None,
                        None,
                        Some(km_per_hour.to_f64().unwrap_or(0.0)),
                    ),
                    KmAuditKind::SuddenJump { km, minutes } => (
                        "Km tăng đột ngột".to_owned(),
                        Some(km.to_f64().unwrap_or(0.0)),
                        Some(minutes),
                        None,
                    ),
                };
                VehicleKmReportRow {
                    row_key: format!("audit-{}-{}", finding.trip_id, index),
                    year,
                    month: i32::from(month),
                    mode: "audit".to_owned(),
                    vehicle_id: finding.vehicle_id,
                    plate_number: finding.plate_number,
                    loaded_km: 0.0,
                    empty_km: 0.0,
                    total_km: 0.0,
                    trip_count: 0,
                    trip_id: finding.trip_id,
                    source,
                    kind,
                    km,
                    minutes,
                    km_per_hour,
                }
            })
            .collect();
        if let Some(search) = search.filter(|value| !value.trim().is_empty()) {
            rows.retain(|row| {
                plate_matches(&row.plate_number, search)
                    || text_matches(&row.kind, search)
                    || text_matches(&row.source, search)
            });
        }
        return Ok(rows);
    }

    let mut rows: Vec<VehicleKmReportRow> = Vec::new();
    let summary = vehicle_km_summary(&[], from, to).await?;
    if !summary.is_empty() {
        let vehicle_ids: Vec<u64> = summary.iter().map(|row| row.vehicle_id).collect();
        let plates: HashMap<u64, String> = Vehicle::query()
            .filter(Vehicle::id.is_in(&vehicle_ids))
            .get()
            .await?
            .into_iter()
            .map(|vehicle| (vehicle.id, vehicle.plate_number))
            .collect();
        rows = summary
            .into_iter()
            .map(|row| {
                let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
                let empty = row.empty_km.to_f64().unwrap_or(0.0);
                let plate_number = plates.get(&row.vehicle_id).cloned().unwrap_or_default();
                VehicleKmReportRow {
                    row_key: format!("km-{}", row.vehicle_id),
                    year,
                    month: i32::from(month),
                    mode: "km".to_owned(),
                    vehicle_id: row.vehicle_id,
                    plate_number,
                    loaded_km: loaded,
                    empty_km: empty,
                    total_km: loaded + empty,
                    trip_count: row.trip_count,
                    trip_id: 0,
                    source: String::new(),
                    kind: String::new(),
                    km: None,
                    minutes: None,
                    km_per_hour: None,
                }
            })
            .collect();
    }
    if let Some(search) = search.filter(|value| !value.trim().is_empty()) {
        rows.retain(|row| plate_matches(&row.plate_number, search));
    }
    Ok(rows)
}

fn compare_rows(left: &VehicleKmReportRow, right: &VehicleKmReportRow, field: &str) -> Ordering {
    match field {
        "row_key" => left.row_key.cmp(&right.row_key),
        "vehicle_id" => left.vehicle_id.cmp(&right.vehicle_id),
        "plate_number" => reports_plate_order(&left.plate_number, &right.plate_number),
        "loaded_km" => left.loaded_km.total_cmp(&right.loaded_km),
        "empty_km" => left.empty_km.total_cmp(&right.empty_km),
        "total_km" => left.total_km.total_cmp(&right.total_km),
        "trip_count" => left.trip_count.cmp(&right.trip_count),
        "trip_id" => left.trip_id.cmp(&right.trip_id),
        "source" => left.source.cmp(&right.source),
        "kind" => left.kind.cmp(&right.kind),
        "km" => left.km.unwrap_or(0.0).total_cmp(&right.km.unwrap_or(0.0)),
        "minutes" => left.minutes.cmp(&right.minutes),
        "km_per_hour" => left
            .km_per_hour
            .unwrap_or(0.0)
            .total_cmp(&right.km_per_hour.unwrap_or(0.0)),
        _ => Ordering::Equal,
    }
}

fn reports_plate_order(left: &str, right: &str) -> Ordering {
    left.to_lowercase().cmp(&right.to_lowercase())
}

fn report_table() -> Table<VehicleKmReportRow> {
    Table::new()
        .columns((
            TextColumn::new(VehicleKmReportRow::plate_number)
                .label("Biển số")
                .searchable()
                .sortable(),
            TextColumn::new(VehicleKmReportRow::loaded_km)
                .label("Km có hàng")
                .numeric(1)
                .sortable(),
            TextColumn::new(VehicleKmReportRow::empty_km)
                .label("Km không hàng")
                .numeric(1)
                .sortable(),
            TextColumn::new(VehicleKmReportRow::total_km)
                .label("Tổng km")
                .numeric(1)
                .sortable(),
            TextColumn::new(VehicleKmReportRow::trip_count)
                .label("Số chuyến")
                .numeric(0)
                .sortable(),
            TextColumn::new(VehicleKmReportRow::trip_id).label("Chuyến").sortable(),
            TextColumn::new(VehicleKmReportRow::source).label("Nguồn").sortable(),
            TextColumn::new(VehicleKmReportRow::kind).label("Bất thường").sortable(),
            TextColumn::new(VehicleKmReportRow::km).label("Km lỗi").sortable(),
            TextColumn::new(VehicleKmReportRow::minutes).label("Phút").sortable(),
            TextColumn::new(VehicleKmReportRow::km_per_hour)
                .label("Km/h")
                .sortable(),
        ))
        .filters((
            SelectFilter::new(VehicleKmReportRow::year)
                .label("Năm")
                .options(year_options()),
            SelectFilter::new(VehicleKmReportRow::month)
                .label("Tháng")
                .options(month_options()),
            SelectFilter::new(VehicleKmReportRow::mode)
                .label("Chế độ")
                .options([("km", "Km xe"), ("audit", "Rà lỗi km")]),
        ))
        .default_sort(VehicleKmReportRow::plate_number, SortDirection::Asc)
        .paginated([1, 10, 25, 50])
        .default_pagination_page_option(10)
}

fn page_table() -> PageTable<User> {
    PageTable::source(VehicleKmReportSource, report_table())
}

#[halogen::page(
    policy = AdminPolicy::view_vehicle_km_report,
    slug = "vehicle-km-report",
    title = "Báo cáo km xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for VehicleKmReport {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportVehicleKmExcelAction>()
    }
}

#[halogen::page(
    policy = AdminPolicy::view_vehicle_km_report,
    slug = "vehicle-km-reports",
    title = "Báo cáo km xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for VehicleKmReportsAlias {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportVehicleKmExcelAction>()
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportVehicleKmInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
    #[serde(default)]
    pub mode: Option<String>,
}

#[derive(halogen::Action)]
pub struct ExportVehicleKmExcelAction;

impl PageAction<VehicleKmReport> for ExportVehicleKmExcelAction {
    type Input = ExportVehicleKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_heading("Xuất Excel báo cáo km xe")
            .modal_description("Chọn kỳ báo cáo và chế độ dữ liệu cần xuất.")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                TextInput::new(ExportVehicleKmInput::year).label("Năm").integer(),
                TextInput::new(ExportVehicleKmInput::month).label("Tháng").integer(),
                Select::new(ExportVehicleKmInput::mode)
                    .label("Chế độ")
                    .options([("km", "Km xe"), ("audit", "Rà lỗi km")])
                    .default("km"),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_vehicle_km_report, Some(user), ()).await
    }

    async fn handle(_user: &User, input: ExportVehicleKmInput) -> laravel::Result<ActionResult> {
        let (year, month) = crate::admin::pages::reports::period(input.year, input.month);
        let mode = if input.mode.as_deref() == Some("audit") {
            "audit"
        } else {
            "km"
        };
        Ok(ActionResult::none().redirect(format!(
            "/admin/vehicle-km-report/export?year={year}&month={month}&mode={mode}"
        )))
    }
}

#[laravel::query]
pub struct ExportVehicleKmQuery {
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub mode: Option<String>,
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ExportVehicleKmQuery>,
) -> laravel::Result<Download> {
    crate::admin::pages::reports::require_permission(&user, "View:VehicleKmReport").await?;
    let (year, month) = crate::admin::pages::reports::period(query.year, query.month);
    let mode = if query.mode.as_deref() == Some("audit") {
        "audit"
    } else {
        "km"
    };
    let rows = collect_rows(year, month, None, mode, None).await?;
    let (headers, values, filename) = if mode == "audit" {
        (
            vec!["Biển số", "Chuyến", "Nguồn", "Bất thường", "Km", "Phút", "Km/h"],
            rows.iter()
                .map(|row| {
                    vec![
                        row.plate_number.clone(),
                        row.trip_id.to_string(),
                        row.source.clone(),
                        row.kind.clone(),
                        row.km.map(|value| value.to_string()).unwrap_or_default(),
                        row.minutes.map(|value| value.to_string()).unwrap_or_default(),
                        row.km_per_hour.map(|value| value.to_string()).unwrap_or_default(),
                    ]
                })
                .collect::<Vec<_>>(),
            format!("ra-loi-km-xe-{year}-{month}.xlsx"),
        )
    } else {
        (
            vec!["Biển số", "Km có hàng", "Km không hàng", "Tổng km", "Số chuyến"],
            rows.iter()
                .map(|row| {
                    vec![
                        row.plate_number.clone(),
                        row.loaded_km.to_string(),
                        row.empty_km.to_string(),
                        row.total_km.to_string(),
                        row.trip_count.to_string(),
                    ]
                })
                .collect::<Vec<_>>(),
            format!("bao-cao-km-xe-{year}-{month}.xlsx"),
        )
    };
    let bytes = export_simple_table_xlsx(&headers, &values)?;
    Ok(Download::new(filename, bytes))
}

impl PageAction<VehicleKmReportsAlias> for ExportVehicleKmExcelAction {
    type Input = ExportVehicleKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<VehicleKmReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<VehicleKmReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<VehicleKmReport>>::handle(user, input).await
    }
}
