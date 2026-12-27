use std::cmp::Ordering;
use std::collections::BTreeMap;

use halogen::action::{ActionDefinition, ActionResult, PageAction, PageActions};
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Color, Icon, PageTable, Width};
use laravel::auth::{Ability, Access, Authenticated};
use laravel::http::Download;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::admin::pages::reports::{
    apply_sorts, month_options, next_month_first, period, selected_date_bounds, selected_period, source_page,
    source_page_size, text_matches, year_options,
};
use crate::admin::widgets::DriverDutySummaryWidget;
use crate::models::{AdminPolicy, DriverShift, ShiftType, TripLeg, User};
use crate::services::exports::export_simple_table_xlsx;
use crate::support::km::{ShiftWindow, ShiftWork};

#[derive(halogen::Row, Serialize, Clone)]
pub struct DriverDutyRow {
    #[row(key)]
    pub shift_id: u64,
    pub year: i32,
    pub month: i32,
    pub driver_id: u64,
    pub driver_name: String,
    pub employee_code: Option<String>,
    pub work_date: String,
    pub shift_type: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub day_minutes: u32,
    pub night_minutes: u32,
    pub total_minutes: u32,
    pub credit: Option<String>,
    pub credit_value: f64,
    pub km_loaded: f64,
    pub km_empty: f64,
    pub km_total: f64,
    pub trip_count: usize,
}

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ngày",
        ShiftType::MorningHalf => "Nửa ngày",
        ShiftType::NightHalf => "Nửa đêm",
    }
}

async fn collect_duty_rows(year: i32, month: u8, day: Option<u8>) -> laravel::Result<Vec<DriverDutyRow>> {
    let (from, _to) = selected_date_bounds(year, month, day);
    let next = if day.is_some() {
        from.plus(1.day())
    } else {
        next_month_first(year, month)
    };
    let shifts = DriverShift::query()
        .filter(DriverShift::work_date.ge(from) & DriverShift::work_date.lt(next))
        .with(DriverShift::driver.with(crate::models::Driver::user))
        .oldest(DriverShift::started_at)
        .get()
        .await?;

    let shift_ids: Vec<u64> = shifts.iter().map(|shift| shift.id).collect();
    let mut legs_by_shift: BTreeMap<u64, (f64, f64, usize, BTreeMap<u64, ()>)> = BTreeMap::new();
    if !shift_ids.is_empty() {
        let legs = TripLeg::query()
            .filter(TripLeg::shift_id.is_in(&shift_ids))
            .get()
            .await?;
        for leg in legs {
            let Some(shift_id) = leg.shift_id else { continue };
            let entry = legs_by_shift
                .entry(shift_id)
                .or_insert_with(|| (0.0, 0.0, 0, BTreeMap::new()));
            entry.0 += leg.loaded_km.to_f64().unwrap_or(0.0);
            entry.1 += leg.empty_km.to_f64().unwrap_or(0.0);
            entry.3.insert(leg.trip_id, ());
            entry.2 = entry.3.len();
        }
    }

    let now = laravel::now().timestamp();
    Ok(shifts
        .into_iter()
        .map(|shift| {
            let work = ShiftWork::classify(&ShiftWindow {
                shift_id: shift.id,
                started_at: shift.started_at,
                ended_at: shift.ended_at,
                as_of: now,
            });
            let (loaded, empty, trips) = legs_by_shift
                .get(&shift.id)
                .map(|entry| (entry.0, entry.1, entry.2))
                .unwrap_or((0.0, 0.0, 0));
            let driver_user = shift.driver.user.try_loaded();
            let day_minutes = work.day_minutes;
            let night_minutes = work.night_minutes;
            DriverDutyRow {
                shift_id: shift.id,
                year,
                month: i32::from(month),
                driver_id: shift.driver_id,
                driver_name: driver_user
                    .map(|user| user.name.clone())
                    .unwrap_or_else(|| format!("Lái xe #{}", shift.driver_id)),
                employee_code: driver_user.and_then(|user| user.employee_code.clone()),
                work_date: shift.work_date.to_string(),
                shift_type: shift_type_label(shift.shift_type).to_owned(),
                started_at: shift.started_at.to_string(),
                ended_at: shift.ended_at.map(|value| value.to_string()),
                day_minutes,
                night_minutes,
                total_minutes: day_minutes + night_minutes,
                credit: work
                    .credit
                    .map(|credit| crate::admin::pages::reports::credit_symbol(Some(credit), false).to_owned()),
                credit_value: work.credit_value().to_f64().unwrap_or(0.0),
                km_loaded: loaded,
                km_empty: empty,
                km_total: loaded + empty,
                trip_count: trips,
            }
        })
        .collect())
}

