import type { CustomPageProps } from '@halogenhq/core';
import {
    Alert,
    AlertDescription,
    AlertTitle,
    Button,
    Card,
    CardContent,
    CardHeader,
    CardTitle,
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
    active_settlement_id: number | null;
    invoice_symbol: string | null;
    invoice_number: string | null;
    invoice_date: string | null;
    settled_at: string | null;
    voided_count: number;
}

interface BillingSummary {
    total_trips: number;
    unsettled_count: number;
    settled_count: number;
    voided_count: number;
    total_amount: string;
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
    export_statement: string;
    export_trips: string;
    import_completed_trips: string;
}

export interface TripStatisticsProps {
    filters: ActiveFilters;
    rows: TripBillingRow[];
    summary: BillingSummary;
    options: {
        customers: CustomerOption[];
        areas: OptionItem[];
        fee_types: OptionItem[];
        templates: TemplateOption[];
    };
    permissions: BillingPermissions;
    urls: BillingUrls;
}

interface ChargeDetailDto {
    id: number;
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

interface TripBillingDetail {
    row: TripBillingRow;
    charge: ChargeDetailDto | null;
    notes: NoteDto[];
    waits: WaitDto[];
    fees: FeeDto[];
    stops: StopOptionDto[];
    settlements: SettlementDto[];
}

interface BatchSettleResult {
    settled_ids: number[];
    failures: Array<[number, string]>;
}

interface ImportCompletedTripsReport {
    succeeded: number;
    errors: Array<{ row_number: number; message: string }>;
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
    const importInputRef = useRef<HTMLInputElement | null>(null);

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

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        const params: Record<string, string> = {
            preset,
            settlement_status: settlementStatus,
        };
        if (preset === 'custom') {
            if (dateFrom) params.date_from = dateFrom;
            if (dateTo) params.date_to = dateTo;
        }
        if (customerId) params.customer_id = customerId;
        if (areaId) params.area_id = areaId;
        if (orderType) params.order_type = orderType;
        if (search.trim()) params.search = search.trim();

        router.get('/admin/trip-statistics', params, {
            preserveState: true,
            replace: true,
        });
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

    async function handleImportCompletedTrips(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = '';
        if (!file) return;

        setBusy(true);
        setBannerError(null);
        try {
            const token = getXsrfToken();
            const formData = new FormData();
            formData.append('file', file);
            const response = await fetch(props.urls.import_completed_trips, {
                method: 'POST',
                credentials: 'same-origin',
                headers: {
                    Accept: 'application/json',
                    ...(token ? { 'X-XSRF-TOKEN': token } : {}),
                },
                body: formData,
            });

            if (!response.ok) {
                throw new Error(await readErrorMessage(response, 'Nhập chuyến hoàn thành thất bại'));
            }

            const report = (await response.json()) as ImportCompletedTripsReport;
            if (report.errors.length > 0) {
                const details = report.errors
                    .slice(0, 10)
                    .map((error) => `Dòng ${error.row_number}: ${error.message}`)
                    .join('\n');
                setBannerError(details);
                void toast({
                    title: `Đã nhập ${report.succeeded} chuyến, ${report.errors.length} dòng lỗi.`,
                    status: 'warning',
                });
            } else {
                void toast({ title: `Đã nhập ${report.succeeded} chuyến hoàn thành.`, status: 'success' });
            }
            reloadTable();
        } catch (error) {
            const msg = error instanceof Error ? error.message : 'Không thể nhập chuyến hoàn thành.';
            setBannerError(msg);
            void toast({ title: msg, status: 'danger' });
        } finally {
            setBusy(false);
        }
    }

    const detailLocked = detail ? detail.row.is_settled || !props.permissions.can_edit : true;
    const allSelected = props.rows.length > 0 && selectedTripIds.length === props.rows.length;

