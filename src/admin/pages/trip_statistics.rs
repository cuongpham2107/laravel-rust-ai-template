use std::collections::{BTreeMap, HashMap, HashSet};

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::schema::{Icon, Width};
use halogen::{Admin, Panel, PanelPage};
use laravel::auth::{Access, Authenticated};
use laravel::db;
use laravel::http::{Download, Query, Request, UploadedFile};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::actions::charge_edits::{self, ChargeOverrideInput, DeliveryNoteInput, ManualFeeInput};
use crate::actions::checkpoint_edits::{self, CheckpointEdit, CheckpointEdits};
use crate::actions::pricing_admin::{self, FreightRateTierRow, SaveFreightRate};
use crate::actions::settlements::{BatchSettleResult, InvoiceDetails};
use crate::actions::{charges, settlements};
use crate::admin::AdminNavGroup;
use crate::models::{
    AdminPolicy, Area, CargoType, CheckpointType, Customer, FeeType, FreightRate, Location, Order, OrderType,
    PricingMethod, RouteStop, SettlementItemKind, StopKind, Trip, TripCharge, TripChargeFee, TripChargeNote,
    TripChargeWait, TripCheckpoint, TripKind, TripLeg, TripSettlement, TripSettlementItem, TripSettlementPolicy,
    TripStatus, User, Vehicle, VehicleType, WaitingMode, Zone,
};
use crate::services::{activity_log, billing_statement, exports, imports};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Màn hình kế toán cước tạm tính, chốt cước, gắn hóa đơn, hủy bản chốt và xuất Excel bảng kê.
pub struct TripStatisticsReport;

impl PanelPage for TripStatisticsReport {
    type User = User;
    const SLUG: &'static str = "trip-statistics";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Table);
    const NAVIGATION_SORT: Option<i32> = Some(0);

    fn title() -> Label {
        "Tổng hợp cước & Chốt cước".into()
    }

    fn navigation_label() -> Label {
        "Bảng kê".into()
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
            .add::<SaveTimestampsHandler>()
            .add::<EditCustomerHandler>()
            .add::<EditOrderHandler>()
            .add::<AddFreightRateHandler>()
            .add::<ImportOrderPackagesHandler>()
            .add::<PreviewCompletedTripsHandler>()
            .add::<ImportTripsHandler>()
            .add::<BulkUpdateAreaHandler>()
            .add::<BulkUpdateCustomerHandler>()
    }
}

/// Đăng ký Custom Page `TripStatisticsReport` và các route xuất/nhập Excel vào Panel `/admin`.
pub fn register_billing_page(panel: Panel<User, Admin>) -> Panel<User, Admin> {
    panel
        .custom_page::<TripStatisticsReport>()
        .authenticated_routes(|route| {
            route.get("/trip-statistics/export-statement", export_statement_get);
            route.post("/trip-statistics/export-statement", export_statement_post);
            route.post("/trip-statistics/export-trips", export_trips);
            route.post("/trip-statistics/import-completed-trips", import_completed_trips);
            route.get("/trip-statistics/route-rate-preview", route_rate_preview);
        })
}

