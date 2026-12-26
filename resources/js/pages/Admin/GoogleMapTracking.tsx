import { Head, Link, router } from '@inertiajs/react';
import * as L from 'leaflet';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

interface GoogleMapStats {
    moving_vehicles?: number;
    stopped_vehicles?: number;
    stale_gps_vehicles: number;
    active_trips?: number;
    total_vehicles: number;
    running_count: number;
    available_count: number;
    maintenance_count: number;
    off_count: number;
}

interface MapGpsPoint {
    lat: number;
    lng: number;
    speed?: number | null;
    direction?: number | null;
    address?: string | null;
    recorded_at: string;
    is_stale: boolean;
}

interface MapVehicleCard {
    vehicle_id: number;
    plate_number: string;
    vehicle_type?: string;
    ownership?: string;
    availability: string;
    driver_name?: string | null;
    driver_phone?: string | null;
    current_trip_status?: string | null;
    trip_code?: string | null;
    route_summary?: string | null;
    speed?: number | null;
    address?: string | null;
    last_gps_update?: string | null;
    position?: MapGpsPoint | null;
    is_stale: boolean;
}

interface Props {
    vehicles: MapVehicleCard[];
    stats: GoogleMapStats;
    fleet_scope?: string;
    positionsUrl: string;
    routeUrlBase: string;
}

type VehicleStatus = 'running' | 'available' | 'maintenance' | 'off';
type StatusFilter = 'all' | VehicleStatus;

const STATUS_META: Record<VehicleStatus, { label: string; color: string; badge: string }> = {
    running: {
        label: 'Đang chạy',
        color: '#f59e0b',
        badge: 'border-amber-200 bg-amber-50 text-amber-700',
    },
    available: {
        label: 'Sẵn sàng',
        color: '#16a34a',
        badge: 'border-emerald-200 bg-emerald-50 text-emerald-700',
    },
    maintenance: {
        label: 'Bảo dưỡng',
        color: '#2563eb',
        badge: 'border-blue-200 bg-blue-50 text-blue-700',
    },
    off: {
        label: 'Tắt máy',
        color: '#64748b',
        badge: 'border-slate-200 bg-slate-100 text-slate-600',
    },
};

const STATUS_FILTERS: { key: StatusFilter; label: string }[] = [
    { key: 'all', label: 'Tất cả' },
    { key: 'running', label: 'Đang chạy' },
    { key: 'available', label: 'Sẵn sàng' },
    { key: 'maintenance', label: 'Bảo dưỡng' },
    { key: 'off', label: 'Tắt máy' },
];

const FLEET_SCOPES: { key: string; label: string }[] = [
    { key: 'company', label: 'Xe công ty' },
    { key: 'rent', label: 'Xe thuê' },
    { key: 'all', label: 'Tất cả' },
];

const DEFAULT_CENTER: [number, number] = [21.0285, 105.8542];

function vehicleStatus(vehicle: MapVehicleCard): VehicleStatus {
    if (vehicle.current_trip_status) return 'running';
    if (vehicle.availability === 'maintenance') return 'maintenance';
    if (vehicle.availability === 'off') return 'off';
    return 'available';
}