    return (
        <div className="space-y-6">
            {bannerError && (
                <Alert variant="destructive">
                    <AlertTitle>Thông báo nghiệp vụ</AlertTitle>
                    <AlertDescription>{bannerError}</AlertDescription>
                </Alert>
            )}

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Card>
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm font-medium text-muted-foreground">Tổng số chuyến</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div className="text-2xl font-bold">{props.summary.total_trips}</div>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm font-medium text-muted-foreground">Chưa chốt</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div className="text-2xl font-bold">{props.summary.unsettled_count}</div>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm font-medium text-muted-foreground">Đã chốt</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div className="text-2xl font-bold">{props.summary.settled_count}</div>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader className="pb-2">
                        <CardTitle className="text-sm font-medium text-muted-foreground">Tổng tiền</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div className="text-2xl font-bold">{formatVnd(props.summary.total_amount)}</div>
                    </CardContent>
                </Card>
            </div>

            <Card>
                <CardHeader>
                    <CardTitle className="text-base">Bộ lọc & Thao tác kế toán</CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                    <form onSubmit={applyFilters} className="grid gap-3 md:grid-cols-4 lg:grid-cols-7">
                        <div>
                            <Label htmlFor="filter-preset">Khoảng thời gian</Label>
                            <select
                                id="filter-preset"
                                className={SELECT_CLASS}
                                value={preset}
                                onChange={(e) => setPreset(e.target.value)}
                            >
                                <option value="this_month">Tháng này</option>
                                <option value="today">Hôm nay</option>
                                <option value="last_month">Tháng trước</option>
                                <option value="all">Tất cả</option>
                                <option value="custom">Tùy chọn</option>
                            </select>
                        </div>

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
                                        {c.code} - {c.name}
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
                            <Label htmlFor="filter-order-type">Loại đơn</Label>
                            <select
                                id="filter-order-type"
                                className={SELECT_CLASS}
                                value={orderType}
                                onChange={(e) => setOrderType(e.target.value)}
                            >
                                <option value="">Tất cả loại đơn</option>
                                <option value="HHHK">HHHK</option>
                                <option value="external">Hàng ngoài</option>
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
                                        {c.code} - {c.name}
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
                                    ref={importInputRef}
                                    type="file"
                                    accept=".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                                    className="hidden"
                                    aria-label="Tệp Excel chuyến hoàn thành"
                                    onChange={(event) => void handleImportCompletedTrips(event)}
                                />
                                <Button
                                    type="button"
                                    variant="outline"
                                    disabled={busy}
                                    onClick={() => importInputRef.current?.click()}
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
                        <table className="w-full border-collapse text-sm">
                            <thead>
                                <tr className="border-b bg-muted/40 text-left">
                                    <th className="sticky left-0 z-20 bg-muted/40 px-3 py-2.5">
                                        <input
                                            type="checkbox"
                                            aria-label="Chọn tất cả chuyến"
                                            checked={allSelected}
                                            onChange={(e) => toggleSelectAll(e.target.checked)}
                                        />
                                    </th>
                                    <th className="sticky left-9 z-20 bg-muted/40 px-3 py-2.5 font-medium">
                                        Mã đơn / Chuyến
                                    </th>
                                    <th className="px-3 py-2.5 font-medium">Ngày chạy</th>
                                    <th className="px-3 py-2.5 font-medium">Biển số</th>
                                    <th className="px-3 py-2.5 font-medium">Khách hàng</th>
                                    <th className="px-3 py-2.5 font-medium">Khu vực</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Cước gốc</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Sau NL</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Phí chờ</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Phí khác</th>
                                    <th className="px-3 py-2.5 text-right font-medium">VAT</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Tổng cộng</th>
                                    <th className="px-3 py-2.5 font-medium">Trạng thái chốt</th>
                                    <th className="px-3 py-2.5 font-medium">Hóa đơn</th>
                                    <th className="px-3 py-2.5 text-right font-medium">Thao tác</th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.rows.length === 0 ? (
                                    <tr>
                                        <td colSpan={15} className="px-4 py-8 text-center text-muted-foreground">
                                            Không có chuyến nào khớp bộ lọc hiện tại.
                                        </td>
                                    </tr>
                                ) : (
                                    props.rows.map((row) => (
                                        <tr key={row.trip_id} className="border-b hover:bg-muted/20">
                                            <td className="sticky left-0 z-10 bg-card px-3 py-2">
                                                <input
                                                    type="checkbox"
                                                    aria-label={`Chọn chuyến ${row.order_code ?? row.trip_code}`}
                                                    checked={selectedTripIds.includes(row.trip_id)}
                                                    onChange={(e) => toggleRow(row.trip_id, e.target.checked)}
                                                />
                                            </td>
                                            <td className="sticky left-9 z-10 bg-card px-3 py-2 font-medium">
                                                <div>{row.order_code ?? row.trip_code}</div>
                                                <div className="text-xs text-muted-foreground">{row.trip_code}</div>
                                            </td>
                                            <td className="px-3 py-2 whitespace-nowrap">{row.run_date ?? '-'}</td>
                                            <td className="px-3 py-2 whitespace-nowrap">{row.plate_number ?? '-'}</td>
                                            <td className="px-3 py-2">{row.customer_name}</td>
                                            <td className="px-3 py-2">{row.area_name ?? '-'}</td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                {row.base_price ? formatVnd(row.base_price) : '-'}
                                            </td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                {row.adjusted_price ? formatVnd(row.adjusted_price) : '-'}
                                            </td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                <div>{formatVnd(row.waiting_fee)}</div>
                                                {row.missing_waiting_mode_count > 0 && !row.is_settled && (
                                                    <span className="text-xs text-amber-600">Thiếu kiểu chờ</span>
                                                )}
                                            </td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                {formatVnd(row.other_fees_total)}
                                            </td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                {formatVnd(row.vat_amount)}
                                            </td>
                                            <td className="px-3 py-2 text-right font-semibold whitespace-nowrap">
                                                {formatVnd(row.total)}
                                            </td>
                                            <td className="px-3 py-2 whitespace-nowrap">
                                                {settlementStatusBadge(row.settlement_status)}
                                            </td>
                                            <td className="px-3 py-2 text-xs whitespace-nowrap">
                                                {row.invoice_number
                                                    ? `${row.invoice_symbol ? `${row.invoice_symbol}/` : ''}${row.invoice_number}`
                                                    : '-'}
                                            </td>
                                            <td className="px-3 py-2 text-right whitespace-nowrap">
                                                <div className="flex justify-end gap-1.5">
                                                    <Button
                                                        type="button"
                                                        size="sm"
                                                        variant="outline"
                                                        onClick={() => void openDetail(row.trip_id)}
                                                    >
                                                        Chi tiết
                                                    </Button>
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
                </CardContent>
            </Card>

            <Dialog open={detailOpen} onOpenChange={setDetailOpen}>
                <DialogContent className="max-h-[90vh] max-w-4xl overflow-y-auto">
                    {detail && (
                        <>
                            <DialogHeader>
                                <DialogTitle className="flex items-center gap-3">
                                    <span>Chi tiết cước chuyến {detail.row.order_code ?? detail.row.trip_code}</span>
                                    {settlementStatusBadge(detail.row.settlement_status)}
                                </DialogTitle>
                                <DialogDescription>
                                    {detail.row.customer_name} • Biển số {detail.row.plate_number ?? '-'} • Tổng:{' '}
                                    {formatVnd(detail.row.total)}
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
                <DialogContent>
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
                <DialogContent>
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
        </div>
    );
}
