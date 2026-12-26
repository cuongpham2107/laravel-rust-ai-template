import { APIProvider, Map, Marker, Polyline } from '@vis.gl/react-google-maps';

export interface MapMarker {
    lat: number;
    lng: number;
    label: string;
    stale?: boolean;
}

interface Props {
    apiKey?: string;
    center: [number, number];
    markers: MapMarker[];
    polyline?: [number, number][];
    height?: number;
}

export default function MapCanvas({ apiKey, center, markers, polyline = [], height = 420 }: Props) {
    if (!apiKey) {
        return (
            <div
                data-testid="map-fallback"
                className="relative overflow-hidden rounded-lg border border-slate-200 bg-slate-50 p-4 text-sm text-slate-700"
                style={{ minHeight: height }}
            >
                <p className="mb-2 font-medium text-slate-900">
                    Bản đồ Google Maps (chưa cấu hình khóa)&nbsp;· Tâm {center[0].toFixed(4)}, {center[1].toFixed(4)}
                </p>
                <ul className="space-y-1">
                    {markers.map((marker, index) => (
                        <li
                            key={`${marker.label}-${index}`}
                            data-testid="map-marker"
                            data-stale={marker.stale ? 'true' : 'false'}
                        >
                            {marker.stale ? '⚠ ' : '📍 '}
                            {marker.label} ({marker.lat.toFixed(4)}, {marker.lng.toFixed(4)})
                        </li>
                    ))}
                </ul>
                {polyline.length > 1 && (
                    <p data-testid="map-polyline" className="mt-2 text-xs text-slate-500">
                        Tuyến OSRM: {polyline.length} điểm
                    </p>
                )}
            </div>
        );
    }

    return (
        <div className="overflow-hidden rounded-lg border border-slate-200" style={{ height }}>
            <APIProvider apiKey={apiKey}>
                <Map
                    defaultCenter={{ lat: center[0], lng: center[1] }}
                    defaultZoom={13}
                    style={{ width: '100%', height: '100%' }}
                    gestureHandling="greedy"
                >
                    {markers.map((marker, index) => (
                        <Marker
                            key={`${marker.label}-${index}`}
                            position={{ lat: marker.lat, lng: marker.lng }}
                            title={marker.label}
                            opacity={marker.stale ? 0.5 : 1}
                        />
                    ))}
                    {polyline.length > 1 && (
                        <Polyline
                            path={polyline.map(([lat, lng]) => ({ lat, lng }))}
                            strokeColor="#2563eb"
                            strokeWeight={4}
                        />
                    )}
                </Map>
            </APIProvider>
        </div>
    );
}
