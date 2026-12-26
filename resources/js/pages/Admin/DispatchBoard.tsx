import type { CustomPageProps } from '@halogenhq/core';
import { errorMessage, requestJson } from '@halogenhq/core';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@halogenhq/react';
import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

interface StopSummary {
    locationId: number | null;
    locationName: string | null;
    address: string | null;
    sequence: number;
}

interface DispatchOrderRow {
    id: number;
    orderCode: string;
    status: string;
    statusLabel: string;
    orderType: string;
    orderTypeLabel: string;
    areaId: number;
    areaName: string | null;
    customerId: number;
    customerName: string | null;
    cargoName: string | null;
    cargoType: string;
    totalPackages: number | null;
    totalWeight: string | number | null;
    chargeableWeight: string | number | null;
    plannedLoadingAt: string | null;
    notes: string | null;
    pickups: StopSummary[];
    deliveries: StopSummary[];
    tripId: number | null;
    tripCode: string | null;
    tripStatus: string | null;
    tripStatusLabel: string | null;
    vehicleId: number | null;
    vehiclePlate: string | null;
    driverId: number | null;
    driverName: string | null;
    sent: boolean;
}

interface VehicleCard {
    id: number;
    plateNumber: string;
    availability: string;
    availabilityLabel: string;
    ownership: string;
    driverName: string | null;
    tripId: number | null;
    tripCode: string | null;
    tripStatus: string | null;
    tripStatusLabel: string | null;
    orderId: number | null;
    orderCode: string | null;
}

interface VehicleCardGroup {
    key: string;
    label: string;
    vehicles: VehicleCard[];
}

interface ActionTrip {
    id: number;
    tripCode: string;
    status: string;
    statusLabel: string;
    vehicleId: number;
    vehiclePlate: string | null;
    driverId: number | null;
    driverName: string | null;
    orderId: number | null;
    orderCode: string | null;
}

interface PendingKmReport {
    id: number;
    tripId: number;
    tripCode: string | null;
    vehiclePlate: string | null;
    reportedKm: string | number;
    systemKm: string | number | null;
    note: string | null;
    createdAt: string;
}

interface IdCodeName {
    id: number;
    code: string;
    name: string;
}

interface VehicleOption {
    id: number;
    plateNumber: string;
    availability: string;
    ownership: string;
    externalDriverName: string | null;
    isActive: boolean;
}

interface DriverOption {
    id: number;
    userId: number;
    name: string;
    vehicleId: number | null;
    isActive: boolean;
}

interface LocationOption {
    id: number;
    code: string | null;
    name: string;
    address: string | null;
}

interface StatusOption {
    key: string;
    label: string;
}

interface VehicleBoardRow {
    id: number;
    plateNumber: string;
    vehicleType: string;
    vehicleTypeLabel: string;
    ownership: string;
    ownershipLabel: string;
    availability: string;
    availabilityLabel: string;
    status: string;
    statusLabel: string;
    driverId: number | null;
    driverName: string | null;
    tripId: number | null;
    tripCode: string | null;
    tripStatus: string | null;
    tripStatusLabel: string | null;
    orderId: number | null;
    orderCode: string | null;
    areaId: number | null;
    areaName: string | null;
    gpsLat: number | null;
    gpsLng: number | null;
    gpsSpeed: number | null;
    gpsRecordedAt: string | null;
    isGpsStale: boolean;
}

interface DispatchPlanRow {
    id: number;
    kind: string;
    kindLabel: string;
    orderId: number | null;
    orderCode: string | null;
    orderType: string | null;
    orderTypeLabel: string | null;
    status: string;
    statusLabel: string;
    areaId: number | null;
    areaName: string | null;
    customerId: number | null;
    customerName: string | null;
    cargoName: string | null;
    cargoType: string | null;
    totalPackages: number | null;
    totalWeight: string | number | null;
    chargeableWeight: string | number | null;
    plannedLoadingAt: string | null;
    tripId: number | null;
    tripCode: string | null;
    vehicleId: number | null;
    vehiclePlate: string | null;
    driverId: number | null;
    driverName: string | null;
    maintenanceTypes: string[];
    note: string | null;
}

interface VehicleGpsPayload {
    vehicle_id: number;
    plate_number: string;
    lat: number | null;
    lng: number | null;
    speed_kmh: number | null;
    recorded_at: string | null;
    is_stale: boolean;
}

interface TripModalRow {
    id: number;
    tripCode: string;
    kind: string;
    status: string;
    statusLabel: string;
    driverId: number | null;
    driverName: string | null;
    orderId: number | null;
    orderCode: string | null;
    customerName: string | null;
    plannedAt: string | null;
    startedAt: string | null;
    deliveredAt: string | null;
    completedAt: string | null;
    note: string | null;
}

interface VehicleTripModalPayload {
    vehicleId: number;
    plateNumber: string;
    trips: TripModalRow[];
}

interface TimelineCheckpointRow {
    id: number;
    checkpointType: string;
    checkpointTypeLabel: string;
    occurredAt: string;
    adjustedAt: string | null;
    effectiveAt: string;
    kmReading: string | null;
    stopId: number | null;
    stopLabel: string | null;
    driverId: number | null;
    driverName: string | null;
    note: string | null;
}

interface TripTimelinePayload {
    tripId: number;
    tripCode: string;
    kind: string;
    status: string;
    statusLabel: string;
    vehicleId: number;
    vehiclePlate: string | null;
    driverId: number | null;
    driverName: string | null;
    orderId: number | null;
    orderCode: string | null;
    note: string | null;
    plannedAt: string | null;
    checkpoints: TimelineCheckpointRow[];
}

interface DispatchBoardProps {
    date: string;
    dateLabel: string;
    today: string;
    statusFilter: string | null;
    filters: {
        areaId: number | null;
        vehicleStatus: string | null;
        vehicleType: string | null;
        ownership: string | null;
        search: string;
    };
    orders: DispatchOrderRow[];
    plans: DispatchPlanRow[];
    vehicles: VehicleBoardRow[];
    vehicleGroups: VehicleCardGroup[];
    gpsStaleMinutes: number;
    actionRequired: {
        handoverTrips: ActionTrip[];
        pendingKmReports: PendingKmReport[];
    };
    options: {
        areas: IdCodeName[];
        customers: IdCodeName[];
        vehicles: VehicleOption[];
        drivers: DriverOption[];
        locations: LocationOption[];
        orderStatuses: StatusOption[];
        vehicleTypes: StatusOption[];
        vehicleStatuses: StatusOption[];
        ownerships: StatusOption[];
    };
    handlers: {
        createOrder: string;
        assignOrder: string;
        sendOrder: string;
        recallOrder: string;
        cancelOrder: string;
        updateOrder: string;
        deleteDraft: string;
        replicateOrder: string;
        reassignOrder: string;
        createEmptyTrip: string;
        vehicleTripModal: string;
        vehicleGpsModal: string;
        tripTimelineModal: string;
        editTripModal: string;
        driverSwapModal: string;
        assignTransportModal: string;
        bdscTripModal: string;
    };
}

const buttonClass =
    'rounded-md border border-border bg-background px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50';
const primaryButtonClass =
    'rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50';
const inputClass = 'h-9 w-full rounded-md border border-input bg-background px-3 text-sm';

function formText(form: FormData, name: string) {
    const value = form.get(name);
    return typeof value === 'string' ? value : '';
}

