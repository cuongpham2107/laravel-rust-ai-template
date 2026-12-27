use std::cmp::Ordering;

use halogen::action::{ActionDefinition, ActionResult, PageAction, PageActions};
use halogen::form::{FileUpload, Form, Select, TextInput};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Color, Icon, PageTable, Width};
use laravel::auth::{Ability, Access, Authenticated};
use laravel::http::{Download, UploadedFile};
use laravel::inertia;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::km_cycles::{cycle_bounds_for, record_cycle_end, update_cycle_limit};
use crate::admin::pages::reports::{
    apply_sorts, month_options, period, plate_matches, selected_period, source_page, source_page_size, text_matches,
    year_options,
};
use crate::admin::widgets::{VehicleKmOverCostTrendChartWidget, month_bounds};
use crate::models::{AdminPolicy, User, Vehicle, VehicleKmCycle};
use crate::services::exports::export_simple_table_xlsx;
use crate::services::imports::cycle_start_km::import_cycle_start_km;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[derive(halogen::Row, Serialize, Clone)]
pub struct VehicleKmCycleRow {
    #[row(key)]
    pub id: u64,
    pub year: i32,
    pub month: i32,
    pub vehicle_id: u64,
    pub plate_number: String,
    pub cycle_start: String,
    pub cycle_end: Option<String>,
    pub start_km: f64,
    pub end_km: Option<f64>,
    pub km_run: Option<f64>,
    pub tracks_km_over: bool,
    pub km_limit: i32,
    pub over_km: f64,
    pub over_fee: f64,
    pub over_fee_per_km: f64,
}

pub struct VehicleKmCycleSource;

impl TableSource<User> for VehicleKmCycleSource {
    type Row = VehicleKmCycleRow;

    const SORTABLE: &'static [&'static str] = &[
        "id",
        "vehicle_id",
        "plate_number",
        "cycle_start",
        "start_km",
        "end_km",
        "km_run",
        "km_limit",
        "over_km",
        "over_fee",
        "over_fee_per_km",
    ];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["year", "month"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Self::Row>> {
        let (year, month, _day) = selected_period(&query.filters);
        let mut rows = collect_cycle_rows(year, month).await?;
        if let Some(search) = query.search.as_deref().filter(|value| !value.trim().is_empty()) {
            rows.retain(|row| plate_matches(&row.plate_number, search) || text_matches(&row.cycle_start, search));
        }
        apply_sorts(&mut rows, &query.sort, compare_cycle_rows);
        let (offset, per_page) = source_page_size(query);
        Ok(source_page(rows, offset, per_page))
    }
}

async fn collect_cycle_rows(year: i32, month: u8) -> laravel::Result<Vec<VehicleKmCycleRow>> {
    let (from, to) = month_bounds(year, month);
    let cycles = VehicleKmCycle::query()
        .with(VehicleKmCycle::vehicle)
        .filter(VehicleKmCycle::cycle_start.ge(from) & VehicleKmCycle::cycle_start.lt(to))
        .order_by(VehicleKmCycle::cycle_start.desc())
        .order_by(VehicleKmCycle::id.desc())
        .get()
        .await?;
    Ok(cycles
        .into_iter()
        .map(|cycle| VehicleKmCycleRow {
            id: cycle.id,
            year,
            month: i32::from(month),
            vehicle_id: cycle.vehicle_id,
            plate_number: cycle
                .vehicle
                .try_loaded()
                .map(|vehicle| vehicle.plate_number.clone())
                .unwrap_or_default(),
            cycle_start: cycle.cycle_start.to_string(),
            cycle_end: cycle.cycle_end.map(|value| value.to_string()),
            start_km: cycle.start_km.to_f64().unwrap_or(0.0),
            end_km: cycle.end_km.as_ref().and_then(|value| value.to_f64()),
            km_run: cycle.km_run.as_ref().and_then(|value| value.to_f64()),
            tracks_km_over: cycle.tracks_km_over,
            km_limit: cycle.km_limit,
            over_km: cycle.over_km.to_f64().unwrap_or(0.0),
            over_fee: cycle.over_fee.to_f64().unwrap_or(0.0),
            over_fee_per_km: cycle.over_fee_per_km.to_f64().unwrap_or(0.0),
        })
        .collect())
}

