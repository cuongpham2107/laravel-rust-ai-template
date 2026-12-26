use std::collections::{HashMap, HashSet};

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::schema::{Icon, Width};
use halogen::{Admin, Panel, PanelPage};
use halogen_react::React;
use laravel::auth::{Access, Authenticated};
use laravel::http::{Download, Query, Request, UploadedFile};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::actions::charge_edits::{self, ChargeOverrideInput, DeliveryNoteInput, ManualFeeInput};
use crate::actions::charges;
use crate::actions::settlements::{self, BatchSettleResult, InvoiceDetails};
use crate::admin::AdminNavGroup;
use crate::models::{
    AdminPolicy, Area, Customer, FeeType, Location, Order, OrderType, RouteStop, SettlementItemKind, StopKind, Trip,
    TripCharge, TripChargeFee, TripChargeNote, TripChargeWait, TripKind, TripSettlement, TripSettlementItem,
    TripSettlementPolicy, TripStatus, User, Vehicle, WaitingMode,
};
use crate::services::{activity_log, billing_statement, exports, imports};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Màn hình kế toán cước tạm tính, chốt cước, gắn hóa đơn, hủy bản chốt và xuất Excel bảng kê.
pub struct TripStatisticsReport;

impl PanelPage for TripStatisticsReport {
    type User = User;
    const SLUG: &'static str = "trip-statistics";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::FileSpreadsheet);

    fn title() -> Label {
        "Tổng hợp cước & Chốt cước".into()
    }

    fn navigation_label() -> Label {
        "Tổng hợp cước".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(AdminNavGroup::FreightAndBilling.into())
    }
}

impl CustomPage for TripStatisticsReport {
    type Props = TripStatisticsProps;
    type Query = Query<TripStatisticsQuery>;
    const COMPONENT: &'static str = "TripStatistics";
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            AdminPolicy::view_trip_statistics(user).await?,
            "Bạn không có quyền xem bảng tổng hợp cước.",
        ))
    }

    async fn props(user: &User, Query(query): Query<TripStatisticsQuery>) -> laravel::Result<TripStatisticsProps> {
        build_page_props(user, query).await
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers
            .add::<TripDetailHandler>()
            .add::<SaveManualFeeHandler>()
            .add::<DeleteManualFeeHandler>()
            .add::<SaveNotesHandler>()
            .add::<OverrideAmountsHandler>()
            .add::<SetWaitingModeHandler>()
            .add::<RecalculateChargeHandler>()
            .add::<SettleBatchHandler>()
            .add::<AttachInvoiceHandler>()
            .add::<VoidSettlementHandler>()
    }
}

/// Đăng ký Custom Page `TripStatisticsReport`, asset module React và các route xuất/nhập Excel vào Panel `/admin`.
pub fn register_billing_page(panel: Panel<User, Admin>) -> Panel<User, Admin> {
    panel
        .custom_page::<TripStatisticsReport>()
        .asset_module(
            halogen::AssetModule::new(React, "/halogen-extensions/extensions.js")
                .pages([TripStatisticsReport::COMPONENT]),
        )
        .authenticated_routes(|route| {
            route.get("/trip-statistics/export-statement", export_statement_get);
            route.post("/trip-statistics/export-statement", export_statement_post);
            route.post("/trip-statistics/export-trips", export_trips);
            route.post("/trip-statistics/import-completed-trips", import_completed_trips);
        })
}

