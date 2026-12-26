import { Head, Link } from '@inertiajs/react';

import ReportFilters from '../../components/ReportFilters';

interface VehicleKmRow {
    vehicle_id: number;
    plate_number: string;
    loaded_km: number;
    empty_km: number;
    total_km: number;
    trip_count: number;
}

interface AuditFinding {
    vehicle_id: number;
    plate_number: string;
    trip_id: number;
    source: string;
    kind: string;
    km?: number | null;
    minutes?: number | null;
    km_per_hour?: number | null;
}

interface Props {
    year: number;
    month: number;
    from: string;
    to: string;
    tab: string;
    search?: string | null;
    rows: VehicleKmRow[];
    findings: AuditFinding[];
}

export default function VehicleKmReport({ year, month, tab, search, rows, findings }: Props) {
    const kmTab = tab === 'audit' ? 'km' : tab;
    const auditHref = `/admin/vehicle-km-reports?year=${year}&month=${month}&tab=audit`;
    const kmHref = `/admin/vehicle-km-reports?year=${year}&month=${month}&tab=km`;

    return (
        <>
            <Head title="Báo cáo km xe" />
            <main className="w-full space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Báo cáo km xe</h1>
                        <p className="text-sm text-slate-500">
                            Tháng {month}/{year}
                        </p>
                    </div>
                    <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                        Về bảng điều khiển
                    </Link>
                </div>
                <div className="flex flex-wrap items-end gap-4">
                    <ReportFilters action="/admin/vehicle-km-reports" year={year} month={month} />
                    <nav className="flex gap-2" aria-label="Chế độ báo cáo">
                        <Link
                            href={kmHref}
                            className={`rounded-md px-3 py-1.5 text-sm font-medium ${kmTab === 'km' ? 'bg-primary text-primary-foreground' : 'bg-secondary text-secondary-foreground'}`}
                        >
                            Km xe
                        </Link>
                        <Link
                            href={auditHref}
                            className={`rounded-md px-3 py-1.5 text-sm font-medium ${tab === 'audit' ? 'bg-primary text-primary-foreground' : 'bg-secondary text-secondary-foreground'}`}
                        >
                            Rà lỗi km
                        </Link>
                    </nav>
                </div>

                {tab === 'audit' ? (
                    <>
                        <form method="get" action="/admin/vehicle-km-reports" className="flex items-end gap-2">
                            <input type="hidden" name="year" value={year} />
                            <input type="hidden" name="month" value={month} />
                            <input type="hidden" name="tab" value="audit" />
                            <label className="flex flex-col text-sm text-slate-600">
                                Tìm biển số
                                <input
                                    type="text"
                                    name="search"
                                    defaultValue={search ?? ''}
                                    className="mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900"
                                />
                            </label>
                            <button
                                type="submit"
                                className="rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground"
                            >
                                Tìm
                            </button>
                        </form>
                        <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
                            <table className="min-w-full text-sm">
                                <thead className="bg-slate-50 text-left text-slate-600">
                                    <tr>
                                        <th className="px-3 py-2">Biển số</th>
                                        <th className="px-3 py-2">Chuyến</th>
                                        <th className="px-3 py-2">Nguồn</th>
                                        <th className="px-3 py-2">Bất thường</th>
                                        <th className="px-3 py-2">Km</th>
                                        <th className="px-3 py-2">Phút</th>
                                        <th className="px-3 py-2">Km/h</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {findings.map((finding, index) => (
                                        <tr key={`${finding.trip_id}-${index}`} className="border-t border-slate-100">
                                            <td className="px-3 py-2">{finding.plate_number}</td>
                                            <td className="px-3 py-2">#{finding.trip_id}</td>
                                            <td className="px-3 py-2">{finding.source}</td>
                                            <td className="px-3 py-2">{finding.kind}</td>
                                            <td className="px-3 py-2">{finding.km ?? ''}</td>
                                            <td className="px-3 py-2">{finding.minutes ?? ''}</td>
                                            <td className="px-3 py-2">{finding.km_per_hour ?? ''}</td>
                                        </tr>
                                    ))}
                                    {findings.length === 0 && (
                                        <tr>
                                            <td className="px-3 py-6 text-center text-slate-500" colSpan={7}>
                                                Không phát hiện bất thường km.
                                            </td>
                                        </tr>
                                    )}
                                </tbody>
                            </table>
                        </div>
                    </>
                ) : (
                    <div className="overflow-x-auto rounded-lg border border-slate-200">
                        <table className="min-w-full text-sm">
                            <thead className="bg-slate-50 text-left text-slate-600">
                                <tr>
                                    <th className="px-3 py-2">Biển số</th>
                                    <th className="px-3 py-2">Km có hàng</th>
                                    <th className="px-3 py-2">Km không hàng</th>
                                    <th className="px-3 py-2">Tổng km</th>
                                    <th className="px-3 py-2">Số chuyến</th>
                                </tr>
                            </thead>
                            <tbody>
                                {rows.map((row) => (
                                    <tr key={row.vehicle_id} className="border-t border-slate-100">
                                        <td className="px-3 py-2">{row.plate_number}</td>
                                        <td className="px-3 py-2">{row.loaded_km}</td>
                                        <td className="px-3 py-2">{row.empty_km}</td>
                                        <td className="px-3 py-2">{row.total_km}</td>
                                        <td className="px-3 py-2">{row.trip_count}</td>
                                    </tr>
                                ))}
                                {rows.length === 0 && (
                                    <tr>
                                        <td className="px-3 py-6 text-center text-slate-500" colSpan={5}>
                                            Chưa có km xe trong tháng.
                                        </td>
                                    </tr>
                                )}
                            </tbody>
                        </table>
                    </div>
                )}
            </main>
        </>
    );
}