fn compare_cycle_rows(left: &VehicleKmCycleRow, right: &VehicleKmCycleRow, field: &str) -> Ordering {
    match field {
        "id" => left.id.cmp(&right.id),
        "vehicle_id" => left.vehicle_id.cmp(&right.vehicle_id),
        "plate_number" => left.plate_number.to_lowercase().cmp(&right.plate_number.to_lowercase()),
        "cycle_start" => left.cycle_start.cmp(&right.cycle_start),
        "start_km" => left.start_km.total_cmp(&right.start_km),
        "end_km" => left.end_km.unwrap_or(0.0).total_cmp(&right.end_km.unwrap_or(0.0)),
        "km_run" => left.km_run.unwrap_or(0.0).total_cmp(&right.km_run.unwrap_or(0.0)),
        "km_limit" => left.km_limit.cmp(&right.km_limit),
        "over_km" => left.over_km.total_cmp(&right.over_km),
        "over_fee" => left.over_fee.total_cmp(&right.over_fee),
        "over_fee_per_km" => left.over_fee_per_km.total_cmp(&right.over_fee_per_km),
        _ => Ordering::Equal,
    }
}

fn cycle_table() -> Table<VehicleKmCycleRow> {
    Table::new()
        .columns((
            TextColumn::new(VehicleKmCycleRow::plate_number)
                .label("Biển số")
                .searchable()
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::cycle_start)
                .label("Bắt đầu kỳ")
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::cycle_end).label("Kết thúc kỳ"),
            TextColumn::new(VehicleKmCycleRow::start_km)
                .label("Km đầu")
                .numeric(1)
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::end_km).label("Km cuối").sortable(),
            TextColumn::new(VehicleKmCycleRow::km_run).label("Km chạy").sortable(),
            TextColumn::new(VehicleKmCycleRow::km_limit)
                .label("Định mức")
                .numeric(0)
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::over_km)
                .label("Vượt km")
                .numeric(1)
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::over_fee)
                .label("Phí vượt")
                .numeric(0)
                .sortable(),
            TextColumn::new(VehicleKmCycleRow::over_fee_per_km)
                .label("Đơn giá vượt")
                .numeric(0)
                .sortable(),
        ))
        .filters((
            SelectFilter::new(VehicleKmCycleRow::year)
                .label("Năm")
                .options(year_options()),
            SelectFilter::new(VehicleKmCycleRow::month)
                .label("Tháng")
                .options(month_options()),
        ))
        .default_sort(VehicleKmCycleRow::cycle_start, SortDirection::Desc)
        .paginated([1, 10, 25, 50])
        .default_pagination_page_option(10)
}

fn cycle_page_table() -> PageTable<User> {
    PageTable::source(VehicleKmCycleSource, cycle_table())
}

fn cycle_actions(actions: PageActions<VehicleKmCycleReport>) -> PageActions<VehicleKmCycleReport> {
    actions
        .add::<ImportCycleStartKmAction>()
        .add::<CloseKmCycleAction>()
        .add::<UpdateKmLimitAction>()
        .add::<ExportKmCycleExcelAction>()
}

fn alias_actions(actions: PageActions<VehicleKmCycleReportsAlias>) -> PageActions<VehicleKmCycleReportsAlias> {
    actions
        .add::<ImportCycleStartKmAction>()
        .add::<CloseKmCycleAction>()
        .add::<UpdateKmLimitAction>()
        .add::<ExportKmCycleExcelAction>()
}

#[halogen::page(
    policy = AdminPolicy::view_vehicle_km_cycle,
    slug = "vehicle-km-cycle-report",
    title = "Kỳ km xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for VehicleKmCycleReport {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<VehicleKmOverCostTrendChartWidget<()>>()
    }

    fn table() -> Option<PageTable<User>> {
        Some(cycle_page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        cycle_actions(actions)
    }
}

