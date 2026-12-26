import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import ReportFilters from '../../components/ReportFilters';

interface DriverKmRow {
    driver_id: number;
    driver_name: string;
    loaded_km: number;
    empty_km: number;
    total_km: number;
    trip_count: number;
    anomalous_trip_count: number;
}

interface DriverTripRow {
    trip_id: number;
    trip_code: string;
    driver_id?: number | null;
    driver_name: string;
    plate_number: string;
    started_at?: string | null;
    completed_at?: string | null;
    status: string;
    loaded_km: number;
    empty_km: number;
    total_km: number;
}

interface TimelineCheckpoint {
    id: number;
    checkpoint_type: string;
    label: string;
    occurred_at: string;
    adjusted_at?: string | null;
    km_reading?: number | null;
    lat?: number | null;
    lng?: number | null;
    stop_name?: string | null;
    photos: string[];
}

interface TimelineLeg {
    sequence: number;
    driver_name: string;
    loaded_km: number;
    empty_km: number;
    started_at?: string | null;
    ended_at?: string | null;
}

interface TripTimeline {
    trip_id: number;
    trip_code: string;
    status: string;
    plate_number: string;
    driver_name: string;
    started_at?: string | null;
    completed_at?: string | null;
    loaded_km: number;
    empty_km: number;
    total_km: number;
    checkpoints: TimelineCheckpoint[];
    legs: TimelineLeg[];
}

interface Props {
    year: number;
    month: number;
    from: string;
    to: string;
    rows: DriverKmRow[];
    trips: DriverTripRow[];
    exportUrl: string;
}

function tripStatusLabel(status: string): string {
    switch (status) {
        case 'completed':
            return 'Hoàn thành';
        case 'cancelled':
            return 'Đã hủy';
        case 'delivering':
            return 'Đang giao';
        case 'delivered':
            return 'Đã giao';
        case 'started':
            return 'Đã bắt đầu';
        default:
            return status;
    }
}