#[laravel::query]
#[derive(Clone, Debug, Default)]
pub struct TripStatisticsQuery {
    pub preset: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<u64>,
    pub area_id: Option<u64>,
    pub order_type: Option<String>,
    pub settlement_status: Option<String>,
    pub search: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripStatisticsProps {
    pub filters: ActiveFilters,
    pub rows: Vec<TripBillingRow>,
    pub summary: BillingSummary,
    pub options: BillingOptions,
    pub permissions: BillingPermissions,
    pub urls: BillingUrls,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActiveFilters {
    pub preset: String,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<u64>,
    pub area_id: Option<u64>,
    pub order_type: Option<String>,
    pub settlement_status: String,
    pub search: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripBillingRow {
    pub trip_id: u64,
    pub trip_code: String,
    pub order_id: Option<u64>,
    pub order_code: Option<String>,
    pub order_type: Option<String>,
    pub customer_id: Option<u64>,
    pub customer_code: Option<String>,
    pub customer_name: String,
    pub area_id: Option<u64>,
    pub area_name: Option<String>,
    pub plate_number: Option<String>,
    pub trip_status: String,
    pub run_date: Option<String>,
    pub has_charge: bool,
    pub base_price: Option<String>,
    pub fuel_adjustment_percent: String,
    pub adjusted_price: Option<String>,
    pub waiting_minutes: i32,
    pub waiting_fee: String,
    pub other_fees_total: String,
    pub subtotal: String,
    pub vat_percent: String,
    pub vat_amount: String,
    pub total: String,
    pub manually_updated_at: Option<String>,
    pub missing_waiting_mode_count: usize,
    pub settlement_status: String,
    pub is_settled: bool,
    pub active_settlement_id: Option<u64>,
    pub invoice_symbol: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_date: Option<String>,
    pub settled_at: Option<String>,
    pub voided_count: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct BillingSummary {
    pub total_trips: usize,
    pub unsettled_count: usize,
    pub settled_count: usize,
    pub voided_count: usize,
    pub total_amount: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BillingOptions {
    pub customers: Vec<CustomerOption>,
    pub areas: Vec<OptionItem>,
    pub fee_types: Vec<FeeTypeOption>,
    pub templates: Vec<TemplateOption>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerOption {
    pub id: u64,
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct OptionItem {
    pub id: u64,
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FeeTypeOption {
    pub id: u64,
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TemplateOption {
    pub key: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BillingPermissions {
    pub can_edit: bool,
    pub can_settle: bool,
    pub can_attach_invoice: bool,
    pub can_void: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BillingUrls {
    pub trip_detail: String,
    pub save_manual_fee: String,
    pub delete_manual_fee: String,
    pub save_notes: String,
    pub override_amounts: String,
    pub set_waiting_mode: String,
    pub recalculate: String,
    pub settle_batch: String,
    pub attach_invoice: String,
    pub void_settlement: String,
    pub export_statement: String,
    pub export_trips: String,
    pub import_completed_trips: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripBillingDetail {
    pub row: TripBillingRow,
    pub charge: Option<ChargeDetailDto>,
    pub notes: Vec<NoteDto>,
    pub waits: Vec<WaitDto>,
    pub fees: Vec<FeeDto>,
    pub stops: Vec<StopOptionDto>,
    pub settlements: Vec<SettlementDto>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChargeDetailDto {
    pub id: u64,
    pub base_price: Option<String>,
    pub fuel_adjustment_percent: String,
    pub adjusted_price: Option<String>,
    pub waiting_minutes: i32,
    pub waiting_fee: String,
    pub other_fees_total: String,
    pub subtotal: String,
    pub vat_percent: String,
    pub vat_amount: String,
    pub total: String,
    pub note: Option<String>,
    pub manually_updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NoteDto {
    pub id: u64,
    pub sequence: i16,
    pub number: Option<String>,
    pub actual_kg: Option<String>,
    pub chargeable_kg: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct WaitDto {
    pub id: u64,
    pub stop_id: u64,
    pub stop_kind: String,
    pub stop_label: String,
    pub waiting_mode: Option<WaitingMode>,
    pub service_minutes: i32,
    pub queue_minutes: i32,
    pub free_minutes: i32,
    pub billable_minutes: i32,
    pub unit_price: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FeeDto {
    pub id: u64,
    pub fee_type_id: u64,
    pub fee_type_code: String,
    pub fee_type_name: String,
    pub stop_id: Option<u64>,
    pub stop_label: Option<String>,
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    pub amount: String,
    pub note: Option<String>,
    pub is_auto: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct StopOptionDto {
    pub id: u64,
    pub kind: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SettlementDto {
    pub id: u64,
    pub total: String,
    pub settled_at: String,
    pub settled_by_name: Option<String>,
    pub invoice_symbol: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_date: Option<String>,
    pub voided_at: Option<String>,
    pub void_reason: Option<String>,
    pub items: Vec<SettlementItemDto>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SettlementItemDto {
    pub id: u64,
    pub kind: String,
    pub description: String,
    pub waiting_mode: Option<WaitingMode>,
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    pub amount: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TripIdInput {
    pub trip_id: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveManualFeeInput {
    pub trip_id: u64,
    #[serde(default)]
    pub fee_id: Option<u64>,
    pub fee_type_id: u64,
    #[serde(default)]
    pub stop_id: Option<u64>,
    #[serde(default)]
    pub quantity: Option<Decimal>,
    #[serde(default)]
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
    #[serde(default)]
    pub note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteManualFeeInput {
    pub trip_id: u64,
    pub fee_id: u64,
}

#[laravel::input]
#[validate(anyone)]
pub struct NoteItemInput {
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub actual_kg: Option<Decimal>,
    #[serde(default)]
    pub chargeable_kg: Option<Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveNotesInput {
    pub trip_id: u64,
    #[serde(default)]
    pub notes: Vec<NoteItemInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OverrideAmountsInput {
    pub trip_id: u64,
    #[serde(default)]
    pub base_price: Option<Decimal>,
    #[serde(default)]
    pub fuel_adjustment_percent: Option<Decimal>,
    #[serde(default)]
    pub adjusted_price: Option<Decimal>,
    #[serde(default)]
    pub vat_percent: Option<Decimal>,
    #[serde(default)]
    pub note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetWaitingModeInput {
    pub trip_charge_wait_id: u64,
    pub waiting_mode: WaitingMode,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettleBatchInput {
    #[validate(min_items(1))]
    pub trip_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AttachInvoiceInput {
    pub settlement_id: u64,
    #[serde(default)]
    pub invoice_symbol: Option<String>,
    #[validate(required, max_length(255))]
    pub invoice_number: String,
    pub invoice_date: Date,
}

#[laravel::input]
#[validate(authenticated)]
pub struct VoidSettlementInput {
    pub settlement_id: u64,
    #[validate(required)]
    pub reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ExportTripsInput {
    #[validate(min_items(1))]
    pub trip_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportCompletedTripsInput {
    #[validate(required, extensions("xlsx"), max_kilobytes(10_240))]
    pub file: UploadedFile,
}

#[derive(Serialize)]
pub struct ImportCompletedTripsOutput {
    pub succeeded: usize,
    pub errors: Vec<ImportRowOutput>,
}

#[derive(Serialize)]
pub struct ImportRowOutput {
    pub row_number: usize,
    pub message: String,
}

#[derive(Serialize)]
pub struct InvoiceAttachOutput {
    pub trip_id: u64,
    pub settlement_id: u64,
    pub invoice_symbol: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_date: Option<String>,
}

#[derive(Serialize)]
pub struct VoidSettlementOutput {
    pub trip_id: u64,
    pub settlement_id: u64,
}

struct TripDetailHandler;

impl PageHandler<TripStatisticsReport> for TripDetailHandler {
    const NAME: &'static str = "trip-detail";
    type Input = TripIdInput;
    type Output = TripBillingDetail;

    async fn handle(_user: &User, input: TripIdInput) -> laravel::Result<TripBillingDetail> {
        load_trip_detail(input.trip_id).await
    }
}

struct SaveManualFeeHandler;

impl PageHandler<TripStatisticsReport> for SaveManualFeeHandler {
    const NAME: &'static str = "save-manual-fee";
    type Input = SaveManualFeeInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: SaveManualFeeInput) -> laravel::Result<TripBillingDetail> {
        activity_log::with_actor(
            user.id,
            charge_edits::save_manual_fee(
                input.trip_id,
                input.fee_id,
                ManualFeeInput {
                    fee_type_id: input.fee_type_id,
                    stop_id: input.stop_id,
                    quantity: input.quantity,
                    unit_price: input.unit_price,
                    amount: input.amount,
                    note: input.note,
                },
            ),
        )
        .await?;

        load_trip_detail(input.trip_id).await
    }
}

struct DeleteManualFeeHandler;

impl PageHandler<TripStatisticsReport> for DeleteManualFeeHandler {
    const NAME: &'static str = "delete-manual-fee";
    type Input = DeleteManualFeeInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: DeleteManualFeeInput) -> laravel::Result<TripBillingDetail> {
        activity_log::with_actor(user.id, charge_edits::delete_manual_fee(input.trip_id, input.fee_id)).await?;

        load_trip_detail(input.trip_id).await
    }
}

struct SaveNotesHandler;

impl PageHandler<TripStatisticsReport> for SaveNotesHandler {
    const NAME: &'static str = "save-notes";
    type Input = SaveNotesInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: SaveNotesInput) -> laravel::Result<TripBillingDetail> {
        let notes = input
            .notes
            .into_iter()
            .map(|item| DeliveryNoteInput {
                number: item.number,
                actual_kg: item.actual_kg,
                chargeable_kg: item.chargeable_kg,
            })
            .collect();

        activity_log::with_actor(user.id, charge_edits::replace_notes(input.trip_id, notes)).await?;

        load_trip_detail(input.trip_id).await
    }
}

struct OverrideAmountsHandler;

impl PageHandler<TripStatisticsReport> for OverrideAmountsHandler {
    const NAME: &'static str = "override-amounts";
    type Input = OverrideAmountsInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: OverrideAmountsInput) -> laravel::Result<TripBillingDetail> {
        activity_log::with_actor(
            user.id,
            charge_edits::override_amounts(
                input.trip_id,
                ChargeOverrideInput {
                    base_price: input.base_price,
                    fuel_adjustment_percent: input.fuel_adjustment_percent,
                    adjusted_price: input.adjusted_price,
                    vat_percent: input.vat_percent,
                    note: input.note,
                },
            ),
        )
        .await?;

        load_trip_detail(input.trip_id).await
    }
}

struct SetWaitingModeHandler;

impl PageHandler<TripStatisticsReport> for SetWaitingModeHandler {
    const NAME: &'static str = "set-waiting-mode";
    type Input = SetWaitingModeInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: SetWaitingModeInput) -> laravel::Result<TripBillingDetail> {
        let charge = charges::set_waiting_mode(input.trip_charge_wait_id, input.waiting_mode).await?;

        load_trip_detail(charge.trip_id).await
    }
}

struct RecalculateChargeHandler;

impl PageHandler<TripStatisticsReport> for RecalculateChargeHandler {
    const NAME: &'static str = "recalculate";
    type Input = TripIdInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: TripIdInput) -> laravel::Result<TripBillingDetail> {
        charges::calculate(input.trip_id).await?;

        load_trip_detail(input.trip_id).await
    }
}

struct SettleBatchHandler;

impl PageHandler<TripStatisticsReport> for SettleBatchHandler {
    const NAME: &'static str = "settle-batch";
    type Input = SettleBatchInput;
    type Output = BatchSettleResult;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            TripSettlementPolicy::settle(user).await?,
            "Bạn không có quyền chốt cước chuyến.",
        ))
    }

    async fn handle(user: &User, input: SettleBatchInput) -> laravel::Result<BatchSettleResult> {
        settlements::settle_batch(&input.trip_ids, user).await
    }
}

struct AttachInvoiceHandler;

impl PageHandler<TripStatisticsReport> for AttachInvoiceHandler {
    const NAME: &'static str = "attach-invoice";
    type Input = AttachInvoiceInput;
    type Output = InvoiceAttachOutput;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            user.has_permission("Update:TripSettlement").await?,
            "Bạn không có quyền gắn thông tin hóa đơn.",
        ))
    }

    async fn handle(_user: &User, input: AttachInvoiceInput) -> laravel::Result<InvoiceAttachOutput> {
        let updated = settlements::attach_invoice(
            input.settlement_id,
            InvoiceDetails {
                symbol: normalize_opt_str(input.invoice_symbol.as_deref()),
                number: input.invoice_number.trim().to_owned(),
                date: input.invoice_date,
            },
        )
        .await?;

        Ok(InvoiceAttachOutput {
            trip_id: updated.trip_id,
            settlement_id: updated.id,
            invoice_symbol: updated.invoice_symbol,
            invoice_number: updated.invoice_number,
            invoice_date: updated.invoice_date.map(|date| date.to_string()),
        })
    }
}

struct VoidSettlementHandler;

impl PageHandler<TripStatisticsReport> for VoidSettlementHandler {
    const NAME: &'static str = "void-settlement";
    type Input = VoidSettlementInput;
    type Output = VoidSettlementOutput;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            can_void_settlement(user).await?,
            "Bạn không có quyền hủy bản chốt cước.",
        ))
    }

    async fn handle(user: &User, input: VoidSettlementInput) -> laravel::Result<VoidSettlementOutput> {
        let voided = settlements::void(input.settlement_id, input.reason, user).await?;

        Ok(VoidSettlementOutput {
            trip_id: voided.trip_id,
            settlement_id: voided.id,
        })
    }
}

#[laravel::input]
#[validate(authenticated)]
struct ExportStatementPayload {
    customer_id: u64,
    template: String,
    trip_ids: Vec<u64>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    sign_date: Option<Date>,
    #[serde(default)]
    invoice_symbol: Option<String>,
    #[serde(default)]
    invoice_number: Option<String>,
    #[serde(default)]
    invoice_date: Option<Date>,
}

#[laravel::query]
struct ExportStatementQuery {
    customer_id: Option<u64>,
    template: Option<String>,
    trip_ids: Option<String>,
    title: Option<String>,
    sign_date: Option<Date>,
    invoice_symbol: Option<String>,
    invoice_number: Option<String>,
    invoice_date: Option<Date>,
}

async fn export_statement_get(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ExportStatementQuery>,
) -> laravel::Result<Download> {
    if !AdminPolicy::view_trip_statistics(&user).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xuất bảng kê."));
    }

    let customer_id = query
        .customer_id
        .ok_or_else(|| laravel::abort_with(422, "Vui lòng chọn khách hàng để xuất bảng kê."))?;
    let template = query
        .template
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| laravel::abort_with(422, "Vui lòng chọn mẫu bảng kê."))?
        .to_owned();
    let trip_ids: Vec<u64> = query
        .trip_ids
        .as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|raw| raw.trim().parse::<u64>().ok())
        .collect();

    build_statement_download(ExportStatementPayload {
        customer_id,
        template,
        trip_ids,
        title: query.title,
        sign_date: query.sign_date,
        invoice_symbol: query.invoice_symbol,
        invoice_number: query.invoice_number,
        invoice_date: query.invoice_date,
    })
    .await
}

async fn export_statement_post(
    Authenticated(user): Authenticated<User>,
    mut request: Request,
) -> laravel::Result<Download> {
    if !AdminPolicy::view_trip_statistics(&user).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xuất bảng kê."));
    }

    request.load_input().await?;
    let payload: ExportStatementPayload = request.parse()?;

    build_statement_download(payload).await
}

async fn build_statement_download(payload: ExportStatementPayload) -> laravel::Result<Download> {
    let invoice = match (
        normalize_opt_str(payload.invoice_number.as_deref()),
        payload.invoice_date,
    ) {
        (Some(number), Some(date)) => Some(InvoiceDetails {
            symbol: normalize_opt_str(payload.invoice_symbol.as_deref()),
            number,
            date,
        }),
        _ => None,
    };

    let options = billing_statement::ExportOptions {
        title: normalize_opt_str(payload.title.as_deref()),
        sign_date: payload.sign_date,
        invoice,
    };

    let built =
        billing_statement::build_xlsx_for_trips(payload.customer_id, &payload.template, &payload.trip_ids, &options)
            .await?;
    let filename = format!("bang-ke-{}.xlsx", payload.template.to_lowercase());

    Ok(Download::new(filename, built.xlsx_bytes))
}

async fn export_trips(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ExportTripsInput>,
) -> laravel::Result<Download> {
    if !AdminPolicy::view_trip_statistics(&user).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xuất dữ liệu chuyến."));
    }

    let xlsx = exports::export_trips_xlsx(&input.trip_ids).await?;

    Ok(Download::new("tong-hop-chuyen.xlsx", xlsx))
}

async fn import_completed_trips(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportCompletedTripsInput>,
) -> laravel::Result<Json<ImportCompletedTripsOutput>> {
    if !user.has_permission("Update:TripCharge").await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền nhập dữ liệu chuyến."));
    }

    let bytes = input.file.bytes().await?;
    let report = imports::import_completed_trips(&bytes, &user).await?;

    Ok(Json(ImportCompletedTripsOutput {
        succeeded: report.succeeded,
        errors: report
            .errors
            .into_iter()
            .map(|error| ImportRowOutput {
                row_number: error.row_number,
                message: error.message,
            })
            .collect(),
    }))
}

async fn build_page_props(user: &User, query: TripStatisticsQuery) -> laravel::Result<TripStatisticsProps> {
    let range = resolve_date_range(&query)?;
    let settlement_status = query
        .settlement_status
        .as_deref()
        .map(str::trim)
        .filter(|value| matches!(*value, "all" | "unsettled" | "settled" | "voided"))
        .unwrap_or("all")
        .to_owned();
    let search = query.search.as_deref().map(str::trim).unwrap_or("").to_owned();
    let order_type_filter = query
        .order_type
        .as_deref()
        .map(str::trim)
        .filter(|value| matches!(*value, "HHHK" | "external"))
        .map(str::to_owned);

    let trips = Trip::query()
        .filter(Trip::kind.eq(TripKind::Cargo))
        .order_by(Trip::id.desc())
        .get()
        .await?;

    let order_ids: Vec<u64> = trips.iter().filter_map(|trip| trip.order_id).collect();
    let orders_by_id: HashMap<u64, Order> = if order_ids.is_empty() {
        HashMap::new()
    } else {
        Order::query()
            .filter(Order::id.is_in(&order_ids))
            .get()
            .await?
            .into_iter()
            .map(|order| (order.id, order))
            .collect()
    };

    let customers = Customer::query()
        .filter(Customer::is_not_deleted())
        .order_by(Customer::name.asc())
        .get()
        .await?;
    let customers_by_id: HashMap<u64, Customer> = customers
        .iter()
        .map(|customer| (customer.id, customer.clone()))
        .collect();

    let areas = Area::query().order_by(Area::sort_order.asc()).get().await?;
    let areas_by_id: HashMap<u64, Area> = areas.iter().map(|area| (area.id, area.clone())).collect();

    let vehicle_ids: Vec<u64> = trips
        .iter()
        .map(|trip| trip.vehicle_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let vehicles_by_id: HashMap<u64, Vehicle> = if vehicle_ids.is_empty() {
        HashMap::new()
    } else {
        Vehicle::query()
            .filter(Vehicle::id.is_in(&vehicle_ids))
            .get()
            .await?
            .into_iter()
            .map(|vehicle| (vehicle.id, vehicle))
            .collect()
    };

    let trip_ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();
    let charges_by_trip: HashMap<u64, TripCharge> = if trip_ids.is_empty() {
        HashMap::new()
    } else {
        TripCharge::query()
            .filter(TripCharge::trip_id.is_in(&trip_ids))
            .get()
            .await?
            .into_iter()
            .map(|charge| (charge.trip_id, charge))
            .collect()
    };

    let charge_ids: Vec<u64> = charges_by_trip.values().map(|charge| charge.id).collect();
    let mut missing_waits_by_charge: HashMap<u64, usize> = HashMap::new();
    if !charge_ids.is_empty() {
        for wait in TripChargeWait::query()
            .filter(TripChargeWait::trip_charge_id.is_in(&charge_ids) & TripChargeWait::waiting_mode.is_null())
            .get()
            .await?
        {
            *missing_waits_by_charge.entry(wait.trip_charge_id).or_insert(0) += 1;
        }
    }

    let mut active_settlement_by_trip: HashMap<u64, TripSettlement> = HashMap::new();
    let mut voided_count_by_trip: HashMap<u64, usize> = HashMap::new();
    if !trip_ids.is_empty() {
        for settlement in TripSettlement::query()
            .filter(TripSettlement::trip_id.is_in(&trip_ids))
            .order_by(TripSettlement::id.desc())
            .get()
            .await?
        {
            if settlement.voided_at.is_none() {
                active_settlement_by_trip
                    .entry(settlement.trip_id)
                    .or_insert(settlement);
            } else {
                *voided_count_by_trip.entry(settlement.trip_id).or_insert(0) += 1;
            }
        }
    }

    let search_lower = search.to_lowercase();
    let mut rows = Vec::new();
    let mut summary = BillingSummary::default();
    let mut total_amount_sum = Decimal::from(0);

    for trip in &trips {
        let order = trip.order_id.and_then(|id| orders_by_id.get(&id));
        let effective_ts = trip_effective_timestamp(trip, order);

        if let Some(start) = range.start
            && effective_ts < start
        {
            continue;
        }
        if let Some(end) = range.end
            && effective_ts > end
        {
            continue;
        }

        let customer = order.and_then(|ord| customers_by_id.get(&ord.customer_id)).or_else(|| {
            charges_by_trip
                .get(&trip.id)
                .and_then(|charge| customers_by_id.get(&charge.customer_id))
        });
        let customer_id = customer.map(|c| c.id).or_else(|| order.map(|ord| ord.customer_id));
        if let Some(filter_customer) = query.customer_id
            && customer_id != Some(filter_customer)
        {
            continue;
        }

        let area_id = order.map(|ord| ord.area_id);
        if let Some(filter_area) = query.area_id
            && area_id != Some(filter_area)
        {
            continue;
        }

        let order_type_code = order.map(|ord| match ord.order_type {
            OrderType::Hhhk => "HHHK".to_owned(),
            OrderType::External => "external".to_owned(),
        });
        if let Some(filter_type) = &order_type_filter
            && order_type_code.as_deref() != Some(filter_type.as_str())
        {
            continue;
        }

        let charge = charges_by_trip.get(&trip.id);
        let active_settlement = active_settlement_by_trip.get(&trip.id);
        let voided_count = voided_count_by_trip.get(&trip.id).copied().unwrap_or(0);
        let row_status = if active_settlement.is_some() {
            "settled"
        } else if voided_count > 0 {
            "voided"
        } else {
            "unsettled"
        };

        if settlement_status != "all" && settlement_status != row_status {
            continue;
        }

        let vehicle = vehicles_by_id.get(&trip.vehicle_id);
        let area = area_id.and_then(|id| areas_by_id.get(&id));
        let customer_name = active_settlement
            .map(|s| s.customer_name.clone())
            .or_else(|| customer.map(|c| c.name.clone()))
            .unwrap_or_default();
        let plate_number = active_settlement
            .and_then(|s| s.plate_number.clone())
            .or_else(|| vehicle.map(|v| v.plate_number.clone()));
        let order_code = order.map(|ord| ord.order_code.clone());

        if !search_lower.is_empty() {
            let matches_search = trip.trip_code.to_lowercase().contains(&search_lower)
                || order_code
                    .as_deref()
                    .is_some_and(|code| code.to_lowercase().contains(&search_lower))
                || plate_number
                    .as_deref()
                    .is_some_and(|plate| plate.to_lowercase().contains(&search_lower))
                || customer_name.to_lowercase().contains(&search_lower);
            if !matches_search {
                continue;
            }
        }

        let row = build_billing_row(
            trip,
            order,
            customer,
            area,
            plate_number,
            charge,
            active_settlement,
            voided_count,
            charge
                .and_then(|c| missing_waits_by_charge.get(&c.id).copied())
                .unwrap_or(0),
            effective_ts,
        )?;

        match row.settlement_status.as_str() {
            "settled" => summary.settled_count += 1,
            "voided" => summary.voided_count += 1,
            _ => summary.unsettled_count += 1,
        }
        summary.total_trips += 1;
        total_amount_sum += active_settlement
            .map(|s| s.total.clone())
            .or_else(|| charge.map(|c| c.total.clone()))
            .unwrap_or_else(|| Decimal::from(0));

        rows.push(row);
    }

    summary.total_amount = total_amount_sum.to_string();

    let fee_types = FeeType::query()
        .filter(FeeType::is_active.eq(true))
        .order_by(FeeType::sort_order.asc())
        .order_by(FeeType::id.asc())
        .get()
        .await?;

    let can_edit = user.has_permission("Update:TripCharge").await?;
    let can_settle = TripSettlementPolicy::settle(user).await?;
    let can_attach_invoice = user.has_permission("Update:TripSettlement").await?;
    let can_void = can_void_settlement(user).await?;

    Ok(TripStatisticsProps {
        filters: ActiveFilters {
            preset: range.preset,
            date_from: range.date_from,
            date_to: range.date_to,
            customer_id: query.customer_id,
            area_id: query.area_id,
            order_type: order_type_filter,
            settlement_status,
            search,
        },
        rows,
        summary,
        options: BillingOptions {
            customers: customers
                .into_iter()
                .map(|c| CustomerOption {
                    id: c.id,
                    code: c.code,
                    name: c.name,
                })
                .collect(),
            areas: areas
                .into_iter()
                .map(|a| OptionItem {
                    id: a.id,
                    code: a.code,
                    name: a.name,
                })
                .collect(),
            fee_types: fee_types
                .into_iter()
                .map(|ft| FeeTypeOption {
                    id: ft.id,
                    code: ft.code,
                    name: ft.name,
                })
                .collect(),
            templates: vec![
                TemplateOption {
                    key: "ASGL".to_owned(),
                    label: "Bảng kê ASGL".to_owned(),
                },
                TemplateOption {
                    key: "ASGL_HANG_LE".to_owned(),
                    label: "Bảng kê ASGL Hàng lẻ".to_owned(),
                },
                TemplateOption {
                    key: "ADVANT".to_owned(),
                    label: "Bảng kê ADVANT".to_owned(),
                },
                TemplateOption {
                    key: "ALSB".to_owned(),
                    label: "Bảng kê ALSB".to_owned(),
                },
            ],
        },
        permissions: BillingPermissions {
            can_edit,
            can_settle,
            can_attach_invoice,
            can_void,
        },
        urls: BillingUrls {
            trip_detail: TripDetailHandler::url()?,
            save_manual_fee: SaveManualFeeHandler::url()?,
            delete_manual_fee: DeleteManualFeeHandler::url()?,
            save_notes: SaveNotesHandler::url()?,
            override_amounts: OverrideAmountsHandler::url()?,
            set_waiting_mode: SetWaitingModeHandler::url()?,
            recalculate: RecalculateChargeHandler::url()?,
            settle_batch: SettleBatchHandler::url()?,
            attach_invoice: AttachInvoiceHandler::url()?,
            void_settlement: VoidSettlementHandler::url()?,
            export_statement: "/admin/trip-statistics/export-statement".to_owned(),
            export_trips: "/admin/trip-statistics/export-trips".to_owned(),
            import_completed_trips: "/admin/trip-statistics/import-completed-trips".to_owned(),
        },
    })
}

async fn load_trip_detail(trip_id: u64) -> laravel::Result<TripBillingDetail> {
    let trip = Trip::find_or_fail(trip_id).await?;
    let order = match trip.order_id {
        Some(order_id) => Order::find(order_id).await?,
        None => None,
    };
    let vehicle = Vehicle::find(trip.vehicle_id).await?;
    let charge = TripCharge::query()
        .filter(TripCharge::trip_id.eq(trip.id))
        .first()
        .await?;

    let customer_id = order
        .as_ref()
        .map(|ord| ord.customer_id)
        .or_else(|| charge.as_ref().map(|c| c.customer_id));
    let customer = match customer_id {
        Some(id) => Customer::find(id).await?,
        None => None,
    };
    let area = match order.as_ref().map(|ord| ord.area_id) {
        Some(id) => Area::find(id).await?,
        None => None,
    };

    let stops = match order.as_ref() {
        Some(ord) => {
            RouteStop::query()
                .filter(RouteStop::order_id.eq(ord.id))
                .order_by(RouteStop::sequence.asc())
                .order_by(RouteStop::id.asc())
                .get()
                .await?
        }
        None => Vec::new(),
    };
    let location_ids: Vec<u64> = stops
        .iter()
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let locations_by_id: HashMap<u64, Location> = if location_ids.is_empty() {
        HashMap::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(&location_ids))
            .get()
            .await?
            .into_iter()
            .map(|loc| (loc.id, loc))
            .collect()
    };

    let stop_labels: HashMap<u64, String> = stops
        .iter()
        .map(|stop| (stop.id, format_stop_label(stop, &locations_by_id)))
        .collect();
    let stop_kinds: HashMap<u64, String> = stops
        .iter()
        .map(|stop| (stop.id, stop_kind_label(stop.kind).to_owned()))
        .collect();

    let (notes, waits, fees) = match &charge {
        Some(c) => {
            let notes = TripChargeNote::query()
                .filter(TripChargeNote::trip_charge_id.eq(c.id))
                .order_by(TripChargeNote::sequence.asc())
                .order_by(TripChargeNote::id.asc())
                .get()
                .await?;
            let waits = TripChargeWait::query()
                .filter(TripChargeWait::trip_charge_id.eq(c.id))
                .order_by(TripChargeWait::id.asc())
                .get()
                .await?;
            let fees = TripChargeFee::query()
                .filter(TripChargeFee::trip_charge_id.eq(c.id))
                .order_by(TripChargeFee::is_auto.desc())
                .order_by(TripChargeFee::id.asc())
                .get()
                .await?;
            (notes, waits, fees)
        }
        None => (Vec::new(), Vec::new(), Vec::new()),
    };

    let fee_type_ids: Vec<u64> = fees
        .iter()
        .map(|fee| fee.fee_type_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let fee_types_by_id: HashMap<u64, FeeType> = if fee_type_ids.is_empty() {
        HashMap::new()
    } else {
        FeeType::query()
            .filter(FeeType::id.is_in(&fee_type_ids))
            .get()
            .await?
            .into_iter()
            .map(|ft| (ft.id, ft))
            .collect()
    };

    let settlements = TripSettlement::query()
        .with(TripSettlement::items)
        .filter(TripSettlement::trip_id.eq(trip.id))
        .order_by(TripSettlement::id.desc())
        .get()
        .await?;
    let settler_ids: Vec<u64> = settlements
        .iter()
        .filter_map(|s| s.settled_by)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let settlers_by_id: HashMap<u64, User> = if settler_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&settler_ids))
            .get()
            .await?
            .into_iter()
            .map(|u| (u.id, u))
            .collect()
    };

    let active_settlement = settlements.iter().find(|s| s.voided_at.is_none());
    let voided_count = settlements.iter().filter(|s| s.voided_at.is_some()).count();
    let missing_waits = waits.iter().filter(|w| w.waiting_mode.is_none()).count();
    let effective_ts = trip_effective_timestamp(&trip, order.as_ref());

    let row = build_billing_row(
        &trip,
        order.as_ref(),
        customer.as_ref(),
        area.as_ref(),
        active_settlement
            .and_then(|s| s.plate_number.clone())
            .or_else(|| vehicle.as_ref().map(|v| v.plate_number.clone())),
        charge.as_ref(),
        active_settlement,
        voided_count,
        missing_waits,
        effective_ts,
    )?;

    Ok(TripBillingDetail {
        row,
        charge: charge.as_ref().map(|c| ChargeDetailDto {
            id: c.id,
            base_price: c.base_price.as_ref().map(ToString::to_string),
            fuel_adjustment_percent: c.fuel_adjustment_percent.to_string(),
            adjusted_price: c.adjusted_price.as_ref().map(ToString::to_string),
            waiting_minutes: c.waiting_minutes,
            waiting_fee: c.waiting_fee.to_string(),
            other_fees_total: c.other_fees_total.to_string(),
            subtotal: c.subtotal.to_string(),
            vat_percent: c.vat_percent.to_string(),
            vat_amount: c.vat_amount.to_string(),
            total: c.total.to_string(),
            note: c.note.clone(),
            manually_updated_at: c.manually_updated_at.map(|ts| ts.to_string()),
        }),
        notes: notes
            .into_iter()
            .map(|note| NoteDto {
                id: note.id,
                sequence: note.sequence,
                number: note.number,
                actual_kg: note.actual_kg.map(|v| v.to_string()),
                chargeable_kg: note.chargeable_kg.map(|v| v.to_string()),
            })
            .collect(),
        waits: waits
            .into_iter()
            .map(|wait| WaitDto {
                id: wait.id,
                stop_id: wait.stop_id,
                stop_kind: stop_kinds
                    .get(&wait.stop_id)
                    .cloned()
                    .unwrap_or_else(|| "Điểm dừng".to_owned()),
                stop_label: stop_labels
                    .get(&wait.stop_id)
                    .cloned()
                    .unwrap_or_else(|| format!("Điểm #{}", wait.stop_id)),
                waiting_mode: wait.waiting_mode,
                service_minutes: wait.service_minutes,
                queue_minutes: wait.queue_minutes,
                free_minutes: wait.free_minutes,
                billable_minutes: wait.billable_minutes,
                unit_price: wait.unit_price.map(|v| v.to_string()),
            })
            .collect(),
        fees: fees
            .into_iter()
            .map(|fee| {
                let fee_type = fee_types_by_id.get(&fee.fee_type_id);
                FeeDto {
                    id: fee.id,
                    fee_type_id: fee.fee_type_id,
                    fee_type_code: fee_type.map_or_else(String::new, |ft| ft.code.clone()),
                    fee_type_name: fee_type.map_or_else(|| format!("Phí #{}", fee.fee_type_id), |ft| ft.name.clone()),
                    stop_id: fee.stop_id,
                    stop_label: fee.stop_id.and_then(|id| stop_labels.get(&id).cloned()),
                    quantity: fee.quantity.map(|v| v.to_string()),
                    unit_price: fee.unit_price.map(|v| v.to_string()),
                    amount: fee.amount.to_string(),
                    note: fee.note,
                    is_auto: fee.is_auto,
                }
            })
            .collect(),
        stops: stops
            .into_iter()
            .map(|stop| StopOptionDto {
                id: stop.id,
                kind: stop_kind_label(stop.kind).to_owned(),
                label: format_stop_label(&stop, &locations_by_id),
            })
            .collect(),
        settlements: settlements
            .into_iter()
            .map(|settlement| {
                let settled_by_name = settlement
                    .settled_by
                    .and_then(|uid| settlers_by_id.get(&uid))
                    .map(|u| u.name.clone());
                let items: Vec<TripSettlementItem> = settlement.items.to_vec();
                SettlementDto {
                    id: settlement.id,
                    total: settlement.total.to_string(),
                    settled_at: settlement.settled_at.to_string(),
                    settled_by_name,
                    invoice_symbol: settlement.invoice_symbol,
                    invoice_number: settlement.invoice_number,
                    invoice_date: settlement.invoice_date.map(|d| d.to_string()),
                    voided_at: settlement.voided_at.map(|ts| ts.to_string()),
                    void_reason: settlement.void_reason,
                    items: items
                        .into_iter()
                        .map(|item| SettlementItemDto {
                            id: item.id,
                            kind: settlement_item_kind_label(item.kind).to_owned(),
                            description: item.description,
                            waiting_mode: item.waiting_mode,
                            quantity: item.quantity.map(|v| v.to_string()),
                            unit_price: item.unit_price.map(|v| v.to_string()),
                            amount: item.amount.to_string(),
                        })
                        .collect(),
                }
            })
            .collect(),
    })
}

#[expect(clippy::too_many_arguments, reason = "maps loaded relations into flat row DTO")]
fn build_billing_row(
    trip: &Trip,
    order: Option<&Order>,
    customer: Option<&Customer>,
    area: Option<&Area>,
    plate_number: Option<String>,
    charge: Option<&TripCharge>,
    active_settlement: Option<&TripSettlement>,
    voided_count: usize,
    missing_waiting_mode_count: usize,
    effective_ts: Timestamp,
) -> laravel::Result<TripBillingRow> {
    let run_date = active_settlement
        .and_then(|s| s.run_on)
        .map(|d| d.to_string())
        .or_else(|| effective_ts.in_tz(VIETNAM_TZ).ok().map(|dt| dt.date().to_string()));

    let settlement_status = if active_settlement.is_some() {
        "settled"
    } else if voided_count > 0 {
        "voided"
    } else {
        "unsettled"
    };

    Ok(TripBillingRow {
        trip_id: trip.id,
        trip_code: trip.trip_code.clone(),
        order_id: order.map(|ord| ord.id),
        order_code: order.map(|ord| ord.order_code.clone()),
        order_type: order.map(|ord| match ord.order_type {
            OrderType::Hhhk => "HHHK".to_owned(),
            OrderType::External => "external".to_owned(),
        }),
        customer_id: customer.map(|c| c.id).or_else(|| order.map(|ord| ord.customer_id)),
        customer_code: customer.map(|c| c.code.clone()),
        customer_name: active_settlement
            .map(|s| s.customer_name.clone())
            .or_else(|| customer.map(|c| c.name.clone()))
            .unwrap_or_default(),
        area_id: order.map(|ord| ord.area_id),
        area_name: area.map(|a| a.name.clone()),
        plate_number,
        trip_status: trip_status_label(trip.status).to_owned(),
        run_date,
        has_charge: charge.is_some(),
        base_price: active_settlement
            .and_then(|s| s.base_price.as_ref().map(ToString::to_string))
            .or_else(|| charge.and_then(|c| c.base_price.as_ref().map(ToString::to_string))),
        fuel_adjustment_percent: charge
            .map(|c| c.fuel_adjustment_percent.to_string())
            .unwrap_or_else(|| "0".to_owned()),
        adjusted_price: active_settlement
            .and_then(|s| s.adjusted_price.as_ref().map(ToString::to_string))
            .or_else(|| charge.and_then(|c| c.adjusted_price.as_ref().map(ToString::to_string))),
        waiting_minutes: charge.map_or(0, |c| c.waiting_minutes),
        waiting_fee: active_settlement
            .map(|s| s.waiting_fee.to_string())
            .or_else(|| charge.map(|c| c.waiting_fee.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        other_fees_total: active_settlement
            .map(|s| s.other_fees_total.to_string())
            .or_else(|| charge.map(|c| c.other_fees_total.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        subtotal: active_settlement
            .map(|s| s.subtotal.to_string())
            .or_else(|| charge.map(|c| c.subtotal.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        vat_percent: active_settlement
            .map(|s| s.vat_percent.to_string())
            .or_else(|| charge.map(|c| c.vat_percent.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        vat_amount: active_settlement
            .map(|s| s.vat_amount.to_string())
            .or_else(|| charge.map(|c| c.vat_amount.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        total: active_settlement
            .map(|s| s.total.to_string())
            .or_else(|| charge.map(|c| c.total.to_string()))
            .unwrap_or_else(|| "0".to_owned()),
        manually_updated_at: charge.and_then(|c| c.manually_updated_at.map(|ts| ts.to_string())),
        missing_waiting_mode_count,
        settlement_status: settlement_status.to_owned(),
        is_settled: active_settlement.is_some(),
        active_settlement_id: active_settlement.map(|s| s.id),
        invoice_symbol: active_settlement.and_then(|s| s.invoice_symbol.clone()),
        invoice_number: active_settlement.and_then(|s| s.invoice_number.clone()),
        invoice_date: active_settlement.and_then(|s| s.invoice_date.map(|d| d.to_string())),
        settled_at: active_settlement.map(|s| s.settled_at.to_string()),
        voided_count,
    })
}

struct DateRange {
    preset: String,
    date_from: Option<String>,
    date_to: Option<String>,
    start: Option<Timestamp>,
    end: Option<Timestamp>,
}

fn resolve_date_range(query: &TripStatisticsQuery) -> laravel::Result<DateRange> {
    let vn_now = laravel::now().in_tz(VIETNAM_TZ)?;
    let preset = query
        .preset
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("this_month");

    match preset {
        "all" => Ok(DateRange {
            preset: "all".to_owned(),
            date_from: None,
            date_to: None,
            start: None,
            end: None,
        }),
        "today" => {
            let start = vn_now.start_of_day()?;
            let end = vn_now.end_of_day()?;
            let day = vn_now.date().to_string();
            Ok(DateRange {
                preset: "today".to_owned(),
                date_from: Some(day.clone()),
                date_to: Some(day),
                start: Some(start.timestamp()),
                end: Some(end.timestamp()),
            })
        }
        "last_month" => {
            let prev = vn_now.first_of_month()?.minus(1.day());
            let start = prev.first_of_month()?.start_of_day()?;
            let end = prev.last_of_month()?.end_of_day()?;
            Ok(DateRange {
                preset: "last_month".to_owned(),
                date_from: Some(start.date().to_string()),
                date_to: Some(end.date().to_string()),
                start: Some(start.timestamp()),
                end: Some(end.timestamp()),
            })
        }
        "custom" => {
            let start_date = query
                .date_from
                .as_deref()
                .and_then(|raw| raw.trim().parse::<Date>().ok());
            let end_date = query.date_to.as_deref().and_then(|raw| raw.trim().parse::<Date>().ok());

            let start = match start_date {
                Some(d) => Some(d.at(0, 0, 0, 0).in_tz(VIETNAM_TZ)?.timestamp()),
                None => None,
            };
            let end = match end_date {
                Some(d) => Some(d.at(23, 59, 59, 999_999_999).in_tz(VIETNAM_TZ)?.timestamp()),
                None => None,
            };

            Ok(DateRange {
                preset: "custom".to_owned(),
                date_from: start_date.map(|d| d.to_string()),
                date_to: end_date.map(|d| d.to_string()),
                start,
                end,
            })
        }
        _ => {
            let start = vn_now.first_of_month()?.start_of_day()?;
            let end = vn_now.last_of_month()?.end_of_day()?;
            Ok(DateRange {
                preset: "this_month".to_owned(),
                date_from: Some(start.date().to_string()),
                date_to: Some(end.date().to_string()),
                start: Some(start.timestamp()),
                end: Some(end.timestamp()),
            })
        }
    }
}

fn trip_effective_timestamp(trip: &Trip, order: Option<&Order>) -> Timestamp {
    trip.completed_at
        .or(trip.delivered_at)
        .or(trip.started_at)
        .or(trip.planned_at)
        .or_else(|| order.and_then(|ord| ord.planned_loading_at))
        .unwrap_or(trip.created_at)
}

async fn can_edit_charges(user: &User) -> laravel::Result<Access> {
    Ok(allow_or_deny(
        user.has_permission("Update:TripCharge").await?,
        "Bạn không có quyền chỉnh sửa cước tạm tính.",
    ))
}

async fn can_void_settlement(user: &User) -> laravel::Result<bool> {
    Ok(TripSettlementPolicy::settle(user).await?
        || user.has_permission("Update:TripSettlement").await?
        || user.has_permission("Delete:TripSettlement").await?)
}

fn allow_or_deny(allowed: bool, message: &'static str) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(message)
    }
}

fn format_stop_label(stop: &RouteStop, locations: &HashMap<u64, Location>) -> String {
    let kind = stop_kind_label(stop.kind);
    let place = stop
        .location_id
        .and_then(|id| locations.get(&id))
        .map(|loc| loc.name.as_str())
        .or(stop.address.as_deref())
        .unwrap_or("Chưa rõ điểm");

    format!("{kind} #{}: {place}", stop.sequence)
}

fn stop_kind_label(kind: StopKind) -> &'static str {
    match kind {
        StopKind::Pickup => "Điểm lấy",
        StopKind::Delivery => "Điểm trả",
        StopKind::Start => "Điểm đầu",
        StopKind::End => "Điểm cuối",
    }
}

fn trip_status_label(status: TripStatus) -> &'static str {
    match status {
        TripStatus::Pending => "Chờ chạy",
        TripStatus::Started => "Đã bắt đầu",
        TripStatus::Delivering => "Đang giao",
        TripStatus::Delivered => "Đã giao",
        TripStatus::Handover => "Bàn giao",
        TripStatus::Completed => "Hoàn thành",
        TripStatus::Cancelled => "Đã hủy",
    }
}

fn settlement_item_kind_label(kind: SettlementItemKind) -> &'static str {
    match kind {
        SettlementItemKind::Freight => "Cước vận chuyển",
        SettlementItemKind::Waiting => "Phí chờ",
        SettlementItemKind::Fee => "Phí khác",
    }
}

fn normalize_opt_str(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}
