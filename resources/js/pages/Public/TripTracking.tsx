import { Head, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import MapCanvas, { type MapMarker } from '../../components/MapCanvas';
import type { PublicActiveWait, PublicOrderTimeline, PublicTripMap, SharedProps } from '../../types/tracking';

interface Props {
    map: PublicTripMap;
    timeline?: PublicOrderTimeline[];
    pollUrl: string;
}

const STAGE_TONE_CLASSES: Record<string, string> = {
    slate: 'bg-slate-100 text-slate-700',
    blue: 'bg-blue-100 text-blue-700',
    amber: 'bg-amber-100 text-amber-800',
    emerald: 'bg-emerald-100 text-emerald-700',
    rose: 'bg-rose-100 text-rose-700',
};

function stageToneClass(tone: string): string {
    return STAGE_TONE_CLASSES[tone] ?? STAGE_TONE_CLASSES.slate;
}

function elapsedSecondsForWait(wait: PublicActiveWait, nowMs: number, fetchedAtMs: number): number {
    const delta = Math.max(0, Math.floor((nowMs - fetchedAtMs) / 1000));
    if (typeof wait.elapsed_seconds === 'number' && Number.isFinite(wait.elapsed_seconds)) {
        return Math.max(0, Math.floor(wait.elapsed_seconds) + delta);
    }
    const startedMs = Date.parse(wait.started_at);
    if (Number.isNaN(startedMs)) return 0;
    return Math.max(0, Math.floor((nowMs - startedMs) / 1000));
}

function formatElapsed(totalSeconds: number): string {
    const seconds = Math.max(0, Math.floor(totalSeconds));
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const remainder = seconds % 60;
    return `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}:${String(remainder).padStart(2, '0')}`;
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

export default function TripTracking({ map: initialMap, timeline: initialTimeline, pollUrl }: Props) {
    const { googleMapsKey } = usePage<SharedProps>().props;
    const [map, setMap] = useState(initialMap);
    const [nowMs, setNowMs] = useState(() => Date.now());
    const fetchedAtRef = useRef(Date.now());

    useEffect(() => {
        if (map.is_finished) return;
        const timer = window.setInterval(() => {
            void fetch(pollUrl, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : null))
                .then((data: PublicTripMap | null) => {
                    if (!data) return;
                    fetchedAtRef.current = Date.now();
                    setNowMs(fetchedAtRef.current);
                    setMap(data);
                    if (data.is_finished) window.clearInterval(timer);
                });
        }, 15000);
        return () => window.clearInterval(timer);
    }, [map.is_finished, pollUrl]);

    const timeline = map.timeline ?? initialTimeline ?? [];
    const hasActiveWait = timeline.some((order) => order.active_wait != null);

    useEffect(() => {
        if (!hasActiveWait) return;
        const timer = window.setInterval(() => setNowMs(Date.now()), 1000);
        return () => window.clearInterval(timer);
    }, [hasActiveWait]);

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
                {timeline.length > 0 && (
                    <section className="space-y-4" data-testid="order-timeline">
                        {timeline.map((order) => {
                            const wait = order.active_wait;
                            const waitElapsed = wait ? elapsedSecondsForWait(wait, nowMs, fetchedAtRef.current) : 0;
                            return (
                                <article
                                    key={order.order_id}
                                    data-testid="timeline-order"
                                    className="rounded-lg border border-slate-200 bg-white p-4 shadow-sm"
                                >
                                    <header className="mb-3 flex flex-wrap items-center justify-between gap-2">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <h2 className="text-base font-semibold text-slate-900">
                                                Hành trình đơn hàng
                                            </h2>
                                            {order.order_code && (
                                                <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-600">
                                                    Đơn {order.order_code}
                                                </span>
                                            )}
                                        </div>
                                        <span
                                            data-testid="order-stage"
                                            className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${stageToneClass(order.stage_tone)}`}
                                        >
                                            {order.stage_label}
                                        </span>
                                    </header>
                                    {wait && (
                                        <div
                                            data-testid="active-wait"
                                            className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-md border border-amber-200 bg-amber-50 px-3 py-2"
                                        >
                                            <div className="text-sm text-amber-900">
                                                <p className="font-semibold">
                                                    {wait.label} tại {wait.location || wait.location_name}
                                                </p>
                                                {wait.started_at_display && (
                                                    <p className="text-xs text-amber-700">
                                                        Xe đã đến lúc {wait.started_at_display}
                                                    </p>
                                                )}
                                            </div>
                                            <div
                                                data-testid="active-wait-timer"
                                                className="font-mono text-base font-semibold text-amber-900"
                                            >
                                                Đã chờ {formatElapsed(waitElapsed)}
                                            </div>
                                        </div>
                                    )}
                                    <ol className="space-y-3">
                                        {order.steps.map((step, index) => {
                                            const isWaiting = Boolean(step.waiting_started_at);
                                            const isDone = step.state === 'done';
                                            const isCurrent = step.state === 'current';
                                            const isCancelled = step.state === 'cancelled';
                                            return (
                                                <li
                                                    key={step.key}
                                                    data-testid="timeline-step"
                                                    data-state={step.state}
                                                    className="flex gap-3"
                                                >
                                                    <div className="flex flex-col items-center">
                                                        <span
                                                            className={`flex h-6 w-6 shrink-0 items-center justify-center rounded-full border text-xs font-bold ${
                                                                isDone
                                                                    ? 'border-emerald-200 bg-emerald-50 text-emerald-700'
                                                                    : isCurrent
                                                                      ? 'border-amber-300 bg-amber-50 text-amber-700'
                                                                      : isCancelled
                                                                        ? 'border-rose-200 bg-rose-50 text-rose-700'
                                                                        : 'border-slate-200 bg-slate-50 text-slate-400'
                                                            }`}
                                                        >
                                                            {isDone ? '✓' : isCurrent ? '●' : isCancelled ? '✕' : ''}
                                                        </span>
                                                        {index < order.steps.length - 1 && (
                                                            <span
                                                                className="mt-1 w-px flex-1 bg-slate-200"
                                                                aria-hidden="true"
                                                            />
                                                        )}
                                                    </div>
                                                    <div className="min-w-0 flex-1 pb-1">
                                                        <div className="flex flex-wrap items-baseline justify-between gap-2">
                                                            <span
                                                                className={`text-sm font-medium ${
                                                                    isDone || isCurrent
                                                                        ? 'text-slate-900'
                                                                        : isCancelled
                                                                          ? 'text-rose-700'
                                                                          : 'text-slate-500'
                                                                }`}
                                                            >
                                                                {step.label}
                                                            </span>
                                                            <span className="text-xs text-slate-500">
                                                                {step.occurred_at_display ?? 'Chưa cập nhật'}
                                                            </span>
                                                        </div>
                                                        {step.location && (
                                                            <div className="text-xs text-slate-700">
                                                                {step.location}
                                                            </div>
                                                        )}
                                                        {step.address && (
                                                            <div className="text-xs text-slate-500">{step.address}</div>
                                                        )}
                                                        {step.detail && (
                                                            <div className="text-xs text-slate-500">{step.detail}</div>
                                                        )}
                                                        {isWaiting && (
                                                            <div
                                                                data-testid="step-wait"
                                                                className="mt-1 inline-flex rounded-full bg-amber-50 px-2 py-0.5 text-xs font-medium text-amber-800"
                                                            >
                                                                {step.waiting_label}: {formatElapsed(waitElapsed)}
                                                            </div>
                                                        )}
                                                        {!isWaiting && step.duration_text && step.duration_label && (
                                                            <div className="mt-1 inline-flex rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-600">
                                                                {step.duration_label}: {step.duration_text}
                                                            </div>
                                                        )}
                                                    </div>
                                                </li>
                                            );
                                        })}
                                    </ol>
                                </article>
                            );
                        })}
                    </section>
                )}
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
