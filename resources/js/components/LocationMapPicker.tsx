import MapCanvas from './MapCanvas';

interface LocationMapPickerProps {
    apiKey?: string;
    lat?: number | null;
    lng?: number | null;
    height?: number;
    label?: string;
    onChange?: (lat: number, lng: number) => void;
}

export default function LocationMapPicker({
    apiKey,
    lat,
    lng,
    height = 350,
    label = 'Chọn vị trí trên bản đồ',
    onChange,
}: LocationMapPickerProps) {
    const center: [number, number] = [
        typeof lat === 'number' && Number.isFinite(lat) ? lat : 21.0285,
        typeof lng === 'number' && Number.isFinite(lng) ? lng : 105.8542,
    ];
    const markers =
        typeof lat === 'number' && typeof lng === 'number' && Number.isFinite(lat) && Number.isFinite(lng)
            ? [{ lat, lng, label: label }]
            : [];

    return (
        <div data-testid="location-map-picker" className="space-y-2">
            <div className="text-sm font-medium text-slate-700">{label}</div>
            <MapCanvas apiKey={apiKey} center={center} markers={markers} height={height} />
            <div className="grid grid-cols-2 gap-2">
                <input
                    type="number"
                    step="0.0000001"
                    value={lat ?? ''}
                    placeholder="Vĩ độ (Lat)"
                    aria-label="Vĩ độ (Lat)"
                    onChange={(event) => {
                        const nextLat = Number(event.target.value);
                        if (Number.isFinite(nextLat)) {
                            onChange?.(nextLat, center[1]);
                        }
                    }}
                    className="rounded border border-slate-300 px-2 py-1.5 text-sm"
                />
                <input
                    type="number"
                    step="0.0000001"
                    value={lng ?? ''}
                    placeholder="Kinh độ (Lng)"
                    aria-label="Kinh độ (Lng)"
                    onChange={(event) => {
                        const nextLng = Number(event.target.value);
                        if (Number.isFinite(nextLng)) {
                            onChange?.(center[0], nextLng);
                        }
                    }}
                    className="rounded border border-slate-300 px-2 py-1.5 text-sm"
                />
            </div>
            <p className="text-xs text-slate-500">
                Nhập tọa độ hoặc chọn điểm trên bản đồ để cấu hình geofence cho địa điểm.
            </p>
        </div>
    );
}
