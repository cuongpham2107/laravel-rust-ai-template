import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';

import MapCanvas, { type MapMarker } from '../../components/MapCanvas';
import type { PublicVehicleCard, SharedProps } from '../../types/tracking';

interface Props {
    vehicles: PublicVehicleCard[];
    positionsUrl: string;
    routeUrlBase: string;
}

function statusLabel(status: string | null | undefined): string {
    switch (status) {
        case 'started':
            return 'Đã xuất phát';
        case 'delivering':
            return 'Đang giao';
        case 'delivered':
            return 'Đã giao';
        case 'handover':
            return 'Chờ bàn giao';
        default:
            return 'Chưa có chuyến';
    }
}

export default function GoogleMapTracking({ vehicles: initialVehicles, positionsUrl, routeUrlBase }: Props) {
    const { googleMapsKey } = usePage<SharedProps>().props;
    const [vehicles, setVehicles] = useState(initialVehicles);
    const [selectedVehicle, setSelectedVehicle] = useState<number | null>(null);
    const [routePoints, setRoutePoints] = useState<[number, number][]>([]);

    useEffect(() => {
        const timer = window.setInterval(() => {
            void fetch(positionsUrl, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : null))
                .then((data: { vehicles?: PublicVehicleCard[] } | null) => {
                    if (data?.vehicles) setVehicles(data.vehicles);
                });
        }, 15000);
        return () => window.clearInterval(timer);
    }, [positionsUrl]);

    const markers: MapMarker[] = useMemo(
        () =>
            vehicles.flatMap((vehicle) =>
                vehicle.position
                    ? [
                          {
                              lat: vehicle.position.lat,
                              lng: vehicle.position.lng,
                              label: `${vehicle.plate_number} · ${statusLabel(vehicle.current_trip_status)} · ${vehicle.driver_name ?? 'Chưa có lái xe'}`,
                              stale: vehicle.is_stale,
                          },
                      ]
                    : [],
            ),
        [vehicles],
    );

    const running = vehicles.filter((vehicle) => vehicle.current_trip_status);
    const staleCount = vehicles.filter((vehicle) => vehicle.is_stale).length;
    const onlineCount = vehicles.filter((vehicle) => vehicle.position && !vehicle.is_stale).length;
    const center = markers[0]
        ? ([markers[0].lat, markers[0].lng] as [number, number])
        : ([21.0285, 105.8542] as [number, number]);

    async function selectVehicle(vehicleId: number) {
        setSelectedVehicle(vehicleId);
        setRoutePoints([]);
        const response = await fetch(`${routeUrlBase}/${vehicleId}`, { headers: { Accept: 'application/json' } });
        if (!response.ok) return;
        const data = (await response.json()) as { coordinates?: [number, number][] };
        setRoutePoints(data.coordinates ?? []);
    }

    return (
        <>
            <Head title="Bản đồ theo dõi đội xe" />
            <main className="mx-auto max-w-7xl space-y-4 p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Theo dõi đội xe trực tiếp</h1>
                        <p className="text-sm text-slate-500">Vị trí GPS mới nhất, cảnh báo khi quá 15 phút.</p>
                    </div>
                    <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                        Về bảng điều khiển
                    </Link>
                </div>

                <section data-testid="google-map-stats-overview" className="grid gap-3 sm:grid-cols-4">
                    <div className="rounded-lg border border-slate-200 p-4">
                        <p className="text-sm text-slate-500">Tổng xe</p>
                        <p className="text-2xl font-semibold">{vehicles.length}</p>
                    </div>
                    <div className="rounded-lg border border-slate-200 p-4">
                        <p className="text-sm text-slate-500">GPS trực tuyến</p>
                        <p className="text-2xl font-semibold text-emerald-600">{onlineCount}</p>
                    </div>
                    <div className="rounded-lg border border-slate-200 p-4">
                        <p className="text-sm text-slate-500">GPS cũ (&gt;15 phút)</p>
                        <p className="text-2xl font-semibold text-amber-600">{staleCount}</p>
                    </div>
                    <div className="rounded-lg border border-slate-200 p-4">
                        <p className="text-sm text-slate-500">Xe đang chạy</p>
                        <p className="text-2xl font-semibold text-blue-600">{running.length}</p>
                    </div>
                </section>

                <label className="flex flex-wrap items-center gap-2 text-sm text-slate-600">
                    Chọn chuyến đang chạy để vẽ tuyến OSRM:
                    <select
                        className="rounded border border-slate-300 px-2 py-1 text-slate-900"
                        value={selectedVehicle ?? ''}
                        onChange={(event) => {
                            const value = event.target.value;
                            if (value) void selectVehicle(Number(value));
                        }}
                    >
                        <option value="">— Chọn xe —</option>
                        {running.map((vehicle) => (
                            <option key={vehicle.vehicle_id} value={vehicle.vehicle_id}>
                                {vehicle.plate_number} · {statusLabel(vehicle.current_trip_status)}
                            </option>
                        ))}
                    </select>
                </label>

                <MapCanvas apiKey={googleMapsKey} center={center} markers={markers} polyline={routePoints} />

                <div className="overflow-x-auto rounded-lg border border-slate-200">
                    <table className="min-w-full text-sm">
                        <thead className="bg-slate-50 text-left text-slate-600">
                            <tr>
                                <th className="px-3 py-2">Biển số</th>
                                <th className="px-3 py-2">Lái xe</th>
                                <th className="px-3 py-2">Trạng thái chuyến</th>
                                <th className="px-3 py-2">GPS</th>
                                <th className="px-3 py-2">Cập nhật</th>
                            </tr>
                        </thead>
                        <tbody>
                            {vehicles.map((vehicle) => (
                                <tr key={vehicle.vehicle_id} className="border-t border-slate-100">
                                    <td className="px-3 py-2 font-medium">{vehicle.plate_number}</td>
                                    <td className="px-3 py-2">{vehicle.driver_name ?? ''}</td>
                                    <td className="px-3 py-2">{statusLabel(vehicle.current_trip_status)}</td>
                                    <td className="px-3 py-2">
                                        {vehicle.position
                                            ? vehicle.is_stale
                                                ? `Cũ · ${vehicle.position.recorded_at}`
                                                : `Trực tuyến · ${vehicle.position.recorded_at}`
                                            : 'Chưa có GPS'}
                                    </td>
                                    <td className="px-3 py-2">
                                        {vehicle.position
                                            ? `${vehicle.position.lat.toFixed(5)}, ${vehicle.position.lng.toFixed(5)}`
                                            : ''}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </main>
        </>
    );
}
