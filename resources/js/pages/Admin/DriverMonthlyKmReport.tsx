import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import ReportFilters from '../../components/ReportFilters';

interface DriverKmRow {
    driver_id: number;
    driver_name: string;
    employee_code?: string | null;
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
    plate?: string | null;
    rows: DriverKmRow[];
    trips: DriverTripRow[];
    page: number;
    perPage: number;
    totalTrips: number;
    lastPage: number;
    exportUrl: string;
}

interface QueuedExport {
    export_id: string;
    status: string;
    status_url: string;
    message?: string;
}

interface ExportStatus {
    export_id: string;
    status: string;
    download_url?: string | null;
    filename?: string | null;
}

function buildReportUrl({
    year,
    month,
    plate,
    page,
    perPage,
}: {
    year: number;
    month: number;
    plate?: string | null;
    page: number;
    perPage: number;
}): string {
    const params = new URLSearchParams({
        year: String(year),
        month: String(month),
    });
    if (plate?.trim()) {
        params.set('plate', plate.trim());
    }
    if (page > 1) {
        params.set('page', String(page));
    }
    if (perPage !== 25) {
        params.set('per_page', String(perPage));
    }
    return `/admin/driver-monthly-km-reports?${params.toString()}`;
}

function triggerBlobDownload(blob: Blob, filename: string) {
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = filename;
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    URL.revokeObjectURL(url);
}

function filenameFromDisposition(header: string | null, fallback: string): string {
    if (!header) {
        return fallback;
    }
    const match = /filename\*?=(?:UTF-8''|")?([^";]+)/i.exec(header);
    return match?.[1] ? decodeURIComponent(match[1].replaceAll('"', '')) : fallback;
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

export default function DriverMonthlyKmReport({
    year,
    month,
    plate,
    rows,
    trips,
    page,
    perPage,
    totalTrips,
    lastPage,
    exportUrl,
}: Props) {
    const [timeline, setTimeline] = useState<TripTimeline | null>(null);
    const [timelineOpen, setTimelineOpen] = useState(false);
    const [timelineLoading, setTimelineLoading] = useState(false);
    const [timelineError, setTimelineError] = useState<string | null>(null);
    const [exporting, setExporting] = useState(false);
    const [exportMessage, setExportMessage] = useState<string | null>(null);
    const [exportError, setExportError] = useState<string | null>(null);
    const [exportDownloadUrl, setExportDownloadUrl] = useState<string | null>(null);
    const [exportFilename, setExportFilename] = useState<string | null>(null);

    async function pollExportStatus(statusUrl: string) {
        for (let attempt = 0; attempt < 120; attempt += 1) {
            await new Promise((resolve) => window.setTimeout(resolve, 1000));
            const response = await fetch(statusUrl, { headers: { Accept: 'application/json' } });
            if (!response.ok) {
                throw new Error('Không kiểm tra được trạng thái xuất Excel.');
            }
            const status = (await response.json()) as ExportStatus;
            if (status.status === 'completed' && status.download_url) {
                setExportDownloadUrl(status.download_url);
                setExportFilename(status.filename ?? null);
                setExportMessage('Tệp Excel đã sẵn sàng để tải về.');
                return;
            }
            if (status.status === 'failed') {
                throw new Error('Xuất Excel thất bại, vui lòng thử lại.');
            }
        }
        throw new Error('Xuất Excel mất quá nhiều thời gian, vui lòng thử lại.');
    }

    async function requestExport() {
        setExporting(true);
        setExportError(null);
        setExportDownloadUrl(null);
        setExportFilename(null);
        setExportMessage('Đang chuẩn bị tệp Excel…');
        try {
            const response = await fetch(exportUrl, {
                headers: {
                    Accept: 'application/json, application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
                },
            });
            if (!response.ok) {
                throw new Error('Không xuất được file Excel.');
            }
            const contentType = response.headers.get('content-type') ?? '';
            if (contentType.includes('application/json')) {
                const queued = (await response.json()) as QueuedExport;
                setExportMessage(queued.message ?? 'Đang tạo tệp Excel trong nền…');
                await pollExportStatus(queued.status_url);
                return;
            }
            const blob = await response.blob();
            const filename = filenameFromDisposition(
                response.headers.get('content-disposition'),
                `km-lai-xe-${year}-${month}.xlsx`,
            );
            triggerBlobDownload(blob, filename);
            setExportMessage('Đã tải file Excel.');
        } catch (error) {
            setExportMessage(null);
            setExportError(error instanceof Error ? error.message : 'Không xuất được file Excel.');
        } finally {
            setExporting(false);
        }
    }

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
                        <button
                            type="button"
                            onClick={() => void requestExport()}
                            disabled={exporting}
                            className="rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            {exporting ? 'Đang xuất…' : 'Xuất Excel'}
                        </button>
                        <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                            Về bảng điều khiển
                        </Link>
                    </div>
                </div>
                <ReportFilters action="/admin/driver-monthly-km-reports" year={year} month={month} plate={plate} />
                {exportMessage && <p className="text-sm text-slate-600">{exportMessage}</p>}
                {exportError && <p className="text-sm text-red-600">{exportError}</p>}
                {exportDownloadUrl && (
                    <a
                        href={exportDownloadUrl}
                        className="inline-flex text-sm font-medium text-blue-600 hover:underline"
                        download={exportFilename ?? undefined}
                    >
                        Tải file Excel {exportFilename ? `(${exportFilename})` : ''}
                    </a>
                )}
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
                    <div className="flex flex-wrap items-center justify-between gap-3 text-sm text-slate-600">
                        <span>
                            Hiển thị {trips.length} / {totalTrips} chuyến · Trang {page}/{lastPage}
                        </span>
                        <div className="flex items-center gap-2">
                            {page > 1 && (
                                <Link
                                    href={buildReportUrl({ year, month, plate, page: page - 1, perPage })}
                                    className="rounded border border-slate-300 px-2 py-1 hover:bg-slate-50"
                                >
                                    Trang trước
                                </Link>
                            )}
                            {page < lastPage && (
                                <Link
                                    href={buildReportUrl({ year, month, plate, page: page + 1, perPage })}
                                    className="rounded border border-slate-300 px-2 py-1 hover:bg-slate-50"
                                >
                                    Trang sau
                                </Link>
                            )}
                            <label className="flex items-center gap-1">
                                Mỗi trang
                                <select
                                    value={perPage}
                                    onChange={(event) =>
                                        window.location.assign(
                                            buildReportUrl({
                                                year,
                                                month,
                                                plate,
                                                page: 1,
                                                perPage: Number(event.target.value),
                                            }),
                                        )
                                    }
                                    className="h-8 rounded border border-slate-300 bg-white px-1"
                                >
                                    {[25, 50, 100].map((size) => (
                                        <option key={size} value={size}>
                                            {size}
                                        </option>
                                    ))}
                                </select>
                            </label>
                        </div>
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