export default function DriverMonthlyKmReport({ year, month, rows, trips, exportUrl }: Props) {
    const [timeline, setTimeline] = useState<TripTimeline | null>(null);
    const [timelineOpen, setTimelineOpen] = useState(false);
    const [timelineLoading, setTimelineLoading] = useState(false);
    const [timelineError, setTimelineError] = useState<string | null>(null);

    async function openTripTimeline(tripId: number) {
        setTimelineOpen(true);
        setTimeline(null);
        setTimelineError(null);
        setTimelineLoading(true);
        try {
            const response = await fetch(`/admin/driver-monthly-km-reports/trips/${tripId}/timeline`, {
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) {
                throw new Error('Không tải được hành trình chuyến.');
            }
            setTimeline((await response.json()) as TripTimeline);
        } catch (error) {
            setTimelineError(error instanceof Error ? error.message : 'Không tải được hành trình chuyến.');
        } finally {
            setTimelineLoading(false);
        }
    }

    return (
        <>
            <Head title="Km tháng lái xe" />
            <main className="w-full space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Báo cáo km tháng lái xe</h1>
                        <p className="text-sm text-slate-500">
                            Tháng {month}/{year}
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <a
                            href={exportUrl}
                            className="rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500"
                        >
                            Xuất Excel
                        </a>
                        <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                            Về bảng điều khiển
                        </Link>
                    </div>
                </div>
                <ReportFilters action="/admin/driver-monthly-km-reports" year={year} month={month} />
                <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
                    <table className="min-w-full text-sm">
                        <thead className="bg-slate-50 text-left text-slate-600">
                            <tr>
                                <th className="px-3 py-2">Lái xe</th>
                                <th className="px-3 py-2">Km có hàng</th>
                                <th className="px-3 py-2">Km không hàng</th>
                                <th className="px-3 py-2">Tổng km</th>
                                <th className="px-3 py-2">Số chuyến</th>
                                <th className="px-3 py-2">Chuyến bất thường</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr key={row.driver_id} className="border-t border-slate-100">
                                    <td className="px-3 py-2">{row.driver_name}</td>
                                    <td className="px-3 py-2">{row.loaded_km}</td>
                                    <td className="px-3 py-2">{row.empty_km}</td>
                                    <td className="px-3 py-2">{row.total_km}</td>
                                    <td className="px-3 py-2">{row.trip_count}</td>
                                    <td className="px-3 py-2">{row.anomalous_trip_count}</td>
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr>
                                    <td className="px-3 py-6 text-center text-slate-500" colSpan={6}>
                                        Chưa có km trong tháng.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>

                <section className="space-y-2">
                    <h2 className="text-base font-semibold text-slate-900">Chuyến trong kỳ</h2>
                    <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
                        <table className="min-w-full text-sm">
                            <thead className="bg-slate-50 text-left text-slate-600">
                                <tr>
                                    <th className="px-3 py-2">Mã chuyến</th>
                                    <th className="px-3 py-2">Lái xe</th>
                                    <th className="px-3 py-2">Biển số</th>
                                    <th className="px-3 py-2">Bắt đầu</th>
                                    <th className="px-3 py-2">Kết thúc</th>
                                    <th className="px-3 py-2">Tổng km</th>
                                    <th className="px-3 py-2">Trạng thái</th>
                                    <th className="px-3 py-2">Hành trình</th>
                                </tr>
                            </thead>
                            <tbody>
                                {trips.map((trip) => (
                                    <tr key={trip.trip_id} className="border-t border-slate-100">
                                        <td className="px-3 py-2 font-medium">{trip.trip_code}</td>
                                        <td className="px-3 py-2">{trip.driver_name}</td>
                                        <td className="px-3 py-2">{trip.plate_number}</td>
                                        <td className="px-3 py-2">{trip.started_at ?? ''}</td>
                                        <td className="px-3 py-2">{trip.completed_at ?? ''}</td>
                                        <td className="px-3 py-2">{trip.total_km}</td>
                                        <td className="px-3 py-2">{tripStatusLabel(trip.status)}</td>
                                        <td className="px-3 py-2">
                                            <button
                                                type="button"
                                                onClick={() => void openTripTimeline(trip.trip_id)}
                                                className="rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
                                            >
                                                Xem hành trình
                                            </button>
                                        </td>
                                    </tr>
                                ))}
                                {trips.length === 0 && (
                                    <tr>
                                        <td className="px-3 py-6 text-center text-slate-500" colSpan={8}>
                                            Chưa có chuyến trong tháng.
                                        </td>
                                    </tr>
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            </main>

            {timelineOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4">
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label="Hành trình chuyến"
                        className="max-h-[85vh] w-full max-w-3xl overflow-y-auto rounded-lg bg-white p-5 shadow-xl"
                    >
                        <div className="mb-4 flex items-start justify-between gap-3">
                            <h2 className="text-lg font-semibold text-slate-900">
                                {timeline
                                    ? `Hành trình — ${timeline.trip_code} · ${timeline.plate_number} · ${timeline.driver_name}`
                                    : 'Hành trình chuyến'}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setTimelineOpen(false)}
                                className="rounded border border-slate-300 px-2 py-1 text-sm text-slate-700 hover:bg-slate-50"
                            >
                                Đóng
                            </button>
                        </div>
                        {timelineLoading && <p className="text-sm text-slate-500">Đang tải hành trình…</p>}
                        {timelineError && <p className="text-sm text-red-600">{timelineError}</p>}
                        {timeline && (
                            <div className="space-y-4 text-sm">
                                <div className="grid gap-2 sm:grid-cols-3">
                                    <p>
                                        <span className="text-slate-500">Tổng km:</span>{' '}
                                        <span className="font-medium">{timeline.total_km} km</span>
                                    </p>
                                    <p>
                                        <span className="text-slate-500">Có hàng:</span>{' '}
                                        <span className="font-medium">{timeline.loaded_km} km</span>
                                    </p>
                                    <p>
                                        <span className="text-slate-500">Không hàng:</span>{' '}
                                        <span className="font-medium">{timeline.empty_km} km</span>
                                    </p>
                                </div>
                                {timeline.checkpoints.length === 0 ? (
                                    <p className="text-slate-500">Chưa có mốc hành trình.</p>
                                ) : (
                                    <ol className="space-y-2">
                                        {timeline.checkpoints.map((checkpoint) => (
                                            <li key={checkpoint.id} className="rounded border border-slate-200 p-3">
                                                <div className="flex flex-wrap items-center justify-between gap-2">
                                                    <span className="font-medium text-slate-900">
                                                        {checkpoint.label}
                                                    </span>
                                                    <span className="text-slate-500">{checkpoint.occurred_at}</span>
                                                </div>
                                                <div className="mt-1 flex flex-wrap gap-3 text-slate-600">
                                                    {checkpoint.stop_name && <span>{checkpoint.stop_name}</span>}
                                                    {checkpoint.km_reading != null && (
                                                        <span>{checkpoint.km_reading} km</span>
                                                    )}
                                                    {checkpoint.photos.length > 0 && (
                                                        <span>{checkpoint.photos.length} ảnh</span>
                                                    )}
                                                </div>
                                            </li>
                                        ))}
                                    </ol>
                                )}
                            </div>
                        )}
                    </div>
                </div>
            )}
        </>
    );
}