pub struct DriverDutySource;

impl TableSource<User> for DriverDutySource {
    type Row = DriverDutyRow;

    const SORTABLE: &'static [&'static str] = &[
        "shift_id",
        "driver_id",
        "driver_name",
        "work_date",
        "started_at",
        "day_minutes",
        "night_minutes",
        "total_minutes",
        "credit_value",
        "km_loaded",
        "km_empty",
        "km_total",
        "trip_count",
    ];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["year", "month"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Self::Row>> {
        let (year, month, day) = selected_period(&query.filters);
        let mut rows = collect_duty_rows(year, month, day).await?;
        if let Some(search) = query.search.as_deref().filter(|value| !value.trim().is_empty()) {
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

fn compare_rows(left: &DriverDutyRow, right: &DriverDutyRow, field: &str) -> Ordering {
    match field {
        "shift_id" => left.shift_id.cmp(&right.shift_id),
        "driver_id" => left.driver_id.cmp(&right.driver_id),
        "driver_name" => left.driver_name.to_lowercase().cmp(&right.driver_name.to_lowercase()),
        "work_date" => left.work_date.cmp(&right.work_date),
        "started_at" => left.started_at.cmp(&right.started_at),
        "day_minutes" => left.day_minutes.cmp(&right.day_minutes),
        "night_minutes" => left.night_minutes.cmp(&right.night_minutes),
        "total_minutes" => left.total_minutes.cmp(&right.total_minutes),
        "credit_value" => left.credit_value.total_cmp(&right.credit_value),
        "km_loaded" => left.km_loaded.total_cmp(&right.km_loaded),
        "km_empty" => left.km_empty.total_cmp(&right.km_empty),
        "km_total" => left.km_total.total_cmp(&right.km_total),
        "trip_count" => left.trip_count.cmp(&right.trip_count),
        _ => Ordering::Equal,
    }
}

fn duty_table() -> Table<DriverDutyRow> {
    Table::new()
        .columns((
            TextColumn::new(DriverDutyRow::work_date).label("Ngày").sortable(),
            TextColumn::new(DriverDutyRow::driver_name)
                .label("Lái xe")
                .searchable()
                .sortable(),
            TextColumn::new(DriverDutyRow::employee_code).label("Mã NV"),
            TextColumn::new(DriverDutyRow::shift_type).label("Ca"),
            TextColumn::new(DriverDutyRow::started_at).label("Bắt đầu"),
            TextColumn::new(DriverDutyRow::ended_at).label("Kết thúc"),
            TextColumn::new(DriverDutyRow::day_minutes)
                .label("Phút ngày")
                .numeric(0)
                .sortable(),
            TextColumn::new(DriverDutyRow::night_minutes)
                .label("Phút đêm")
                .numeric(0)
                .sortable(),
            TextColumn::new(DriverDutyRow::total_minutes)
                .label("Tổng phút")
                .numeric(0)
                .sortable(),
            TextColumn::new(DriverDutyRow::credit).label("Công"),
            TextColumn::new(DriverDutyRow::km_total)
                .label("Km")
                .numeric(1)
                .sortable(),
            TextColumn::new(DriverDutyRow::trip_count)
                .label("Chuyến")
                .numeric(0)
                .sortable(),
        ))
        .filters((
            SelectFilter::new(DriverDutyRow::year)
                .label("Năm")
                .options(year_options()),
            SelectFilter::new(DriverDutyRow::month)
                .label("Tháng")
                .options(month_options()),
        ))
        .default_sort(DriverDutyRow::started_at, SortDirection::Asc)
        .paginated([1, 10, 25, 50])
        .default_pagination_page_option(10)
}

fn page_table() -> PageTable<User> {
    PageTable::source(DriverDutySource, duty_table())
}

#[halogen::page(
    policy = AdminPolicy::view_driver_duty_report,
    slug = "driver-duty-report",
    title = "Báo cáo trực ca",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for DriverDutyReport {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<DriverDutySummaryWidget>()
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportDriverDutyExcelAction>()
    }
}

#[halogen::page(
    policy = AdminPolicy::view_driver_duty_report,
    slug = "driver-duty-reports",
    title = "Báo cáo trực ca",
    navigation = false,
    max_content_width = Width::Full
)]
impl halogen::Page for DriverDutyReportsAlias {
    type Data = ();

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<DriverDutySummaryWidget>()
    }

    fn table() -> Option<PageTable<User>> {
        Some(page_table())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ExportDriverDutyExcelAction>()
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ExportDriverDutyInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
}

