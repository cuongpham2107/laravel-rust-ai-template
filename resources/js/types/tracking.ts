export interface PublicGpsPoint {
    lat: number;
    lng: number;
    speed?: number | null;
    direction?: number | null;
    address?: string | null;
    recorded_at: string;
    is_stale: boolean;
}

export interface PublicMapStop {
    kind: string;
    sequence: number;
    name?: string | null;
    address?: string | null;
    lat?: number | null;
    lng?: number | null;
}

export interface PublicTripMap {
    trip_id: number;
    trip_code: string;
    status: string;
    is_finished: boolean;
    center: [number, number];
    current_position?: PublicGpsPoint | null;
    is_gps_stale: boolean;
    stops: PublicMapStop[];
}

export interface PublicVehicleCard {
    vehicle_id: number;
    plate_number: string;
    availability: string;
    driver_name?: string | null;
    current_trip_status?: string | null;
    position?: PublicGpsPoint | null;
    is_stale: boolean;
}

export interface SharedProps {
    googleMapsKey?: string;
    name?: string;
    status?: string | null;
    [key: string]: unknown;
}
