import { Head, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import MapCanvas, { type MapMarker } from '../../components/MapCanvas';
import type { PublicTripMap, SharedProps } from '../../types/tracking';

interface Props {
    map: PublicTripMap;
    pollUrl: string;
}

export function tripStatusLabel(status: string, isFinished: boolean): string {
    if (isFinished && status === 'completed') return 'Chuyến đã hoàn thành';
    if (isFinished && status === 'cancelled') return 'Chuyến đã hủy';
    switch (status) {
        case 'pending':
            return 'Chuyến đang chờ';
        case 'started':
            return 'Xe đã xuất phát';
        case 'delivering':
            return 'Xe đang giao hàng';
        case 'delivered':
            return 'Xe đã giao hàng';
        case 'handover':
            return 'Xe đang bàn giao';
        default:
            return status;
    }
}

export default function TripTracking({ map: initialMap, pollUrl }: Props) {
    const { googleMapsKey } = usePage<SharedProps>().props;
    const [map, setMap] = useState(initialMap);

    useEffect(() => {
        if (map.is_finished) return;
        const timer = window.setInterval(() => {
            void fetch(pollUrl, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : null))
                .then((data: PublicTripMap | null) => {
                    if (!data) return;
                    setMap(data);
                    if (data.is_finished) window.clearInterval(timer);
                });
        }, 15000);
        return () => window.clearInterval(timer);
    }, [map.is_finished, pollUrl]);

    const markers: MapMarker[] = map.stops.flatMap((stop) =>
        stop.lat != null && stop.lng != null
            ? [
                  {
                      lat: stop.lat,
                      lng: stop.lng,
                      label: `${stop.kind === 'pickup' ? 'Lấy hàng' : stop.kind === 'delivery' ? 'Trả hàng' : 'Điểm dừng'} · ${stop.name ?? stop.address ?? ''}`,
                  },
              ]
            : [],
    );
    if (map.current_position) {
        markers.unshift({
            lat: map.current_position.lat,
            lng: map.current_position.lng,
            label: `Vị trí xe${map.is_gps_stale ? ' (GPS cũ)' : ''}`,
            stale: map.is_gps_stale,
        });
    }

    return (
        <>
            <Head title={`Theo dõi chuyến ${map.trip_code}`} />
            <main className="mx-auto max-w-5xl space-y-4 p-6">
                <header className="space-y-1">
                    <h1 className="text-xl font-semibold text-slate-900">Theo dõi chuyến {map.trip_code}</h1>
                    <p data-testid="trip-status" className="text-base font-medium text-blue-700">
                        {tripStatusLabel(map.status, map.is_finished)}
                    </p>
                    {map.is_gps_stale && !map.is_finished && (
                        <p className="text-sm text-amber-600">Tín hiệu GPS quá 15 phút chưa cập nhật.</p>
                    )}
                </header>
                <MapCanvas apiKey={googleMapsKey} center={map.center} markers={markers} height={420} />
                <section className="rounded-lg border border-slate-200 p-4">
                    <h2 className="mb-2 font-medium text-slate-900">Lộ trình</h2>
                    <ul className="space-y-1 text-sm text-slate-700">
                        {map.stops.map((stop, index) => (
                            <li key={`${stop.kind}-${stop.sequence}-${index}`}>
                                {stop.kind === 'pickup'
                                    ? 'Lấy hàng'
                                    : stop.kind === 'delivery'
                                      ? 'Trả hàng'
                                      : 'Điểm dừng'}
                                : {stop.name ?? ''} {stop.address ?? ''}
                            </li>
                        ))}
                        {map.stops.length === 0 && <li>Chưa có lộ trình.</li>}
                    </ul>
                </section>
            </main>
        </>
    );
}
