import { Head, Link } from '@inertiajs/react';

import ReportFilters from '../../components/ReportFilters';

interface DayCell {
    day: number;
    symbol: string;
    is_short: boolean;
    is_mismatch: boolean;
}

interface TimesheetRow {
    driver_id: number;
    employee_code?: string | null;
    driver_name: string;
    days: DayCell[];
    total_credit: number;
}

interface Props {
    year: number;
    month: number;
    station?: string | null;
    daysInMonth: number;
    rows: TimesheetRow[];
    exportUrl: string;
}

export default function DriverTimesheetReport({ year, month, station, daysInMonth, rows, exportUrl }: Props) {
    const days = Array.from({ length: daysInMonth }, (_, index) => index + 1);

    return (
        <>
            <Head title="Bảng công lái xe" />
            <main className="mx-auto max-w-full space-y-4 p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Bảng công lái xe</h1>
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
                <ReportFilters action="/admin/driver-timesheet-reports" year={year} month={month} station={station} />
                <div className="overflow-x-auto rounded-lg border border-slate-200">
                    <table className="min-w-full text-sm">
                        <thead className="bg-slate-50 text-center text-slate-600">
                            <tr>
                                <th className="px-2 py-2 text-left">Mã NV</th>
                                <th className="px-2 py-2 text-left">Lái xe</th>
                                {days.map((day) => (
                                    <th key={day} className="px-2 py-2">
                                        {day}
                                    </th>
                                ))}
                                <th className="px-2 py-2">Tổng công</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr
                                    key={row.driver_id}
                                    data-testid={`timesheet-row-${row.driver_id}`}
                                    className="border-t border-slate-100 text-center"
                                >
                                    <td className="px-2 py-2 text-left">{row.employee_code ?? ''}</td>
                                    <td className="px-2 py-2 text-left">{row.driver_name}</td>
                                    {row.days.map((cell) => (
                                        <td
                                            key={cell.day}
                                            className={[
                                                'px-2 py-2',
                                                cell.is_short ? 'bg-amber-50 text-amber-700' : '',
                                                cell.is_mismatch ? 'font-semibold text-red-600' : '',
                                            ].join(' ')}
                                        >
                                            {cell.symbol}
                                        </td>
                                    ))}
                                    <td className="px-2 py-2 font-medium">{row.total_credit}</td>
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr>
                                    <td className="px-3 py-6 text-center text-slate-500" colSpan={daysInMonth + 3}>
                                        Chưa có ca trực trong tháng.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
                <p className="text-xs text-slate-500">
                    Ký hiệu: X = đủ ngày, X/2 = nửa ngày, Y/2 = nửa đêm, ! = thiếu giờ.
                </p>
            </main>
        </>
    );
}