#[laravel::query]
#[derive(Clone, Debug, Default)]
pub struct TripStatisticsQuery {
    pub preset: Option<String>,
    pub period: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<u64>,
    pub area_id: Option<u64>,
    pub order_type: Option<String>,
    pub settlement_status: Option<String>,
    pub search: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripStatisticsProps {
    pub filters: ActiveFilters,
    pub rows: Vec<TripBillingRow>,
    pub summary: BillingSummary,
    pub pagination: TripStatisticsPagination,
    pub tab_counts: BTreeMap<String, usize>,
    pub area_counts: Vec<AreaCount>,
    pub checkpoint_times: Vec<TripCheckpointTimes>,
    pub options: BillingOptions,
    pub permissions: BillingPermissions,
    pub urls: BillingUrls,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripStatisticsPagination {
    pub current_page: usize,
    pub per_page: usize,
    pub total: usize,
    pub last_page: usize,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct AreaCount {
    pub id: u64,
    pub code: String,
    pub label: String,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripCheckpointTimes {
    pub trip_id: u64,
    pub time_a: Option<String>,
    pub time_b: Option<String>,
    pub time_c: Option<String>,
    pub time_d: Option<String>,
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
    pub missing_freight_rate: bool,
    pub active_settlement_id: Option<u64>,
    pub invoice_symbol: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_date: Option<String>,
    pub settled_at: Option<String>,
    pub voided_count: usize,
    pub journey: Option<String>,
    pub cargo_name: Option<String>,
    pub cargo_type: Option<String>,
    pub time_a: Option<String>,
    pub time_b: Option<String>,
    pub time_c: Option<String>,
    pub time_d: Option<String>,
    pub total_km: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct BillingSummary {
    pub total_trips: usize,
    pub unsettled_count: usize,
    pub settled_count: usize,
    pub voided_count: usize,
    pub total_amount: String,
    pub total_km: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BillingOptions {
    pub customers: Vec<CustomerOption>,
    pub bulk_customers: Vec<CustomerOption>,
    pub areas: Vec<OptionItem>,
    pub zones: Vec<OptionItem>,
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
    pub can_edit_orders: bool,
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
    pub save_timestamps: String,
    pub edit_customer: String,
    pub edit_order: String,
    pub add_freight_rate: String,
    pub route_rate_preview: String,
    pub bulk_update_area: String,
    pub bulk_update_customer: String,
    pub import_packages: String,
    pub preview_completed_trips: String,
    pub import_trips: String,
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
    pub checkpoints: Vec<CheckpointDto>,
    pub order: Option<OrderDetailDto>,
    pub customer: Option<CustomerDetailDto>,
    pub freight_context: Option<FreightContextDto>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CheckpointDto {
    pub id: u64,
    pub checkpoint_type: String,
    pub occurred_at: String,
    pub adjusted_at: Option<String>,
    pub effective_at: String,
    pub km_reading: Option<String>,
    pub stop_id: Option<u64>,
    pub stop_label: Option<String>,
    pub driver_id: Option<u64>,
    pub driver_name: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct OrderDetailDto {
    pub id: u64,
    pub order_code: String,
    pub order_type: String,
    pub area_id: u64,
    pub customer_id: u64,
    pub cargo_name: Option<String>,
    pub cargo_type: String,
    pub total_packages: Option<i32>,
    pub total_weight: Option<String>,
    pub chargeable_weight: Option<String>,
    pub planned_loading_at: Option<String>,
    pub is_return_load: bool,
    pub rate_type: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerDetailDto {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub contact_person: Option<String>,
    pub tax_code: Option<String>,
    pub fuel_adjustment_percent: String,
    pub cancel_trip_percent: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FreightContextDto {
    pub trip_id: u64,
    pub customer_id: u64,
    pub origin_zone_id: Option<u64>,
    pub destination_zone_id: Option<u64>,
    pub vehicle_type: String,
    pub tonnage: Option<String>,
    pub cargo_type: String,
    pub rate_type: String,
    pub effective_from: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChargeDetailDto {
    pub id: u64,
    pub freight_rate_id: Option<u64>,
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

#[laravel::input]
#[validate(anyone)]
pub struct TimestampCheckpointInput {
    pub checkpoint_id: u64,
    #[serde(default)]
    pub adjusted_at: Option<Timestamp>,
    #[serde(default)]
    pub km_reading: Option<Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveTimestampsInput {
    pub trip_id: u64,
    #[serde(default)]
    pub checkpoints: Vec<TimestampCheckpointInput>,
    #[serde(default, alias = "deletions", alias = "deleted_ids")]
    pub deletes: Vec<u64>,
    #[serde(default)]
    pub checkpoint_id: Option<u64>,
    #[serde(default)]
    pub adjusted_at: Option<Timestamp>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditCustomerInput {
    pub trip_id: u64,
    #[serde(default)]
    pub customer_id: Option<u64>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub contact_person: Option<String>,
    #[serde(default)]
    pub tax_code: Option<String>,
    #[serde(default)]
    pub fuel_adjustment_percent: Option<Decimal>,
    #[serde(default)]
    pub cancel_trip_percent: Option<Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditOrderInput {
    pub trip_id: u64,
    #[serde(default)]
    pub order_id: Option<u64>,
    #[serde(default)]
    pub order_type: Option<String>,
    #[serde(default)]
    pub area_id: Option<u64>,
    #[serde(default)]
    pub customer_id: Option<u64>,
    #[serde(default)]
    pub cargo_name: Option<String>,
    #[serde(default)]
    pub cargo_type: Option<String>,
    #[serde(default)]
    pub total_packages: Option<i32>,
    #[serde(default)]
    pub total_weight: Option<Decimal>,
    #[serde(default)]
    pub chargeable_weight: Option<Decimal>,
    #[serde(default)]
    pub planned_loading_at: Option<String>,
    #[serde(default)]
    pub is_return_load: Option<bool>,
    #[serde(default)]
    pub rate_type: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

/// Đầu vào thêm nhanh bảng giá cước ngay từ Bảng kê cho một chuyến đang thiếu giá.
#[laravel::input]
#[validate(authenticated)]
pub struct QuickFreightRateInput {
    pub trip_id: u64,
    pub customer_id: u64,
    pub origin_zone_id: u64,
    pub destination_zone_id: u64,
    pub vehicle_type: String,
    pub unit_price: Decimal,
    pub effective_from: String,
    #[serde(default)]
    pub cargo_type: Option<String>,
    #[serde(default)]
    pub rate_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkUpdateAreaInput {
    pub area_id: u64,
    #[serde(default)]
    pub trip_ids: Vec<u64>,
    #[serde(default, alias = "orderIds")]
    pub order_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkUpdateCustomerInput {
    pub customer_id: u64,
    #[serde(default)]
    pub trip_ids: Vec<u64>,
    #[serde(default, alias = "orderIds")]
    pub order_ids: Vec<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BulkUpdateAreaResult {
    pub updated: usize,
    pub unchanged: usize,
    pub skipped_settled: usize,
    pub skipped_missing: usize,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BulkUpdateCustomerResult {
    pub updated: usize,
    pub unchanged: usize,
    pub skipped_settled: usize,
    pub locked: usize,
    pub skipped_missing: usize,
    pub forbidden: usize,
    pub missing_price: usize,
    pub message: String,
}

#[laravel::query]
#[derive(Clone, Debug, Default)]
struct RouteRatePreviewQuery {
    customer_id: Option<u64>,
    origin_zone_id: Option<u64>,
    destination_zone_id: Option<u64>,
    cargo_type: Option<String>,
    rate_type: Option<String>,
    #[allow(dead_code)]
    vehicle_type: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FreightRateTierPreview {
    pub id: u64,
    pub vehicle_type: Option<String>,
    pub tonnage: Option<Decimal>,
    pub from_ton: Option<Decimal>,
    pub to_ton: Option<Decimal>,
    pub price: Decimal,
    pub label: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FreightRatePreview {
    pub id: u64,
    pub customer_id: u64,
    pub origin_zone_id: u64,
    pub destination_zone_id: u64,
    pub cargo_type: String,
    pub rate_type: String,
    pub pricing_method: String,
    pub effective_from: Option<String>,
    pub effective_to: Option<String>,
    pub notes: Option<String>,
    pub tiers: Vec<FreightRateTierPreview>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteRatePreview {
    pub found: bool,
    pub rate_id: Option<u64>,
    pub pricing_method: Option<String>,
    pub notes: Option<String>,
    pub tiers: Vec<FreightRateTierPreview>,
    pub rate: Option<FreightRatePreview>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportFileInput {
    #[validate(required, extensions("xlsx"), max_kilobytes(10_240))]
    pub file: UploadedFile,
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

struct SaveTimestampsHandler;

impl PageHandler<TripStatisticsReport> for SaveTimestampsHandler {
    const NAME: &'static str = "save-timestamps";
    type Input = SaveTimestampsInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: SaveTimestampsInput) -> laravel::Result<TripBillingDetail> {
        let mut edits = CheckpointEdits::new();
        for item in input.checkpoints {
            edits = edits.edit(CheckpointEdit {
                checkpoint_id: item.checkpoint_id,
                adjusted_at: item.adjusted_at,
                km_reading: item.km_reading,
            });
        }
        if let Some(checkpoint_id) = input.checkpoint_id {
            edits = edits.edit(CheckpointEdit {
                checkpoint_id,
                adjusted_at: input.adjusted_at,
                km_reading: None,
            });
        }
        edits.deletes = input.deletes;

        save_timestamps(input.trip_id, edits, user).await
    }
}

/// Lưu giờ điều chỉnh/km các mốc của chuyến, khóa chuyến và từ chối `409` nếu đã chốt cước.
pub async fn save_timestamps(trip_id: u64, edits: CheckpointEdits, actor: &User) -> laravel::Result<TripBillingDetail> {
    if edits.edits.is_empty() && edits.deletes.is_empty() {
        Box::pin(db::transaction_with_attempts(3, async move |_| {
            lock_unsettled_trip(trip_id).await?;
            Ok(())
        }))
        .await?;
    } else {
        Box::pin(checkpoint_edits::apply_billing_edits(trip_id, edits, actor)).await?;
    }
    Box::pin(load_trip_detail(trip_id)).await
}

struct EditCustomerHandler;

impl PageHandler<TripStatisticsReport> for EditCustomerHandler {
    const NAME: &'static str = "edit-customer";
    type Input = EditCustomerInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: EditCustomerInput) -> laravel::Result<TripBillingDetail> {
        let trip_id = input.trip_id;
        let outcome = Box::pin(db::transaction_with_attempts(3, async move |_| {
            let trip = lock_unsettled_trip(trip_id).await?;
            let order = match trip.order_id {
                Some(order_id) => Order::find(order_id).await?,
                None => None,
            };
            let charge = TripCharge::query()
                .filter(TripCharge::trip_id.eq(trip.id))
                .first()
                .await?;
            let customer_id = input
                .customer_id
                .or_else(|| order.as_ref().map(|order| order.customer_id))
                .or_else(|| charge.as_ref().map(|charge| charge.customer_id))
                .ok_or_else(|| laravel::abort_with(422, "Chuyến chưa xác định được khách hàng."))?;

            let mut customer = Customer::query().lock_for_update().find_or_fail(customer_id).await?;
            let next_name = match input.name {
                Some(name) => {
                    let trimmed = name.trim();
                    if trimmed.is_empty() {
                        return Err(laravel::abort_with(422, "Tên khách hàng không được để trống."));
                    }
                    trimmed.to_owned()
                }
                None => customer.name.clone(),
            };
            let next_code = match input.code {
                Some(code) => {
                    let trimmed = code.trim();
                    if trimmed.is_empty() {
                        return Err(laravel::abort_with(422, "Mã khách hàng không được để trống."));
                    }
                    trimmed.to_owned()
                }
                None => customer.code.clone(),
            };

            update!(customer {
                code: next_code,
                name: next_name,
                phone: replace_text(input.phone, customer.phone.clone()),
                email: replace_text(input.email, customer.email.clone()),
                address: replace_text(input.address, customer.address.clone()),
                contact_person: replace_text(input.contact_person, customer.contact_person.clone()),
                tax_code: replace_text(input.tax_code, customer.tax_code.clone()),
                fuel_adjustment_percent: input
                    .fuel_adjustment_percent
                    .unwrap_or_else(|| customer.fuel_adjustment_percent.clone()),
                cancel_trip_percent: input
                    .cancel_trip_percent
                    .unwrap_or_else(|| customer.cancel_trip_percent.clone()),
            })
            .await?;

            Ok(())
        }))
        .await;

        charges::map_settled_error(outcome)?;
        Box::pin(load_trip_detail(trip_id)).await
    }
}

struct EditOrderHandler;

impl PageHandler<TripStatisticsReport> for EditOrderHandler {
    const NAME: &'static str = "edit-order";
    type Input = EditOrderInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: EditOrderInput) -> laravel::Result<TripBillingDetail> {
        let trip_id = input.trip_id;
        let outcome = Box::pin(db::transaction_with_attempts(3, async move |_| {
            let trip = lock_unsettled_trip(trip_id).await?;
            let order_id = input
                .order_id
                .or(trip.order_id)
                .ok_or_else(|| laravel::abort_with(422, "Chuyến không gắn đơn hàng."))?;
            let mut order = Order::query().lock_for_update().find_or_fail(order_id).await?;

            let next_order_type = match input.order_type.as_deref() {
                Some(raw) => parse_order_type(raw)?,
                None => order.order_type,
            };
            let next_cargo_type = match input.cargo_type.as_deref() {
                Some(raw) => parse_cargo_type(raw)?,
                None => order.cargo_type,
            };
            let next_planned_loading_at = match input.planned_loading_at.as_deref() {
                Some(raw) => Some(parse_timestamp(raw)?),
                None => order.planned_loading_at,
            };
            if let Some(area_id) = input.area_id {
                Area::find_or_fail(area_id).await?;
            }
            if let Some(customer_id) = input.customer_id {
                Customer::find_or_fail(customer_id).await?;
            }

            update!(order {
                order_type: next_order_type,
                area_id: input.area_id.unwrap_or(order.area_id),
                customer_id: input.customer_id.unwrap_or(order.customer_id),
                cargo_name: replace_text(input.cargo_name, order.cargo_name.clone()),
                cargo_type: next_cargo_type,
                total_packages: input.total_packages.or(order.total_packages),
                total_weight: input.total_weight.or_else(|| order.total_weight.clone()),
                chargeable_weight: input.chargeable_weight.or_else(|| order.chargeable_weight.clone()),
                planned_loading_at: next_planned_loading_at,
                is_return_load: input.is_return_load.unwrap_or(order.is_return_load),
                rate_type: replace_text(input.rate_type, order.rate_type.clone()),
                notes: replace_text(input.notes, order.notes.clone()),
            })
            .await?;

            Ok(())
        }))
        .await;

        charges::map_settled_error(outcome)?;
        Box::pin(load_trip_detail(trip_id)).await
    }
}

struct AddFreightRateHandler;

impl PageHandler<TripStatisticsReport> for AddFreightRateHandler {
    const NAME: &'static str = "add-freight-rate";
    type Input = QuickFreightRateInput;
    type Output = TripBillingDetail;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: QuickFreightRateInput) -> laravel::Result<TripBillingDetail> {
        let vehicle_type = parse_vehicle_type(&input.vehicle_type)?;
        let effective_from = parse_effective_date(&input.effective_from)?;
        let trip_id = input.trip_id;

        let context = Box::pin(db::transaction_with_attempts(3, async move |_| {
            let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
            charges::ensure_not_settled(trip_id).await?;
            if trip.kind != TripKind::Cargo {
                return Err(laravel::abort_with(422, "Chỉ chuyến chở hàng mới có bảng giá cước."));
            }
            let order_id = trip
                .order_id
                .ok_or_else(|| laravel::abort_with(422, "Chuyến chưa gắn đơn hàng."))?;
            let order = Order::find_or_fail(order_id).await?;
            let charge = TripCharge::query()
                .filter(TripCharge::trip_id.eq(trip.id))
                .first()
                .await?;
            let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
            let tonnage = charge
                .as_ref()
                .and_then(|charge| charge.chargeable_tonnage.clone())
                .or_else(|| vehicle.load_capacity.clone())
                .ok_or_else(|| laravel::abort_with(422, "Chuyến chưa có tải trọng tính cước."))?;
            let rate_type = normalize_opt_str(order.rate_type.as_deref())
                .filter(|value| !value.eq_ignore_ascii_case("chuẩn"))
                .unwrap_or_default();
            Ok((trip.trip_code.clone(), order.cargo_type, rate_type, tonnage))
        }))
        .await;
        let (trip_code, default_cargo_type, default_rate_type, tonnage) = charges::map_settled_error(context)?;
        let cargo_type = match input
            .cargo_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(raw) => parse_cargo_type(raw)?,
            None => default_cargo_type,
        };
        let rate_type = match input.rate_type.as_deref() {
            Some(raw) => normalize_opt_str(Some(raw))
                .filter(|value| !value.eq_ignore_ascii_case("chuẩn"))
                .unwrap_or_default(),
            None => default_rate_type,
        };

        Box::pin(pricing_admin::save_freight_rate(SaveFreightRate {
            id: None,
            customer_id: input.customer_id,
            origin_zone_id: input.origin_zone_id,
            destination_zone_id: input.destination_zone_id,
            cargo_type,
            rate_type,
            pricing_method: PricingMethod::ByVehicle,
            effective_from: Some(effective_from),
            effective_to: None,
            notes: Some(format!("Thêm nhanh từ bảng kê chuyến {trip_code}")),
            tiers: vec![FreightRateTierRow {
                vehicle_types: vec![vehicle_type],
                tonnage: Some(tonnage),
                from_ton: None,
                to_ton: None,
                price: input.unit_price,
                label: None,
            }],
        }))
        .await?;

        Box::pin(charges::calculate(trip_id)).await?;
        Box::pin(load_trip_detail(trip_id)).await
    }
}

struct ImportOrderPackagesHandler;

impl PageHandler<TripStatisticsReport> for ImportOrderPackagesHandler {
    const NAME: &'static str = "import-packages";
    type Input = ImportFileInput;
    type Output = ImportCompletedTripsOutput;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: ImportFileInput) -> laravel::Result<ImportCompletedTripsOutput> {
        let bytes = input.file.bytes().await?;
        let report = imports::import_order_packages(&bytes).await?;
        Ok(map_import_report(report))
    }
}

struct PreviewCompletedTripsHandler;

impl PageHandler<TripStatisticsReport> for PreviewCompletedTripsHandler {
    const NAME: &'static str = "preview-completed-trips";
    type Input = ImportFileInput;
    type Output = imports::CompletedTripPreview;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(_user: &User, input: ImportFileInput) -> laravel::Result<imports::CompletedTripPreview> {
        let bytes = input.file.bytes().await?;
        imports::preview_completed_trips(&bytes).await
    }
}

struct ImportTripsHandler;

impl PageHandler<TripStatisticsReport> for ImportTripsHandler {
    const NAME: &'static str = "import-trips";
    type Input = ImportFileInput;
    type Output = ImportCompletedTripsOutput;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        can_edit_charges(user).await
    }

    async fn handle(user: &User, input: ImportFileInput) -> laravel::Result<ImportCompletedTripsOutput> {
        let bytes = input.file.bytes().await?;
        import_completed_trips_report(&bytes, user).await
    }
}

struct BulkUpdateAreaHandler;

impl PageHandler<TripStatisticsReport> for BulkUpdateAreaHandler {
    const NAME: &'static str = "bulk-update-area";
    type Input = BulkUpdateAreaInput;
    type Output = BulkUpdateAreaResult;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            user.has_permission("Update:Order").await?,
            "Bạn không có quyền sửa đơn hàng.",
        ))
    }

    async fn handle(user: &User, input: BulkUpdateAreaInput) -> laravel::Result<BulkUpdateAreaResult> {
        let area = Area::find_or_fail(input.area_id).await?;
        let outcome = resolve_bulk_targets(&input.trip_ids, &input.order_ids).await?;
        let mut updated = 0usize;
        let mut unchanged = 0usize;

        for target in outcome.targets {
            let mut order = Order::query().find_or_fail(target.order_id).await?;
            if order.area_id == area.id {
                unchanged += 1;
                continue;
            }
            let old_area_id = order.area_id;
            update!(order { area_id: area.id }).await?;
            updated += 1;
            Box::pin(activity_log::record(activity_log::ActivityEntry {
                actor_id: Some(user.id),
                subject_type: "order".to_owned(),
                subject_id: order.id,
                event: "updated".to_owned(),
                description: format!("Đổi khu vực đơn {} hàng loạt", order.order_code),
                properties: serde_json::json!({
                    "order_code": order.order_code,
                    "attributes": { "area_id": area.id },
                    "old": { "area_id": old_area_id },
                    "bulk": true,
                }),
            }))
            .await?;
        }

        let mut message = format!("Đã đổi khu vực cho {updated} đơn sang {}", area_label(&area));
        if unchanged > 0 {
            message.push_str(&format!(" {unchanged} đơn đã ở khu vực này nên giữ nguyên."));
        }
        if outcome.skipped_settled > 0 {
            message.push_str(&format!(" {} chuyến đã chốt được giữ nguyên.", outcome.skipped_settled));
        }
        if outcome.skipped_missing > 0 {
            message.push_str(&format!(" {} dòng không tìm thấy đơn/chuyến.", outcome.skipped_missing));
        }

        Ok(BulkUpdateAreaResult {
            updated,
            unchanged,
            skipped_settled: outcome.skipped_settled,
            skipped_missing: outcome.skipped_missing,
            message,
        })
    }
}

struct BulkUpdateCustomerHandler;

impl PageHandler<TripStatisticsReport> for BulkUpdateCustomerHandler {
    const NAME: &'static str = "bulk-update-customer";
    type Input = BulkUpdateCustomerInput;
    type Output = BulkUpdateCustomerResult;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(allow_or_deny(
            user.has_permission("Update:Order").await?,
            "Bạn không có quyền sửa đơn hàng.",
        ))
    }

    async fn handle(user: &User, input: BulkUpdateCustomerInput) -> laravel::Result<BulkUpdateCustomerResult> {
        let customer = Customer::find_or_fail(input.customer_id).await?;
        let outcome = resolve_bulk_targets(&input.trip_ids, &input.order_ids).await?;
        if outcome.has_external && !user.has_permission("Update:TripCharge").await? {
            return Err(laravel::abort_with(403, "Bạn không có quyền sửa cước hàng ngoài."));
        }

        let mut updated = 0usize;
        let mut unchanged = 0usize;
        let mut skipped_settled = outcome.skipped_settled;
        let mut missing_price = 0usize;

        for target in outcome.targets {
            let mut order = Order::query().find_or_fail(target.order_id).await?;
            if order.customer_id == customer.id {
                unchanged += 1;
                continue;
            }
            let old_customer_id = order.customer_id;
            let order_type = order.order_type;
            update!(order {
                customer_id: customer.id,
            })
            .await?;
            updated += 1;
            Box::pin(activity_log::record(activity_log::ActivityEntry {
                actor_id: Some(user.id),
                subject_type: "order".to_owned(),
                subject_id: order.id,
                event: "updated".to_owned(),
                description: format!("Đổi khách hàng đơn {} hàng loạt", order.order_code),
                properties: serde_json::json!({
                    "order_code": order.order_code,
                    "attributes": { "customer_id": customer.id },
                    "old": { "customer_id": old_customer_id },
                    "bulk": true,
                }),
            }))
            .await?;

            if order_type == OrderType::External
                && let Some(trip_id) = target.trip_id
            {
                let has_charge = TripCharge::query()
                    .filter(TripCharge::trip_id.eq(trip_id))
                    .exists()
                    .await?;
                if has_charge {
                    match charges::calculate(trip_id).await {
                        Ok(charge) => {
                            if charge.base_price.is_none() {
                                missing_price += 1;
                            }
                        }
                        Err(error) if error.status().as_u16() == 409 => {
                            skipped_settled += 1;
                        }
                        Err(error) => return Err(error),
                    }
                }
            }
        }

        let mut notes = Vec::new();
        if missing_price > 0 {
            notes.push(format!(
                "{missing_price} đơn chưa có giá theo khách mới, cần bổ sung bảng giá."
            ));
        }
        if skipped_settled > 0 {
            notes.push(format!("{skipped_settled} chuyến đã chốt được giữ nguyên."));
        }
        if unchanged > 0 {
            notes.push(format!("{unchanged} đơn đã là khách này nên giữ nguyên."));
        }
        if outcome.skipped_missing > 0 {
            notes.push(format!("{} dòng không tìm thấy đơn/chuyến.", outcome.skipped_missing));
        }
        let mut message = format!("Đã đổi {updated} đơn sang khách hàng {}", customer.code);
        if !notes.is_empty() {
            message.push(' ');
            message.push_str(&notes.join(" "));
        }

        Ok(BulkUpdateCustomerResult {
            updated,
            unchanged,
            skipped_settled,
            locked: skipped_settled,
            skipped_missing: outcome.skipped_missing,
            forbidden: 0,
            missing_price,
            message,
        })
    }
}

struct BulkTarget {
    order_id: u64,
    trip_id: Option<u64>,
}

struct BulkTargetsOutcome {
    targets: Vec<BulkTarget>,
    skipped_settled: usize,
    skipped_missing: usize,
    has_external: bool,
}

async fn resolve_bulk_targets(trip_ids: &[u64], order_ids: &[u64]) -> laravel::Result<BulkTargetsOutcome> {
    let mut seen_orders = HashSet::new();
    let mut targets = Vec::new();
    let mut skipped_settled = 0usize;
    let mut skipped_missing = 0usize;
    let mut has_external = false;

    if !trip_ids.is_empty() {
        let unique_trip_ids: Vec<u64> = trip_ids.iter().copied().collect::<HashSet<_>>().into_iter().collect();
        let trips: HashMap<u64, Trip> = Trip::query()
            .filter(Trip::id.is_in(&unique_trip_ids))
            .get()
            .await?
            .into_iter()
            .map(|trip| (trip.id, trip))
            .collect();
        for &trip_id in &unique_trip_ids {
            let Some(trip) = trips.get(&trip_id) else {
                skipped_missing += 1;
                continue;
            };
            let Some(order_id) = trip.order_id else {
                skipped_missing += 1;
                continue;
            };
            if !seen_orders.insert(order_id) {
                continue;
            }
            let Some(order) = Order::find(order_id).await? else {
                skipped_missing += 1;
                continue;
            };
            if order.order_type == OrderType::External {
                has_external = true;
            }
            let settled = TripSettlement::query()
                .filter(TripSettlement::trip_id.eq(trip_id) & TripSettlement::voided_at.is_null())
                .exists()
                .await?;
            if settled {
                skipped_settled += 1;
                continue;
            }
            targets.push(BulkTarget {
                order_id,
                trip_id: Some(trip_id),
            });
        }
    }

    if !order_ids.is_empty() {
        let unique_order_ids: Vec<u64> = order_ids.iter().copied().collect::<HashSet<_>>().into_iter().collect();
        let orders: HashMap<u64, Order> = Order::query()
            .filter(Order::id.is_in(&unique_order_ids))
            .get()
            .await?
            .into_iter()
            .map(|order| (order.id, order))
            .collect();
        for &order_id in &unique_order_ids {
            let Some(order) = orders.get(&order_id) else {
                skipped_missing += 1;
                continue;
            };
            if !seen_orders.insert(order_id) {
                continue;
            }
            if order.order_type == OrderType::External {
                has_external = true;
            }
            let trip = Trip::query()
                .filter(Trip::order_id.eq(order_id))
                .order_by(Trip::id.desc())
                .first()
                .await?;
            if let Some(trip) = &trip {
                let settled = TripSettlement::query()
                    .filter(TripSettlement::trip_id.eq(trip.id) & TripSettlement::voided_at.is_null())
                    .exists()
                    .await?;
                if settled {
                    skipped_settled += 1;
                    continue;
                }
            }
            targets.push(BulkTarget {
                order_id,
                trip_id: trip.map(|trip| trip.id),
            });
        }
    }

    Ok(BulkTargetsOutcome {
        targets,
        skipped_settled,
        skipped_missing,
        has_external,
    })
}

fn area_label(area: &Area) -> String {
    if area.code.eq_ignore_ascii_case("PROVINCE") {
        "Điểm khác".to_owned()
    } else if area.code.trim().is_empty() {
        area.name.clone()
    } else {
        area.code.clone()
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

async fn route_rate_preview(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<RouteRatePreviewQuery>,
) -> laravel::Result<Json<RouteRatePreview>> {
    if !user.has_permission("Update:TripCharge").await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xem bảng giá cước."));
    }

    let empty = RouteRatePreview {
        found: false,
        rate_id: None,
        pricing_method: None,
        notes: None,
        tiers: Vec::new(),
        rate: None,
    };
    let (Some(customer_id), Some(origin_zone_id), Some(destination_zone_id)) =
        (query.customer_id, query.origin_zone_id, query.destination_zone_id)
    else {
        return Ok(Json(empty));
    };
    let cargo_type = match query
        .cargo_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(raw) => parse_cargo_type(raw)?,
        None => CargoType::Gcr,
    };
    let rate_type = normalize_opt_str(query.rate_type.as_deref())
        .filter(|value| !value.eq_ignore_ascii_case("chuẩn"))
        .unwrap_or_default();

    let rate = FreightRate::query()
        .with(FreightRate::tiers)
        .filter(
            FreightRate::customer_id.eq(customer_id)
                & FreightRate::origin_zone_id.eq(origin_zone_id)
                & FreightRate::destination_zone_id.eq(destination_zone_id)
                & FreightRate::cargo_type.eq(cargo_type)
                & FreightRate::rate_type.eq(rate_type),
        )
        .order_by(FreightRate::effective_from.desc())
        .order_by(FreightRate::id.desc())
        .first()
        .await?;

    let Some(rate) = rate else {
        return Ok(Json(empty));
    };
    let tiers: Vec<FreightRateTierPreview> = rate
        .tiers
        .iter()
        .map(|tier| FreightRateTierPreview {
            id: tier.id,
            vehicle_type: tier.vehicle_type.map(|value| vehicle_type_key(value).to_owned()),
            tonnage: tier.tonnage.clone(),
            from_ton: tier.from_ton.clone(),
            to_ton: tier.to_ton.clone(),
            price: tier.price.clone(),
            label: tier.label.clone(),
        })
        .collect();
    let pricing_method = pricing_method_key(rate.pricing_method).to_owned();
    let preview = FreightRatePreview {
        id: rate.id,
        customer_id: rate.customer_id,
        origin_zone_id: rate.origin_zone_id,
        destination_zone_id: rate.destination_zone_id,
        cargo_type: cargo_type_key(rate.cargo_type).to_owned(),
        rate_type: rate.rate_type.clone(),
        pricing_method: pricing_method.clone(),
        effective_from: rate.effective_from.map(|date| date.to_string()),
        effective_to: rate.effective_to.map(|date| date.to_string()),
        notes: rate.notes.clone(),
        tiers: tiers.clone(),
    };

    Ok(Json(RouteRatePreview {
        found: true,
        rate_id: Some(rate.id),
        pricing_method: Some(pricing_method),
        notes: rate.notes,
        tiers,
        rate: Some(preview),
    }))
}

fn pricing_method_key(method: PricingMethod) -> &'static str {
    match method {
        PricingMethod::ByVehicle => "by_vehicle",
        PricingMethod::ByWeightRange => "by_weight_range",
    }
}

async fn import_completed_trips(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportCompletedTripsInput>,
) -> laravel::Result<Json<ImportCompletedTripsOutput>> {
    if !user.has_permission("Update:TripCharge").await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền nhập dữ liệu chuyến."));
    }

    let bytes = input.file.bytes().await?;
    let output = import_completed_trips_report(&bytes, &user).await?;

    Ok(Json(output))
}

async fn import_completed_trips_report(bytes: &[u8], actor: &User) -> laravel::Result<ImportCompletedTripsOutput> {
    let report = imports::import_completed_trips(bytes, actor).await?;
    Ok(map_import_report(report))
}

fn map_import_report(report: imports::ImportReport) -> ImportCompletedTripsOutput {
    ImportCompletedTripsOutput {
        succeeded: report.succeeded,
        errors: report
            .errors
            .into_iter()
            .map(|error| ImportRowOutput {
                row_number: error.row_number,
                message: error.message,
            })
            .collect(),
    }
}

async fn lock_unsettled_trip(trip_id: u64) -> laravel::Result<Trip> {
    let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
    charges::ensure_not_settled(trip_id).await?;
    Ok(trip)
}

fn replace_text(value: Option<String>, fallback: Option<String>) -> Option<String> {
    match value {
        Some(text) => normalize_opt_str(Some(&text)),
        None => fallback,
    }
}

fn parse_order_type(raw: &str) -> laravel::Result<OrderType> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "hhhk" => Ok(OrderType::Hhhk),
        "external" | "hàng ngoài" | "hang ngoai" => Ok(OrderType::External),
        _ => Err(laravel::abort_with(422, "Loại đơn phải là HHHK hoặc external.")),
    }
}

fn parse_cargo_type(raw: &str) -> laravel::Result<CargoType> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "gcr" | "hàng thường" | "hang thuong" => Ok(CargoType::Gcr),
        "dgr" | "hàng nguy hiểm" | "hang nguy hiem" => Ok(CargoType::Dgr),
        _ => Err(laravel::abort_with(422, "Loại hàng phải là GCR hoặc DGR.")),
    }
}

fn parse_timestamp(raw: &str) -> laravel::Result<Timestamp> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(laravel::abort_with(422, "Thời gian không được để trống."));
    }
    if let Ok(timestamp) = trimmed.parse::<Timestamp>() {
        return Ok(timestamp);
    }
    if let Ok(date) = trimmed.parse::<Date>() {
        return date
            .at(0, 0, 0, 0)
            .in_tz(VIETNAM_TZ)
            .map(|datetime| datetime.timestamp())
            .map_err(|_| laravel::abort_with(422, "Thời gian không đúng định dạng."));
    }
    Err(laravel::abort_with(422, "Thời gian không đúng định dạng."))
}

fn parse_vehicle_type(raw: &str) -> laravel::Result<VehicleType> {
    match raw.trim().to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
        "normal" | "xe_thuong" | "xe_thường" => Ok(VehicleType::Normal),
        "cold" | "xe_lanh" | "xe_lạnh" => Ok(VehicleType::Cold),
        "anti_vibration" | "chong_rung" | "chống_rung" => Ok(VehicleType::AntiVibration),
        "container" => Ok(VehicleType::Container),
        "flatbed" | "xe_san" | "xe_sàn" => Ok(VehicleType::Flatbed),
        "bat_wing" | "canh_doi" | "cánh_dơi" => Ok(VehicleType::BatWing),
        "aviation_security" | "an_ninh_hang_khong" => Ok(VehicleType::AviationSecurity),
        "other" | "khac" | "khác" => Ok(VehicleType::Other),
        _ => Err(laravel::abort_with(422, "Loại xe không hợp lệ.")),
    }
}

fn parse_effective_date(raw: &str) -> laravel::Result<Date> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(crate::support::pricing::vietnam_date(laravel::now().timestamp()));
    }
    trimmed
        .parse::<Date>()
        .map_err(|_| laravel::abort_with(422, "Ngày hiệu lực không đúng định dạng."))
}

fn vehicle_type_key(vehicle_type: VehicleType) -> &'static str {
    match vehicle_type {
        VehicleType::Normal => "normal",
        VehicleType::Cold => "cold",
        VehicleType::AntiVibration => "anti_vibration",
        VehicleType::Container => "container",
        VehicleType::Flatbed => "flatbed",
        VehicleType::BatWing => "bat_wing",
        VehicleType::AviationSecurity => "aviation_security",
        VehicleType::Other => "other",
    }
}

fn cargo_type_key(cargo_type: CargoType) -> &'static str {
    match cargo_type {
        CargoType::Gcr => "GCR",
        CargoType::Dgr => "DGR",
    }
}

fn order_type_key(order_type: OrderType) -> &'static str {
    match order_type {
        OrderType::Hhhk => "HHHK",
        OrderType::External => "external",
    }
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
        .filter(|value| !value.is_empty())
        .map(|value| match value.to_lowercase().as_str() {
            "hhhk" | "hàng không" | "hang khong" => "HHHK".to_owned(),
            "external" | "hàng ngoài" | "hang ngoai" => "external".to_owned(),
            "empty" | "xe không hàng" | "xe khong hang" => "empty".to_owned(),
            "all" | "tất cả" | "tat ca" => "all".to_owned(),
            _ => "HHHK".to_owned(),
        })
        .unwrap_or_else(|| "HHHK".to_owned());