#[halogen::page(
    policy = AdminPolicy::view_vehicle_km_cycle,
    slug = "vehicle-km-cycle-reports",
    title = "Kỳ km xe",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for VehicleKmCycleReportsAlias {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<VehicleKmOverCostTrendChartWidget<()>>()
    }

    fn table() -> Option<PageTable<User>> {
        Some(cycle_page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        alias_actions(actions)
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ImportCycleStartKmInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
    pub file: String,
}

#[derive(halogen::Action)]
pub struct ImportCycleStartKmAction;

impl PageAction<VehicleKmCycleReport> for ImportCycleStartKmAction {
    type Input = ImportCycleStartKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Import km đầu kỳ")
            .icon(Icon::Upload)
            .color(Color::Primary)
            .outlined()
            .modal_heading("Import km đầu kỳ")
            .modal_description("Chọn tháng/năm và tệp Excel km đầu kỳ đã chốt với kế toán.")
            .modal_width(Width::TwoExtraLarge)
            .schema((
                TextInput::new(ImportCycleStartKmInput::year).label("Năm").integer(),
                TextInput::new(ImportCycleStartKmInput::month).label("Tháng").integer(),
                FileUpload::new(ImportCycleStartKmInput::file)
                    .label("Tệp Excel km đầu kỳ")
                    .accepted_file_types(["xlsx"])
                    .required(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_vehicle_km_cycle, Some(user), ()).await
    }

    async fn handle(user: &User, input: ImportCycleStartKmInput) -> laravel::Result<ActionResult> {
        if !user.has_permission("Update:VehicleKmCycle").await? {
            return Ok(ActionResult::danger("Bạn không có quyền cập nhật kỳ km."));
        }
        let (year, month) = period(input.year, input.month);
        let disk = laravel::storage::default_disk()?;
        let bytes = disk.get(&input.file).await?;
        let report = import_cycle_start_km(&bytes, year, month).await?;
        let message = if report.errors.is_empty() {
            format!(
                "Đã nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công",
                report.succeeded
            )
        } else {
            format!(
                "Nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công, {} dòng lỗi. {}",
                report.succeeded,
                report.errors.len(),
                report
                    .errors
                    .first()
                    .map(|error| format!("Dòng {}: {}", error.row_number, error.message))
                    .unwrap_or_default()
            )
        };
        Ok(ActionResult::success(message))
    }
}

impl PageAction<VehicleKmCycleReportsAlias> for ImportCycleStartKmAction {
    type Input = ImportCycleStartKmInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<VehicleKmCycleReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<VehicleKmCycleReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<VehicleKmCycleReport>>::handle(user, input).await
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CloseKmCycleInput {
    pub vehicle_id: u64,
    pub end_km: Decimal,
}

#[derive(halogen::Action)]
pub struct CloseKmCycleAction;

impl PageAction<VehicleKmCycleReport> for CloseKmCycleAction {
    type Input = CloseKmCycleInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        // Kept synchronous: the definition closure cannot await, so build the modal directly.
        definition
            .label("Chốt chu kỳ KM")
            .icon(Icon::Lock)
            .color(Color::Warning)
            .outlined()
            .modal_heading("Chốt chu kỳ KM")
            .modal_description("Chốt kỳ đang mở của xe tại số km cuối kỳ và mở kỳ kế tiếp.")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Chốt kỳ")
            .schema((
                Select::relationship(CloseKmCycleInput::vehicle_id, Vehicle::plate_number)
                    .label("Xe")
                    .searchable(),
                TextInput::new(CloseKmCycleInput::end_km).label("Km cuối kỳ").numeric(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_vehicle_km_cycle, Some(user), ()).await
    }

    async fn handle(user: &User, input: CloseKmCycleInput) -> laravel::Result<ActionResult> {
        if !user.has_permission("Update:VehicleKmCycle").await? {
            return Ok(ActionResult::danger("Bạn không có quyền chốt kỳ km."));
        }
        let open = VehicleKmCycle::query()
            .filter(VehicleKmCycle::vehicle_id.eq(input.vehicle_id) & VehicleKmCycle::end_km.is_null())
            .order_by(VehicleKmCycle::cycle_start.desc())
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("Không tìm thấy kỳ km đang mở để chốt."))?;
        let (_, next_boundary) = cycle_bounds_for(open.cycle_start);
        let cycle_end = open.cycle_end.unwrap_or(next_boundary);
        let cycle = record_cycle_end(input.vehicle_id, input.end_km, open.cycle_start, cycle_end).await?;
        Ok(ActionResult::success(format!(
            "Đã chốt kỳ km #{}: vượt {} km, phí vượt {} đ.",
            cycle.id, cycle.over_km, cycle.over_fee
        )))
    }
}

impl PageAction<VehicleKmCycleReportsAlias> for CloseKmCycleAction {
    type Input = CloseKmCycleInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<VehicleKmCycleReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<VehicleKmCycleReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<VehicleKmCycleReport>>::handle(user, input).await
    }
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
pub struct EditKmLimitInput {
    #[validate(required)]
    pub km_limit: i32,
    #[serde(default)]
    pub over_fee_per_km: Option<Decimal>,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct UpdateKmLimitInput {
    pub cycle_id: u64,
    pub km_limit: i32,
    #[serde(default)]
    pub over_fee_per_km: Option<Decimal>,
}

#[derive(halogen::Action)]
pub struct UpdateKmLimitAction;

async fn label_cycle(id: u64) -> laravel::Result<Option<String>> {
    let Some(cycle) = VehicleKmCycle::query().with(VehicleKmCycle::vehicle).find(id).await? else {
        return Ok(None);
    };
    let plate = cycle
        .vehicle
        .try_loaded()
        .map(|vehicle| vehicle.plate_number.clone())
        .unwrap_or_default();
    Ok(Some(format!("{plate} · {}", cycle.cycle_start)))
}

async fn search_cycles(search: String) -> laravel::Result<Vec<(u64, String)>> {
    let needle = search.trim().to_lowercase();
    let cycles = VehicleKmCycle::query()
        .with(VehicleKmCycle::vehicle)
        .order_by(VehicleKmCycle::cycle_start.desc())
        .limit(80)
        .get()
        .await?;
    Ok(cycles
        .into_iter()
        .filter_map(|cycle| {
            let plate = cycle.vehicle.try_loaded()?.plate_number.clone();
            let label = format!("{plate} · {}", cycle.cycle_start);
            if needle.is_empty() || label.to_lowercase().contains(&needle) {
                Some((cycle.id, label))
            } else {
                None
            }
        })
        .collect())
}

impl PageAction<VehicleKmCycleReport> for UpdateKmLimitAction {
    type Input = UpdateKmLimitInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Cập nhật hạn mức KM")
            .icon(Icon::Gauge)
            .color(Color::Primary)
            .outlined()
            .modal_heading("Cập nhật hạn mức KM")
            .modal_description("Chọn kỳ km cần sửa định mức và đơn giá vượt.")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Lưu định mức")
            .schema((
                Select::new(UpdateKmLimitInput::cycle_id)
                    .label("Kỳ km")
                    .search_results_with(search_cycles)
                    .option_label_with(label_cycle)
                    .searchable()
                    .required(),
                TextInput::new(UpdateKmLimitInput::km_limit)
                    .label("Km định mức")
                    .integer()
                    .required(),
                TextInput::new(UpdateKmLimitInput::over_fee_per_km)
                    .label("Đơn giá vượt (đ/km)")
                    .numeric(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_vehicle_km_cycle, Some(user), ()).await
    }

    async fn handle(user: &User, input: UpdateKmLimitInput) -> laravel::Result<ActionResult> {
        if !user.has_permission("Update:VehicleKmCycle").await? {
            return Ok(ActionResult::danger("Bạn không có quyền cập nhật định mức km."));
        }
        if !(1_000..=100_000).contains(&input.km_limit) {
            return Ok(ActionResult::danger("Km định mức phải từ 1.000 đến 100.000."));
        }
        let cycle = VehicleKmCycle::query().find_or_fail(input.cycle_id).await?;
        let fee_per_km = input.over_fee_per_km.unwrap_or_else(|| cycle.over_fee_per_km.clone());
        update_cycle_limit(cycle.id, Decimal::from(input.km_limit), fee_per_km, user).await?;
        Ok(ActionResult::success("Đã lưu km định mức."))
    }
}

impl PageAction<VehicleKmCycleReportsAlias> for UpdateKmLimitAction {
    type Input = UpdateKmLimitInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<VehicleKmCycleReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<VehicleKmCycleReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<VehicleKmCycleReport>>::handle(user, input).await
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportKmCycleInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
}

#[derive(halogen::Action)]
pub struct ExportKmCycleExcelAction;

impl PageAction<VehicleKmCycleReport> for ExportKmCycleExcelAction {
    type Input = ExportKmCycleInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_heading("Xuất Excel kỳ km xe")
            .modal_description("Chọn kỳ báo cáo cần xuất.")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                TextInput::new(ExportKmCycleInput::year).label("Năm").integer(),
                TextInput::new(ExportKmCycleInput::month).label("Tháng").integer(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_vehicle_km_cycle, Some(user), ()).await
    }

    async fn handle(_user: &User, input: ExportKmCycleInput) -> laravel::Result<ActionResult> {
        let (year, month) = period(input.year, input.month);
        Ok(ActionResult::none().redirect(format!(
            "/admin/vehicle-km-cycle-report/export?year={year}&month={month}"
        )))
    }
}

#[laravel::query]
pub struct ExportKmCycleQuery {
    pub year: Option<i32>,
    pub month: Option<u8>,
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ExportKmCycleQuery>,
) -> laravel::Result<Download> {
    crate::admin::pages::reports::require_permission(&user, "View:VehicleKmCycle").await?;
    let (year, month) = period(query.year, query.month);
    let rows = collect_cycle_rows(year, month).await?;
    let headers = vec![
        "Biển số",
        "Bắt đầu kỳ",
        "Kết thúc kỳ",
        "Km đầu",
        "Km cuối",
        "Km chạy",
        "Định mức",
        "Vượt km",
        "Phí vượt",
        "Đơn giá vượt",
    ];
    let values = rows
        .iter()
        .map(|row| {
            vec![
                row.plate_number.clone(),
                row.cycle_start.clone(),
                row.cycle_end.clone().unwrap_or_default(),
                row.start_km.to_string(),
                row.end_km.map(|value| value.to_string()).unwrap_or_default(),
                row.km_run.map(|value| value.to_string()).unwrap_or_default(),
                row.km_limit.to_string(),
                row.over_km.to_string(),
                row.over_fee.to_string(),
                row.over_fee_per_km.to_string(),
            ]
        })
        .collect::<Vec<_>>();
    let bytes = export_simple_table_xlsx(&headers, &values)?;
    Ok(Download::new(format!("ky-km-xe-{year}-{month}.xlsx"), bytes))
}

impl PageAction<VehicleKmCycleReportsAlias> for ExportKmCycleExcelAction {
    type Input = ExportKmCycleInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<VehicleKmCycleReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<VehicleKmCycleReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<VehicleKmCycleReport>>::handle(user, input).await
    }
}

/// Handler cũ `POST /admin/vehicle-km-cycle-reports/{cycle}/limit` để tương thích ngược.
pub async fn update_limit(
    Authenticated(user): Authenticated<User>,
    Params(cycle): Params<u64>,
    Valid(input): Valid<EditKmLimitInput>,
) -> laravel::Result<Redirect> {
    crate::admin::pages::reports::require_permission(&user, "Update:VehicleKmCycle").await?;
    let cycle = VehicleKmCycle::query().find_or_fail(cycle).await?;
    if !(1_000..=100_000).contains(&input.km_limit) {
        return Err(InvalidInput::new()
            .with("km_limit", "Km định mức phải từ 1.000 đến 100.000.")
            .into());
    }

    let fee_per_km = input.over_fee_per_km.unwrap_or_else(|| cycle.over_fee_per_km.clone());
    update_cycle_limit(cycle.id, Decimal::from(input.km_limit), fee_per_km, &user).await?;

    let local = cycle
        .cycle_start
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone");
    let day = local.date();
    inertia::flash("message", "Đã lưu km định mức.")?;

    Ok(Redirect::to(format!(
        "/admin/vehicle-km-cycle-reports?year={}&month={}",
        day.year(),
        day.month()
    )))
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
pub struct LegacyImportCycleStartKmInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
    #[validate(required)]
    pub file: UploadedFile,
}

/// Handler cũ `POST /admin/vehicle-km-cycle-reports/import` để tương thích ngược.
pub async fn import(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<LegacyImportCycleStartKmInput>,
) -> laravel::Result<Redirect> {
    crate::admin::pages::reports::require_permission(&user, "Update:VehicleKmCycle").await?;
    let (year, month) = period(input.year, input.month);
    let bytes = input
        .file
        .bytes()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let report = import_cycle_start_km(&bytes, year, month).await?;

    let message = if report.errors.is_empty() {
        format!(
            "Đã nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công",
            report.succeeded
        )
    } else {
        format!(
            "Nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công, {} dòng lỗi. {}",
            report.succeeded,
            report.errors.len(),
            report
                .errors
                .first()
                .map(|error| format!("Dòng {}: {}", error.row_number, error.message))
                .unwrap_or_default()
        )
    };
    inertia::flash("message", message)?;

    Ok(Redirect::to(format!(
        "/admin/vehicle-km-cycle-reports?year={year}&month={month}"
    )))
}
