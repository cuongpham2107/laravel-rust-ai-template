import { Head, Link } from '@inertiajs/react';

import ReportFilters from '../../components/ReportFilters';

interface DutyRow {
    shift_id: number;
    driver_id: number;
    driver_name: string;
    employee_code?: string | null;
    work_date: string;
    shift_type: string;
    started_at: string;
    ended_at?: string | null;
    day_minutes: number;
    night_minutes: number;
    credit?: string | null;
    credit_value: number;
    km_loaded: number;
    km_empty: number;
    km_total: number;
    trip_count: number;
}

interface Props {
    year: number;
    month: number;
    from: string;
    to: string;
    rows: DutyRow[];
}

export default function DriverDutyReport({ year, month, rows }: Props) {
    return (
        <>
            <Head title="Báo cáo trực ca" />
            <main className="mx-auto max-w-7xl space-y-4 p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Báo cáo trực ca</h1>
                        <p className="text-sm text-slate-500">
                            KPI ca tháng {month}/{year}
                        </p>
                    </div>
                    <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                        Về bảng điều khiển
                    </Link>
                </div>
                <ReportFilters action="/admin/driver-duty-reports" year={year} month={month} />
                <div className="overflow-x-auto rounded-lg border border-slate-200">
                    <table className="min-w-full text-sm">
                        <thead className="bg-slate-50 text-left text-slate-600">
                            <tr>
                                <th className="px-3 py-2">Ngày</th>
                                <th className="px-3 py-2">Lái xe</th>
                                <th className="px-3 py-2">Mã NV</th>
                                <th className="px-3 py-2">Ca</th>
                                <th className="px-3 py-2">Bắt đầu</th>
                                <th className="px-3 py-2">Kết thúc</th>
                                <th className="px-3 py-2">Phút ngày</th>
                                <th className="px-3 py-2">Phút đêm</th>
                                <th className="px-3 py-2">Công</th>
                                <th className="px-3 py-2">Km</th>
                                <th className="px-3 py-2">Chuyến</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr key={row.shift_id} className="border-t border-slate-100">
                                    <td className="px-3 py-2">{row.work_date}</td>
                                    <td className="px-3 py-2">{row.driver_name}</td>
                                    <td className="px-3 py-2">{row.employee_code ?? ''}</td>
                                    <td className="px-3 py-2">{row.shift_type}</td>
                                    <td className="px-3 py-2">{row.started_at}</td>
                                    <td className="px-3 py-2">{row.ended_at ?? ''}</td>
                                    <td className="px-3 py-2">{row.day_minutes}</td>
                                    <td className="px-3 py-2">{row.night_minutes}</td>
                                    <td className="px-3 py-2">{row.credit ?? '!'}</td>
                                    <td className="px-3 py-2">{row.km_total}</td>
                                    <td className="px-3 py-2">{row.trip_count}</td>
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr>
                                    <td className="px-3 py-6 text-center text-slate-500" colSpan={11}>
                                        Chưa có ca trực trong tháng.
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