    let trips = Trip::query()
        .filter(Trip::kind.is_in([TripKind::Cargo, TripKind::Empty]))
        .order_by(Trip::id.desc())
        .get()
        .await?;

    let order_ids: Vec<u64> = trips.iter().filter_map(|trip| trip.order_id).collect();
    let orders_by_id: HashMap<u64, Order> = if order_ids.is_empty() {
        HashMap::new()
    } else {
        Order::query()
            .with(Order::stops)
            .filter(Order::id.is_in(&order_ids))
            .get()
            .await?
            .into_iter()
            .map(|order| (order.id, order))
            .collect()
    };
    let stop_location_ids: Vec<u64> = orders_by_id
        .values()
        .flat_map(|order| order.stops.iter())
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let locations_by_id: HashMap<u64, Location> = if stop_location_ids.is_empty() {
        HashMap::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(stop_location_ids))
            .get()
            .await?
            .into_iter()
            .map(|location| (location.id, location))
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
    let zones = Zone::query()
        .order_by(Zone::name.asc())
        .order_by(Zone::id.asc())
        .get()
        .await?;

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
    let mut checkpoints_by_trip: HashMap<u64, Vec<TripCheckpoint>> = HashMap::new();
    if !trip_ids.is_empty() {
        for checkpoint in TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.is_in(&trip_ids))
            .order_by(TripCheckpoint::occurred_at.asc())
            .order_by(TripCheckpoint::id.asc())
            .get()
            .await?
        {
            checkpoints_by_trip
                .entry(checkpoint.trip_id)
                .or_default()
                .push(checkpoint);
        }
    }
    let mut km_by_trip: HashMap<u64, Decimal> = HashMap::new();
    if !trip_ids.is_empty() {
        for leg in TripLeg::query().filter(TripLeg::trip_id.is_in(&trip_ids)).get().await? {
            let total = if leg.total_km > Decimal::from(0) {
                leg.total_km
            } else {
                leg.loaded_km + leg.empty_km
            };
            *km_by_trip.entry(leg.trip_id).or_insert_with(|| Decimal::from(0)) += total;
        }
    }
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
    let active_kind = order_type_filter.clone();
    let mut scoped_customer_ids: HashSet<u64> = HashSet::new();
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
        let charge = charges_by_trip.get(&trip.id);
        let customer_id = order
            .map(|ord| ord.customer_id)
            .or_else(|| charge.map(|charge| charge.customer_id));
        let service_type = if trip.kind == TripKind::Empty {
            "empty"
        } else {
            match order.map(|ord| ord.order_type) {
                Some(OrderType::Hhhk) => "HHHK",
                Some(OrderType::External) => "external",
                None => "HHHK",
            }
        };
        if active_kind != "all" && active_kind != service_type {
            continue;
        }
        let area_id = order.map(|ord| ord.area_id);
        if let Some(filter_area) = query.area_id
            && area_id != Some(filter_area)
        {
            continue;
        }
        if !search_lower.is_empty() {
            let customer = customer_id.and_then(|id| customers_by_id.get(&id));
            let area = area_id.and_then(|id| areas_by_id.get(&id));
            let vehicle = vehicles_by_id.get(&trip.vehicle_id);
            let matches_search = trip.trip_code.to_lowercase().contains(&search_lower)
                || order.is_some_and(|order| order.order_code.to_lowercase().contains(&search_lower))
                || vehicle.is_some_and(|vehicle| vehicle.plate_number.to_lowercase().contains(&search_lower))
                || customer.is_some_and(|customer| customer.name.to_lowercase().contains(&search_lower))
                || area.is_some_and(|area| {
                    area.name.to_lowercase().contains(&search_lower) || area.code.to_lowercase().contains(&search_lower)
                });
            if !matches_search {
                continue;
            }
        }
        if let Some(customer_id) = customer_id {
            scoped_customer_ids.insert(customer_id);
        }
    }
    let mut rows = Vec::new();
    let mut summary = BillingSummary::default();
    let mut total_amount_sum = Decimal::from(0);
    let mut total_km_sum = Decimal::from(0);
    let mut tab_counts = BTreeMap::new();
    tab_counts.insert("HHHK".to_owned(), 0_usize);
    tab_counts.insert("external".to_owned(), 0_usize);
    tab_counts.insert("empty".to_owned(), 0_usize);
    let mut area_count_map: HashMap<u64, usize> = HashMap::new();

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
        let area_id = order.map(|ord| ord.area_id);
        let area = area_id.and_then(|id| areas_by_id.get(&id));
        let customer_name = active_settlement
            .map(|s| s.customer_name.clone())
            .or_else(|| customer.map(|c| c.name.clone()))
            .unwrap_or_default();
        let plate_number = active_settlement
            .and_then(|s| s.plate_number.clone())
            .or_else(|| vehicle.map(|v| v.plate_number.clone()));
        let order_code = order.map(|ord| ord.order_code.clone());
        let service_type = if trip.kind == TripKind::Empty {
            "empty"
        } else {
            match order.map(|ord| ord.order_type) {
                Some(OrderType::Hhhk) => "HHHK",
                Some(OrderType::External) => "external",
                None => "HHHK",
            }
        };

        if !search_lower.is_empty() {
            let matches_search = trip.trip_code.to_lowercase().contains(&search_lower)
                || order_code
                    .as_deref()
                    .is_some_and(|code| code.to_lowercase().contains(&search_lower))
                || plate_number
                    .as_deref()
                    .is_some_and(|plate| plate.to_lowercase().contains(&search_lower))
                || customer_name.to_lowercase().contains(&search_lower)
                || area.is_some_and(|area| {
                    area.name.to_lowercase().contains(&search_lower) || area.code.to_lowercase().contains(&search_lower)
                });
            if !matches_search {
                continue;
            }
        }

        if (active_kind == "all" || active_kind == service_type)
            && let Some(area_id) = area_id
        {
            *area_count_map.entry(area_id).or_insert(0) += 1;
        }

        if let Some(filter_area) = query.area_id
            && area_id != Some(filter_area)
        {
            continue;
        }

        if let Some(count) = tab_counts.get_mut(service_type) {
            *count += 1;
        }

        if active_kind != "all" && active_kind != service_type {
            continue;
        }

        let mut row = build_billing_row(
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
        let (time_a, time_b, time_c, time_d) = compute_trip_times(
            trip,
            order,
            checkpoints_by_trip.get(&trip.id).map(Vec::as_slice).unwrap_or(&[]),
        );
        let trip_km = km_by_trip.get(&trip.id).cloned().unwrap_or_else(|| Decimal::from(0));
        row.journey = build_journey(order, &locations_by_id);
        row.cargo_name = order.and_then(|ord| ord.cargo_name.clone());
        row.time_a = time_a.map(|ts| ts.to_string());
        row.time_b = time_b.map(|ts| ts.to_string());
        row.time_c = time_c.map(|ts| ts.to_string());
        row.time_d = time_d.map(|ts| ts.to_string());
        row.total_km = trip_km.to_string();
        total_km_sum += trip_km;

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
    summary.total_km = total_km_sum.to_string();

    let area_counts: Vec<AreaCount> = areas
        .iter()
        .map(|area| {
            let label = if area.code.eq_ignore_ascii_case("PROVINCE") {
                "Điểm khác".to_owned()
            } else if area.code.trim().is_empty() {
                area.name.clone()
            } else {
                area.code.clone()
            };
            AreaCount {
                id: area.id,
                code: area.code.clone(),
                label,
                count: area_count_map.get(&area.id).copied().unwrap_or(0),
            }
        })
        .collect();

    let pagination = resolve_pagination(query.page, query.per_page, rows.len());
    let total_rows = rows.len();
    let page_rows: Vec<TripBillingRow> = rows
        .into_iter()
        .skip(pagination.from.saturating_sub(1))
        .take(pagination.per_page)
        .collect();
    let checkpoint_times: Vec<TripCheckpointTimes> = page_rows
        .iter()
        .map(|row| TripCheckpointTimes {
            trip_id: row.trip_id,
            time_a: row.time_a.clone(),
            time_b: row.time_b.clone(),
            time_c: row.time_c.clone(),
            time_d: row.time_d.clone(),
        })
        .collect();
    debug_assert!(pagination.to <= total_rows);

    let fee_types = FeeType::query()
        .filter(FeeType::is_active.eq(true))
        .order_by(FeeType::sort_order.asc())
        .order_by(FeeType::id.asc())
        .get()
        .await?;

    let can_edit = user.has_permission("Update:TripCharge").await?;
    let can_edit_orders = user.has_permission("Update:Order").await?;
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
            order_type: Some(order_type_filter),
            settlement_status,
            search,
        },
        rows: page_rows,
        summary,
        pagination,
        tab_counts,
        area_counts,
        checkpoint_times,
        options: BillingOptions {
            customers: customers
                .iter()
                .filter(|customer| scoped_customer_ids.contains(&customer.id) || query.customer_id == Some(customer.id))
                .cloned()
                .map(|c| CustomerOption {
                    id: c.id,
                    code: c.code,
                    name: c.name,
                })
                .collect(),
            bulk_customers: customers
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
            zones: zones
                .into_iter()
                .map(|zone| OptionItem {
                    id: zone.id,
                    code: zone.code,
                    name: zone.name,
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
                TemplateOption {
                    key: "SDS_HCM".to_owned(),
                    label: "Bảng kê SDS HCM".to_owned(),
                },
            ],
        },
        permissions: BillingPermissions {
            can_edit,
            can_edit_orders,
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
            save_timestamps: SaveTimestampsHandler::url()?,
            edit_customer: EditCustomerHandler::url()?,
            edit_order: EditOrderHandler::url()?,
            add_freight_rate: AddFreightRateHandler::url()?,
            route_rate_preview: "/admin/trip-statistics/route-rate-preview".to_owned(),
            bulk_update_area: BulkUpdateAreaHandler::url()?,
            bulk_update_customer: BulkUpdateCustomerHandler::url()?,
            import_packages: ImportOrderPackagesHandler::url()?,
            preview_completed_trips: PreviewCompletedTripsHandler::url()?,
            import_trips: ImportTripsHandler::url()?,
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

    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;
    let checkpoint_driver_ids: Vec<u64> = checkpoints
        .iter()
        .filter_map(|checkpoint| checkpoint.driver_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let checkpoint_drivers: HashMap<u64, String> = if checkpoint_driver_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&checkpoint_driver_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect()
    };
    let checkpoint_dtos = checkpoints
        .into_iter()
        .map(|checkpoint| {
            let effective_at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);
            CheckpointDto {
                id: checkpoint.id,
                checkpoint_type: checkpoint_type_key(checkpoint.checkpoint_type).to_owned(),
                occurred_at: checkpoint.occurred_at.to_string(),
                adjusted_at: checkpoint.adjusted_at.map(|ts| ts.to_string()),
                effective_at: effective_at.to_string(),
                km_reading: checkpoint.km_reading.map(|value| value.to_string()),
                stop_id: checkpoint.stop_id,
                stop_label: checkpoint.stop_id.and_then(|id| stop_labels.get(&id).cloned()),
                driver_id: checkpoint.driver_id,
                driver_name: checkpoint.driver_id.and_then(|id| checkpoint_drivers.get(&id).cloned()),
                note: checkpoint.voice_note,
            }
        })
        .collect::<Vec<_>>();

    let order_detail = order.as_ref().map(|order| OrderDetailDto {
        id: order.id,
        order_code: order.order_code.clone(),
        order_type: order_type_key(order.order_type).to_owned(),
        area_id: order.area_id,
        customer_id: order.customer_id,
        cargo_name: order.cargo_name.clone(),
        cargo_type: cargo_type_key(order.cargo_type).to_owned(),
        total_packages: order.total_packages,
        total_weight: order.total_weight.as_ref().map(ToString::to_string),
        chargeable_weight: order.chargeable_weight.as_ref().map(ToString::to_string),
        planned_loading_at: order.planned_loading_at.map(|ts| ts.to_string()),
        is_return_load: order.is_return_load,
        rate_type: order.rate_type.clone(),
        notes: order.notes.clone(),
    });
    let customer_detail = customer.as_ref().map(|customer| CustomerDetailDto {
        id: customer.id,
        code: customer.code.clone(),
        name: customer.name.clone(),
        phone: customer.phone.clone(),
        email: customer.email.clone(),
        address: customer.address.clone(),
        contact_person: customer.contact_person.clone(),
        tax_code: customer.tax_code.clone(),
        fuel_adjustment_percent: customer.fuel_adjustment_percent.to_string(),
        cancel_trip_percent: customer.cancel_trip_percent.to_string(),
    });
    let pickup_zone_id = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .find_map(|stop| stop.location_id)
        .and_then(|location_id| locations_by_id.get(&location_id))
        .and_then(|location| location.zone_id);
    let destination_zone_id = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .find_map(|stop| stop.location_id)
        .and_then(|location_id| locations_by_id.get(&location_id))
        .and_then(|location| location.zone_id);
    let freight_context = order.as_ref().zip(customer.as_ref()).map(|(order, _customer)| {
        let effective_date = crate::support::pricing::vietnam_date(effective_ts);
        FreightContextDto {
            trip_id: trip.id,
            customer_id: order.customer_id,
            origin_zone_id: pickup_zone_id,
            destination_zone_id,
            vehicle_type: vehicle
                .as_ref()
                .map(|vehicle| vehicle_type_key(vehicle.vehicle_type).to_owned())
                .unwrap_or_default(),
            tonnage: charge
                .as_ref()
                .and_then(|charge| charge.chargeable_tonnage.clone())
                .or_else(|| vehicle.as_ref().and_then(|vehicle| vehicle.load_capacity.clone()))
                .map(|value| value.to_string()),
            cargo_type: cargo_type_key(order.cargo_type).to_owned(),
            rate_type: normalize_opt_str(order.rate_type.as_deref()).unwrap_or_default(),
            effective_from: Some(effective_date.to_string()),
        }
    });
    Ok(TripBillingDetail {
        row,
        charge: charge.as_ref().map(|c| ChargeDetailDto {
            id: c.id,
            freight_rate_id: c.freight_rate_id,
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
        checkpoints: checkpoint_dtos,
        order: order_detail,
        customer: customer_detail,
        freight_context,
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
        missing_freight_rate: active_settlement.is_none() && charge.is_none_or(|charge| charge.base_price.is_none()),
        active_settlement_id: active_settlement.map(|s| s.id),
        invoice_symbol: active_settlement.and_then(|s| s.invoice_symbol.clone()),
        invoice_number: active_settlement.and_then(|s| s.invoice_number.clone()),
        invoice_date: active_settlement.and_then(|s| s.invoice_date.map(|d| d.to_string())),
        settled_at: active_settlement.map(|s| s.settled_at.to_string()),
        voided_count,
        journey: None,
        cargo_name: None,
        cargo_type: order
            .map(|ord| cargo_type_key(ord.cargo_type).to_owned())
            .or_else(|| charge.map(|charge| cargo_type_key(charge.cargo_type).to_owned())),
        time_a: None,
        time_b: None,
        time_c: None,
        time_d: None,
        total_km: "0".to_owned(),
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
    let raw_preset = query
        .preset
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| query.period.as_deref().map(str::trim).filter(|value| !value.is_empty()))
        .unwrap_or("this_month");
    let normalized = raw_preset.to_ascii_lowercase().replace(['-', ' '], "_");

    match normalized.as_str() {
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
        "yesterday" => {
            let day = vn_now.date().minus(1.day());
            let start = day.at(0, 0, 0, 0).in_tz(VIETNAM_TZ)?;
            let end = day.at(23, 59, 59, 999_999_999).in_tz(VIETNAM_TZ)?;
            let label = day.to_string();
            Ok(DateRange {
                preset: "yesterday".to_owned(),
                date_from: Some(label.clone()),
                date_to: Some(label),
                start: Some(start.timestamp()),
                end: Some(end.timestamp()),
            })
        }
        "last7days" | "last_7_days" | "last_7days" | "7_days" | "7days" => {
            let mut start_day = vn_now.date();
            for _ in 0..6 {
                start_day = start_day.minus(1.day());
            }
            let start = start_day.at(0, 0, 0, 0).in_tz(VIETNAM_TZ)?;
            let end = vn_now.end_of_day()?;
            Ok(DateRange {
                preset: "last7days".to_owned(),
                date_from: Some(start_day.to_string()),
                date_to: Some(vn_now.date().to_string()),
                start: Some(start.timestamp()),
                end: Some(end.timestamp()),
            })
        }
        "last_month" | "lastmonth" | "previous_month" => {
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

fn resolve_pagination(
    requested_page: Option<u64>,
    requested_per_page: Option<u64>,
    total: usize,
) -> TripStatisticsPagination {
    let per_page = match requested_per_page.unwrap_or(50) {
        25 | 50 | 100 | 200 => requested_per_page.unwrap_or(50) as usize,
        _ => 50,
    };
    let last_page = total.div_ceil(per_page).max(1);
    let current_page = requested_page.unwrap_or(1).clamp(1, last_page as u64) as usize;
    let from = if total == 0 {
        0
    } else {
        (current_page - 1) * per_page + 1
    };
    let to = if total == 0 {
        0
    } else {
        (current_page * per_page).min(total)
    };
    TripStatisticsPagination {
        current_page,
        per_page,
        total,
        last_page,
        from,
        to,
    }
}

fn stop_place_label(stop: &RouteStop, locations: &HashMap<u64, Location>) -> Option<String> {
    stop.location_id
        .and_then(|location_id| locations.get(&location_id))
        .map(|location| {
            location
                .code
                .clone()
                .filter(|code| !code.trim().is_empty())
                .unwrap_or_else(|| location.name.clone())
        })
        .or_else(|| {
            stop.address
                .clone()
                .map(|address| address.trim().to_owned())
                .filter(|value| !value.is_empty())
        })
}

fn build_journey(order: Option<&Order>, locations: &HashMap<u64, Location>) -> Option<String> {
    let order = order?;
    let mut pickups = order
        .stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .collect::<Vec<_>>();
    pickups.sort_by_key(|stop| (stop.sequence, stop.id));
    let mut deliveries = order
        .stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .collect::<Vec<_>>();
    deliveries.sort_by_key(|stop| (stop.sequence, stop.id));
    let pickup = pickups.iter().find_map(|stop| stop_place_label(stop, locations));
    let delivery_names = deliveries
        .iter()
        .filter_map(|stop| stop_place_label(stop, locations))
        .collect::<Vec<_>>();
    match (pickup, delivery_names.is_empty()) {
        (Some(pickup), false) => Some(format!("{pickup} → {}", delivery_names.join(" → "))),
        (Some(pickup), true) => Some(pickup),
        (None, false) => Some(delivery_names.join(" → ")),
        (None, true) => None,
    }
}

fn compute_trip_times(
    trip: &Trip,
    order: Option<&Order>,
    checkpoints: &[TripCheckpoint],
) -> (
    Option<Timestamp>,
    Option<Timestamp>,
    Option<Timestamp>,
    Option<Timestamp>,
) {
    let effective = |kind: CheckpointType| {
        checkpoints
            .iter()
            .find(|checkpoint| checkpoint.checkpoint_type == kind)
            .map(|checkpoint| checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at))
    };
    let time_a = effective(CheckpointType::ArrivedPickup)
        .or_else(|| order.and_then(|ord| ord.planned_loading_at))
        .or(trip.started_at);
    let time_b = effective(CheckpointType::LeftPickup).or(trip.started_at).or(time_a);
    let time_c = effective(CheckpointType::ArrivedDelivery).or(trip.delivered_at);
    let time_d = effective(CheckpointType::Completed)
        .or(trip.completed_at)
        .or(trip.delivered_at);
    (time_a, time_b, time_c, time_d)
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

fn checkpoint_type_key(kind: CheckpointType) -> &'static str {
    match kind {
        CheckpointType::Started => "started",
        CheckpointType::ArrivedPickup => "arrived_pickup",
        CheckpointType::LeftPickup => "left_pickup",
        CheckpointType::ArrivedDelivery => "arrived_delivery",
        CheckpointType::Completed => "completed",
        CheckpointType::DriverSwap => "driver_swap",
        CheckpointType::End => "end",
        CheckpointType::Cancelled => "cancelled",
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
