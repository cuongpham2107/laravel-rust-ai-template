import type { CustomPageProps } from '@halogenhq/core';
import {
    Alert,
    AlertDescription,
    AlertTitle,
    Button,
    Card,
    CardContent,
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    Input,
    Label,
    StatusBadge,
    Tabs,
    TabsContent,
    TabsList,
    TabsTrigger,
    toast,
} from '@halogenhq/react';
import { router } from '@inertiajs/react';
import { type ChangeEvent, type FormEvent, useEffect, useRef, useState } from 'react';

type WaitingMode = 'normal' | 'engine_on' | 'engine_off';

interface TripBillingRow {
    trip_id: number;
    trip_code: string;
    order_id: number | null;
    order_code: string | null;
    order_type: string | null;
    customer_id: number | null;
    customer_code: string | null;
    customer_name: string;
    area_id: number | null;
    area_name: string | null;
    plate_number: string | null;
    trip_status: string;
    run_date: string | null;
    has_charge: boolean;
    base_price: string | null;
    fuel_adjustment_percent: string;
    adjusted_price: string | null;
    waiting_minutes: number;
    waiting_fee: string;
    other_fees_total: string;
    subtotal: string;
    vat_percent: string;
    vat_amount: string;
    total: string;
    manually_updated_at: string | null;
    missing_waiting_mode_count: number;
    settlement_status: 'unsettled' | 'settled' | 'voided';
    is_settled: boolean;
    missing_freight_rate: boolean;
    active_settlement_id: number | null;
    invoice_symbol: string | null;
    invoice_number: string | null;
    invoice_date: string | null;
    settled_at: string | null;
    voided_count: number;
    journey: string | null;
    cargo_name: string | null;
    cargo_type: string | null;
    time_a: string | null;
    time_b: string | null;
    time_c: string | null;
    time_d: string | null;
    total_km: string;
}

interface BillingSummary {
    total_trips: number;
    unsettled_count: number;
    settled_count: number;
    voided_count: number;
    total_amount: string;
    total_km: string;
}

interface TripStatisticsPagination {
    current_page: number;
    per_page: number;
    total: number;
    last_page: number;
    from: number;
    to: number;
}

interface AreaCount {
    id: number;
    code: string;
    label: string;
    count: number;
}

interface TripCheckpointTimes {
    trip_id: number;
    time_a: string | null;
    time_b: string | null;
    time_c: string | null;
    time_d: string | null;
}

interface CustomerOption {
    id: number;
    code: string;
    name: string;
}

interface OptionItem {
    id: number;
    code: string;
    name: string;
}

interface TemplateOption {
    key: string;
    label: string;
}

interface ActiveFilters {
    preset: string;
    date_from: string | null;
    date_to: string | null;
    customer_id: number | null;
    area_id: number | null;
    order_type: string | null;
    settlement_status: string;
    search: string;
}

interface BillingPermissions {
    can_edit: boolean;
    can_edit_orders: boolean;
    can_settle: boolean;
    can_attach_invoice: boolean;
    can_void: boolean;
}

interface BillingUrls {
    trip_detail: string;
    save_manual_fee: string;
    delete_manual_fee: string;
    save_notes: string;
    override_amounts: string;
    set_waiting_mode: string;
    recalculate: string;
    settle_batch: string;
    attach_invoice: string;
    void_settlement: string;
    save_timestamps: string;
    edit_customer: string;
    edit_order: string;
    add_freight_rate: string;
    route_rate_preview: string;
    bulk_update_area: string;
    bulk_update_customer: string;
    import_packages: string;
    preview_completed_trips: string;
    import_trips: string;
    export_statement: string;
    export_trips: string;
    import_completed_trips: string;
}

interface FreightRateTierPreview {
    id: number;
    vehicle_type: string | null;
    tonnage: string | null;
    from_ton: string | null;
    to_ton: string | null;
    price: string;
    label: string | null;
}

interface RouteRatePreview {
    found: boolean;
    rate_id: number | null;
    pricing_method: string | null;
    notes: string | null;
    tiers: FreightRateTierPreview[];
}

interface BulkUpdateResult {
    updated: number;
    unchanged: number;
    skipped_settled?: number;
    missing_price?: number;
    message: string;
}

export interface TripStatisticsProps {
    filters: ActiveFilters;
    rows: TripBillingRow[];
    summary: BillingSummary;
    pagination: TripStatisticsPagination;
    tab_counts: Record<string, number>;
    area_counts: AreaCount[];
    checkpoint_times: TripCheckpointTimes[];
    options: {
        customers: CustomerOption[];
        bulk_customers: CustomerOption[];
        areas: OptionItem[];
        zones: OptionItem[];
        fee_types: OptionItem[];
        templates: TemplateOption[];
    };
    permissions: BillingPermissions;
    urls: BillingUrls;
}

interface ChargeDetailDto {
    id: number;
    freight_rate_id: number | null;
    base_price: string | null;
    fuel_adjustment_percent: string;
    adjusted_price: string | null;
    waiting_minutes: number;
    waiting_fee: string;
    other_fees_total: string;
    subtotal: string;
    vat_percent: string;
    vat_amount: string;
    total: string;
    note: string | null;
    manually_updated_at: string | null;
}

interface NoteDto {
    id: number;
    sequence: number;
    number: string | null;
    actual_kg: string | null;
    chargeable_kg: string | null;
}

interface WaitDto {
    id: number;
    stop_id: number;
    stop_kind: string;
    stop_label: string;
    waiting_mode: WaitingMode | null;
    service_minutes: number;
    queue_minutes: number;
    free_minutes: number;
    billable_minutes: number;
    unit_price: string | null;
}

interface FeeDto {
    id: number;
    fee_type_id: number;
    fee_type_code: string;
    fee_type_name: string;
    stop_id: number | null;
    stop_label: string | null;
    quantity: string | null;
    unit_price: string | null;
    amount: string;
    note: string | null;
    is_auto: boolean;
}

interface StopOptionDto {
    id: number;
    kind: string;
    label: string;
}

interface SettlementItemDto {
    id: number;
    kind: string;
    description: string;
    waiting_mode: WaitingMode | null;
    quantity: string | null;
    unit_price: string | null;
    amount: string;
}

interface SettlementDto {
    id: number;
    total: string;
    settled_at: string;
    settled_by_name: string | null;
    invoice_symbol: string | null;
    invoice_number: string | null;
    invoice_date: string | null;
    voided_at: string | null;
    void_reason: string | null;
    items: SettlementItemDto[];
}

interface CheckpointDetailDto {
    id: number;
    checkpoint_type: string;
    occurred_at: string;
    adjusted_at: string | null;
    effective_at: string;
    km_reading: string | null;
    stop_id: number | null;
    stop_label: string | null;
    driver_id: number | null;
    driver_name: string | null;
    note: string | null;
}

interface OrderDetailDto {
    id: number;
    order_code: string;
    order_type: string;
    area_id: number;
    customer_id: number;
    cargo_name: string | null;
    cargo_type: string;
    total_packages: number | null;
    total_weight: string | null;
    chargeable_weight: string | null;
    planned_loading_at: string | null;
    is_return_load: boolean;
    rate_type: string | null;
    notes: string | null;
}

interface CustomerDetailDto {
    id: number;
    code: string;
    name: string;
    phone: string | null;
    email: string | null;
    address: string | null;
    contact_person: string | null;
    tax_code: string | null;
    fuel_adjustment_percent: string;
    cancel_trip_percent: string;
}

interface FreightContextDto {
    trip_id: number;
    customer_id: number;
    origin_zone_id: number | null;
    destination_zone_id: number | null;
    vehicle_type: string;
    tonnage: string | null;
    cargo_type: string;
    rate_type: string;
    effective_from: string | null;
}

interface TripBillingDetail {
    row: TripBillingRow;
    charge: ChargeDetailDto | null;
    notes: NoteDto[];
    waits: WaitDto[];
    fees: FeeDto[];
    stops: StopOptionDto[];
    settlements: SettlementDto[];
    checkpoints: CheckpointDetailDto[];
    order: OrderDetailDto | null;
    customer: CustomerDetailDto | null;
    freight_context: FreightContextDto | null;
}

interface BatchSettleResult {
    settled_ids: number[];
    failures: Array<[number, string]>;
}

interface ImportCompletedTripsReport {
    succeeded: number;
    errors: Array<{ row_number: number; message: string }>;
}

interface CompletedTripPreviewRow {
    row_number: number;
    plate_number: string;
    customer_code: string;
    valid: boolean;
    error: string | null;
}

interface CompletedTripPreview {
    total_rows: number;
    valid_count: number;
    error_count: number;
    rows: CompletedTripPreviewRow[];
}

interface EditableNoteRow {
    number: string;
    actual_kg: string;
    chargeable_kg: string;
}

const SELECT_CLASS =
    'h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50';

function getXsrfToken(): string | undefined {
    const match = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
    return match?.[1] ? decodeURIComponent(match[1]) : undefined;
}

async function readErrorMessage(response: Response, fallback: string): Promise<string> {
    const text = await response.text();
    let message = `${fallback} (${response.status})`;
    try {
        const parsed = JSON.parse(text) as { message?: string; error?: string };
        if (parsed.message) {
            message = parsed.message;
        } else if (parsed.error) {
            message = parsed.error;
        }
    } catch {
        if (text.trim()) {
            message = text;
        }
    }
    return message;
}

async function postJson<T>(url: string, body: unknown): Promise<T> {
    const token = getXsrfToken();
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            ...(token ? { 'X-XSRF-TOKEN': token } : {}),
        },
        body: JSON.stringify(body),
    });

    if (!response.ok) {
        throw new Error(await readErrorMessage(response, 'Yêu cầu thất bại'));
    }

    return (await response.json()) as T;
}

async function getJson<T>(url: string, params: Record<string, string | number | undefined>): Promise<T> {
    const search = new URLSearchParams();
    Object.entries(params).forEach(([key, value]) => {
        if (value !== undefined && value !== '') {
            search.set(key, String(value));
        }
    });
    const query = search.toString();
    const response = await fetch(query ? `${url}?${query}` : url, {
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
    });
    if (!response.ok) {
        throw new Error(await readErrorMessage(response, 'Không tải được bảng giá cước.'));
    }
    return (await response.json()) as T;
}

async function downloadXlsxFromPost(url: string, body: unknown, filename: string, fallback: string): Promise<void> {
    const token = getXsrfToken();
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json',
            'Content-Type': 'application/json',
            ...(token ? { 'X-XSRF-TOKEN': token } : {}),
        },
        body: JSON.stringify(body),
    });

    if (!response.ok) {
        throw new Error(await readErrorMessage(response, fallback));
    }

    const blob = await response.blob();
    const blobUrl = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = blobUrl;
    anchor.download = filename;
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    URL.revokeObjectURL(blobUrl);
}

async function uploadFile<T>(url: string, file: File, fallback: string): Promise<T> {
    const token = getXsrfToken();
    const formData = new FormData();
    formData.append('file', file);
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            ...(token ? { 'X-XSRF-TOKEN': token } : {}),
        },
        body: formData,
    });
    if (!response.ok) {
        throw new Error(await readErrorMessage(response, fallback));
    }
    return (await response.json()) as T;
}

function formatVnd(raw: string | number | null | undefined): string {
    if (raw === null || raw === undefined || raw === '') {
        return '0 đ';
    }
    const num = Number(raw);
    if (!Number.isFinite(num)) {
        return String(raw);
    }
    return `${new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 0 }).format(num)} đ`;
}

function formatKm(raw: string | number | null | undefined): string {
    const num = Number(raw ?? 0);
    if (!Number.isFinite(num)) return String(raw ?? '0');
    return `${num.toLocaleString('vi-VN', { maximumFractionDigits: 1 })} km`;
}

