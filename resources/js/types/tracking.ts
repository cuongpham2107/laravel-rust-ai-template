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

export interface PublicTimelineStep {
    key: string;
    label: string;
    state: string;
    location?: string | null;
    address?: string | null;
    occurred_at?: string | null;
    occurred_at_display?: string | null;
    detail?: string | null;
    waiting_started_at?: string | null;
    waiting_label?: string | null;
    duration_minutes?: number | null;
    duration_text?: string | null;
    duration_label?: string | null;
}

export interface PublicActiveWait {
    label: string;
    location: string;
    location_name?: string;
    started_at: string;
    started_at_display?: string;
    elapsed_seconds: number;
    minutes?: number;
    duration_text?: string;
}

export interface PublicOrderTimeline {
    order_id: number;
    order_code: string;
    planned_loading_at?: string | null;
    planned_loading_display?: string | null;
    stage_label: string;
    stage_tone: string;
    active_wait?: PublicActiveWait | null;
    steps: PublicTimelineStep[];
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
    timeline: PublicOrderTimeline[];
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
