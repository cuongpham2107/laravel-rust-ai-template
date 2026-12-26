import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';

import MapCanvas, { type MapMarker } from '../../components/MapCanvas';
import type { PublicVehicleCard, SharedProps } from '../../types/tracking';

interface GoogleMapStats {
    moving_vehicles: number;
    stopped_vehicles: number;
    stale_gps_vehicles: number;
    active_trips: number;
}

interface Props {
    vehicles: PublicVehicleCard[];
    stats: GoogleMapStats;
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

function GoogleMapStatsOverview({ stats }: { stats: GoogleMapStats }) {
    return (
        <section data-testid="google-map-stats-overview" className="space-y-3">
            <h2 className="text-base font-semibold text-slate-900">Thống kê giám sát phương tiện</h2>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <div className="rounded-lg border border-slate-200 p-4">
                    <p className="text-sm text-slate-500">Xe đang chạy</p>
                    <p data-testid="stat-moving-vehicles" className="text-2xl font-semibold text-blue-600">
                        {stats.moving_vehicles}
                    </p>
                </div>
                <div className="rounded-lg border border-slate-200 p-4">
                    <p className="text-sm text-slate-500">Xe dừng</p>
                    <p data-testid="stat-stopped-vehicles" className="text-2xl font-semibold text-slate-700">
                        {stats.stopped_vehicles}
                    </p>
                </div>
                <div className="rounded-lg border border-slate-200 p-4">
                    <p className="text-sm text-slate-500">Mất tín hiệu GPS (&gt;15 phút)</p>
                    <p data-testid="stat-stale-gps" className="text-2xl font-semibold text-amber-600">
                        {stats.stale_gps_vehicles}
                    </p>
                </div>
                <div className="rounded-lg border border-slate-200 p-4">
                    <p className="text-sm text-slate-500">Chuyến đang chạy</p>
                    <p data-testid="stat-active-trips" className="text-2xl font-semibold text-emerald-600">
                        {stats.active_trips}
                    </p>
                </div>
            </div>
        </section>
    );
}

export default function GoogleMapTracking({
    vehicles: initialVehicles,
    stats: initialStats,
    positionsUrl,
    routeUrlBase,
}: Props) {
    const { googleMapsKey } = usePage<SharedProps>().props;
    const [vehicles, setVehicles] = useState(initialVehicles);
    const [stats, setStats] = useState(initialStats);
    const [selectedVehicle, setSelectedVehicle] = useState<number | null>(null);
    const [routePoints, setRoutePoints] = useState<[number, number][]>([]);
    const [search, setSearch] = useState('');
    const [statusFilter, setStatusFilter] = useState('all');

    useEffect(() => {
        const timer = window.setInterval(() => {
            void fetch(positionsUrl, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : null))
                .then((data: { vehicles?: PublicVehicleCard[]; stats?: GoogleMapStats } | null) => {
                    if (data?.vehicles) setVehicles(data.vehicles);
                    if (data?.stats) setStats(data.stats);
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

    const filteredVehicles = useMemo(() => {
        const keyword = search.trim().toLowerCase();
        return vehicles.filter((vehicle) => {
            const matchesKeyword =
                keyword.length === 0 ||
                vehicle.plate_number.toLowerCase().includes(keyword) ||
                (vehicle.driver_name ?? '').toLowerCase().includes(keyword);
            const matchesStatus =
                statusFilter === 'all' ||
                (statusFilter === 'running' && vehicle.current_trip_status != null) ||
                (statusFilter === 'stale' && vehicle.is_stale) ||
                (statusFilter === 'online' && vehicle.position != null && !vehicle.is_stale) ||
                (statusFilter === 'no_gps' && vehicle.position == null);
            return matchesKeyword && matchesStatus;
        });
    }, [vehicles, search, statusFilter]);

    const selected = vehicles.find((vehicle) => vehicle.vehicle_id === selectedVehicle) ?? null;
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

                <GoogleMapStatsOverview stats={stats} />

                <div className="grid gap-4 lg:grid-cols-[320px_minmax(0,1fr)]">
                    <aside data-testid="vehicle-sidebar" className="space-y-3 rounded-lg border border-slate-200 p-4">
                        <label className="flex flex-col text-sm text-slate-700">
                            Tìm xe
                            <input
                                type="search"
                                value={search}
                                onChange={(event) => setSearch(event.target.value)}
                                placeholder="Biển số hoặc lái xe"
                                className="mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900"
                            />
                        </label>
                        <label className="flex flex-col text-sm text-slate-700">
                            Lọc trạng thái
                            <select
                                value={statusFilter}
                                onChange={(event) => setStatusFilter(event.target.value)}
                                className="mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900"
                            >
                                <option value="all">Tất cả</option>
                                <option value="running">Đang chạy</option>
                                <option value="stale">Mất tín hiệu GPS</option>
                                <option value="online">GPS trực tuyến</option>
                                <option value="no_gps">Chưa có GPS</option>
                            </select>
                        </label>
                        <ul className="max-h-96 space-y-1 overflow-y-auto">
                            {filteredVehicles.map((vehicle) => (
                                <li key={vehicle.vehicle_id}>
                                    <button
                                        type="button"
                                        onClick={() => void selectVehicle(vehicle.vehicle_id)}
                                        className={`w-full rounded border px-2 py-1.5 text-left text-sm ${
                                            selectedVehicle === vehicle.vehicle_id
                                                ? 'border-blue-400 bg-blue-50'
                                                : 'border-slate-200 hover:bg-slate-50'
                                        }`}
                                    >
                                        <span className="block font-medium text-slate-900">{vehicle.plate_number}</span>
                                        <span className="block text-xs text-slate-500">
                                            {vehicle.driver_name ?? 'Chưa có lái xe'} ·{' '}
                                            {statusLabel(vehicle.current_trip_status)}
                                            {vehicle.is_stale ? ' · GPS cũ' : ''}
                                        </span>
                                    </button>
                                </li>
                            ))}
                            {filteredVehicles.length === 0 && (
                                <li className="py-3 text-center text-sm text-slate-500">Không có xe phù hợp.</li>
                            )}
                        </ul>
                    </aside>

                    <div className="space-y-3">
                        <MapCanvas apiKey={googleMapsKey} center={center} markers={markers} polyline={routePoints} />

                        {selected && (
                            <section
                                role="dialog"
                                aria-label="Chi tiết xe"
                                className="rounded-lg border border-slate-200 p-4"
                            >
                                <div className="flex items-start justify-between gap-3">
                                    <h2 className="text-base font-semibold text-slate-900">
                                        Chi tiết xe {selected.plate_number}
                                    </h2>
                                    <button
                                        type="button"
                                        onClick={() => setSelectedVehicle(null)}
                                        className="rounded border border-slate-300 px-2 py-1 text-xs text-slate-700 hover:bg-slate-50"
                                    >
                                        Đóng chi tiết
                                    </button>
                                </div>
                                <dl className="mt-2 grid gap-2 text-sm sm:grid-cols-2">
                                    <div>
                                        <dt className="text-slate-500">Lái xe</dt>
                                        <dd>{selected.driver_name ?? 'Chưa có lái xe'}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-slate-500">Trạng thái chuyến</dt>
                                        <dd>{statusLabel(selected.current_trip_status)}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-slate-500">Trạng thái xe</dt>
                                        <dd>{selected.availability}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-slate-500">GPS</dt>
                                        <dd>
                                            {selected.position
                                                ? `${selected.position.lat.toFixed(5)}, ${selected.position.lng.toFixed(5)} · ${selected.is_stale ? 'Cũ' : 'Trực tuyến'} · ${selected.position.recorded_at}`
                                                : 'Chưa có GPS'}
                                        </dd>
                                    </div>
                                </dl>
                            </section>
                        )}
                    </div>
                </div>
            </main>
        </>
    );
}
