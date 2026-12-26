import type { CustomPageProps } from '@halogenhq/core';
import { errorMessage, requestJson } from '@halogenhq/core';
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

interface DispatchBoardProps {
    date: string;
    dateLabel: string;
    today: string;
    statusFilter: string | null;
    orders: DispatchOrderRow[];
    vehicleGroups: VehicleCardGroup[];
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

    const filter = async (nextDate: string, nextStatus: string) => {
        router.get(
            window.location.pathname,
            {
                date: nextDate || undefined,
                status: nextStatus || undefined,
            },
            { only: ['props'], preserveState: true, preserveScroll: true },
        );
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
                    <button className={buttonClass} type="button" onClick={() => void filter(date, status)}>
                        Lọc
                    </button>
                    <button
                        className={buttonClass}
                        type="button"
                        onClick={() => {
                            setDate(props.today);
                            setStatus('');
                            void filter(props.today, '');
                        }}
                    >
                        Hôm nay
                    </button>
                    <span className="text-sm text-muted-foreground">{props.dateLabel}</span>
                </div>
            </section>

            <section className="space-y-3 rounded-lg border bg-card p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="text-lg font-semibold">Kế hoạch đơn</h2>
                    <div className="flex gap-2">
                        <button className={primaryButtonClass} type="button" onClick={() => setShowCreate(!showCreate)}>
                            Tạo đơn
                        </button>
                        <button className={buttonClass} type="button" onClick={() => setShowEmptyTrip(!showEmptyTrip)}>
                            Tạo chuyến rỗng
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
                                                <button
                                                    className={buttonClass}
                                                    type="button"
                                                    onClick={() => setAssigningOrder(order)}
                                                >
                                                    Gán xe
                                                </button>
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
                <h2 className="text-lg font-semibold">Thẻ xe</h2>
                <div className="grid gap-4 md:grid-cols-3">
                    {props.vehicleGroups.map((group) => (
                        <div key={group.key} className="space-y-2 rounded-md border p-3">
                            <h3 className="font-medium">
                                {group.label} ({group.vehicles.length})
                            </h3>
                            {group.vehicles.map((vehicle) => (
                                <div key={vehicle.id} className="rounded-md border p-2 text-sm">
                                    <div className="font-semibold">{vehicle.plateNumber}</div>
                                    <div>{vehicle.availabilityLabel}</div>
                                    {vehicle.driverName && <div>Lái xe: {vehicle.driverName}</div>}
                                    {vehicle.tripCode && (
                                        <div>
                                            Chuyến {vehicle.tripCode} · {vehicle.tripStatusLabel}
                                        </div>
                                    )}
                                    {vehicle.orderCode && <div>Đơn {vehicle.orderCode}</div>}
                                </div>
                            ))}
                            {group.vehicles.length === 0 && (
                                <div className="text-sm text-muted-foreground">Không có xe.</div>
                            )}
                        </div>
                    ))}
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
        </div>
    );
}