function tripStatusLabel(status: string | null | undefined): string {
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

function escapeHtml(value: string): string {
    return value.replace(/[&<>"']/g, (ch) => {
        switch (ch) {
            case '&':
                return '&amp;';
            case '<':
                return '&lt;';
            case '>':
                return '&gt;';
            case '"':
                return '&quot;';
            default:
                return '&#39;';
        }
    });
}

function popupHtml(vehicle: MapVehicleCard): string {
    const status = vehicleStatus(vehicle);
    const meta = STATUS_META[status];
    const speed = vehicle.speed ?? vehicle.position?.speed ?? null;
    const address = vehicle.address ?? vehicle.position?.address ?? null;
    const lines: string[] = [
        `<div style="display:flex;align-items:center;gap:6px;margin-bottom:4px">
            <strong style="font-size:14px;color:#0f172a">${escapeHtml(vehicle.plate_number)}</strong>
            <span style="border-radius:9999px;padding:1px 7px;font-size:11px;font-weight:600;color:#fff;background:${meta.color}">${meta.label}</span>
        </div>`,
    ];
    if (vehicle.vehicle_type) {
        lines.push(`<div>Loại xe: ${escapeHtml(vehicle.vehicle_type)}</div>`);
    }
    lines.push(
        `<div>Lái xe: ${escapeHtml(vehicle.driver_name ?? 'Chưa có lái xe')}${vehicle.driver_phone ? ` · ${escapeHtml(vehicle.driver_phone)}` : ''}</div>`,
    );
    if (vehicle.trip_code) {
        lines.push(
            `<div>Chuyến: ${escapeHtml(vehicle.trip_code)} · ${tripStatusLabel(vehicle.current_trip_status)}</div>`,
        );
    }
    if (vehicle.route_summary) {
        lines.push(`<div>Lộ trình: ${escapeHtml(vehicle.route_summary)}</div>`);
    }
    if (speed != null) {
        lines.push(`<div>Tốc độ: ${Math.round(speed)} km/h</div>`);
    }
    if (address) {
        lines.push(`<div>Vị trí: ${escapeHtml(address)}</div>`);
    }
    const updated = vehicle.last_gps_update ?? vehicle.position?.recorded_at;
    if (updated) {
        lines.push(
            `<div style="color:#64748b">GPS: ${escapeHtml(updated)}${vehicle.is_stale ? ' (quá 15 phút)' : ''}</div>`,
        );
    }
    return `<div style="min-width:220px;max-width:320px;font-size:12px;line-height:1.55;color:#334155">${lines.join('')}</div>`;
}

function GoogleMapStatsOverview({ stats }: { stats: GoogleMapStats }) {
    const total = stats.total_vehicles;
    const cards = [
        {
            label: 'Tổng phương tiện',
            value: stats.total_vehicles,
            description: 'Tất cả xe hoạt động',
            tone: 'text-slate-900',
            testId: 'stat-total-vehicles',
        },
        {
            label: 'Đang chạy',
            value: stats.running_count,
            description: `${total > 0 ? Math.round((stats.running_count / total) * 100) : 0}% tổng đội xe`,
            tone: 'text-amber-600',
            testId: 'stat-moving-vehicles',
        },
        {
            label: 'Sẵn sàng',
            value: stats.available_count,
            description: `${total > 0 ? Math.round((stats.available_count / total) * 100) : 0}% tổng đội xe`,
            tone: 'text-emerald-600',
            testId: 'stat-available-vehicles',
        },
        {
            label: 'Bảo dưỡng / SC',
            value: stats.maintenance_count,
            description: `${total > 0 ? Math.round((stats.maintenance_count / total) * 100) : 0}% tổng đội xe`,
            tone: 'text-blue-600',
            testId: 'stat-maintenance-vehicles',
        },
        {
            label: 'Tắt máy / Tạm dừng',
            value: stats.off_count,
            description: `${total > 0 ? Math.round((stats.off_count / total) * 100) : 0}% tổng đội xe`,
            tone: 'text-slate-600',
            testId: 'stat-off-vehicles',
        },
    ];

    return (
        <section data-testid="google-map-stats-overview" className="space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h2 className="text-base font-semibold text-slate-900">Thống kê giám sát phương tiện</h2>
                <span className="text-xs text-slate-500">
                    Mất tín hiệu GPS (&gt;15 phút):{' '}
                    <strong data-testid="stat-stale-gps" className="text-amber-600">
                        {stats.stale_gps_vehicles}
                    </strong>
                </span>
            </div>
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-5">
                {cards.map((card) => (
                    <div
                        key={card.label}
                        data-testid={card.testId}
                        className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm"
                    >
                        <p className="text-xs font-medium text-slate-500">{card.label}</p>
                        <p className={`mt-1 text-2xl font-bold tabular-nums ${card.tone}`}>{card.value}</p>
                        <p className="mt-0.5 text-[11px] text-slate-400">{card.description}</p>
                    </div>
                ))}
            </div>
        </section>
    );
}

export default function GoogleMapTracking({
    vehicles: initialVehicles,
    stats: initialStats,
    fleet_scope = 'company',
    positionsUrl,
    routeUrlBase,
}: Props) {
    const [vehicles, setVehicles] = useState<MapVehicleCard[]>(initialVehicles);
    const [stats, setStats] = useState<GoogleMapStats>(initialStats);
    const [selectedVehicle, setSelectedVehicle] = useState<number | null>(null);
    const [routePoints, setRoutePoints] = useState<[number, number][]>([]);
    const [search, setSearch] = useState('');
    const [statusFilter, setStatusFilter] = useState<StatusFilter>('all');
    const [hiddenIds, setHiddenIds] = useState<Set<number>>(() => new Set());
    const [lastUpdated, setLastUpdated] = useState<Date | null>(null);
    const [refreshing, setRefreshing] = useState(false);

    const mapContainerRef = useRef<HTMLDivElement | null>(null);
    const mapRef = useRef<L.Map | null>(null);
    const markerLayerRef = useRef<L.LayerGroup | null>(null);
    const markersByIdRef = useRef<Map<number, L.Marker>>(new Map());
    const polylineRef = useRef<L.Polyline | null>(null);

    useEffect(() => {
        if (!mapContainerRef.current || mapRef.current) return;
        const map = L.map(mapContainerRef.current, { center: DEFAULT_CENTER, zoom: 12 });
        const googleLayer = L.tileLayer('https://mt1.google.com/vt/lyrs=m&x={x}&y={y}&z={z}', {
            maxZoom: 20,
            attribution: '&copy; Google Maps',
        });
        const osmLayer = L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
            maxZoom: 19,
            attribution: '&copy; OpenStreetMap',
        });
        googleLayer.addTo(map);
        L.control.layers({ 'Google Maps': googleLayer, OpenStreetMap: osmLayer }).addTo(map);
        mapRef.current = map;
        markerLayerRef.current = L.layerGroup().addTo(map);

        return () => {
            map.remove();
            mapRef.current = null;
            markerLayerRef.current = null;
            polylineRef.current = null;
            markersByIdRef.current.clear();
        };
    }, []);

    const loadPositions = useCallback(async () => {
        setRefreshing(true);
        try {
            const response = await fetch(positionsUrl, { headers: { Accept: 'application/json' } });
            if (!response.ok) return;
            const data = (await response.json()) as { vehicles?: MapVehicleCard[]; stats?: GoogleMapStats };
            if (data.vehicles) setVehicles(data.vehicles);
            if (data.stats) setStats(data.stats);
            setLastUpdated(new Date());
        } finally {
            setRefreshing(false);
        }
    }, [positionsUrl]);

    useEffect(() => {
        const timer = window.setInterval(() => {
            void loadPositions();
        }, 15000);
        return () => window.clearInterval(timer);
    }, [loadPositions]);

    useEffect(() => {
        const layer = markerLayerRef.current;
        if (!layer) return;
        layer.clearLayers();
        markersByIdRef.current.clear();
        for (const vehicle of vehicles) {
            if (hiddenIds.has(vehicle.vehicle_id) || !vehicle.position) continue;
            const status = vehicleStatus(vehicle);
            const color = STATUS_META[status].color;
            const icon = L.divIcon({
                className: 'tms-map-marker',
                html: `<div style="width:18px;height:18px;border-radius:9999px;background:${color};border:2px solid #ffffff;box-shadow:0 1px 4px rgba(15,23,42,0.45)"></div>`,
                iconSize: [18, 18],
                iconAnchor: [9, 9],
                popupAnchor: [0, -10],
            });
            const marker = L.marker([vehicle.position.lat, vehicle.position.lng], {
                icon,
                title: vehicle.plate_number,
            });
            marker.bindPopup(popupHtml(vehicle));
            marker.on('click', () => setSelectedVehicle(vehicle.vehicle_id));
            marker.addTo(layer);
            markersByIdRef.current.set(vehicle.vehicle_id, marker);
        }
    }, [vehicles, hiddenIds]);

    useEffect(() => {
        const map = mapRef.current;
        if (!map) return;
        if (polylineRef.current) {
            map.removeLayer(polylineRef.current);
            polylineRef.current = null;
        }
        if (routePoints.length > 1) {
            const line = L.polyline(routePoints, { color: '#2563eb', weight: 4, opacity: 0.85 }).addTo(map);
            polylineRef.current = line;
            map.fitBounds(line.getBounds(), { padding: [32, 32] });
        }
    }, [routePoints]);

    const filteredVehicles = useMemo(() => {
        const keyword = search.trim().toLowerCase();
        return vehicles.filter((vehicle) => {
            const status = vehicleStatus(vehicle);
            if (statusFilter !== 'all' && status !== statusFilter) return false;
            if (keyword.length === 0) return true;
            return (
                vehicle.plate_number.toLowerCase().includes(keyword) ||
                (vehicle.driver_name ?? '').toLowerCase().includes(keyword) ||
                (vehicle.driver_phone ?? '').toLowerCase().includes(keyword) ||
                (vehicle.trip_code ?? '').toLowerCase().includes(keyword)
            );
        });
    }, [vehicles, search, statusFilter]);

    const selected = vehicles.find((vehicle) => vehicle.vehicle_id === selectedVehicle) ?? null;

    async function selectVehicle(vehicleId: number) {
        setSelectedVehicle(vehicleId);
        setRoutePoints([]);
        const vehicle = vehicles.find((item) => item.vehicle_id === vehicleId);
        const map = mapRef.current;
        if (vehicle?.position && map) {
            map.setView([vehicle.position.lat, vehicle.position.lng], Math.max(map.getZoom(), 14), { animate: true });
            if (!hiddenIds.has(vehicleId)) {
                markersByIdRef.current.get(vehicleId)?.openPopup();
            }
        }
        try {
            const response = await fetch(`${routeUrlBase}/${vehicleId}`, { headers: { Accept: 'application/json' } });
            if (!response.ok) return;
            const data = (await response.json()) as { coordinates?: [number, number][] };
            setRoutePoints(data.coordinates ?? []);
        } catch {
            setRoutePoints([]);
        }
    }

    function selectAll() {
        setHiddenIds(new Set());
    }

    function clearSelection() {
        setHiddenIds(new Set(vehicles.map((vehicle) => vehicle.vehicle_id)));
    }

    function toggleVehicle(vehicleId: number) {
        setHiddenIds((current) => {
            const next = new Set(current);
            if (next.has(vehicleId)) {
                next.delete(vehicleId);
            } else {
                next.add(vehicleId);
            }
            return next;
        });
    }

    function switchScope(scope: string) {
        if (scope === fleet_scope) return;
        router.get('/admin/google-map-tracking', scope === 'company' ? {} : { ownership: scope }, {
            preserveState: false,
            preserveScroll: true,
        });
    }

    const updatedLabel = lastUpdated
        ? lastUpdated.toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit', second: '2-digit' })
        : '--:--';

    return (
        <>
            <Head title="Bản đồ theo dõi đội xe" />
            <main className="w-full space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Theo dõi đội xe trực tiếp</h1>
                        <p className="text-sm text-slate-500">
                            Vị trí GPS mới nhất, cảnh báo khi quá 15 phút. Bản đồ Leaflet không cần khóa Google Maps.
                        </p>
                    </div>
                    <div className="flex flex-wrap items-center gap-2">
                        <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                            Về bảng điều khiển
                        </Link>
                    </div>
                </div>

                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div
                        className="inline-flex rounded-lg border border-slate-200 bg-white p-1"
                        role="group"
                        aria-label="Phạm vi đội xe"
                    >
                        {FLEET_SCOPES.map((scope) => (
                            <button
                                key={scope.key}
                                type="button"
                                onClick={() => switchScope(scope.key)}
                                className={`rounded-md px-3 py-1.5 text-sm font-medium transition-colors ${
                                    fleet_scope === scope.key
                                        ? 'bg-sky-600 text-white shadow-sm'
                                        : 'text-slate-600 hover:bg-slate-100'
                                }`}
                            >
                                {scope.label}
                            </button>
                        ))}
                    </div>
                    <div className="flex items-center gap-3 text-xs text-slate-500">
                        <span>Cập nhật lúc {updatedLabel}</span>
                        <button
                            type="button"
                            onClick={() => void loadPositions()}
                            disabled={refreshing}
                            className="rounded-md border border-slate-300 bg-white px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-60"
                        >
                            {refreshing ? 'Đang làm mới...' : 'Làm mới'}
                        </button>
                    </div>
                </div>

                <GoogleMapStatsOverview stats={stats} />

                <div className="grid gap-4 lg:grid-cols-[360px_minmax(0,1fr)]">
                    <aside
                        data-testid="vehicle-sidebar"
                        className="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm"
                    >
                        <div className="relative">
                            <input
                                type="search"
                                value={search}
                                onChange={(event) => setSearch(event.target.value)}
                                placeholder="Tìm biển số, lái xe, SĐT, mã chuyến"
                                aria-label="Tìm xe"
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 outline-none focus:border-sky-500 focus:ring-2 focus:ring-sky-100"
                            />
                        </div>

                        <div className="flex flex-wrap gap-1.5" role="group" aria-label="Lọc trạng thái">
                            {STATUS_FILTERS.map((filter) => (
                                <button
                                    key={filter.key}
                                    type="button"
                                    onClick={() => setStatusFilter(filter.key)}
                                    className={`rounded-full border px-2.5 py-1 text-xs font-medium transition-colors ${
                                        statusFilter === filter.key
                                            ? 'border-sky-500 bg-sky-50 text-sky-700'
                                            : 'border-slate-200 bg-white text-slate-600 hover:bg-slate-50'
                                    }`}
                                >
                                    {filter.label}
                                </button>
                            ))}
                        </div>

                        <div className="flex items-center justify-between gap-2 text-xs text-slate-500">
                            <span>
                                Hiển thị {filteredVehicles.length} / {vehicles.length} xe
                            </span>
                            <div className="flex items-center gap-2">
                                <button
                                    type="button"
                                    onClick={selectAll}
                                    className="font-medium text-sky-600 hover:underline"
                                >
                                    Chọn hết
                                </button>
                                <span className="text-slate-300">|</span>
                                <button
                                    type="button"
                                    onClick={clearSelection}
                                    className="font-medium text-slate-600 hover:underline"
                                >
                                    Bỏ chọn
                                </button>
                            </div>
                        </div>

                        <ul className="max-h-[560px] space-y-2 overflow-y-auto pr-1">
                            {filteredVehicles.map((vehicle) => {
                                const status = vehicleStatus(vehicle);
                                const meta = STATUS_META[status];
                                const isSelected = selectedVehicle === vehicle.vehicle_id;
                                const isHidden = hiddenIds.has(vehicle.vehicle_id);
                                return (
                                    <li key={vehicle.vehicle_id}>
                                        <div
                                            className={`flex items-start gap-2 rounded-lg border p-2.5 transition-colors ${
                                                isSelected
                                                    ? 'border-sky-400 bg-sky-50'
                                                    : 'border-slate-200 bg-white hover:bg-slate-50'
                                            } ${isHidden ? 'opacity-55' : ''}`}
                                        >
                                            <input
                                                type="checkbox"
                                                checked={!isHidden}
                                                onChange={() => toggleVehicle(vehicle.vehicle_id)}
                                                aria-label={`Hiện ${vehicle.plate_number} trên bản đồ`}
                                                className="mt-1 size-4 rounded border-slate-300 accent-sky-600"
                                            />
                                            <button
                                                type="button"
                                                onClick={() => void selectVehicle(vehicle.vehicle_id)}
                                                className="min-w-0 flex-1 text-left"
                                            >
                                                <div className="flex items-center justify-between gap-2">
                                                    <span className="truncate text-sm font-semibold text-slate-900">
                                                        {vehicle.plate_number}
                                                    </span>
                                                    <span
                                                        className={`shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-semibold ${meta.badge}`}
                                                    >
                                                        {meta.label}
                                                    </span>
                                                </div>
                                                <div className="mt-0.5 truncate text-xs text-slate-600">
                                                    {vehicle.driver_name ?? 'Chưa có lái xe'}
                                                    {vehicle.driver_phone ? ` · ${vehicle.driver_phone}` : ''}
                                                </div>
                                                <div className="mt-0.5 flex items-center justify-between gap-2 text-[11px] text-slate-400">
                                                    <span className="truncate">
                                                        {vehicle.trip_code
                                                            ? `${vehicle.trip_code} · ${tripStatusLabel(vehicle.current_trip_status)}`
                                                            : 'Chưa có chuyến'}
                                                    </span>
                                                    {vehicle.is_stale && (
                                                        <span className="shrink-0 font-medium text-amber-600">
                                                            GPS cũ
                                                        </span>
                                                    )}
                                                </div>
                                                {vehicle.route_summary && (
                                                    <div className="mt-0.5 truncate text-[11px] text-slate-400">
                                                        {vehicle.route_summary}
                                                    </div>
                                                )}
                                            </button>
                                        </div>
                                    </li>
                                );
                            })}
                            {filteredVehicles.length === 0 && (
                                <li className="py-6 text-center text-sm text-slate-500">Không có xe phù hợp.</li>
                            )}
                        </ul>
                    </aside>

                    <div className="space-y-3">
                        <div className="relative overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                            <div ref={mapContainerRef} className="h-[520px] w-full" data-testid="leaflet-map" />
                            <div
                                data-testid="map-legend"
                                className="pointer-events-none absolute bottom-3 left-1/2 z-[500] flex -translate-x-1/2 flex-wrap items-center justify-center gap-3 rounded-full border border-slate-200 bg-white/95 px-4 py-1.5 text-xs text-slate-600 shadow-sm backdrop-blur"
                            >
                                <span className="font-medium text-slate-700">Chú giải:</span>
                                {(['running', 'available', 'maintenance', 'off'] as VehicleStatus[]).map((status) => (
                                    <span key={status} className="inline-flex items-center gap-1.5">
                                        <span
                                            className="inline-block size-2.5 rounded-full"
                                            style={{ backgroundColor: STATUS_META[status].color }}
                                        />
                                        {STATUS_META[status].label}
                                    </span>
                                ))}
                            </div>
                        </div>

                        {selected && (
                            <section
                                role="dialog"
                                aria-label="Chi tiết xe"
                                className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm"
                            >
                                <div className="flex items-start justify-between gap-3">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <h2 className="text-base font-semibold text-slate-900">
                                            Chi tiết xe {selected.plate_number}
                                        </h2>
                                        <span
                                            className={`rounded-full border px-2 py-0.5 text-xs font-semibold ${
                                                STATUS_META[vehicleStatus(selected)].badge
                                            }`}
                                        >
                                            {STATUS_META[vehicleStatus(selected)].label}
                                        </span>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() => setSelectedVehicle(null)}
                                        className="rounded-md border border-slate-300 px-2 py-1 text-xs text-slate-700 hover:bg-slate-50"
                                    >
                                        Đóng chi tiết
                                    </button>
                                </div>
                                <dl className="mt-3 grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-3">
                                    <div>
                                        <dt className="text-xs text-slate-500">Loại xe</dt>
                                        <dd className="text-slate-900">{selected.vehicle_type ?? '—'}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Lái xe</dt>
                                        <dd className="text-slate-900">
                                            {selected.driver_name ?? 'Chưa có lái xe'}
                                            {selected.driver_phone ? ` · ${selected.driver_phone}` : ''}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Trạng thái chuyến</dt>
                                        <dd className="text-slate-900">
                                            {tripStatusLabel(selected.current_trip_status)}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Mã chuyến</dt>
                                        <dd className="text-slate-900">{selected.trip_code ?? '—'}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Lộ trình</dt>
                                        <dd className="text-slate-900">{selected.route_summary ?? '—'}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Tốc độ</dt>
                                        <dd className="text-slate-900">
                                            {selected.speed != null || selected.position?.speed != null
                                                ? `${Math.round(selected.speed ?? selected.position?.speed ?? 0)} km/h`
                                                : '—'}
                                        </dd>
                                    </div>
                                    <div className="sm:col-span-2">
                                        <dt className="text-xs text-slate-500">Vị trí</dt>
                                        <dd className="text-slate-900">
                                            {selected.position
                                                ? `${selected.position.lat.toFixed(5)}, ${selected.position.lng.toFixed(5)} · ${
                                                      selected.is_stale ? 'GPS cũ' : 'Trực tuyến'
                                                  } · ${selected.position.recorded_at}`
                                                : 'Chưa có GPS'}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt className="text-xs text-slate-500">Địa chỉ GPS</dt>
                                        <dd className="text-slate-900">
                                            {selected.address ?? selected.position?.address ?? '—'}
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