function shortDateTime(value: string | null): string {
    if (!value) return '—';
    const time = /T(\d{2}:\d{2})/.exec(value)?.[1] ?? /(\d{2}:\d{2})/.exec(value)?.[1] ?? '';
    const dateMatch = /(\d{4})-(\d{2})-(\d{2})/.exec(value);
    const date = dateMatch ? `${dateMatch[3]}/${dateMatch[2]}` : '';
    return [time, date].filter(Boolean).join(' ') || value;
}

function paginationPages(current: number, last: number): Array<number | null> {
    const pages = [
        ...new Set([1, last, current - 1, current, current + 1].filter((page) => page >= 1 && page <= last)),
    ].sort((a, b) => a - b);
    const result: Array<number | null> = [];
    pages.forEach((page, index) => {
        if (index > 0 && page - pages[index - 1] > 1) result.push(null);
        result.push(page);
    });
    return result;
}

function settlementStatusBadge(status: TripBillingRow['settlement_status']) {
    if (status === 'settled') {
        return <StatusBadge color="success">Đã chốt</StatusBadge>;
    }
    if (status === 'voided') {
        return <StatusBadge color="warning">Đã hủy chốt</StatusBadge>;
    }
    return <StatusBadge color="gray">Chưa chốt</StatusBadge>;
}

function waitingModeLabel(mode: WaitingMode | null): string {
    if (mode === 'engine_on') return 'Nổ máy';
    if (mode === 'engine_off') return 'Không nổ máy';
    if (mode === 'normal') return 'Thông thường';
    return 'Chưa chọn';
}

