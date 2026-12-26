import { Head, Link } from '@inertiajs/react';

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

interface Props {
    year: number;
    month: number;
    from: string;
    to: string;
    rows: DriverKmRow[];
    exportUrl: string;
}

export default function DriverMonthlyKmReport({ year, month, rows, exportUrl }: Props) {
    return (
        <>
            <Head title="Km tháng lái xe" />
            <main className="mx-auto max-w-6xl space-y-4 p-6">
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
                <div className="overflow-x-auto rounded-lg border border-slate-200">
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
            </main>
        </>
    );
}
