import { Head, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import MapCanvas, { type MapMarker } from '../../components/MapCanvas';
import type { PublicTripMap, SharedProps } from '../../types/tracking';
import { tripStatusLabel } from './TripTracking';

interface Props {
    map: PublicTripMap;
    plateNumber: string;
    pollUrl: string;
}

export default function VehicleTracking({ map: initialMap, plateNumber, pollUrl }: Props) {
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
            label: `Xe ${plateNumber}${map.is_gps_stale ? ' (GPS cũ)' : ''}`,
            stale: map.is_gps_stale,
        });
    }

    return (
        <>
            <Head title={`Vị trí xe ${plateNumber}`} />
            <main className="mx-auto max-w-5xl space-y-4 p-6">
                <header className="space-y-1">
                    <h1 className="text-xl font-semibold text-slate-900">Vị trí xe {plateNumber}</h1>
                    <p data-testid="trip-status" className="text-base font-medium text-blue-700">
                        {tripStatusLabel(map.status, map.is_finished)}
                    </p>
                </header>
                <MapCanvas apiKey={googleMapsKey} center={map.center} markers={markers} height={420} />
            </main>
        </>
    );
}