export default function DispatchBoard({ props }: CustomPageProps<DispatchBoardProps>) {
    const [showCreate, setShowCreate] = useState(false);
    const [assigningOrder, setAssigningOrder] = useState<DispatchOrderRow | null>(null);
    const [reassigningOrder, setReassigningOrder] = useState<DispatchOrderRow | null>(null);
    const [editingOrder, setEditingOrder] = useState<DispatchOrderRow | null>(null);
    const [showEmptyTrip, setShowEmptyTrip] = useState(false);
    const [message, setMessage] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [date, setDate] = useState(props.date);
    const [status, setStatus] = useState(props.statusFilter ?? '');
    const [areaId, setAreaId] = useState(props.filters.areaId ? String(props.filters.areaId) : '');
    const [vehicleStatus, setVehicleStatus] = useState(props.filters.vehicleStatus ?? '');
    const [vehicleType, setVehicleType] = useState(props.filters.vehicleType ?? '');
    const [ownership, setOwnership] = useState(props.filters.ownership ?? '');
    const [search, setSearch] = useState(props.filters.search ?? '');

    const [gpsModal, setGpsModal] = useState<{ vehicle: VehicleBoardRow; data: VehicleGpsPayload } | null>(null);
    const [tripModal, setTripModal] = useState<{ vehicle: VehicleBoardRow; data: VehicleTripModalPayload } | null>(
        null,
    );
    const [timelineModal, setTimelineModal] = useState<TripTimelinePayload | null>(null);
    const [editTripModal, setEditTripModal] = useState<{
        tripId: number;
        note: string;
        plannedAt: string;
        checkpoints: Array<{
            checkpointId: number;
            label: string;
            adjustedAt: string;
            kmReading: string;
        }>;
    } | null>(null);
    const [swapModal, setSwapModal] = useState<{
        vehicle: VehicleBoardRow;
        driverId: string;
    } | null>(null);
    const [transportModal, setTransportModal] = useState<{
        orderId: number;
        orderCode: string;
        vehicleId: string;
        driverId: string;
    } | null>(null);
    const [bdscModal, setBdscModal] = useState<{
        mode: 'create' | 'edit' | 'assign_driver';
        tripId: number | null;
        vehicleId: string;
        driverId: string;
        jobType: string;
        plannedDate: string;
        note: string;
        startLocationId: string;
        endLocationId: string;
    } | null>(null);

    const reload = async () => {
        router.reload({ only: ['props'] });
    };

    const run = async (action: () => Promise<void>) => {
        setError(null);
        try {
            await action();
        } catch (caught) {
            setError(errorMessage(caught) ?? 'Không thực hiện được thao tác.');
        }
    };

    const filter = async (nextDate: string = date, nextStatus: string = status) => {
        const params: Record<string, string> = {};
        if (nextDate) params.date = nextDate;
        if (nextStatus) params.status = nextStatus;
        if (areaId) params.area_id = areaId;
        if (vehicleStatus) params.vehicle_status = vehicleStatus;
        if (vehicleType) params.vehicle_type = vehicleType;
        if (ownership) params.ownership = ownership;
        if (search.trim()) params.search = search.trim();
        router.get(window.location.pathname, params, {
            only: ['props'],
            preserveState: true,
            preserveScroll: true,
        });
    };

    const openTripModal = async (vehicle: VehicleBoardRow) => {
        await run(async () => {
            const data = (await requestJson({
                method: 'post',
                url: props.handlers.vehicleTripModal,
                data: { vehicle_id: vehicle.id },
            })) as VehicleTripModalPayload;
            setTripModal({ vehicle, data });
        });
    };

    const openGpsModal = async (vehicle: VehicleBoardRow) => {
        await run(async () => {
            const data = (await requestJson({
                method: 'post',
                url: props.handlers.vehicleGpsModal,
                data: { vehicle_id: vehicle.id },
            })) as VehicleGpsPayload;
            setGpsModal({ vehicle, data });
        });
    };

    const openTimelineModal = async (vehicle: VehicleBoardRow) => {
        if (!vehicle.tripId) {
            setError('Xe chưa có chuyến để xem hành trình.');
            return;
        }
        await run(async () => {
            const data = (await requestJson({
                method: 'post',
                url: props.handlers.tripTimelineModal,
                data: { trip_id: vehicle.tripId },
            })) as TripTimelinePayload;
            setTimelineModal(data);
        });
    };

    const openEditTripModal = async (vehicle: VehicleBoardRow) => {
        if (!vehicle.tripId) {
            setError('Xe chưa có chuyến để sửa.');
            return;
        }
        await run(async () => {
            const data = (await requestJson({
                method: 'post',
                url: props.handlers.tripTimelineModal,
                data: { trip_id: vehicle.tripId },
            })) as TripTimelinePayload;
            setEditTripModal({
                tripId: data.tripId,
                note: data.note ?? '',
                plannedAt: data.plannedAt ?? '',
                checkpoints: data.checkpoints.map((checkpoint) => ({
                    checkpointId: checkpoint.id,
                    label: `${checkpoint.checkpointTypeLabel}${checkpoint.stopLabel ? ` · ${checkpoint.stopLabel}` : ''}`,
                    adjustedAt: checkpoint.adjustedAt ?? '',
                    kmReading: checkpoint.kmReading ?? '',
                })),
            });
        });
    };

    const submitEditTrip = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!editTripModal) return;
        await run(async () => {
            await requestJson({
                method: 'post',
                url: props.handlers.editTripModal,
                data: {
                    trip_id: editTripModal.tripId,
                    note: editTripModal.note,
                    planned_at: editTripModal.plannedAt.trim() || null,
                    checkpoints: editTripModal.checkpoints
                        .filter((checkpoint) => checkpoint.adjustedAt.trim() || checkpoint.kmReading.trim())
                        .map((checkpoint) => ({
                            checkpoint_id: checkpoint.checkpointId,
                            adjusted_at: checkpoint.adjustedAt.trim() || null,
                            km_reading: checkpoint.kmReading.trim() || null,
                        })),
                },
            });
            setEditTripModal(null);
            setMessage('Đã cập nhật chuyến và mốc.');
            await reload();
        });
    };

    const submitSwap = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!swapModal || !swapModal.vehicle.tripId) return;
        await run(async () => {
            await requestJson({
                method: 'post',
                url: props.handlers.driverSwapModal,
                data: {
                    trip_id: swapModal.vehicle.tripId,
                    new_driver_id: Number(swapModal.driverId),
                },
            });
            setSwapModal(null);
            setMessage('Đã đảo lái chuyến.');
            await reload();
        });
    };

    const submitTransport = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!transportModal) return;
        await run(async () => {
            await requestJson({
                method: 'post',
                url: props.handlers.assignTransportModal,
                data: {
                    order_id: transportModal.orderId,
                    vehicle_id: Number(transportModal.vehicleId),
                    driver_id: transportModal.driverId ? Number(transportModal.driverId) : null,
                    send: true,
                },
            });
            setTransportModal(null);
            setMessage('Đã gán xe và gửi lệnh.');
            await reload();
        });
    };

    const openEditBdsc = (plan: DispatchPlanRow) => {
        const type = plan.maintenanceTypes[0] ?? 'maintenance';
        const jobType = type === 'repair' ? 'repair' : type === 'inspection' ? 'inspection' : 'periodic_maintenance';
        setBdscModal({
            mode: 'edit',
            tripId: plan.tripId,
            vehicleId: plan.vehicleId ? String(plan.vehicleId) : '',
            driverId: plan.driverId ? String(plan.driverId) : '',
            jobType,
            plannedDate: plan.plannedLoadingAt ? plan.plannedLoadingAt.slice(0, 10) : props.today,
            note: plan.note ?? '',
            startLocationId: '',
            endLocationId: '',
        });
    };

    const submitBdsc = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!bdscModal) return;
        const mode = bdscModal.mode;
        await run(async () => {
            const payload: Record<string, unknown> = {
                mode,
                trip_id: bdscModal.tripId,
                vehicle_id: bdscModal.vehicleId ? Number(bdscModal.vehicleId) : null,
                driver_id: bdscModal.driverId ? Number(bdscModal.driverId) : null,
                job_type: bdscModal.jobType,
                planned_date: bdscModal.plannedDate || null,
                note: bdscModal.note || null,
                start_location_id: bdscModal.startLocationId ? Number(bdscModal.startLocationId) : null,
                end_location_id: bdscModal.endLocationId ? Number(bdscModal.endLocationId) : null,
            };
            await requestJson({ method: 'post', url: props.handlers.bdscTripModal, data: payload });
            setBdscModal(null);
            setMessage(
                mode === 'create'
                    ? 'Đã tạo chuyến BDSC.'
                    : mode === 'edit'
                      ? 'Đã cập nhật chuyến BDSC.'
                      : 'Đã gán lái chuyến BDSC.',
            );
            await reload();
        });
    };

    const createOrder = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = new FormData(event.currentTarget);
        const payload = {
            area_id: Number(form.get('areaId')),
            customer_id: Number(form.get('customerId')),
            order_type: formText(form, 'orderType') || 'HHHK',
            cargo_name: formText(form, 'cargoName') || null,
            total_packages: form.get('totalPackages') ? Number(form.get('totalPackages')) : null,
            total_weight: formText(form, 'totalWeight') || null,
            notes: formText(form, 'notes') || null,
            pickup_location_id: form.get('pickupLocationId') ? Number(form.get('pickupLocationId')) : null,
            delivery_location_id: form.get('deliveryLocationId') ? Number(form.get('deliveryLocationId')) : null,
        };
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.createOrder, data: payload });
            setMessage('Đã tạo đơn hàng.');
            setShowCreate(false);
            await reload();
        });
    };

    const assignVehicle = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!assigningOrder) return;
        const form = new FormData(event.currentTarget);
        const payload = {
            order_id: assigningOrder.id,
            vehicle_id: Number(form.get('vehicleId')),
            driver_id: form.get('driverId') ? Number(form.get('driverId')) : null,
        };
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.assignOrder, data: payload });
            setMessage('Đã gán xe cho đơn.');
            setAssigningOrder(null);
            await reload();
        });
    };

    const reassignVehicle = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!reassigningOrder) return;
        const form = new FormData(event.currentTarget);
        const payload = {
            order_id: reassigningOrder.id,
            vehicle_id: Number(form.get('vehicleId')),
            driver_id: form.get('driverId') ? Number(form.get('driverId')) : null,
        };
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.reassignOrder, data: payload });
            setMessage('Đã đổi xe và giữ nguyên mã chuyến.');
            setReassigningOrder(null);
            await reload();
        });
    };

    const updateOrder = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        if (!editingOrder) return;
        const form = new FormData(event.currentTarget);
        const payload = {
            order_id: editingOrder.id,
            area_id: Number(form.get('areaId')),
            customer_id: Number(form.get('customerId')),
            order_type: formText(form, 'orderType') || 'HHHK',
            cargo_name: formText(form, 'cargoName') || null,
            total_packages: form.get('totalPackages') ? Number(form.get('totalPackages')) : null,
            total_weight: formText(form, 'totalWeight') || null,
            notes: formText(form, 'notes') || null,
        };
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.updateOrder, data: payload });
            setMessage('Đã cập nhật đơn hàng.');
            setEditingOrder(null);
            await reload();
        });
    };

    const sendOrder = async (order: DispatchOrderRow) => {
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.sendOrder, data: { order_id: order.id } });
            setMessage('Đã gửi lệnh chuyến.');
            await reload();
        });
    };

    const recallOrder = async (order: DispatchOrderRow) => {
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.recallOrder, data: { order_id: order.id } });
            setMessage('Đã thu hồi chuyến về nháp.');
            await reload();
        });
    };

    const cancelOrder = async (order: DispatchOrderRow) => {
        await run(async () => {
            await requestJson({
                method: 'post',
                url: props.handlers.cancelOrder,
                data: { order_id: order.id, reason: 'Hủy từ bảng điều phối' },
            });
            setMessage('Đã hủy đơn.');
            await reload();
        });
    };

    const deleteDraft = async (order: DispatchOrderRow) => {
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.deleteDraft, data: { order_id: order.id } });
            setMessage('Đã xóa đơn nháp.');
            await reload();
        });
    };

    const replicateOrder = async (order: DispatchOrderRow) => {
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.replicateOrder, data: { order_id: order.id } });
            setMessage('Đã sao chép đơn.');
            await reload();
        });
    };

    const createEmptyTrip = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = new FormData(event.currentTarget);
        const payload = {
            vehicle_id: Number(form.get('vehicleId')),
            driver_id: form.get('driverId') ? Number(form.get('driverId')) : null,
            start_location_id: form.get('startLocationId') ? Number(form.get('startLocationId')) : null,
            end_location_id: form.get('endLocationId') ? Number(form.get('endLocationId')) : null,
            note: formText(form, 'note') || null,
        };
        await run(async () => {
            await requestJson({ method: 'post', url: props.handlers.createEmptyTrip, data: payload });
            setMessage('Đã tạo chuyến rỗng.');
            setShowEmptyTrip(false);
            await reload();
        });
    };

    return (
        <div className="space-y-6">
            {message && <div className="rounded-md border border-emerald-300 bg-emerald-50 p-3 text-sm">{message}</div>}
            {error && <div className="rounded-md border border-red-300 bg-red-50 p-3 text-sm">{error}</div>}

            <section className="rounded-lg border bg-card p-4">
                <div className="flex flex-wrap items-end gap-3">
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Ngày</span>
                        <input
                            className={inputClass}
                            type="date"
                            value={date}
                            onChange={(event) => setDate(event.target.value)}
                        />
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Trạng thái đơn</span>
                        <select
                            className={inputClass}
                            value={status}
                            onChange={(event) => setStatus(event.target.value)}
                        >
                            <option value="">Tất cả</option>
                            {props.options.orderStatuses.map((option) => (
                                <option key={option.key} value={option.key}>
                                    {option.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Khu vực lọc</span>
                        <select
                            className={inputClass}
                            value={areaId}
                            onChange={(event) => setAreaId(event.target.value)}
                        >
                            <option value="">Tất cả khu vực</option>
                            {props.options.areas.map((area) => (
                                <option key={area.id} value={area.id}>
                                    {area.code} - {area.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Trạng thái xe</span>
                        <select
                            className={inputClass}
                            value={vehicleStatus}
                            onChange={(event) => setVehicleStatus(event.target.value)}
                        >
                            <option value="">Tất cả</option>
                            {props.options.vehicleStatuses.map((option) => (
                                <option key={option.key} value={option.key}>
                                    {option.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Loại xe</span>
                        <select
                            className={inputClass}
                            value={vehicleType}
                            onChange={(event) => setVehicleType(event.target.value)}
                        >
                            <option value="">Tất cả</option>
                            {props.options.vehicleTypes.map((option) => (
                                <option key={option.key} value={option.key}>
                                    {option.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Đơn vị xe</span>
                        <select
                            className={inputClass}
                            value={ownership}
                            onChange={(event) => setOwnership(event.target.value)}
                        >
                            <option value="">Tất cả</option>
                            {props.options.ownerships.map((option) => (
                                <option key={option.key} value={option.key}>
                                    {option.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1 text-sm">
                        <span>Tìm kiếm</span>
                        <input
                            className={inputClass}
                            placeholder="Biển số, lái xe, mã chuyến..."
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                        />
                    </label>
                    <button className={buttonClass} type="button" onClick={() => void filter(date, status)}>
                        Lọc
                    </button>
                    <button
                        className={buttonClass}
                        type="button"
                        onClick={() => {
                            setDate(props.today);
                            setStatus('');
                            setAreaId('');
                            setVehicleStatus('');
                            setVehicleType('');
                            setOwnership('');
                            setSearch('');
                            void filter(props.today, '');
                        }}
                    >
                        Hôm nay
                    </button>
                    <span className="text-sm text-muted-foreground">{props.dateLabel}</span>
                </div>
            </section>

            <section className="space-y-3 rounded-lg border bg-card p-4">
                <h2 className="text-lg font-semibold">Danh sách xe</h2>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">Biển số</th>
                                <th className="p-2">Loại xe</th>
                                <th className="p-2">Đơn vị xe</th>
                                <th className="p-2">Lái xe</th>
                                <th className="p-2">Trạng thái</th>
                                <th className="p-2">Chuyến</th>
                                <th className="p-2">Vị trí GPS</th>
                                <th className="p-2">Tốc độ</th>
                                <th className="p-2">Thao tác</th>
                            </tr>
                        </thead>
                        <tbody>
                            {props.vehicles.map((vehicle) => (
                                <tr key={vehicle.id} className="border-b align-top">
                                    <td className="p-2 font-medium">{vehicle.plateNumber}</td>
                                    <td className="p-2">{vehicle.vehicleTypeLabel}</td>
                                    <td className="p-2">{vehicle.ownershipLabel}</td>
                                    <td className="p-2">{vehicle.driverName ?? '—'}</td>
                                    <td className="p-2">{vehicle.statusLabel}</td>
                                    <td className="p-2">
                                        {vehicle.tripCode ?? '—'}
                                        {vehicle.tripStatusLabel ? ` · ${vehicle.tripStatusLabel}` : ''}
                                        {vehicle.orderCode ? ` · Đơn ${vehicle.orderCode}` : ''}
                                    </td>
                                    <td className="p-2">
                                        {vehicle.gpsLat != null && vehicle.gpsLng != null
                                            ? `${vehicle.gpsLat.toFixed(5)}, ${vehicle.gpsLng.toFixed(5)}`
                                            : '—'}
                                        {vehicle.isGpsStale && (
                                            <span className="ml-1 rounded bg-amber-100 px-1.5 py-0.5 text-xs text-amber-800">
                                                GPS cũ
                                            </span>
                                        )}
                                    </td>
                                    <td className="p-2">
                                        {vehicle.gpsSpeed != null ? `${vehicle.gpsSpeed} km/h` : '—'}
                                    </td>
                                    <td className="p-2">
                                        <div className="flex flex-wrap gap-1">
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                onClick={() => void openTripModal(vehicle)}
                                            >
                                                Chuyến
                                            </button>
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                onClick={() => void openGpsModal(vehicle)}
                                            >
                                                GPS
                                            </button>
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                disabled={!vehicle.tripId}
                                                onClick={() => void openTimelineModal(vehicle)}
                                            >
                                                Timeline
                                            </button>
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                disabled={!vehicle.tripId}
                                                onClick={() => void openEditTripModal(vehicle)}
                                            >
                                                Sửa chuyến
                                            </button>
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                disabled={!vehicle.tripId}
                                                onClick={() => setSwapModal({ vehicle, driverId: '' })}
                                            >
                                                Đảo lái
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                            {props.vehicles.length === 0 && (
                                <tr>
                                    <td className="p-3 text-muted-foreground" colSpan={9}>
                                        Không có xe khớp bộ lọc.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className="space-y-3 rounded-lg border bg-card p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="text-lg font-semibold">Kế hoạch điều phối</h2>
                    <div className="flex gap-2">
                        <button className={primaryButtonClass} type="button" onClick={() => setShowCreate(!showCreate)}>
                            Tạo đơn
                        </button>
                        <button className={buttonClass} type="button" onClick={() => setShowEmptyTrip(!showEmptyTrip)}>
                            Tạo chuyến rỗng
                        </button>
                        <button
                            className={primaryButtonClass}
                            type="button"
                            onClick={() =>
                                setBdscModal({
                                    mode: 'create',
                                    tripId: null,
                                    vehicleId: '',
                                    driverId: '',
                                    jobType: 'periodic_maintenance',
                                    plannedDate: props.today,
                                    note: '',
                                    startLocationId: '',
                                    endLocationId: '',
                                })
                            }
                        >
                            Tạo chuyến BDSC
                        </button>
                    </div>
                </div>

                {showCreate && (
                    <form
                        className="grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3"
                        onSubmit={createOrder}
                    >
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Khu vực</span>
                            <select className={inputClass} name="areaId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn khu vực
                                </option>
                                {props.options.areas.map((area) => (
                                    <option key={area.id} value={area.id}>
                                        {area.code} - {area.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Khách hàng</span>
                            <select className={inputClass} name="customerId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn khách hàng
                                </option>
                                {props.options.customers.map((customer) => (
                                    <option key={customer.id} value={customer.id}>
                                        {customer.code} - {customer.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Loại đơn</span>
                            <select className={inputClass} name="orderType" defaultValue="HHHK">
                                <option value="HHHK">HHHK</option>
                                <option value="external">Hàng ngoài</option>
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Điểm lấy</span>
                            <select className={inputClass} name="pickupLocationId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn điểm lấy
                                </option>
                                {props.options.locations.map((location) => (
                                    <option key={location.id} value={location.id}>
                                        {location.code ? `${location.code} - ` : ''}
                                        {location.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Điểm trả</span>
                            <select className={inputClass} name="deliveryLocationId" defaultValue="">
                                <option value="">Không chọn</option>
                                {props.options.locations.map((location) => (
                                    <option key={location.id} value={location.id}>
                                        {location.code ? `${location.code} - ` : ''}
                                        {location.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Tên hàng</span>
                            <input className={inputClass} name="cargoName" />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Số kiện</span>
                            <input className={inputClass} name="totalPackages" type="number" min={0} />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Tổng trọng lượng</span>
                            <input className={inputClass} name="totalWeight" type="number" step="0.01" min={0} />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Ghi chú</span>
                            <input className={inputClass} name="notes" />
                        </label>
                        <div className="flex items-end gap-2 md:col-span-3">
                            <button className={primaryButtonClass} type="submit">
                                Lưu đơn
                            </button>
                            <button className={buttonClass} type="button" onClick={() => setShowCreate(false)}>
                                Đóng
                            </button>
                        </div>
                    </form>
                )}

                {showEmptyTrip && (
                    <form
                        className="grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3"
                        onSubmit={createEmptyTrip}
                    >
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Xe chuyến rỗng</span>
                            <select className={inputClass} name="vehicleId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn xe
                                </option>
                                {props.options.vehicles
                                    .filter((vehicle) => vehicle.isActive)
                                    .map((vehicle) => (
                                        <option key={vehicle.id} value={vehicle.id}>
                                            {vehicle.plateNumber}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Lái xe chuyến rỗng</span>
                            <select className={inputClass} name="driverId" defaultValue="">
                                <option value="">Không chọn (xe thuê ngoài)</option>
                                {props.options.drivers
                                    .filter((driver) => driver.isActive)
                                    .map((driver) => (
                                        <option key={driver.id} value={driver.id}>
                                            {driver.name}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Ghi chú chuyến rỗng</span>
                            <input className={inputClass} name="note" />
                        </label>
                        <div className="flex items-end gap-2 md:col-span-3">
                            <button className={primaryButtonClass} type="submit">
                                Lưu chuyến rỗng
                            </button>
                        </div>
                    </form>
                )}

                {editingOrder && (
                    <form
                        className="grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3"
                        onSubmit={updateOrder}
                    >
                        <h3 className="font-medium md:col-span-3">Sửa đơn {editingOrder.orderCode}</h3>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Khu vực</span>
                            <select className={inputClass} name="areaId" defaultValue={editingOrder.areaId} required>
                                {props.options.areas.map((area) => (
                                    <option key={area.id} value={area.id}>
                                        {area.code} - {area.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Khách hàng</span>
                            <select
                                className={inputClass}
                                name="customerId"
                                defaultValue={editingOrder.customerId}
                                required
                            >
                                {props.options.customers.map((customer) => (
                                    <option key={customer.id} value={customer.id}>
                                        {customer.code} - {customer.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Loại đơn</span>
                            <select className={inputClass} name="orderType" defaultValue={editingOrder.orderType}>
                                <option value="HHHK">HHHK</option>
                                <option value="external">Hàng ngoài</option>
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Tên hàng</span>
                            <input
                                className={inputClass}
                                name="cargoName"
                                defaultValue={editingOrder.cargoName ?? ''}
                            />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Số kiện</span>
                            <input
                                className={inputClass}
                                name="totalPackages"
                                type="number"
                                defaultValue={editingOrder.totalPackages ?? ''}
                            />
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Tổng trọng lượng</span>
                            <input
                                className={inputClass}
                                name="totalWeight"
                                type="number"
                                step="0.01"
                                defaultValue={editingOrder.totalWeight ?? ''}
                            />
                        </label>
                        <label className="flex flex-col gap-1 text-sm md:col-span-3">
                            <span>Ghi chú</span>
                            <input className={inputClass} name="notes" defaultValue={editingOrder.notes ?? ''} />
                        </label>
                        <div className="flex items-end gap-2 md:col-span-3">
                            <button className={primaryButtonClass} type="submit">
                                Lưu thay đổi
                            </button>
                            <button className={buttonClass} type="button" onClick={() => setEditingOrder(null)}>
                                Đóng
                            </button>
                        </div>
                    </form>
                )}

                {assigningOrder && (
                    <form className="flex flex-wrap items-end gap-3 rounded-md border p-3" onSubmit={assignVehicle}>
                        <h3 className="w-full font-medium">Gán xe cho đơn {assigningOrder.orderCode}</h3>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Xe</span>
                            <select className={inputClass} name="vehicleId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn xe
                                </option>
                                {props.options.vehicles
                                    .filter((vehicle) => vehicle.isActive && vehicle.availability === 'available')
                                    .map((vehicle) => (
                                        <option key={vehicle.id} value={vehicle.id}>
                                            {vehicle.plateNumber}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Lái xe</span>
                            <select className={inputClass} name="driverId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn lái xe
                                </option>
                                {props.options.drivers
                                    .filter((driver) => driver.isActive)
                                    .map((driver) => (
                                        <option key={driver.id} value={driver.id}>
                                            {driver.name}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <button className={primaryButtonClass} type="submit">
                            Xác nhận gán
                        </button>
                        <button className={buttonClass} type="button" onClick={() => setAssigningOrder(null)}>
                            Hủy bỏ
                        </button>
                    </form>
                )}

                {reassigningOrder && (
                    <form className="flex flex-wrap items-end gap-3 rounded-md border p-3" onSubmit={reassignVehicle}>
                        <h3 className="w-full font-medium">
                            Đổi xe giữ mã chuyến {reassigningOrder.tripCode ?? ''} cho đơn {reassigningOrder.orderCode}
                        </h3>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Xe mới</span>
                            <select className={inputClass} name="vehicleId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn xe
                                </option>
                                {props.options.vehicles
                                    .filter((vehicle) => vehicle.isActive && vehicle.availability === 'available')
                                    .map((vehicle) => (
                                        <option key={vehicle.id} value={vehicle.id}>
                                            {vehicle.plateNumber}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <label className="flex flex-col gap-1 text-sm">
                            <span>Lái xe mới</span>
                            <select className={inputClass} name="driverId" required defaultValue="">
                                <option value="" disabled>
                                    Chọn lái xe
                                </option>
                                {props.options.drivers
                                    .filter((driver) => driver.isActive)
                                    .map((driver) => (
                                        <option key={driver.id} value={driver.id}>
                                            {driver.name}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <button className={primaryButtonClass} type="submit">
                            Xác nhận đổi xe
                        </button>
                        <button className={buttonClass} type="button" onClick={() => setReassigningOrder(null)}>
                            Hủy bỏ
                        </button>
                    </form>
                )}

                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">Mã đơn</th>
                                <th className="p-2">Khách hàng</th>
                                <th className="p-2">Trạng thái</th>
                                <th className="p-2">Chuyến</th>
                                <th className="p-2">Xe / Lái xe</th>
                                <th className="p-2">Giờ đóng hàng</th>
                                <th className="p-2">Thao tác</th>
                            </tr>
                        </thead>
                        <tbody>
                            {props.orders.map((order) => (
                                <tr key={order.id} className="border-b align-top">
                                    <td className="p-2 font-medium">{order.orderCode}</td>
                                    <td className="p-2">{order.customerName ?? order.customerId}</td>
                                    <td className="p-2">{order.statusLabel}</td>
                                    <td className="p-2">{order.tripCode ?? '—'}</td>
                                    <td className="p-2">
                                        {[order.vehiclePlate, order.driverName].filter(Boolean).join(' · ') || '—'}
                                    </td>
                                    <td className="p-2">{order.plannedLoadingAt ?? '—'}</td>
                                    <td className="p-2">
                                        <div className="flex flex-wrap gap-1">
                                            {order.status === 'draft' && (
                                                <>
                                                    <button
                                                        className={buttonClass}
                                                        type="button"
                                                        onClick={() => setAssigningOrder(order)}
                                                    >
                                                        Gán xe
                                                    </button>
                                                    <button
                                                        className={buttonClass}
                                                        type="button"
                                                        onClick={() =>
                                                            setTransportModal({
                                                                orderId: order.id,
                                                                orderCode: order.orderCode,
                                                                vehicleId: '',
                                                                driverId: '',
                                                            })
                                                        }
                                                    >
                                                        Gán xe &amp; lái
                                                    </button>
                                                </>
                                            )}
                                            {order.status === 'assigned' && (
                                                <button
                                                    className={primaryButtonClass}
                                                    type="button"
                                                    onClick={() => void sendOrder(order)}
                                                >
                                                    Gửi lệnh
                                                </button>
                                            )}
                                            {(order.status === 'assigned' || order.status === 'sent') && (
                                                <>
                                                    <button
                                                        className={buttonClass}
                                                        type="button"
                                                        onClick={() => setReassigningOrder(order)}
                                                    >
                                                        Đổi xe
                                                    </button>
                                                    <button
                                                        className={buttonClass}
                                                        type="button"
                                                        onClick={() => void recallOrder(order)}
                                                    >
                                                        Thu hồi
                                                    </button>
                                                </>
                                            )}
                                            {!['completed', 'cancelled'].includes(order.status) && (
                                                <button
                                                    className={buttonClass}
                                                    type="button"
                                                    onClick={() => void cancelOrder(order)}
                                                >
                                                    Hủy
                                                </button>
                                            )}
                                            {!['completed', 'cancelled'].includes(order.status) && (
                                                <button
                                                    className={buttonClass}
                                                    type="button"
                                                    onClick={() => setEditingOrder(order)}
                                                >
                                                    Sửa
                                                </button>
                                            )}
                                            {order.status === 'draft' && (
                                                <button
                                                    className={buttonClass}
                                                    type="button"
                                                    onClick={() => void deleteDraft(order)}
                                                >
                                                    Xóa nháp
                                                </button>
                                            )}
                                            <button
                                                className={buttonClass}
                                                type="button"
                                                onClick={() => void replicateOrder(order)}
                                            >
                                                Sao chép
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                            {props.orders.length === 0 && (
                                <tr>
                                    <td className="p-3 text-muted-foreground" colSpan={7}>
                                        Không có đơn trong ngày.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className="space-y-3 rounded-lg border bg-card p-4">
                <h2 className="text-lg font-semibold">Kế hoạch BDSC</h2>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">Biển số</th>
                                <th className="p-2">Loại bảo dưỡng</th>
                                <th className="p-2">Ngày dự kiến</th>
                                <th className="p-2">Ghi chú</th>
                                <th className="p-2">Thao tác</th>
                            </tr>
                        </thead>
                        <tbody>
                            {props.plans
                                .filter((plan) => plan.kind === 'bdsc_no_driver')
                                .map((plan) => (
                                    <tr key={`bdsc-${plan.id}`} className="border-b align-top">
                                        <td className="p-2 font-medium">{plan.vehiclePlate ?? `#${plan.vehicleId}`}</td>
                                        <td className="p-2">
                                            {plan.maintenanceTypes.length > 0
                                                ? plan.maintenanceTypes.join(', ')
                                                : 'BDSC'}
                                        </td>
                                        <td className="p-2">{plan.plannedLoadingAt ?? '—'}</td>
                                        <td className="p-2">{plan.note ?? '—'}</td>
                                        <td className="p-2">
                                            <div className="flex flex-wrap gap-1">
                                                <button
                                                    className={buttonClass}
                                                    type="button"
                                                    onClick={() => openEditBdsc(plan)}
                                                >
                                                    Sửa
                                                </button>
                                                <button
                                                    className={primaryButtonClass}
                                                    type="button"
                                                    onClick={() =>
                                                        setBdscModal({
                                                            mode: 'assign_driver',
                                                            tripId: plan.tripId,
                                                            vehicleId: plan.vehicleId ? String(plan.vehicleId) : '',
                                                            driverId: plan.driverId ? String(plan.driverId) : '',
                                                            jobType: 'periodic_maintenance',
                                                            plannedDate: props.today,
                                                            note: plan.note ?? '',
                                                            startLocationId: '',
                                                            endLocationId: '',
                                                        })
                                                    }
                                                >
                                                    Gán lái
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            {props.plans.filter((plan) => plan.kind === 'bdsc_no_driver').length === 0 && (
                                <tr>
                                    <td className="p-3 text-muted-foreground" colSpan={5}>
                                        Không có kế hoạch BDSC nào chưa gán lái.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className="space-y-3 rounded-lg border bg-card p-4">
                <h2 className="text-lg font-semibold">Việc cần xử lý ngay</h2>
                <div className="grid gap-4 md:grid-cols-2">
                    <div className="space-y-2 rounded-md border p-3">
                        <h3 className="font-medium">
                            Chuyến chờ đổi lái ({props.actionRequired.handoverTrips.length})
                        </h3>
                        {props.actionRequired.handoverTrips.map((trip) => (
                            <div key={trip.id} className="rounded-md border p-2 text-sm">
                                <div className="font-semibold">{trip.tripCode}</div>
                                <div>
                                    {trip.vehiclePlate ?? trip.vehicleId} · {trip.statusLabel}
                                </div>
                                {trip.orderCode && <div>Đơn {trip.orderCode}</div>}
                                {trip.driverName && <div>Lái xe: {trip.driverName}</div>}
                            </div>
                        ))}
                        {props.actionRequired.handoverTrips.length === 0 && (
                            <div className="text-sm text-muted-foreground">Không có chuyến chờ đổi lái.</div>
                        )}
                    </div>
                    <div className="space-y-2 rounded-md border p-3">
                        <h3 className="font-medium">
                            Báo sai km đang chờ ({props.actionRequired.pendingKmReports.length})
                        </h3>
                        {props.actionRequired.pendingKmReports.map((report) => (
                            <div key={report.id} className="rounded-md border p-2 text-sm">
                                <div className="font-semibold">{report.tripCode ?? `Chuyến #${report.tripId}`}</div>
                                <div>
                                    Báo {String(report.reportedKm)} km · Hệ thống{' '}
                                    {report.systemKm == null ? '—' : String(report.systemKm)} km
                                </div>
                                {report.vehiclePlate && <div>Xe {report.vehiclePlate}</div>}
                                {report.note && <div>{report.note}</div>}
                            </div>
                        ))}
                        {props.actionRequired.pendingKmReports.length === 0 && (
                            <div className="text-sm text-muted-foreground">Không có báo sai km đang chờ.</div>
                        )}
                    </div>
                </div>
            </section>

            <Dialog open={tripModal !== null} onOpenChange={(open) => !open && setTripModal(null)}>
                <DialogContent className="max-h-[90vh] max-w-4xl overflow-y-auto">
                    <DialogHeader>
                        <DialogTitle>Chuyến của xe {tripModal?.vehicle.plateNumber ?? ''}</DialogTitle>
                        <DialogDescription>Danh sách chuyến của xe trong ngày.</DialogDescription>
                    </DialogHeader>
                    {tripModal && (
                        <div className="overflow-x-auto rounded-md border">
                            <table className="w-full text-left text-sm">
                                <thead>
                                    <tr className="border-b bg-muted/40">
                                        <th className="p-2">Mã chuyến</th>
                                        <th className="p-2">Trạng thái</th>
                                        <th className="p-2">Lái xe</th>
                                        <th className="p-2">Đơn</th>
                                        <th className="p-2">Bắt đầu</th>
                                        <th className="p-2">Ghi chú</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {tripModal.data.trips.map((trip) => (
                                        <tr key={trip.id} className="border-b">
                                            <td className="p-2 font-medium">{trip.tripCode}</td>
                                            <td className="p-2">{trip.statusLabel}</td>
                                            <td className="p-2">{trip.driverName ?? '—'}</td>
                                            <td className="p-2">
                                                {trip.orderCode ?? '—'}
                                                {trip.customerName ? ` · ${trip.customerName}` : ''}
                                            </td>
                                            <td className="p-2">{trip.startedAt ?? trip.plannedAt ?? '—'}</td>
                                            <td className="p-2">{trip.note ?? '—'}</td>
                                        </tr>
                                    ))}
                                    {tripModal.data.trips.length === 0 && (
                                        <tr>
                                            <td className="p-3 text-muted-foreground" colSpan={6}>
                                                Xe chưa có chuyến nào.
                                            </td>
                                        </tr>
                                    )}
                                </tbody>
                            </table>
                        </div>
                    )}
                    <DialogFooter>
                        <button className={buttonClass} type="button" onClick={() => setTripModal(null)}>
                            Đóng
                        </button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            <Dialog open={gpsModal !== null} onOpenChange={(open) => !open && setGpsModal(null)}>
                <DialogContent className="max-w-xl">
                    <DialogHeader>
                        <DialogTitle>Vị trí GPS xe {gpsModal?.vehicle.plateNumber ?? ''}</DialogTitle>
                        <DialogDescription>Vị trí mới nhất do thiết bị GPS gửi về.</DialogDescription>
                    </DialogHeader>
                    {gpsModal && (
                        <div className="space-y-2 text-sm">
                            <div>
                                Tọa độ:{' '}
                                {gpsModal.data.lat != null && gpsModal.data.lng != null
                                    ? `${gpsModal.data.lat.toFixed(6)}, ${gpsModal.data.lng.toFixed(6)}`
                                    : 'Chưa có vị trí'}
                            </div>
                            <div>
                                Tốc độ: {gpsModal.data.speed_kmh != null ? `${gpsModal.data.speed_kmh} km/h` : '—'}
                            </div>
                            <div>Thời điểm ghi nhận: {gpsModal.data.recorded_at ?? '—'}</div>
                            {gpsModal.data.is_stale && (
                                <div className="rounded-md border border-amber-300 bg-amber-50 p-2 text-amber-800">
                                    Tín hiệu GPS cũ (&gt; {props.gpsStaleMinutes} phút).
                                </div>
                            )}
                        </div>
                    )}
                    <DialogFooter>
                        <button className={buttonClass} type="button" onClick={() => setGpsModal(null)}>
                            Đóng
                        </button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            <Dialog open={timelineModal !== null} onOpenChange={(open) => !open && setTimelineModal(null)}>
                <DialogContent className="max-h-[90vh] max-w-4xl overflow-y-auto">
                    <DialogHeader>
                        <DialogTitle>Hành trình chuyến {timelineModal?.tripCode ?? ''}</DialogTitle>
                        <DialogDescription>Các mốc hành trình và thời gian điều chỉnh của chuyến.</DialogDescription>
                    </DialogHeader>
                    {timelineModal && (
                        <div className="space-y-3 text-sm">
                            <div>
                                Xe {timelineModal.vehiclePlate ?? '—'} • Lái xe {timelineModal.driverName ?? '—'} •{' '}
                                {timelineModal.statusLabel}
                            </div>
                            <ul className="space-y-2">
                                {timelineModal.checkpoints.map((checkpoint) => (
                                    <li key={checkpoint.id} className="rounded-md border p-2">
                                        <div className="font-medium">
                                            {checkpoint.checkpointTypeLabel}
                                            {checkpoint.stopLabel ? ` · ${checkpoint.stopLabel}` : ''}
                                        </div>
                                        <div>
                                            Gốc: {checkpoint.occurredAt}
                                            {checkpoint.adjustedAt ? ` • Điều chỉnh: ${checkpoint.adjustedAt}` : ''}
                                        </div>
                                        <div>
                                            Km: {checkpoint.kmReading ?? '—'}
                                            {checkpoint.driverName ? ` • Lái xe: ${checkpoint.driverName}` : ''}
                                        </div>
                                        {checkpoint.note && <div>Ghi chú: {checkpoint.note}</div>}
                                    </li>
                                ))}
                                {timelineModal.checkpoints.length === 0 && (
                                    <li className="text-muted-foreground">Chưa có mốc hành trình.</li>
                                )}
                            </ul>
                        </div>
                    )}
                    <DialogFooter>
                        <button className={buttonClass} type="button" onClick={() => setTimelineModal(null)}>
                            Đóng
                        </button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            <Dialog open={editTripModal !== null} onOpenChange={(open) => !open && setEditTripModal(null)}>
                <DialogContent className="max-h-[90vh] max-w-3xl overflow-y-auto">
                    <DialogHeader>
                        <DialogTitle>Sửa chuyến và mốc</DialogTitle>
                        <DialogDescription>Cập nhật ghi chú, giờ dự kiến và giờ điều chỉnh các mốc.</DialogDescription>
                    </DialogHeader>
                    {editTripModal && (
                        <form onSubmit={submitEditTrip} className="space-y-3">
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Giờ dự kiến</span>
                                <input
                                    className={inputClass}
                                    placeholder="2026-12-26T08:00:00+07:00"
                                    value={editTripModal.plannedAt}
                                    onChange={(event) =>
                                        setEditTripModal((state) =>
                                            state ? { ...state, plannedAt: event.target.value } : state,
                                        )
                                    }
                                />
                            </label>
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Ghi chú chuyến</span>
                                <input
                                    className={inputClass}
                                    value={editTripModal.note}
                                    onChange={(event) =>
                                        setEditTripModal((state) =>
                                            state ? { ...state, note: event.target.value } : state,
                                        )
                                    }
                                />
                            </label>
                            <div className="space-y-2">
                                <div className="text-sm font-medium">Mốc hành trình</div>
                                {editTripModal.checkpoints.map((checkpoint) => (
                                    <div
                                        key={checkpoint.checkpointId}
                                        className="grid gap-2 rounded-md border p-2 sm:grid-cols-2"
                                    >
                                        <div className="text-sm font-medium sm:col-span-2">{checkpoint.label}</div>
                                        <input
                                            className={inputClass}
                                            placeholder="Giờ điều chỉnh"
                                            aria-label={`Giờ điều chỉnh ${checkpoint.label}`}
                                            value={checkpoint.adjustedAt}
                                            onChange={(event) =>
                                                setEditTripModal((state) =>
                                                    state
                                                        ? {
                                                              ...state,
                                                              checkpoints: state.checkpoints.map((item) =>
                                                                  item.checkpointId === checkpoint.checkpointId
                                                                      ? { ...item, adjustedAt: event.target.value }
                                                                      : item,
                                                              ),
                                                          }
                                                        : state,
                                                )
                                            }
                                        />
                                        <input
                                            className={inputClass}
                                            placeholder="Số km"
                                            aria-label={`Số km ${checkpoint.label}`}
                                            value={checkpoint.kmReading}
                                            onChange={(event) =>
                                                setEditTripModal((state) =>
                                                    state
                                                        ? {
                                                              ...state,
                                                              checkpoints: state.checkpoints.map((item) =>
                                                                  item.checkpointId === checkpoint.checkpointId
                                                                      ? { ...item, kmReading: event.target.value }
                                                                      : item,
                                                              ),
                                                          }
                                                        : state,
                                                )
                                            }
                                        />
                                    </div>
                                ))}
                            </div>
                            <DialogFooter>
                                <button className={buttonClass} type="button" onClick={() => setEditTripModal(null)}>
                                    Đóng
                                </button>
                                <button className={primaryButtonClass} type="submit">
                                    Lưu thay đổi
                                </button>
                            </DialogFooter>
                        </form>
                    )}
                </DialogContent>
            </Dialog>

            <Dialog open={swapModal !== null} onOpenChange={(open) => !open && setSwapModal(null)}>
                <DialogContent className="max-w-lg">
                    <DialogHeader>
                        <DialogTitle>Đảo lái {swapModal?.vehicle.plateNumber ?? ''}</DialogTitle>
                        <DialogDescription>Chọn tài xế mới cho chuyến đang chờ đổi lái.</DialogDescription>
                    </DialogHeader>
                    {swapModal && (
                        <form onSubmit={submitSwap} className="space-y-3">
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Lái xe mới</span>
                                <select
                                    className={inputClass}
                                    required
                                    value={swapModal.driverId}
                                    onChange={(event) =>
                                        setSwapModal((state) =>
                                            state ? { ...state, driverId: event.target.value } : state,
                                        )
                                    }
                                >
                                    <option value="">Chọn lái xe</option>
                                    {props.options.drivers
                                        .filter((driver) => driver.isActive)
                                        .map((driver) => (
                                            <option key={driver.id} value={driver.id}>
                                                {driver.name}
                                            </option>
                                        ))}
                                </select>
                            </label>
                            <DialogFooter>
                                <button className={buttonClass} type="button" onClick={() => setSwapModal(null)}>
                                    Hủy
                                </button>
                                <button className={primaryButtonClass} type="submit">
                                    Xác nhận đảo lái
                                </button>
                            </DialogFooter>
                        </form>
                    )}
                </DialogContent>
            </Dialog>

            <Dialog open={transportModal !== null} onOpenChange={(open) => !open && setTransportModal(null)}>
                <DialogContent className="max-w-lg">
                    <DialogHeader>
                        <DialogTitle>Gán xe &amp; lái</DialogTitle>
                        <DialogDescription>
                            Gán phương tiện và lái xe cho đơn {transportModal?.orderCode ?? ''}.
                        </DialogDescription>
                    </DialogHeader>
                    {transportModal && (
                        <form onSubmit={submitTransport} className="space-y-3">
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Xe</span>
                                <select
                                    className={inputClass}
                                    required
                                    value={transportModal.vehicleId}
                                    onChange={(event) =>
                                        setTransportModal((state) =>
                                            state ? { ...state, vehicleId: event.target.value } : state,
                                        )
                                    }
                                >
                                    <option value="">Chọn xe</option>
                                    {props.options.vehicles
                                        .filter((vehicle) => vehicle.isActive)
                                        .map((vehicle) => (
                                            <option key={vehicle.id} value={vehicle.id}>
                                                {vehicle.plateNumber}
                                            </option>
                                        ))}
                                </select>
                            </label>
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Lái xe</span>
                                <select
                                    className={inputClass}
                                    required
                                    value={transportModal.driverId}
                                    onChange={(event) =>
                                        setTransportModal((state) =>
                                            state ? { ...state, driverId: event.target.value } : state,
                                        )
                                    }
                                >
                                    <option value="">Chọn lái xe</option>
                                    {props.options.drivers
                                        .filter((driver) => driver.isActive)
                                        .map((driver) => (
                                            <option key={driver.id} value={driver.id}>
                                                {driver.name}
                                            </option>
                                        ))}
                                </select>
                            </label>
                            <DialogFooter>
                                <button className={buttonClass} type="button" onClick={() => setTransportModal(null)}>
                                    Hủy
                                </button>
                                <button className={primaryButtonClass} type="submit">
                                    Gán và gửi
                                </button>
                            </DialogFooter>
                        </form>
                    )}
                </DialogContent>
            </Dialog>

            <Dialog open={bdscModal !== null} onOpenChange={(open) => !open && setBdscModal(null)}>
                <DialogContent className="max-h-[90vh] max-w-2xl overflow-y-auto">
                    <DialogHeader>
                        <DialogTitle>
                            {bdscModal?.mode === 'create'
                                ? 'Tạo chuyến BDSC'
                                : bdscModal?.mode === 'edit'
                                  ? 'Sửa chuyến BDSC'
                                  : 'Gán lái chuyến BDSC'}
                        </DialogTitle>
                        <DialogDescription>
                            Lập kế hoạch đưa xe đi bảo dưỡng, sửa chữa hoặc đăng kiểm.
                        </DialogDescription>
                    </DialogHeader>
                    {bdscModal && (
                        <form onSubmit={submitBdsc} className="grid gap-3 sm:grid-cols-2">
                            {bdscModal.mode !== 'assign_driver' && (
                                <label className="flex flex-col gap-1 text-sm">
                                    <span>Xe</span>
                                    <select
                                        className={inputClass}
                                        required
                                        value={bdscModal.vehicleId}
                                        onChange={(event) =>
                                            setBdscModal((state) =>
                                                state ? { ...state, vehicleId: event.target.value } : state,
                                            )
                                        }
                                    >
                                        <option value="">Chọn xe</option>
                                        {props.options.vehicles
                                            .filter((vehicle) => vehicle.isActive)
                                            .map((vehicle) => (
                                                <option key={vehicle.id} value={vehicle.id}>
                                                    {vehicle.plateNumber}
                                                </option>
                                            ))}
                                    </select>
                                </label>
                            )}
                            {bdscModal.mode !== 'assign_driver' && (
                                <label className="flex flex-col gap-1 text-sm">
                                    <span>Loại bảo dưỡng</span>
                                    <select
                                        className={inputClass}
                                        value={bdscModal.jobType}
                                        onChange={(event) =>
                                            setBdscModal((state) =>
                                                state ? { ...state, jobType: event.target.value } : state,
                                            )
                                        }
                                    >
                                        <option value="periodic_maintenance">Bảo dưỡng định kỳ</option>
                                        <option value="repair">Sửa chữa</option>
                                        <option value="inspection">Kiểm tra</option>
                                        <option value="registration">Đăng kiểm</option>
                                        <option value="insurance">Bảo hiểm</option>
                                    </select>
                                </label>
                            )}
                            {bdscModal.mode !== 'assign_driver' && (
                                <label className="flex flex-col gap-1 text-sm">
                                    <span>Ngày dự kiến</span>
                                    <input
                                        className={inputClass}
                                        type="date"
                                        value={bdscModal.plannedDate}
                                        onChange={(event) =>
                                            setBdscModal((state) =>
                                                state ? { ...state, plannedDate: event.target.value } : state,
                                            )
                                        }
                                    />
                                </label>
                            )}
                            <label className="flex flex-col gap-1 text-sm">
                                <span>Lái xe</span>
                                <select
                                    className={inputClass}
                                    required={bdscModal.mode === 'assign_driver'}
                                    value={bdscModal.driverId}
                                    onChange={(event) =>
                                        setBdscModal((state) =>
                                            state ? { ...state, driverId: event.target.value } : state,
                                        )
                                    }
                                >
                                    <option value="">
                                        {bdscModal.mode === 'assign_driver' ? 'Chọn lái xe' : 'Không chọn'}
                                    </option>
                                    {props.options.drivers
                                        .filter((driver) => driver.isActive)
                                        .map((driver) => (
                                            <option key={driver.id} value={driver.id}>
                                                {driver.name}
                                            </option>
                                        ))}
                                </select>
                            </label>
                            {bdscModal.mode !== 'assign_driver' && (
                                <>
                                    <label className="flex flex-col gap-1 text-sm">
                                        <span>Điểm đầu</span>
                                        <select
                                            className={inputClass}
                                            value={bdscModal.startLocationId}
                                            onChange={(event) =>
                                                setBdscModal((state) =>
                                                    state ? { ...state, startLocationId: event.target.value } : state,
                                                )
                                            }
                                        >
                                            <option value="">Không chọn</option>
                                            {props.options.locations.map((location) => (
                                                <option key={location.id} value={location.id}>
                                                    {location.name}
                                                </option>
                                            ))}
                                        </select>
                                    </label>
                                    <label className="flex flex-col gap-1 text-sm">
                                        <span>Điểm cuối</span>
                                        <select
                                            className={inputClass}
                                            value={bdscModal.endLocationId}
                                            onChange={(event) =>
                                                setBdscModal((state) =>
                                                    state ? { ...state, endLocationId: event.target.value } : state,
                                                )
                                            }
                                        >
                                            <option value="">Không chọn</option>
                                            {props.options.locations.map((location) => (
                                                <option key={location.id} value={location.id}>
                                                    {location.name}
                                                </option>
                                            ))}
                                        </select>
                                    </label>
                                    <label className="flex flex-col gap-1 text-sm sm:col-span-2">
                                        <span>Ghi chú</span>
                                        <input
                                            className={inputClass}
                                            value={bdscModal.note}
                                            onChange={(event) =>
                                                setBdscModal((state) =>
                                                    state ? { ...state, note: event.target.value } : state,
                                                )
                                            }
                                        />
                                    </label>
                                </>
                            )}
                            <DialogFooter className="sm:col-span-2">
                                <button className={buttonClass} type="button" onClick={() => setBdscModal(null)}>
                                    Hủy
                                </button>
                                <button className={primaryButtonClass} type="submit">
                                    {bdscModal.mode === 'create'
                                        ? 'Lưu kế hoạch BDSC'
                                        : bdscModal.mode === 'edit'
                                          ? 'Lưu thay đổi'
                                          : 'Gán lái và gửi lệnh'}
                                </button>
                            </DialogFooter>
                        </form>
                    )}
                </DialogContent>
            </Dialog>
        </div>
    );
}