#[derive(halogen::Action)]
pub struct ExportDriverDutyExcelAction;

impl PageAction<DriverDutyReport> for ExportDriverDutyExcelAction {
    type Input = ExportDriverDutyInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        definition
            .label("Xuất Excel")
            .icon(Icon::Download)
            .color(Color::Success)
            .outlined()
            .modal_heading("Xuất Excel báo cáo trực ca")
            .modal_description("Chọn kỳ báo cáo cần xuất.")
            .modal_width(Width::TwoExtraLarge)
            .modal_submit_action_label("Xuất dữ liệu")
            .schema((
                TextInput::new(ExportDriverDutyInput::year).label("Năm").integer(),
                TextInput::new(ExportDriverDutyInput::month).label("Tháng").integer(),
            ))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_driver_duty_report, Some(user), ()).await
    }

    async fn handle(_user: &User, input: ExportDriverDutyInput) -> laravel::Result<ActionResult> {
        let (year, month) = period(input.year, input.month);
        Ok(ActionResult::none().redirect(format!("/admin/driver-duty-report/export?year={year}&month={month}")))
    }
}

#[laravel::query]
pub struct ExportDriverDutyQuery {
    pub year: Option<i32>,
    pub month: Option<u8>,
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ExportDriverDutyQuery>,
) -> laravel::Result<Download> {
    crate::admin::pages::reports::require_permission(&user, "View:DriverDutyReport").await?;
    let (year, month) = period(query.year, query.month);
    let rows = collect_duty_rows(year, month, None).await?;
    let headers = vec![
        "Ngày",
        "Lái xe",
        "Mã NV",
        "Ca",
        "Bắt đầu",
        "Kết thúc",
        "Phút ngày",
        "Phút đêm",
        "Công",
        "Km",
        "Chuyến",
    ];
    let values = rows
        .iter()
        .map(|row| {
            vec![
                row.work_date.clone(),
                row.driver_name.clone(),
                row.employee_code.clone().unwrap_or_default(),
                row.shift_type.clone(),
                row.started_at.clone(),
                row.ended_at.clone().unwrap_or_default(),
                row.day_minutes.to_string(),
                row.night_minutes.to_string(),
                row.credit.clone().unwrap_or_else(|| "!".to_owned()),
                row.km_total.to_string(),
                row.trip_count.to_string(),
            ]
        })
        .collect::<Vec<_>>();
    let bytes = export_simple_table_xlsx(&headers, &values)?;
    Ok(Download::new(format!("bao-cao-truc-ca-{year}-{month}.xlsx"), bytes))
}

impl PageAction<DriverDutyReportsAlias> for ExportDriverDutyExcelAction {
    type Input = ExportDriverDutyInput;

    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input> {
        <Self as PageAction<DriverDutyReport>>::definition(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        <Self as PageAction<DriverDutyReport>>::authorize(user).await
    }

    async fn handle(user: &User, input: Self::Input) -> laravel::Result<ActionResult> {
        <Self as PageAction<DriverDutyReport>>::handle(user, input).await
    }
}

// Keep dashboard summary parity helpers referenced for future filters.
const _: Option<fn(&[u64]) -> usize> = Some(|ids| ids.len());