export default function TripStatistics({ props }: CustomPageProps<TripStatisticsProps>) {
    const [preset, setPreset] = useState(props.filters.preset);
    const [dateFrom, setDateFrom] = useState(props.filters.date_from ?? '');
    const [dateTo, setDateTo] = useState(props.filters.date_to ?? '');
    const [customerId, setCustomerId] = useState(props.filters.customer_id ? String(props.filters.customer_id) : '');
    const [areaId, setAreaId] = useState(props.filters.area_id ? String(props.filters.area_id) : '');
    const [orderType, setOrderType] = useState(props.filters.order_type ?? '');
    const [settlementStatus, setSettlementStatus] = useState(props.filters.settlement_status);
    const [search, setSearch] = useState(props.filters.search);

    const [selectedTripIds, setSelectedTripIds] = useState<number[]>([]);
    const [exportCustomerId, setExportCustomerId] = useState<string>(
        props.filters.customer_id
            ? String(props.filters.customer_id)
            : props.options.customers[0]
              ? String(props.options.customers[0].id)
              : '',
    );
    const [exportTemplate, setExportTemplate] = useState<string>(props.options.templates[0]?.key ?? 'ASGL');

    const [bannerError, setBannerError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    const [detailOpen, setDetailOpen] = useState(false);
    const [detail, setDetail] = useState<TripBillingDetail | null>(null);
    const [detailTab, setDetailTab] = useState('waits');

    const [manualFeeTypeId, setManualFeeTypeId] = useState<string>(
        props.options.fee_types[0] ? String(props.options.fee_types[0].id) : '',
    );
    const [manualFeeStopId, setManualFeeStopId] = useState<string>('');
    const [manualFeeQuantity, setManualFeeQuantity] = useState<string>('1');
    const [manualFeeUnitPrice, setManualFeeUnitPrice] = useState<string>('');
    const [manualFeeAmount, setManualFeeAmount] = useState<string>('');
    const [manualFeeNote, setManualFeeNote] = useState<string>('');

    const [editableNotes, setEditableNotes] = useState<EditableNoteRow[]>([]);

    const [overrideBasePrice, setOverrideBasePrice] = useState('');
    const [overrideFuelPercent, setOverrideFuelPercent] = useState('');
    const [overrideAdjustedPrice, setOverrideAdjustedPrice] = useState('');
    const [overrideVatPercent, setOverrideVatPercent] = useState('');
    const [overrideNote, setOverrideNote] = useState('');

    const [invoiceSettlementId, setInvoiceSettlementId] = useState<number | null>(null);
    const [invoiceSymbol, setInvoiceSymbol] = useState('');
    const [invoiceNumber, setInvoiceNumber] = useState('');
    const [invoiceDate, setInvoiceDate] = useState('');

    const [voidSettlementId, setVoidSettlementId] = useState<number | null>(null);
    const [voidReason, setVoidReason] = useState('');

    const [addRateOpen, setAddRateOpen] = useState(false);
    const [addRateTripId, setAddRateTripId] = useState<number | null>(null);
    const [addRateContext, setAddRateContext] = useState<FreightContextDto | null>(null);
    const [addRateUnitPrice, setAddRateUnitPrice] = useState('');
    const [addRateOriginZoneId, setAddRateOriginZoneId] = useState('');
    const [addRateDestinationZoneId, setAddRateDestinationZoneId] = useState('');
    const [addRateCargoType, setAddRateCargoType] = useState('GCR');
    const [addRateRateType, setAddRateRateType] = useState('');
    const [routeRatePreview, setRouteRatePreview] = useState<RouteRatePreview | null>(null);
    const [routeRateLoading, setRouteRateLoading] = useState(false);

    const [bulkAreaOpen, setBulkAreaOpen] = useState(false);
    const [bulkAreaId, setBulkAreaId] = useState('');
    const [bulkCustomerOpen, setBulkCustomerOpen] = useState(false);
    const [bulkCustomerId, setBulkCustomerId] = useState('');

    const [timestampsOpen, setTimestampsOpen] = useState(false);
    const [timestampEdits, setTimestampEdits] = useState<
        Array<{ checkpoint_id: number; label: string; adjusted_at: string; km_reading: string }>
    >([]);

    const [editCustomerOpen, setEditCustomerOpen] = useState(false);
    const [customerForm, setCustomerForm] = useState({
        name: '',
        code: '',
        phone: '',
        email: '',
        address: '',
        contact_person: '',
        tax_code: '',
        fuel_adjustment_percent: '',
        cancel_trip_percent: '',
    });

    const [editOrderOpen, setEditOrderOpen] = useState(false);
    const [orderForm, setOrderForm] = useState({
        cargo_name: '',
        cargo_type: 'GCR',
        total_packages: '',
        total_weight: '',
        chargeable_weight: '',
        planned_loading_at: '',
        notes: '',
    });

    const [previewImport, setPreviewImport] = useState<{ file: File; preview: CompletedTripPreview } | null>(null);
    const packageInputRef = useRef<HTMLInputElement | null>(null);
    const previewInputRef = useRef<HTMLInputElement | null>(null);

    useEffect(() => {
        setPreset(props.filters.preset);
        setDateFrom(props.filters.date_from ?? '');
        setDateTo(props.filters.date_to ?? '');
        setCustomerId(props.filters.customer_id ? String(props.filters.customer_id) : '');
        setAreaId(props.filters.area_id ? String(props.filters.area_id) : '');
        setOrderType(props.filters.order_type ?? '');
        setSettlementStatus(props.filters.settlement_status);
        setSearch(props.filters.search);
    }, [props.filters]);

    useEffect(() => {
        if (!addRateOpen || !addRateContext) return;
        const origin = addRateOriginZoneId ? Number(addRateOriginZoneId) : addRateContext.origin_zone_id;
        const destination = addRateDestinationZoneId
            ? Number(addRateDestinationZoneId)
            : addRateContext.destination_zone_id;
        if (!origin || !destination) {
            setRouteRatePreview(null);
            return;
        }
        let cancelled = false;
        setRouteRateLoading(true);
        void getJson<RouteRatePreview>(props.urls.route_rate_preview, {
            customer_id: addRateContext.customer_id,
            origin_zone_id: origin,
            destination_zone_id: destination,
            cargo_type: addRateCargoType,
            rate_type: addRateRateType,
            vehicle_type: addRateContext.vehicle_type,
        })
            .then((preview) => {
                if (!cancelled) setRouteRatePreview(preview);
            })
            .catch(() => {
                if (!cancelled) setRouteRatePreview(null);
            })
            .finally(() => {
                if (!cancelled) setRouteRateLoading(false);
            });

        return () => {
            cancelled = true;
        };
    }, [
        addRateOpen,
        addRateContext,
        addRateOriginZoneId,
        addRateDestinationZoneId,
        addRateCargoType,
        addRateRateType,
        props.urls.route_rate_preview,
    ]);

    function syncDetailForms(next: TripBillingDetail) {
        setDetail(next);
        setEditableNotes(
            next.notes.map((n) => ({
                number: n.number ?? '',
                actual_kg: n.actual_kg ?? '',
                chargeable_kg: n.chargeable_kg ?? '',
            })),
        );
        setOverrideBasePrice(next.charge?.base_price ?? '');
        setOverrideFuelPercent(next.charge?.fuel_adjustment_percent ?? '0');
        setOverrideAdjustedPrice(next.charge?.adjusted_price ?? '');
        setOverrideVatPercent(next.charge?.vat_percent ?? '0');
        setOverrideNote(next.charge?.note ?? '');
        setManualFeeStopId('');
        setManualFeeAmount('');
        setManualFeeUnitPrice('');
        setManualFeeNote('');
    }

    function reloadTable() {
        router.reload({ only: ['props'] });
    }

    function buildFilterParams(overrides: Record<string, string | number | undefined> = {}): Record<string, string> {
        const pick = (key: string, fallback: string): string => {
            if (key in overrides) {
                const value = overrides[key];
                return value === undefined ? '' : String(value);
            }
            return fallback;
        };
        const nextPreset = pick('preset', preset) || 'this_month';
        const params: Record<string, string> = {
            preset: nextPreset,
            settlement_status: pick('settlement_status', settlementStatus),
            page: pick('page', '1') || '1',
            per_page: pick('per_page', String(props.pagination.per_page)) || '50',
        };
        if (nextPreset === 'custom') {
            const from = pick('date_from', dateFrom);
            const to = pick('date_to', dateTo);
            if (from) params.date_from = from;
            if (to) params.date_to = to;
        }
        const customer = pick('customer_id', customerId);
        if (customer) params.customer_id = customer;
        const area = pick('area_id', areaId);
        if (area) params.area_id = area;
        const kind = pick('order_type', orderType);
        if (kind) params.order_type = kind;
        const keyword = pick('search', search).trim();
        if (keyword) params.search = keyword;
        return params;
    }

    function navigateFilters(overrides: Record<string, string | number | undefined> = {}) {
        router.get('/admin/trip-statistics', buildFilterParams(overrides), {
            preserveState: true,
            replace: true,
        });
    }

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        navigateFilters({ page: 1 });
    }

    function selectPreset(nextPreset: string) {
        setPreset(nextPreset);
        if (nextPreset === 'custom') return;
        navigateFilters({ preset: nextPreset, page: 1 });
    }

    function selectOrderType(nextType: string) {
        setOrderType(nextType);
        navigateFilters({ order_type: nextType, page: 1 });
    }

    function selectArea(nextAreaId: string) {
        setAreaId(nextAreaId);
        navigateFilters({ area_id: nextAreaId, page: 1 });
    }

    function goToPage(page: number) {
        navigateFilters({ page });
    }

    function changePerPage(value: number) {
        navigateFilters({ per_page: value, page: 1 });
    }

    function toggleSelectAll(checked: boolean) {
        if (checked) {
            setSelectedTripIds(props.rows.map((r) => r.trip_id));
        } else {
            setSelectedTripIds([]);
        }
    }

    function toggleRow(tripId: number, checked: boolean) {
        setSelectedTripIds((prev) =>
            checked ? (prev.includes(tripId) ? prev : [...prev, tripId]) : prev.filter((id) => id !== tripId),
        );
    }

    async function openDetail(tripId: number) {
        setBusy(true);
        setBannerError(null);
        try {
            const loaded = await postJson<TripBillingDetail>(props.urls.trip_detail, { trip_id: tripId });
            syncDetailForms(loaded);
            setDetailTab(loaded.waits.length > 0 ? 'waits' : 'fees');
            setDetailOpen(true);
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không tải được chi tiết cước.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function openAddRate(tripId: number) {
        setBusy(true);
        setBannerError(null);
        try {
            const loaded = await postJson<TripBillingDetail>(props.urls.trip_detail, { trip_id: tripId });
            syncDetailForms(loaded);
            if (!loaded.freight_context) {
                setBannerError('Chuyến thiếu thông tin tuyến để thêm bảng giá.');
                return;
            }
            setAddRateTripId(tripId);
            setAddRateContext(loaded.freight_context);
            setAddRateOriginZoneId(
                loaded.freight_context.origin_zone_id ? String(loaded.freight_context.origin_zone_id) : '',
            );
            setAddRateDestinationZoneId(
                loaded.freight_context.destination_zone_id ? String(loaded.freight_context.destination_zone_id) : '',
            );
            setAddRateCargoType(loaded.freight_context.cargo_type === 'DGR' ? 'DGR' : 'GCR');
            setAddRateRateType(loaded.freight_context.rate_type ?? '');
            setAddRateUnitPrice('');
            setRouteRatePreview(null);
            setAddRateOpen(true);
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không tải được thông tin bảng giá.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleAddRate(event: FormEvent) {
        event.preventDefault();
        if (!addRateTripId || !addRateContext) return;
        const originZoneId = addRateOriginZoneId ? Number(addRateOriginZoneId) : addRateContext.origin_zone_id;
        const destinationZoneId = addRateDestinationZoneId
            ? Number(addRateDestinationZoneId)
            : addRateContext.destination_zone_id;
        if (!originZoneId || !destinationZoneId) {
            setBannerError('Chuyến chưa đủ vùng đi/vùng đến để thêm bảng giá.');
            return;
        }
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.add_freight_rate, {
                trip_id: addRateTripId,
                customer_id: addRateContext.customer_id,
                origin_zone_id: originZoneId,
                destination_zone_id: destinationZoneId,
                vehicle_type: addRateContext.vehicle_type,
                cargo_type: addRateCargoType,
                rate_type: addRateRateType,
                unit_price: addRateUnitPrice.trim(),
                effective_from: addRateContext.effective_from ?? '',
            });
            syncDetailForms(updated);
            setAddRateOpen(false);
            reloadTable();
            void toast({ title: 'Đã lưu bảng giá và tính lại cước.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể thêm bảng giá cước.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleBulkArea(event: FormEvent) {
        event.preventDefault();
        if (!bulkAreaId) return;
        setBusy(true);
        setBannerError(null);
        try {
            const result = await postJson<BulkUpdateResult>(props.urls.bulk_update_area, {
                area_id: Number(bulkAreaId),
                trip_ids: selectedTripIds,
            });
            setBulkAreaOpen(false);
            setSelectedTripIds([]);
            reloadTable();
            void toast({ title: result.message, status: result.skipped_settled ? 'warning' : 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể đổi khu vực hàng loạt.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleBulkCustomer(event: FormEvent) {
        event.preventDefault();
        if (!bulkCustomerId) return;
        setBusy(true);
        setBannerError(null);
        try {
            const result = await postJson<BulkUpdateResult>(props.urls.bulk_update_customer, {
                customer_id: Number(bulkCustomerId),
                trip_ids: selectedTripIds,
            });
            setBulkCustomerOpen(false);
            setSelectedTripIds([]);
            reloadTable();
            void toast({
                title: result.message,
                status: result.missing_price || result.skipped_settled ? 'warning' : 'success',
            });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể đổi khách hàng hàng loạt.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    function openTimestamps() {
        if (!detail) return;
        setTimestampEdits(
            detail.checkpoints.map((checkpoint) => ({
                checkpoint_id: checkpoint.id,
                label: `${checkpoint.checkpoint_type}${checkpoint.stop_label ? ` · ${checkpoint.stop_label}` : ''}`,
                adjusted_at: checkpoint.adjusted_at ?? '',
                km_reading: checkpoint.km_reading ?? '',
            })),
        );
        setTimestampsOpen(true);
    }

    async function handleSaveTimestamps(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const checkpoints = timestampEdits
                .filter((item) => item.adjusted_at.trim() || item.km_reading.trim())
                .map((item) => ({
                    checkpoint_id: item.checkpoint_id,
                    adjusted_at: item.adjusted_at.trim() || null,
                    km_reading: item.km_reading.trim() || null,
                }));
            const updated = await postJson<TripBillingDetail>(props.urls.save_timestamps, {
                trip_id: detail.row.trip_id,
                checkpoints,
            });
            syncDetailForms(updated);
            setTimestampsOpen(false);
            reloadTable();
            void toast({ title: 'Đã lưu giờ mốc hành trình.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể lưu giờ mốc.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    function openEditCustomer() {
        if (!detail?.customer) return;
        setCustomerForm({
            name: detail.customer.name,
            code: detail.customer.code,
            phone: detail.customer.phone ?? '',
            email: detail.customer.email ?? '',
            address: detail.customer.address ?? '',
            contact_person: detail.customer.contact_person ?? '',
            tax_code: detail.customer.tax_code ?? '',
            fuel_adjustment_percent: detail.customer.fuel_adjustment_percent,
            cancel_trip_percent: detail.customer.cancel_trip_percent,
        });
        setEditCustomerOpen(true);
    }

    async function handleSaveCustomer(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.edit_customer, {
                trip_id: detail.row.trip_id,
                customer_id: detail.customer?.id ?? null,
                code: customerForm.code.trim(),
                name: customerForm.name.trim(),
                phone: customerForm.phone.trim() || null,
                email: customerForm.email.trim() || null,
                address: customerForm.address.trim() || null,
                contact_person: customerForm.contact_person.trim() || null,
                tax_code: customerForm.tax_code.trim() || null,
                fuel_adjustment_percent: customerForm.fuel_adjustment_percent.trim() || null,
                cancel_trip_percent: customerForm.cancel_trip_percent.trim() || null,
            });
            syncDetailForms(updated);
            setEditCustomerOpen(false);
            reloadTable();
            void toast({ title: 'Đã lưu thông tin khách hàng.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể sửa khách hàng.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    function openEditOrder() {
        if (!detail?.order) return;
        setOrderForm({
            cargo_name: detail.order.cargo_name ?? '',
            cargo_type: detail.order.cargo_type === 'DGR' ? 'DGR' : 'GCR',
            total_packages: detail.order.total_packages != null ? String(detail.order.total_packages) : '',
            total_weight: detail.order.total_weight ?? '',
            chargeable_weight: detail.order.chargeable_weight ?? '',
            planned_loading_at: detail.order.planned_loading_at ?? '',
            notes: detail.order.notes ?? '',
        });
        setEditOrderOpen(true);
    }

    async function handleSaveOrder(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.edit_order, {
                trip_id: detail.row.trip_id,
                order_id: detail.order?.id ?? null,
                cargo_name: orderForm.cargo_name.trim() || null,
                cargo_type: orderForm.cargo_type,
                total_packages: orderForm.total_packages.trim() ? Number(orderForm.total_packages) : null,
                total_weight: orderForm.total_weight.trim() || null,
                chargeable_weight: orderForm.chargeable_weight.trim() || null,
                planned_loading_at: orderForm.planned_loading_at.trim() || null,
                notes: orderForm.notes.trim() || null,
            });
            syncDetailForms(updated);
            setEditOrderOpen(false);
            reloadTable();
            void toast({ title: 'Đã lưu thông tin đơn hàng.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể sửa đơn hàng.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleImportPackages(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = '';
        if (!file) return;
        setBusy(true);
        setBannerError(null);
        try {
            const report = await uploadFile<ImportCompletedTripsReport>(
                props.urls.import_packages,
                file,
                'Nhập cân kiện đơn hàng thất bại',
            );
            if (report.errors.length > 0) {
                const details = report.errors
                    .slice(0, 10)
                    .map((error) => `Dòng ${error.row_number}: ${error.message}`)
                    .join('\n');
                setBannerError(details);
            }
            void toast({
                title: `Đã cập nhật cân kiện cho ${report.succeeded} đơn.`,
                status: report.errors.length > 0 ? 'warning' : 'success',
            });
            reloadTable();
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể nhập cân kiện đơn hàng.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handlePreviewCompletedTrips(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = '';
        if (!file) return;
        setBusy(true);
        setBannerError(null);
        try {
            const preview = await uploadFile<CompletedTripPreview>(
                props.urls.preview_completed_trips,
                file,
                'Xem trước chuyến hoàn thành thất bại',
            );
            setPreviewImport({ file, preview });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể xem trước chuyến hoàn thành.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleConfirmImportTrips() {
        if (!previewImport) return;
        setBusy(true);
        setBannerError(null);
        try {
            const report = await uploadFile<ImportCompletedTripsReport>(
                props.urls.import_trips,
                previewImport.file,
                'Nhập chuyến hoàn thành thất bại',
            );
            if (report.errors.length > 0) {
                const details = report.errors
                    .slice(0, 10)
                    .map((error) => `Dòng ${error.row_number}: ${error.message}`)
                    .join('\n');
                setBannerError(details);
            }
            setPreviewImport(null);
            reloadTable();
            void toast({
                title: `Đã nhập ${report.succeeded} chuyến hoàn thành.`,
                status: report.errors.length > 0 ? 'warning' : 'success',
            });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể nhập chuyến hoàn thành.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleSetWaitingMode(waitId: number, mode: string) {
        if (!mode) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.set_waiting_mode, {
                trip_charge_wait_id: waitId,
                waiting_mode: mode,
            });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã cập nhật kiểu chờ và tính lại phí chờ.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể cập nhật kiểu chờ.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleAddManualFee(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.save_manual_fee, {
                trip_id: detail.row.trip_id,
                fee_id: null,
                fee_type_id: Number(manualFeeTypeId),
                stop_id: manualFeeStopId ? Number(manualFeeStopId) : null,
                quantity: manualFeeQuantity.trim() ? manualFeeQuantity.trim() : null,
                unit_price: manualFeeUnitPrice.trim() ? manualFeeUnitPrice.trim() : null,
                amount: manualFeeAmount.trim() || '0',
                note: manualFeeNote.trim() || null,
            });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã thêm phí nhập tay.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể lưu phí nhập tay.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleDeleteManualFee(feeId: number) {
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.delete_manual_fee, {
                trip_id: detail.row.trip_id,
                fee_id: feeId,
            });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã xóa phí nhập tay.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể xóa phí nhập tay.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleSaveNotes(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.save_notes, {
                trip_id: detail.row.trip_id,
                notes: editableNotes.map((n) => ({
                    number: n.number.trim() || null,
                    actual_kg: n.actual_kg.trim() || null,
                    chargeable_kg: n.chargeable_kg.trim() || null,
                })),
            });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã lưu phiếu giao hàng.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể lưu phiếu giao hàng.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleOverrideAmounts(event: FormEvent) {
        event.preventDefault();
        if (!detail) return;
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.override_amounts, {
                trip_id: detail.row.trip_id,
                base_price: overrideBasePrice.trim() || null,
                fuel_adjustment_percent: overrideFuelPercent.trim() || null,
                adjusted_price: overrideAdjustedPrice.trim() || null,
                vat_percent: overrideVatPercent.trim() || null,
                note: overrideNote.trim() || null,
            });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã lưu điều chỉnh cước tay.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể sửa tay giá cước.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleRecalculate(tripId: number) {
        setBusy(true);
        setBannerError(null);
        try {
            const updated = await postJson<TripBillingDetail>(props.urls.recalculate, { trip_id: tripId });
            syncDetailForms(updated);
            reloadTable();
            void toast({ title: 'Đã tính lại cước tạm tính.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể tính lại cước.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleSettleTrips(tripIds: number[]) {
        if (tripIds.length === 0) return;
        setBusy(true);
        setBannerError(null);
        try {
            const result = await postJson<BatchSettleResult>(props.urls.settle_batch, { trip_ids: tripIds });
            reloadTable();
            if (detail && tripIds.includes(detail.row.trip_id)) {
                const refreshed = await postJson<TripBillingDetail>(props.urls.trip_detail, {
                    trip_id: detail.row.trip_id,
                });
                syncDetailForms(refreshed);
            }
            if (result.failures.length > 0) {
                const failureText = result.failures.map(([id, reason]) => `#${id}: ${reason}`).join('; ');
                setBannerError(`Chốt thành công ${result.settled_ids.length} chuyến. Chuyến lỗi: ${failureText}`);
                void toast({ title: `Có ${result.failures.length} chuyến chưa đủ điều kiện chốt.`, status: 'warning' });
            } else {
                void toast({ title: `Đã chốt cước ${result.settled_ids.length} chuyến.`, status: 'success' });
            }
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể chốt cước.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    function openAttachInvoice(row: TripBillingRow) {
        if (!row.active_settlement_id) return;
        setInvoiceSettlementId(row.active_settlement_id);
        setInvoiceSymbol(row.invoice_symbol ?? '');
        setInvoiceNumber(row.invoice_number ?? '');
        setInvoiceDate(row.invoice_date ?? props.filters.date_to ?? '2026-12-25');
    }

    async function handleAttachInvoice(event: FormEvent) {
        event.preventDefault();
        if (!invoiceSettlementId) return;
        setBusy(true);
        setBannerError(null);
        try {
            await postJson(props.urls.attach_invoice, {
                settlement_id: invoiceSettlementId,
                invoice_symbol: invoiceSymbol.trim() || null,
                invoice_number: invoiceNumber.trim(),
                invoice_date: invoiceDate,
            });
            setInvoiceSettlementId(null);
            reloadTable();
            void toast({ title: 'Đã gắn thông tin hóa đơn.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể gắn hóa đơn.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    function openVoidSettlement(row: TripBillingRow) {
        if (!row.active_settlement_id) return;
        setVoidSettlementId(row.active_settlement_id);
        setVoidReason('');
    }

    async function handleVoidSettlement(event: FormEvent) {
        event.preventDefault();
        if (!voidSettlementId) return;
        setBusy(true);
        setBannerError(null);
        try {
            await postJson(props.urls.void_settlement, {
                settlement_id: voidSettlementId,
                reason: voidReason,
            });
            setVoidSettlementId(null);
            reloadTable();
            void toast({ title: 'Đã hủy bản chốt cước.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể hủy bản chốt.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleExportStatement() {
        const targetCustomerId = exportCustomerId
            ? Number(exportCustomerId)
            : props.rows.find((r) => selectedTripIds.includes(r.trip_id))?.customer_id;

        if (!targetCustomerId) {
            setBannerError('Vui lòng chọn khách hàng để xuất bảng kê.');
            return;
        }
        if (selectedTripIds.length === 0) {
            setBannerError('Vui lòng chọn ít nhất một chuyến để xuất bảng kê.');
            return;
        }

        setBusy(true);
        setBannerError(null);
        try {
            await downloadXlsxFromPost(
                props.urls.export_statement,
                {
                    customer_id: targetCustomerId,
                    template: exportTemplate,
                    trip_ids: selectedTripIds,
                },
                `bang-ke-${exportTemplate.toLowerCase()}.xlsx`,
                'Xuất bảng kê thất bại',
            );
            void toast({ title: 'Đã tải xuống file bảng kê .xlsx.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể xuất bảng kê.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    async function handleExportTrips() {
        if (selectedTripIds.length === 0) {
            setBannerError('Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.');
            return;
        }

        setBusy(true);
        setBannerError(null);
        try {
            await downloadXlsxFromPost(
                props.urls.export_trips,
                { trip_ids: selectedTripIds },
                'tong-hop-chuyen.xlsx',
                'Xuất tổng hợp chuyến thất bại',
            );
            void toast({ title: 'Đã tải xuống file tổng hợp chuyến .xlsx.', status: 'success' });
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể xuất tổng hợp chuyến.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    const detailLocked = detail ? detail.row.is_settled || !props.permissions.can_edit : true;
    const allSelected = props.rows.length > 0 && selectedTripIds.length === props.rows.length;

    return (
        <div className="space-y-5">
            {bannerError && (
                <Alert variant="destructive">
                    <AlertTitle>Thông báo nghiệp vụ</AlertTitle>
                    <AlertDescription>{bannerError}</AlertDescription>
                </Alert>
            )}

            <Card>
                <CardContent className="space-y-3 p-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <div className="flex flex-wrap items-center gap-1.5">
                            {[
                                { key: 'today', label: 'Hôm nay' },
                                { key: 'yesterday', label: 'Hôm qua' },
                                { key: 'last7days', label: '7 ngày qua' },
                                { key: 'this_month', label: 'Tháng này' },
                                { key: 'last_month', label: 'Tháng trước' },
                                { key: 'custom', label: 'Chọn ngày' },
                            ].map((item) => (
                                <button
                                    key={item.key}
                                    type="button"
                                    onClick={() => selectPreset(item.key)}
                                    className={`rounded-full px-3 py-1 text-xs font-medium transition ${
                                        preset === item.key
                                            ? 'bg-primary text-primary-foreground shadow-xs'
                                            : 'border border-border bg-background text-muted-foreground hover:text-foreground'
                                    }`}
                                >
                                    {item.label}
                                </button>
                            ))}
                        </div>
                        <div className="flex flex-wrap items-center gap-3 text-xs text-muted-foreground">
                            <span>
                                <b className="font-semibold text-foreground">
                                    {props.summary.total_trips.toLocaleString('vi-VN')}
                                </b>{' '}
                                chuyến
                            </span>
                            <span>
                                <b className="font-semibold text-foreground">{formatKm(props.summary.total_km)}</b>
                            </span>
                            <span>
                                Chưa chốt:{' '}
                                <b className="font-semibold text-foreground">{props.summary.unsettled_count}</b>
                            </span>
                            <span>
                                Tổng cước:{' '}
                                <b className="font-semibold text-sky-700">{formatVnd(props.summary.total_amount)}</b>
                            </span>
                        </div>
                    </div>

                    <div className="flex flex-wrap items-center gap-2 border-t pt-3">
                        {[
                            { key: 'HHHK', label: 'HHHK (Hàng không)', count: props.tab_counts.HHHK ?? 0 },
                            { key: 'external', label: 'Hàng ngoài', count: props.tab_counts.external ?? 0 },
                            { key: 'empty', label: 'Xe không hàng', count: props.tab_counts.empty ?? 0 },
                        ].map((tab) => (
                            <button
                                key={tab.key}
                                type="button"
                                onClick={() => selectOrderType(tab.key)}
                                className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
                                    orderType === tab.key
                                        ? 'bg-slate-800 text-white shadow-xs'
                                        : 'bg-muted/60 text-muted-foreground hover:text-foreground'
                                }`}
                            >
                                <span>{tab.label}</span>
                                <span
                                    className={`rounded-full px-1.5 py-0.5 text-[10px] leading-none ${
                                        orderType === tab.key ? 'bg-white/20' : 'bg-background'
                                    }`}
                                >
                                    {tab.count.toLocaleString('vi-VN')}
                                </span>
                            </button>
                        ))}
                    </div>

                    {props.area_counts.length > 0 && (
                        <div className="flex flex-wrap items-center gap-2 text-xs">
                            <span className="text-muted-foreground">Khu vực:</span>
                            {props.area_counts.map((area) => {
                                const active = areaId === String(area.id);
                                return (
                                    <button
                                        key={area.id}
                                        type="button"
                                        title={active ? 'Bỏ lọc khu vực' : `Chỉ hiện chuyến khu vực ${area.label}`}
                                        onClick={() => selectArea(active ? '' : String(area.id))}
                                        className={`inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-xs font-medium transition ${
                                            active
                                                ? 'bg-sky-100 text-sky-800 ring-1 ring-sky-500'
                                                : 'bg-muted/60 text-muted-foreground hover:text-foreground'
                                        }`}
                                    >
                                        <span>{area.label}</span>
                                        <span className="rounded-full bg-background px-1.5 py-0.5 text-[10px] leading-none text-muted-foreground">
                                            {area.count}
                                        </span>
                                    </button>
                                );
                            })}
                        </div>
                    )}

                    <form onSubmit={applyFilters} className="grid gap-2 border-t pt-3 md:grid-cols-3 lg:grid-cols-6">
                        {preset === 'custom' && (
                            <>
                                <div>
                                    <Label htmlFor="filter-date-from">Từ ngày</Label>
                                    <Input
                                        id="filter-date-from"
                                        type="date"
                                        value={dateFrom}
                                        onChange={(e) => setDateFrom(e.target.value)}
                                    />
                                </div>
                                <div>
                                    <Label htmlFor="filter-date-to">Đến ngày</Label>
                                    <Input
                                        id="filter-date-to"
                                        type="date"
                                        value={dateTo}
                                        onChange={(e) => setDateTo(e.target.value)}
                                    />
                                </div>
                            </>
                        )}

                        <div>
                            <Label htmlFor="filter-customer">Khách hàng</Label>
                            <select
                                id="filter-customer"
                                className={SELECT_CLASS}
                                value={customerId}
                                onChange={(e) => setCustomerId(e.target.value)}
                            >
                                <option value="">Tất cả khách hàng</option>
                                {props.options.customers.map((c) => (
                                    <option key={c.id} value={String(c.id)}>
                                        {c.code?.trim() || c.name}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div>
                            <Label htmlFor="filter-area">Khu vực</Label>
                            <select
                                id="filter-area"
                                className={SELECT_CLASS}
                                value={areaId}
                                onChange={(e) => setAreaId(e.target.value)}
                            >
                                <option value="">Tất cả khu vực</option>
                                {props.options.areas.map((a) => (
                                    <option key={a.id} value={String(a.id)}>
                                        {a.name}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div>
                            <Label htmlFor="filter-settlement-status">Trạng thái chốt</Label>
                            <select
                                id="filter-settlement-status"
                                className={SELECT_CLASS}
                                value={settlementStatus}
                                onChange={(e) => setSettlementStatus(e.target.value)}
                            >
                                <option value="all">Tất cả</option>
                                <option value="unsettled">Chưa chốt</option>
                                <option value="settled">Đã chốt</option>
                                <option value="voided">Đã hủy chốt</option>
                            </select>
                        </div>

                        <div>
                            <Label htmlFor="filter-search">Tìm kiếm</Label>
                            <Input
                                id="filter-search"
                                placeholder="Mã đơn, biển số, khách hàng..."
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                            />
                        </div>

                        <div className="flex items-end">
                            <Button type="submit" disabled={busy}>
                                Lọc
                            </Button>
                        </div>
                    </form>

                    <div className="flex flex-wrap items-end gap-3 border-t pt-4">
                        {props.permissions.can_settle && (
                            <Button
                                type="button"
                                disabled={busy || selectedTripIds.length === 0}
                                onClick={() => void handleSettleTrips(selectedTripIds)}
                            >
                                Chốt cước đã chọn ({selectedTripIds.length})
                            </Button>
                        )}
                        {props.permissions.can_edit_orders && (
                            <>
                                <Button
                                    type="button"
                                    variant="outline"
                                    disabled={busy || selectedTripIds.length === 0}
                                    onClick={() => setBulkAreaOpen(true)}
                                >
                                    Đổi khu vực hàng loạt ({selectedTripIds.length})
                                </Button>
                                <Button
                                    type="button"
                                    variant="outline"
                                    disabled={busy || selectedTripIds.length === 0}
                                    onClick={() => setBulkCustomerOpen(true)}
                                >
                                    Đổi khách hàng hàng loạt ({selectedTripIds.length})
                                </Button>
                            </>
                        )}

                        <div className="w-56">
                            <Label htmlFor="export-customer">Khách hàng xuất bảng kê</Label>
                            <select
                                id="export-customer"
                                className={SELECT_CLASS}
                                value={exportCustomerId}
                                onChange={(e) => setExportCustomerId(e.target.value)}
                            >
                                <option value="">Chọn khách hàng</option>
                                {props.options.customers.map((c) => (
                                    <option key={c.id} value={String(c.id)}>
                                        {c.code?.trim() || c.name}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div className="w-48">
                            <Label htmlFor="export-template">Mẫu bảng kê</Label>
                            <select
                                id="export-template"
                                className={SELECT_CLASS}
                                value={exportTemplate}
                                onChange={(e) => setExportTemplate(e.target.value)}
                            >
                                {props.options.templates.map((t) => (
                                    <option key={t.key} value={t.key}>
                                        {t.label}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <Button
                            type="button"
                            variant="outline"
                            disabled={busy || selectedTripIds.length === 0}
                            onClick={() => void handleExportStatement()}
                        >
                            Xuất bảng kê (.xlsx)
                        </Button>

                        <Button
                            type="button"
                            variant="outline"
                            disabled={busy || selectedTripIds.length === 0}
                            onClick={() => void handleExportTrips()}
                        >
                            Xuất tổng hợp chuyến (.xlsx)
                        </Button>
                        {props.permissions.can_edit && (
                            <>
                                <input
                                    ref={packageInputRef}
                                    type="file"
                                    accept=".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                                    className="hidden"
                                    aria-label="Tệp Excel cân kiện"
                                    onChange={(event) => void handleImportPackages(event)}
                                />
                                <Button
                                    type="button"
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() => packageInputRef.current?.click()}
                                >
                                    Import cân kiện
                                </Button>
                                <input
                                    ref={previewInputRef}
                                    type="file"
                                    accept=".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                                    className="hidden"
                                    aria-label="Tệp Excel chuyến hoàn thành"
                                    onChange={(event) => void handlePreviewCompletedTrips(event)}
                                />
                                <Button
                                    type="button"
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() => previewInputRef.current?.click()}
                                >
                                    Nhập chuyến hoàn thành
                                </Button>
                            </>
                        )}
                    </div>
                </CardContent>
            </Card>

            <Card>
                <CardContent className="p-0">
                    <div className="overflow-x-auto">
                        <table className="w-full min-w-[1400px] border-collapse text-xs">
                            <thead>
                                <tr className="bg-slate-800 text-[10px] font-bold uppercase tracking-wide text-white">
                                    <th colSpan={8} className="border-r border-white/20 px-2 py-1.5 text-center">
                                        1. THÔNG TIN CHUYẾN &amp; HÀNH TRÌNH
                                    </th>
                                    <th colSpan={4} className="border-r border-white/20 px-2 py-1.5 text-center">
                                        2. 4 MỐC THỜI GIAN THỰC TẾ
                                    </th>
                                    <th colSpan={9} className="px-2 py-1.5 text-center">
                                        3. CƯỚC &amp; CHỐT BẢNG KÊ
                                    </th>
                                </tr>
                                <tr className="whitespace-nowrap border-b bg-muted/50 text-left text-[11px] font-semibold uppercase tracking-wide">
                                    <th
                                        className="cursor-pointer select-none px-2 py-1.5"
                                        onClick={() => toggleSelectAll(!allSelected)}
                                    >
                                        <span className="inline-flex items-center gap-1.5">
                                            <input
                                                type="checkbox"
                                                aria-label="Chọn tất cả chuyến"
                                                checked={allSelected}
                                                onClick={(e) => e.stopPropagation()}
                                                onChange={(e) => toggleSelectAll(e.target.checked)}
                                            />
                                            <span>STT</span>
                                        </span>
                                    </th>
                                    <th className="px-2 py-1.5">Mã đơn / Chuyến</th>
                                    <th className="px-2 py-1.5">BSX</th>
                                    <th className="px-2 py-1.5">Ngày</th>
                                    <th className="px-2 py-1.5">Hành trình</th>
                                    <th className="px-2 py-1.5 text-center">Loại hàng</th>
                                    <th className="px-2 py-1.5 text-center">Khu vực</th>
                                    <th className="px-2 py-1.5">Khách hàng</th>
                                    <th className="px-2 py-1.5 text-center">TG đóng hàng (A)</th>
                                    <th className="px-2 py-1.5 text-center">TG xe chạy (B)</th>
                                    <th className="px-2 py-1.5 text-center">TG đến (C)</th>
                                    <th className="px-2 py-1.5 text-center">TG hạ hàng (D)</th>
                                    <th className="px-2 py-1.5 text-right">Cước gốc</th>
                                    <th className="px-2 py-1.5 text-right">Sau NL</th>
                                    <th className="px-2 py-1.5 text-right">Phí chờ</th>
                                    <th className="px-2 py-1.5 text-right">Phí khác</th>
                                    <th className="px-2 py-1.5 text-right">VAT</th>
                                    <th className="px-2 py-1.5 text-right">Tổng cộng</th>
                                    <th className="px-2 py-1.5">Trạng thái chốt</th>
                                    <th className="px-2 py-1.5">Hóa đơn</th>
                                    <th className="px-2 py-1.5 text-right">Thao tác</th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={21} className="px-4 py-8 text-center text-muted-foreground">
                                            Không có chuyến nào khớp bộ lọc hiện tại.
                                        </td>
                                    </tr>
                                ) : (
                                    props.rows.map((row, index) => (
                                        <tr key={row.trip_id} className="border-b hover:bg-muted/20">
                                            <td
                                                className="cursor-pointer select-none px-2 py-1.5 whitespace-nowrap"
                                                onClick={() =>
                                                    toggleRow(row.trip_id, !selectedTripIds.includes(row.trip_id))
                                                }
                                            >
                                                <span className="flex items-center gap-1.5">
                                                    <input
                                                        type="checkbox"
                                                        aria-label={`Chọn chuyến ${row.order_code ?? row.trip_code}`}
                                                        checked={selectedTripIds.includes(row.trip_id)}
                                                        onClick={(e) => e.stopPropagation()}
                                                        onChange={(e) => toggleRow(row.trip_id, e.target.checked)}
                                                    />
                                                    <span className="font-mono text-muted-foreground">
                                                        {props.pagination.from + index}
                                                    </span>
                                                </span>
                                            </td>
                                            <td className="px-2 py-1.5 font-medium whitespace-nowrap">
                                                <div>{row.order_code ?? row.trip_code}</div>
                                                {row.order_code && (
                                                    <div className="text-[10px] text-muted-foreground">
                                                        {row.trip_code}
                                                    </div>
                                                )}
                                            </td>
                                            <td className="px-2 py-1.5 font-mono whitespace-nowrap">
                                                {row.plate_number ?? '—'}
                                            </td>
                                            <td className="px-2 py-1.5 whitespace-nowrap">{row.run_date ?? '—'}</td>
                                            <td className="max-w-48 truncate px-2 py-1.5" title={row.journey ?? ''}>
                                                {row.journey ?? '—'}
                                            </td>
                                            <td className="px-2 py-1.5 text-center">
                                                {row.cargo_type === 'DGR' ? (
                                                    <StatusBadge color="danger">DGR</StatusBadge>
                                                ) : row.cargo_type === 'GCR' ? (
                                                    <StatusBadge color="success">GCR</StatusBadge>
                                                ) : (
                                                    '—'
                                                )}
                                            </td>
                                            <td className="px-2 py-1.5 text-center">
                                                {row.area_name ? (
                                                    <StatusBadge color="info">{row.area_name}</StatusBadge>
                                                ) : (
                                                    '—'
                                                )}
                                            </td>
                                            <td
                                                className="max-w-36 truncate px-2 py-1.5 font-medium"
                                                title={row.customer_name}
                                            >
                                                {row.customer_code || row.customer_name || '—'}
                                            </td>
                                            <td
                                                className="px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap"
                                                title={row.time_a ?? ''}
                                            >
                                                {shortDateTime(row.time_a)}
                                            </td>
                                            <td
                                                className="px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap"
                                                title={row.time_b ?? ''}
                                            >
                                                {shortDateTime(row.time_b)}
                                            </td>
                                            <td
                                                className="px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap"
                                                title={row.time_c ?? ''}
                                            >
                                                {shortDateTime(row.time_c)}
                                            </td>
                                            <td
                                                className="px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap"
                                                title={row.time_d ?? ''}
                                            >
                                                {shortDateTime(row.time_d)}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono whitespace-nowrap">
                                                {row.base_price ? formatVnd(row.base_price) : '—'}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono whitespace-nowrap">
                                                {row.adjusted_price ? formatVnd(row.adjusted_price) : '—'}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono whitespace-nowrap">
                                                <div>{formatVnd(row.waiting_fee)}</div>
                                                {row.missing_waiting_mode_count > 0 && !row.is_settled && (
                                                    <span className="text-[10px] text-amber-600">Thiếu kiểu chờ</span>
                                                )}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono whitespace-nowrap">
                                                {formatVnd(row.other_fees_total)}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono whitespace-nowrap">
                                                {formatVnd(row.vat_amount)}
                                            </td>
                                            <td className="px-2 py-1.5 text-right font-mono font-bold whitespace-nowrap">
                                                {formatVnd(row.total)}
                                            </td>
                                            <td className="px-2 py-1.5 whitespace-nowrap">
                                                {settlementStatusBadge(row.settlement_status)}
                                            </td>
                                            <td className="px-2 py-1.5 text-[11px] whitespace-nowrap">
                                                {row.invoice_number
                                                    ? `${row.invoice_symbol ? `${row.invoice_symbol}/` : ''}${row.invoice_number}`
                                                    : '—'}
                                            </td>
                                            <td className="px-2 py-1.5 text-right whitespace-nowrap">
                                                <div className="flex justify-end gap-1">
                                                    <Button
                                                        type="button"
                                                        size="sm"
                                                        variant="outline"
                                                        onClick={() => void openDetail(row.trip_id)}
                                                    >
                                                        Chi tiết
                                                    </Button>
                                                    {!row.is_settled &&
                                                        props.permissions.can_edit &&
                                                        row.missing_freight_rate && (
                                                            <Button
                                                                type="button"
                                                                size="sm"
                                                                variant="outline"
                                                                disabled={busy}
                                                                onClick={() => void openAddRate(row.trip_id)}
                                                            >
                                                                Thêm bảng giá
                                                            </Button>
                                                        )}
                                                    {!row.is_settled && props.permissions.can_settle && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            disabled={busy}
                                                            onClick={() => void handleSettleTrips([row.trip_id])}
                                                        >
                                                            Chốt cước
                                                        </Button>
                                                    )}
                                                    {row.is_settled && props.permissions.can_attach_invoice && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            variant="outline"
                                                            onClick={() => openAttachInvoice(row)}
                                                        >
                                                            Hóa đơn
                                                        </Button>
                                                    )}
                                                    {row.is_settled && props.permissions.can_void && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            variant="destructive"
                                                            onClick={() => openVoidSettlement(row)}
                                                        >
                                                            Hủy chốt
                                                        </Button>
                                                    )}
                                                </div>
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>

                    {props.pagination.total > 0 && (
                        <div className="flex flex-wrap items-center justify-between gap-2 border-t px-3 py-2 text-xs text-muted-foreground">
                            <span>
                                Hiển thị {props.pagination.from}–{props.pagination.to} /{' '}
                                <b className="font-semibold text-foreground">
                                    {props.pagination.total.toLocaleString('vi-VN')}
                                </b>{' '}
                                chuyến
                            </span>
                            <div className="flex flex-wrap items-center gap-1.5">
                                <select
                                    aria-label="Số dòng mỗi trang"
                                    className="h-8 rounded-md border border-input bg-background px-2 text-xs"
                                    value={props.pagination.per_page}
                                    onChange={(e) => changePerPage(Number(e.target.value))}
                                >
                                    {[25, 50, 100, 200].map((option) => (
                                        <option key={option} value={option}>
                                            {option} / trang
                                        </option>
                                    ))}
                                </select>
                                <button
                                    type="button"
                                    className="rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40"
                                    disabled={props.pagination.current_page <= 1}
                                    onClick={() => goToPage(props.pagination.current_page - 1)}
                                >
                                    Trước
                                </button>
                                {paginationPages(props.pagination.current_page, props.pagination.last_page).map(
                                    (page, index) =>
                                        page === null ? (
                                            <span key={`gap-${index}`} className="px-1">
                                                …
                                            </span>
                                        ) : (
                                            <button
                                                key={page}
                                                type="button"
                                                className={`min-w-7 rounded-md px-2 py-1 font-mono text-xs transition ${
                                                    page === props.pagination.current_page
                                                        ? 'bg-primary font-semibold text-primary-foreground'
                                                        : 'border border-border bg-background hover:bg-accent'
                                                }`}
                                                onClick={() => goToPage(page)}
                                            >
                                                {page}
                                            </button>
                                        ),
                                )}
                                <button
                                    type="button"
                                    className="rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40"
                                    disabled={props.pagination.current_page >= props.pagination.last_page}
                                    onClick={() => goToPage(props.pagination.current_page + 1)}
                                >
                                    Sau
                                </button>
                            </div>
                        </div>
                    )}
                </CardContent>
            </Card>

            <Dialog open={detailOpen} onOpenChange={setDetailOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-5xl">
                    {detail && (
                        <>
                            <DialogHeader>
                                <DialogTitle className="flex items-center gap-3">
                                    <span>Chi tiết cước chuyến {detail.row.order_code ?? detail.row.trip_code}</span>
                                    {settlementStatusBadge(detail.row.settlement_status)}
                                </DialogTitle>
                                <DialogDescription>
                                    {detail.row.customer_code || detail.row.customer_name} • Biển số{' '}
                                    {detail.row.plate_number ?? '-'} • Tổng: {formatVnd(detail.row.total)}
                                </DialogDescription>
                            </DialogHeader>

                            <div className="flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm">
                                <div>
                                    <span>Cước điều chỉnh: {formatVnd(detail.charge?.adjusted_price)}</span>
                                    <span className="mx-2">•</span>
                                    <span>Phí chờ: {formatVnd(detail.charge?.waiting_fee)}</span>
                                    <span className="mx-2">•</span>
                                    <span>Phí khác: {formatVnd(detail.charge?.other_fees_total)}</span>
                                    <span className="mx-2">•</span>
                                    <span className="font-semibold">Tổng cộng: {formatVnd(detail.charge?.total)}</span>
                                </div>
                                <div className="flex flex-wrap items-center justify-end gap-2">
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        disabled={busy || detailLocked}
                                        onClick={openTimestamps}
                                    >
                                        Sửa giờ mốc
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        disabled={busy || detailLocked || !detail.customer}
                                        onClick={openEditCustomer}
                                    >
                                        Sửa khách hàng
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        disabled={busy || detailLocked || !detail.order}
                                        onClick={openEditOrder}
                                    >
                                        Sửa đơn hàng
                                    </Button>
                                    {detail.row.missing_freight_rate && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="outline"
                                            disabled={busy || detailLocked}
                                            onClick={() => void openAddRate(detail.row.trip_id)}
                                        >
                                            Thêm bảng giá
                                        </Button>
                                    )}
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        disabled={busy || detailLocked}
                                        onClick={() => void handleRecalculate(detail.row.trip_id)}
                                    >
                                        Tính lại cước
                                    </Button>
                                </div>
                            </div>

                            <Tabs value={detailTab} onValueChange={(value) => value && setDetailTab(value)}>
                                <TabsList>
                                    <TabsTrigger value="waits">Giờ chờ ({detail.waits.length})</TabsTrigger>
                                    <TabsTrigger value="fees">Phí khác ({detail.fees.length})</TabsTrigger>
                                    <TabsTrigger value="notes">Phiếu giao ({detail.notes.length})</TabsTrigger>
                                    <TabsTrigger value="override">Sửa tay giá</TabsTrigger>
                                    <TabsTrigger value="settlements">
                                        Lịch sử chốt ({detail.settlements.length})
                                    </TabsTrigger>
                                </TabsList>

                                <TabsContent value="waits" className="space-y-3 pt-3">
                                    {detail.waits.length === 0 ? (
                                        <p className="text-sm text-muted-foreground">Chưa có dữ liệu giờ chờ.</p>
                                    ) : (
                                        detail.waits.map((wait) => (
                                            <div
                                                key={wait.id}
                                                className="flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-sm"
                                            >
                                                <div>
                                                    <div className="font-medium">{wait.stop_label}</div>
                                                    <div className="text-xs text-muted-foreground">
                                                        Tại điểm: {wait.service_minutes}p • Xếp hàng:{' '}
                                                        {wait.queue_minutes}p • Miễn: {wait.free_minutes}p • Tính phí:{' '}
                                                        {wait.billable_minutes}p • Đơn giá:{' '}
                                                        {wait.unit_price ? formatVnd(wait.unit_price) : '-'}
                                                    </div>
                                                </div>
                                                <div className="w-48">
                                                    <Label htmlFor={`wait-mode-${wait.id}`}>
                                                        Kiểu chờ {wait.stop_label}
                                                    </Label>
                                                    <select
                                                        id={`wait-mode-${wait.id}`}
                                                        className={SELECT_CLASS}
                                                        disabled={busy || detailLocked}
                                                        value={wait.waiting_mode ?? ''}
                                                        onChange={(e) =>
                                                            void handleSetWaitingMode(wait.id, e.target.value)
                                                        }
                                                    >
                                                        <option value="">-- Chọn kiểu chờ --</option>
                                                        <option value="normal">Thông thường</option>
                                                        <option value="engine_on">Nổ máy</option>
                                                        <option value="engine_off">Không nổ máy</option>
                                                    </select>
                                                </div>
                                            </div>
                                        ))
                                    )}
                                </TabsContent>

                                <TabsContent value="fees" className="space-y-4 pt-3">
                                    <div className="space-y-2">
                                        {detail.fees.map((fee) => (
                                            <div
                                                key={fee.id}
                                                className="flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm"
                                            >
                                                <div>
                                                    <span className="font-medium">{fee.fee_type_name}</span>{' '}
                                                    <StatusBadge color={fee.is_auto ? 'info' : 'gray'}>
                                                        {fee.is_auto ? 'Tự động' : 'Nhập tay'}
                                                    </StatusBadge>
                                                    {fee.stop_label && (
                                                        <span className="ml-2 text-xs text-muted-foreground">
                                                            ({fee.stop_label})
                                                        </span>
                                                    )}
                                                    {fee.note && (
                                                        <div className="text-xs text-muted-foreground">{fee.note}</div>
                                                    )}
                                                </div>
                                                <div className="flex items-center gap-2">
                                                    <span className="font-medium">{formatVnd(fee.amount)}</span>
                                                    {!fee.is_auto && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            variant="destructive"
                                                            disabled={busy || detailLocked}
                                                            onClick={() => void handleDeleteManualFee(fee.id)}
                                                        >
                                                            Xóa phí
                                                        </Button>
                                                    )}
                                                </div>
                                            </div>
                                        ))}
                                    </div>

                                    <form
                                        onSubmit={handleAddManualFee}
                                        className="grid gap-3 rounded-md border p-3 sm:grid-cols-2"
                                    >
                                        <div>
                                            <Label htmlFor="manual-fee-type">Loại phí</Label>
                                            <select
                                                id="manual-fee-type"
                                                className={SELECT_CLASS}
                                                disabled={busy || detailLocked}
                                                value={manualFeeTypeId}
                                                onChange={(e) => setManualFeeTypeId(e.target.value)}
                                            >
                                                {props.options.fee_types.map((ft) => (
                                                    <option key={ft.id} value={String(ft.id)}>
                                                        {ft.name}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                        <div>
                                            <Label htmlFor="manual-fee-stop">Điểm dừng</Label>
                                            <select
                                                id="manual-fee-stop"
                                                className={SELECT_CLASS}
                                                disabled={busy || detailLocked}
                                                value={manualFeeStopId}
                                                onChange={(e) => setManualFeeStopId(e.target.value)}
                                            >
                                                <option value="">Toàn chuyến</option>
                                                {detail.stops.map((s) => (
                                                    <option key={s.id} value={String(s.id)}>
                                                        {s.label}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                        <div>
                                            <Label htmlFor="manual-fee-qty">Số lượng</Label>
                                            <Input
                                                id="manual-fee-qty"
                                                type="number"
                                                step="0.01"
                                                disabled={busy || detailLocked}
                                                value={manualFeeQuantity}
                                                onChange={(e) => setManualFeeQuantity(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="manual-fee-unit-price">Đơn giá</Label>
                                            <Input
                                                id="manual-fee-unit-price"
                                                type="number"
                                                step="1"
                                                disabled={busy || detailLocked}
                                                value={manualFeeUnitPrice}
                                                onChange={(e) => setManualFeeUnitPrice(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="manual-fee-amount">Thành tiền phí tay</Label>
                                            <Input
                                                id="manual-fee-amount"
                                                type="number"
                                                step="1"
                                                required
                                                disabled={busy || detailLocked}
                                                value={manualFeeAmount}
                                                onChange={(e) => setManualFeeAmount(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="manual-fee-note">Ghi chú phí</Label>
                                            <Input
                                                id="manual-fee-note"
                                                disabled={busy || detailLocked}
                                                value={manualFeeNote}
                                                onChange={(e) => setManualFeeNote(e.target.value)}
                                            />
                                        </div>
                                        <div className="sm:col-span-2">
                                            <Button type="submit" disabled={busy || detailLocked || !manualFeeTypeId}>
                                                Thêm phí tay
                                            </Button>
                                        </div>
                                    </form>
                                </TabsContent>

                                <TabsContent value="notes" className="space-y-3 pt-3">
                                    <form onSubmit={handleSaveNotes} className="space-y-3">
                                        {editableNotes.map((note, idx) => (
                                            <div
                                                key={idx}
                                                className="grid gap-2 rounded-md border p-2.5 sm:grid-cols-4"
                                            >
                                                <div>
                                                    <Label htmlFor={`note-num-${idx}`}>Số phiếu #{idx + 1}</Label>
                                                    <Input
                                                        id={`note-num-${idx}`}
                                                        disabled={busy || detailLocked}
                                                        value={note.number}
                                                        onChange={(e) =>
                                                            setEditableNotes((prev) =>
                                                                prev.map((row, i) =>
                                                                    i === idx
                                                                        ? { ...row, number: e.target.value }
                                                                        : row,
                                                                ),
                                                            )
                                                        }
                                                    />
                                                </div>
                                                <div>
                                                    <Label htmlFor={`note-actual-${idx}`}>Kg thực tế</Label>
                                                    <Input
                                                        id={`note-actual-${idx}`}
                                                        type="number"
                                                        step="0.01"
                                                        disabled={busy || detailLocked}
                                                        value={note.actual_kg}
                                                        onChange={(e) =>
                                                            setEditableNotes((prev) =>
                                                                prev.map((row, i) =>
                                                                    i === idx
                                                                        ? { ...row, actual_kg: e.target.value }
                                                                        : row,
                                                                ),
                                                            )
                                                        }
                                                    />
                                                </div>
                                                <div>
                                                    <Label htmlFor={`note-charge-${idx}`}>Kg tính cước</Label>
                                                    <Input
                                                        id={`note-charge-${idx}`}
                                                        type="number"
                                                        step="0.01"
                                                        disabled={busy || detailLocked}
                                                        value={note.chargeable_kg}
                                                        onChange={(e) =>
                                                            setEditableNotes((prev) =>
                                                                prev.map((row, i) =>
                                                                    i === idx
                                                                        ? { ...row, chargeable_kg: e.target.value }
                                                                        : row,
                                                                ),
                                                            )
                                                        }
                                                    />
                                                </div>
                                                <div className="flex items-end">
                                                    <Button
                                                        type="button"
                                                        variant="destructive"
                                                        size="sm"
                                                        disabled={busy || detailLocked}
                                                        onClick={() =>
                                                            setEditableNotes((prev) => prev.filter((_, i) => i !== idx))
                                                        }
                                                    >
                                                        Bỏ dòng
                                                    </Button>
                                                </div>
                                            </div>
                                        ))}
                                        <div className="flex gap-2">
                                            <Button
                                                type="button"
                                                variant="outline"
                                                disabled={busy || detailLocked}
                                                onClick={() =>
                                                    setEditableNotes((prev) => [
                                                        ...prev,
                                                        { number: '', actual_kg: '', chargeable_kg: '' },
                                                    ])
                                                }
                                            >
                                                Thêm dòng phiếu
                                            </Button>
                                            <Button type="submit" disabled={busy || detailLocked}>
                                                Lưu phiếu giao
                                            </Button>
                                        </div>
                                    </form>
                                </TabsContent>

                                <TabsContent value="override" className="pt-3">
                                    <form onSubmit={handleOverrideAmounts} className="grid gap-3 sm:grid-cols-2">
                                        <div>
                                            <Label htmlFor="override-base">Giá gốc</Label>
                                            <Input
                                                id="override-base"
                                                type="number"
                                                disabled={busy || detailLocked}
                                                value={overrideBasePrice}
                                                onChange={(e) => setOverrideBasePrice(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="override-fuel">Phụ phí nhiên liệu (%)</Label>
                                            <Input
                                                id="override-fuel"
                                                type="number"
                                                step="0.01"
                                                disabled={busy || detailLocked}
                                                value={overrideFuelPercent}
                                                onChange={(e) => setOverrideFuelPercent(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="override-adjusted">Giá sau điều chỉnh</Label>
                                            <Input
                                                id="override-adjusted"
                                                type="number"
                                                disabled={busy || detailLocked}
                                                value={overrideAdjustedPrice}
                                                onChange={(e) => setOverrideAdjustedPrice(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <Label htmlFor="override-vat">VAT (%)</Label>
                                            <Input
                                                id="override-vat"
                                                type="number"
                                                step="0.01"
                                                disabled={busy || detailLocked}
                                                value={overrideVatPercent}
                                                onChange={(e) => setOverrideVatPercent(e.target.value)}
                                            />
                                        </div>
                                        <div className="sm:col-span-2">
                                            <Label htmlFor="override-note">Ghi chú cước</Label>
                                            <Input
                                                id="override-note"
                                                disabled={busy || detailLocked}
                                                value={overrideNote}
                                                onChange={(e) => setOverrideNote(e.target.value)}
                                            />
                                        </div>
                                        <div className="sm:col-span-2">
                                            <Button type="submit" disabled={busy || detailLocked}>
                                                Lưu điều chỉnh tay
                                            </Button>
                                        </div>
                                    </form>
                                </TabsContent>

                                <TabsContent value="settlements" className="space-y-3 pt-3">
                                    {detail.settlements.length === 0 ? (
                                        <p className="text-sm text-muted-foreground">Chưa có bản chốt nào.</p>
                                    ) : (
                                        detail.settlements.map((s) => (
                                            <div key={s.id} className="space-y-2 rounded-md border p-3 text-sm">
                                                <div className="flex flex-wrap items-center justify-between gap-2">
                                                    <div className="font-medium">
                                                        Bản chốt #{s.id} • {formatVnd(s.total)}
                                                    </div>
                                                    <StatusBadge color={s.voided_at ? 'warning' : 'success'}>
                                                        {s.voided_at ? 'Đã hủy' : 'Hiệu lực'}
                                                    </StatusBadge>
                                                </div>
                                                <div className="text-xs text-muted-foreground">
                                                    Chốt lúc: {s.settled_at}
                                                    {s.settled_by_name ? ` bởi ${s.settled_by_name}` : ''}
                                                    {s.invoice_number
                                                        ? ` • Hóa đơn: ${s.invoice_symbol ?? ''}/${s.invoice_number} (${s.invoice_date ?? ''})`
                                                        : ''}
                                                    {s.void_reason ? ` • Lý do hủy: ${s.void_reason}` : ''}
                                                </div>
                                                <ul className="list-disc pl-5 text-xs">
                                                    {s.items.map((item) => (
                                                        <li key={item.id}>
                                                            {item.description}
                                                            {item.waiting_mode
                                                                ? ` (${waitingModeLabel(item.waiting_mode)})`
                                                                : ''}
                                                            : {formatVnd(item.amount)}
                                                        </li>
                                                    ))}
                                                </ul>
                                            </div>
                                        ))
                                    )}
                                </TabsContent>
                            </Tabs>

                            <DialogFooter>
                                {!detail.row.is_settled && props.permissions.can_settle && (
                                    <Button
                                        type="button"
                                        disabled={busy}
                                        onClick={() => void handleSettleTrips([detail.row.trip_id])}
                                    >
                                        Chốt cước chuyến này
                                    </Button>
                                )}
                                <Button type="button" variant="outline" onClick={() => setDetailOpen(false)}>
                                    Đóng
                                </Button>
                            </DialogFooter>
                        </>
                    )}
                </DialogContent>
            </Dialog>

            <Dialog open={invoiceSettlementId !== null} onOpenChange={(open) => !open && setInvoiceSettlementId(null)}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Gắn thông tin hóa đơn</DialogTitle>
                        <DialogDescription>
                            Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực.
                        </DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleAttachInvoice} className="space-y-3">
                        <div>
                            <Label htmlFor="invoice-symbol">Ký hiệu hóa đơn</Label>
                            <Input
                                id="invoice-symbol"
                                value={invoiceSymbol}
                                onChange={(e) => setInvoiceSymbol(e.target.value)}
                            />
                        </div>
                        <div>
                            <Label htmlFor="invoice-number">Số hóa đơn</Label>
                            <Input
                                id="invoice-number"
                                required
                                value={invoiceNumber}
                                onChange={(e) => setInvoiceNumber(e.target.value)}
                            />
                        </div>
                        <div>
                            <Label htmlFor="invoice-date">Ngày hóa đơn</Label>
                            <Input
                                id="invoice-date"
                                type="date"
                                required
                                value={invoiceDate}
                                onChange={(e) => setInvoiceDate(e.target.value)}
                            />
                        </div>
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setInvoiceSettlementId(null)}>
                                Hủy
                            </Button>
                            <Button type="submit" disabled={busy}>
                                Lưu hóa đơn
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={voidSettlementId !== null} onOpenChange={(open) => !open && setVoidSettlementId(null)}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Hủy bản chốt cước</DialogTitle>
                        <DialogDescription>
                            Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này.
                        </DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleVoidSettlement} className="space-y-3">
                        <div>
                            <Label htmlFor="void-reason">Lý do hủy bản chốt</Label>
                            <Input
                                id="void-reason"
                                required
                                value={voidReason}
                                onChange={(e) => setVoidReason(e.target.value)}
                            />
                        </div>
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setVoidSettlementId(null)}>
                                Đóng
                            </Button>
                            <Button type="submit" variant="destructive" disabled={busy}>
                                Xác nhận hủy chốt
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={addRateOpen} onOpenChange={setAddRateOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Thêm nhanh bảng giá cước</DialogTitle>
                        <DialogDescription>
                            Lưu bảng giá cho tuyến của chuyến và tính lại cước tạm tính ngay.
                        </DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleAddRate} className="space-y-3">
                        {addRateContext && (
                            <div className="grid gap-1 rounded-md border bg-muted/30 p-3 text-sm">
                                <div>Khách hàng #{addRateContext.customer_id}</div>
                                <div>
                                    Loại xe: {addRateContext.vehicle_type} • Tải trọng: {addRateContext.tonnage ?? '—'}{' '}
                                    tấn
                                </div>
                            </div>
                        )}
                        <div className="grid gap-3 sm:grid-cols-2">
                            <div>
                                <Label htmlFor="add-rate-origin">Vùng đi</Label>
                                <select
                                    id="add-rate-origin"
                                    className={SELECT_CLASS}
                                    value={addRateOriginZoneId}
                                    onChange={(e) => setAddRateOriginZoneId(e.target.value)}
                                >
                                    <option value="">Chọn vùng đi</option>
                                    {props.options.zones.map((zone) => (
                                        <option key={zone.id} value={String(zone.id)}>
                                            {zone.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <Label htmlFor="add-rate-destination">Vùng đến</Label>
                                <select
                                    id="add-rate-destination"
                                    className={SELECT_CLASS}
                                    value={addRateDestinationZoneId}
                                    onChange={(e) => setAddRateDestinationZoneId(e.target.value)}
                                >
                                    <option value="">Chọn vùng đến</option>
                                    {props.options.zones.map((zone) => (
                                        <option key={zone.id} value={String(zone.id)}>
                                            {zone.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <Label htmlFor="add-rate-cargo-type">Loại hàng</Label>
                                <select
                                    id="add-rate-cargo-type"
                                    className={SELECT_CLASS}
                                    value={addRateCargoType}
                                    onChange={(e) => setAddRateCargoType(e.target.value)}
                                >
                                    <option value="GCR">GCR (Hàng thường)</option>
                                    <option value="DGR">DGR (Hàng nguy hiểm)</option>
                                </select>
                            </div>
                            <div>
                                <Label htmlFor="add-rate-rate-type">Loại hình tính cước</Label>
                                <Input
                                    id="add-rate-rate-type"
                                    placeholder="Chuẩn"
                                    value={addRateRateType}
                                    onChange={(e) => setAddRateRateType(e.target.value)}
                                />
                            </div>
                        </div>
                        {routeRateLoading && (
                            <div className="text-xs text-muted-foreground">Đang tải bậc giá hiện có...</div>
                        )}
                        {!routeRateLoading && routeRatePreview?.found && (
                            <div className="rounded-md border bg-muted/30 p-3 text-sm">
                                <div className="font-medium">Bậc giá hiện có của tuyến</div>
                                <ul className="mt-1 space-y-1 text-xs">
                                    {routeRatePreview.tiers.map((tier) => (
                                        <li key={tier.id}>
                                            {tier.vehicle_type ?? 'Mọi loại xe'} •{' '}
                                            {tier.tonnage
                                                ? `${tier.tonnage} tấn`
                                                : `${tier.from_ton ?? '0'}–${tier.to_ton ?? '…'} tấn`}{' '}
                                            : {formatVnd(tier.price)}
                                        </li>
                                    ))}
                                </ul>
                                {routeRatePreview.notes && (
                                    <div className="mt-1 text-xs text-muted-foreground">{routeRatePreview.notes}</div>
                                )}
                            </div>
                        )}
                        {!routeRateLoading && routeRatePreview && !routeRatePreview.found && (
                            <div className="text-xs text-muted-foreground">
                                Chưa có bảng giá hiện có cho tuyến, loại hàng và loại hình này.
                            </div>
                        )}
                        <div>
                            <Label htmlFor="add-rate-price">Đơn giá</Label>
                            <Input
                                id="add-rate-price"
                                type="number"
                                min={0}
                                required
                                value={addRateUnitPrice}
                                onChange={(e) => setAddRateUnitPrice(e.target.value)}
                            />
                        </div>
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setAddRateOpen(false)}>
                                Đóng
                            </Button>
                            <Button type="submit" disabled={busy || !addRateUnitPrice.trim()}>
                                Lưu đơn giá
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={bulkAreaOpen} onOpenChange={setBulkAreaOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Đổi khu vực hàng loạt</DialogTitle>
                        <DialogDescription>
                            Đổi khu vực cho {selectedTripIds.length} chuyến đang chọn; chuyến đã chốt được giữ nguyên.
                        </DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleBulkArea} className="space-y-3">
                        <div>
                            <Label htmlFor="bulk-area-id">Khu vực mới</Label>
                            <select
                                id="bulk-area-id"
                                className={SELECT_CLASS}
                                required
                                value={bulkAreaId}
                                onChange={(e) => setBulkAreaId(e.target.value)}
                            >
                                <option value="">Chọn khu vực</option>
                                {props.options.areas.map((area) => (
                                    <option key={area.id} value={String(area.id)}>
                                        {area.code} - {area.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setBulkAreaOpen(false)}>
                                Hủy
                            </Button>
                            <Button type="submit" disabled={busy || !bulkAreaId || selectedTripIds.length === 0}>
                                Lưu khu vực
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={bulkCustomerOpen} onOpenChange={setBulkCustomerOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Đổi khách hàng hàng loạt</DialogTitle>
                        <DialogDescription>
                            Đổi khách hàng cho {selectedTripIds.length} chuyến đang chọn; đơn hàng ngoài được tính lại
                            cước theo khách mới, chuyến đã chốt được giữ nguyên.
                        </DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleBulkCustomer} className="space-y-3">
                        <div>
                            <Label htmlFor="bulk-customer-id">Khách hàng mới</Label>
                            <select
                                id="bulk-customer-id"
                                className={SELECT_CLASS}
                                required
                                value={bulkCustomerId}
                                onChange={(e) => setBulkCustomerId(e.target.value)}
                            >
                                <option value="">Chọn khách hàng</option>
                                {props.options.bulk_customers.map((customer) => (
                                    <option key={customer.id} value={String(customer.id)}>
                                        {customer.code?.trim() || customer.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setBulkCustomerOpen(false)}>
                                Hủy
                            </Button>
                            <Button type="submit" disabled={busy || !bulkCustomerId || selectedTripIds.length === 0}>
                                Lưu khách hàng
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={timestampsOpen} onOpenChange={setTimestampsOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Chỉnh giờ mốc hành trình</DialogTitle>
                        <DialogDescription>Nhập giờ điều chỉnh cho từng mốc cần sửa.</DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleSaveTimestamps} className="space-y-3">
                        {timestampEdits.map((item, index) => (
                            <div key={item.checkpoint_id} className="grid gap-2 rounded-md border p-3 sm:grid-cols-2">
                                <div className="text-sm font-medium sm:col-span-2">{item.label}</div>
                                <div>
                                    <Label htmlFor={`checkpoint-adjusted-${item.checkpoint_id}`}>Giờ điều chỉnh</Label>
                                    <Input
                                        id={`checkpoint-adjusted-${item.checkpoint_id}`}
                                        placeholder="2026-12-10T08:00:00+07:00"
                                        value={item.adjusted_at}
                                        onChange={(e) =>
                                            setTimestampEdits((rows) =>
                                                rows.map((row, rowIndex) =>
                                                    rowIndex === index ? { ...row, adjusted_at: e.target.value } : row,
                                                ),
                                            )
                                        }
                                    />
                                </div>
                                <div>
                                    <Label htmlFor={`checkpoint-km-${item.checkpoint_id}`}>Số km</Label>
                                    <Input
                                        id={`checkpoint-km-${item.checkpoint_id}`}
                                        value={item.km_reading}
                                        onChange={(e) =>
                                            setTimestampEdits((rows) =>
                                                rows.map((row, rowIndex) =>
                                                    rowIndex === index ? { ...row, km_reading: e.target.value } : row,
                                                ),
                                            )
                                        }
                                    />
                                </div>
                            </div>
                        ))}
                        {timestampEdits.length === 0 && (
                            <div className="text-sm text-muted-foreground">Chuyến chưa có mốc hành trình.</div>
                        )}
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={() => setTimestampsOpen(false)}>
                                Đóng
                            </Button>
                            <Button type="submit" disabled={busy}>
                                Lưu giờ mốc
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={editCustomerOpen} onOpenChange={setEditCustomerOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Sửa khách hàng {detail?.customer?.name ?? ''}</DialogTitle>
                        <DialogDescription>Cập nhật nhanh thông tin khách hàng của chuyến.</DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleSaveCustomer} className="grid gap-3 sm:grid-cols-2">
                        <div>
                            <Label htmlFor="customer-name">Tên khách hàng</Label>
                            <Input
                                id="customer-name"
                                required
                                value={customerForm.name}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, name: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-code">Mã khách hàng</Label>
                            <Input
                                id="customer-code"
                                required
                                value={customerForm.code}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, code: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-phone">Điện thoại</Label>
                            <Input
                                id="customer-phone"
                                value={customerForm.phone}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, phone: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-email">Email</Label>
                            <Input
                                id="customer-email"
                                value={customerForm.email}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, email: e.target.value }))}
                            />
                        </div>
                        <div className="sm:col-span-2">
                            <Label htmlFor="customer-address">Địa chỉ</Label>
                            <Input
                                id="customer-address"
                                value={customerForm.address}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, address: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-contact">Người liên hệ</Label>
                            <Input
                                id="customer-contact"
                                value={customerForm.contact_person}
                                onChange={(e) =>
                                    setCustomerForm((form) => ({ ...form, contact_person: e.target.value }))
                                }
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-tax">Mã số thuế</Label>
                            <Input
                                id="customer-tax"
                                value={customerForm.tax_code}
                                onChange={(e) => setCustomerForm((form) => ({ ...form, tax_code: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-fuel">Phụ phí nhiên liệu (%)</Label>
                            <Input
                                id="customer-fuel"
                                type="number"
                                step="0.01"
                                value={customerForm.fuel_adjustment_percent}
                                onChange={(e) =>
                                    setCustomerForm((form) => ({
                                        ...form,
                                        fuel_adjustment_percent: e.target.value,
                                    }))
                                }
                            />
                        </div>
                        <div>
                            <Label htmlFor="customer-cancel">Hủy chuyến (%)</Label>
                            <Input
                                id="customer-cancel"
                                type="number"
                                step="0.01"
                                value={customerForm.cancel_trip_percent}
                                onChange={(e) =>
                                    setCustomerForm((form) => ({ ...form, cancel_trip_percent: e.target.value }))
                                }
                            />
                        </div>
                        <DialogFooter className="sm:col-span-2">
                            <Button type="button" variant="outline" onClick={() => setEditCustomerOpen(false)}>
                                Đóng
                            </Button>
                            <Button type="submit" disabled={busy}>
                                Lưu khách hàng
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={editOrderOpen} onOpenChange={setEditOrderOpen}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Sửa đơn hàng {detail?.order?.order_code ?? ''}</DialogTitle>
                        <DialogDescription>Cập nhật nhanh thông tin đơn hàng của chuyến.</DialogDescription>
                    </DialogHeader>
                    <form onSubmit={handleSaveOrder} className="grid gap-3 sm:grid-cols-2">
                        <div>
                            <Label htmlFor="order-cargo-name">Tên hàng</Label>
                            <Input
                                id="order-cargo-name"
                                value={orderForm.cargo_name}
                                onChange={(e) => setOrderForm((form) => ({ ...form, cargo_name: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="order-cargo-type">Loại hàng</Label>
                            <select
                                id="order-cargo-type"
                                className={SELECT_CLASS}
                                value={orderForm.cargo_type}
                                onChange={(e) => setOrderForm((form) => ({ ...form, cargo_type: e.target.value }))}
                            >
                                <option value="GCR">GCR</option>
                                <option value="DGR">DGR</option>
                            </select>
                        </div>
                        <div>
                            <Label htmlFor="order-packages">Số kiện</Label>
                            <Input
                                id="order-packages"
                                type="number"
                                min={0}
                                value={orderForm.total_packages}
                                onChange={(e) => setOrderForm((form) => ({ ...form, total_packages: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="order-weight">Tổng trọng lượng</Label>
                            <Input
                                id="order-weight"
                                type="number"
                                step="0.01"
                                value={orderForm.total_weight}
                                onChange={(e) => setOrderForm((form) => ({ ...form, total_weight: e.target.value }))}
                            />
                        </div>
                        <div>
                            <Label htmlFor="order-chargeable">Trọng tải tính cước</Label>
                            <Input
                                id="order-chargeable"
                                type="number"
                                step="0.01"
                                value={orderForm.chargeable_weight}
                                onChange={(e) =>
                                    setOrderForm((form) => ({ ...form, chargeable_weight: e.target.value }))
                                }
                            />
                        </div>
                        <div>
                            <Label htmlFor="order-planned">Giờ đóng hàng</Label>
                            <Input
                                id="order-planned"
                                value={orderForm.planned_loading_at}
                                onChange={(e) =>
                                    setOrderForm((form) => ({ ...form, planned_loading_at: e.target.value }))
                                }
                            />
                        </div>
                        <div className="sm:col-span-2">
                            <Label htmlFor="order-notes">Ghi chú</Label>
                            <Input
                                id="order-notes"
                                value={orderForm.notes}
                                onChange={(e) => setOrderForm((form) => ({ ...form, notes: e.target.value }))}
                            />
                        </div>
                        <DialogFooter className="sm:col-span-2">
                            <Button type="button" variant="outline" onClick={() => setEditOrderOpen(false)}>
                                Đóng
                            </Button>
                            <Button type="submit" disabled={busy}>
                                Lưu đơn hàng
                            </Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>

            <Dialog open={previewImport !== null} onOpenChange={(open) => !open && setPreviewImport(null)}>
                <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-4xl">
                    <DialogHeader>
                        <DialogTitle>Xem trước nhập chuyến hoàn thành</DialogTitle>
                        <DialogDescription>
                            Kiểm tra dòng hợp lệ và dòng lỗi trước khi xác nhận ghi dữ liệu.
                        </DialogDescription>
                    </DialogHeader>
                    {previewImport && (
                        <div className="space-y-3">
                            <div className="text-sm">
                                Tổng: {previewImport.preview.total_rows} dòng • Hợp lệ:{' '}
                                {previewImport.preview.valid_count} • Lỗi: {previewImport.preview.error_count}
                            </div>
                            <div className="overflow-x-auto rounded-md border">
                                <table className="w-full text-left text-sm">
                                    <thead>
                                        <tr className="border-b bg-muted/40">
                                            <th className="p-2">Dòng</th>
                                            <th className="p-2">Biển số</th>
                                            <th className="p-2">Khách hàng</th>
                                            <th className="p-2">Kết quả</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {previewImport.preview.rows.map((row) => (
                                            <tr key={row.row_number} className="border-b">
                                                <td className="p-2">{row.row_number}</td>
                                                <td className="p-2">{row.plate_number}</td>
                                                <td className="p-2">{row.customer_code}</td>
                                                <td className="p-2">
                                                    {row.valid ? 'Hợp lệ' : `Lỗi: ${row.error ?? 'Không hợp lệ'}`}
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    )}
                    <DialogFooter>
                        <Button type="button" variant="outline" onClick={() => setPreviewImport(null)}>
                            Đóng
                        </Button>
                        <Button
                            type="button"
                            disabled={busy || !previewImport || previewImport.preview.valid_count === 0}
                            onClick={() => void handleConfirmImportTrips()}
                        >
                            Xác nhận nhập {previewImport?.preview.valid_count ?? 0} chuyến
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    );
}
