import { Head, Link } from '@inertiajs/react';
import { useMemo, useState } from 'react';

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

interface DailyTotal {
    day: number;
    full: number;
    morning_half: number;
    night_half: number;
    day_total: number;
    night_total: number;
}

interface RawShift {
    shift_id: number;
    driver_id: number;
    employee_code?: string | null;
    driver_name: string;
    plate?: string | null;
    date: string;
    day: number;
    check_in: string;
    check_out?: string | null;
    day_hours: number;
    night_hours: number;
    picked: string;
    computed?: string | null;
    is_short: boolean;
    is_mismatch: boolean;
    mismatch_note?: string | null;
}

interface Props {
    year: number;
    month: number;
    station?: string | null;
    daysInMonth: number;
    rows: TimesheetRow[];
    daily_totals: DailyTotal[];
    raw_shifts: RawShift[];
    exportUrl: string;
}

const TOTAL_ROWS: { key: keyof Omit<DailyTotal, 'day'>; label: string }[] = [
    { key: 'full', label: 'Tổng X' },
    { key: 'morning_half', label: 'Tổng X/2' },
    { key: 'night_half', label: 'Tổng Y/2' },
    { key: 'day_total', label: 'Tổng làm ca ngày (X + X/2)' },
    { key: 'night_total', label: 'Tổng làm ca đêm (X + Y/2)' },
];

function shiftLabel(shift?: string | null): string {
    switch (shift) {
        case 'full':
            return 'X';
        case 'morning_half':
            return 'X/2';
        case 'night_half':
            return 'Y/2';
        default:
            return '—';
    }
}

function formatHours(value: number): string {
    if (value <= 0) {
        return '–';
    }
    return `${Number(value.toFixed(2))}h`;
}

export default function DriverTimesheetReport({
    year,
    month,
    station,
    daysInMonth,
    rows,
    daily_totals,
    raw_shifts,
    exportUrl,
}: Props) {
    const days = Array.from({ length: daysInMonth }, (_, index) => index + 1);
    const [selectedCell, setSelectedCell] = useState<{ driverId: number; day: number } | null>(null);
    const [logSearch, setLogSearch] = useState('');

    const totalsByDay = useMemo(() => new Map(daily_totals.map((total) => [total.day, total])), [daily_totals]);
    const selectedDriver = selectedCell ? rows.find((row) => row.driver_id === selectedCell.driverId) : null;
    const filteredLogs = useMemo(() => {
        const needle = logSearch.trim().toLowerCase();

        return raw_shifts.filter((log) => {
            if (selectedCell && (log.driver_id !== selectedCell.driverId || log.day !== selectedCell.day)) {
                return false;
            }
            if (needle === '') {
                return true;
            }
            return [log.employee_code ?? '', log.driver_name, log.plate ?? ''].join(' ').toLowerCase().includes(needle);
        });
    }, [raw_shifts, selectedCell, logSearch]);

    return (
        <>
            <Head title="Bảng công lái xe" />
            <main className="w-full space-y-4">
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
                <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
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
                                    {row.days.map((cell) => {
                                        const clickable = cell.symbol !== '' || cell.is_short;
                                        const focused =
                                            selectedCell?.driverId === row.driver_id && selectedCell.day === cell.day;
                                        return (
                                            <td
                                                key={cell.day}
                                                data-testid={`timesheet-cell-${row.driver_id}-${cell.day}`}
                                                onClick={
                                                    clickable
                                                        ? () =>
                                                              setSelectedCell({
                                                                  driverId: row.driver_id,
                                                                  day: cell.day,
                                                              })
                                                        : undefined
                                                }
                                                className={[
                                                    'px-2 py-2',
                                                    clickable ? 'cursor-pointer hover:brightness-95' : '',
                                                    cell.is_short ? 'bg-amber-50 text-amber-700' : '',
                                                    cell.is_mismatch ? 'font-semibold text-red-600' : '',
                                                    focused ? 'ring-2 ring-inset ring-sky-500' : '',
                                                ].join(' ')}
                                            >
                                                {cell.symbol}
                                            </td>
                                        );
                                    })}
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
                        <tfoot className="border-t-2 border-slate-200 bg-slate-50 text-center font-semibold">
                            {TOTAL_ROWS.map(({ key, label }) => {
                                const total = daily_totals.reduce((sum, item) => sum + item[key], 0);
                                return (
                                    <tr key={key}>
                                        <td colSpan={2} className="px-3 py-2 text-left">
                                            {label}
                                        </td>
                                        {days.map((day) => (
                                            <td key={day} className="px-2 py-2">
                                                {totalsByDay.get(day)?.[key] ?? 0}
                                            </td>
                                        ))}
                                        <td className="px-2 py-2">{total}</td>
                                    </tr>
                                );
                            })}
                        </tfoot>
                    </table>
                </div>
                <p className="text-xs text-slate-500">
                    Ký hiệu: X = đủ ngày, X/2 = nửa ngày, Y/2 = nửa đêm, ! = thiếu giờ. Chữ đỏ = khác ca chọn trên app.
                    Bấm một ô để lọc dữ liệu chấm vào-ra.
                </p>

                <section aria-labelledby="timesheet-logs-heading" className="space-y-2">
                    <div className="flex flex-wrap items-center gap-3">
                        <h2 id="timesheet-logs-heading" className="text-base font-semibold text-slate-900">
                            Dữ liệu chấm vào-ra
                        </h2>
                        <span className="text-xs text-slate-500">
                            {filteredLogs.length} ca
                            {selectedCell
                                ? ` · đang lọc: ${selectedDriver?.driver_name ?? `Lái xe #${selectedCell.driverId}`} ngày ${selectedCell.day}`
                                : ''}
                        </span>
                        <div className="ml-auto flex items-center gap-2">
                            <input
                                type="search"
                                value={logSearch}
                                onChange={(event) => setLogSearch(event.target.value)}
                                placeholder="Tìm mã NV, tên hoặc biển số…"
                                aria-label="Tìm mã nhân viên, tên hoặc biển số"
                                className="h-9 w-64 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
                            />
                            {(selectedCell || logSearch !== '') && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setSelectedCell(null);
                                        setLogSearch('');
                                    }}
                                    className="h-9 rounded border border-slate-300 px-3 text-sm font-medium text-slate-700 hover:bg-slate-50"
                                >
                                    Bỏ lọc
                                </button>
                            )}
                        </div>
                    </div>
                    <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
                        <table className="min-w-full text-sm" data-testid="raw-shift-table">
                            <thead className="bg-slate-50 text-left text-slate-600">
                                <tr>
                                    <th className="px-3 py-2">Mã NV</th>
                                    <th className="px-3 py-2">Họ và tên</th>
                                    <th className="px-3 py-2">Ngày công</th>
                                    <th className="px-3 py-2">Giờ vào</th>
                                    <th className="px-3 py-2">Giờ ra</th>
                                    <th className="px-3 py-2">Giờ ca ngày</th>
                                    <th className="px-3 py-2">Giờ ca đêm</th>
                                    <th className="px-3 py-2">Ca chọn trên app</th>
                                    <th className="px-3 py-2">Công tính ra</th>
                                    <th className="px-3 py-2">Ghi chú</th>
                                    <th className="px-3 py-2">Xe</th>
                                </tr>
                            </thead>
                            <tbody>
                                {filteredLogs.map((log) => (
                                    <tr
                                        key={log.shift_id}
                                        data-testid={`raw-shift-row-${log.shift_id}`}
                                        className={[
                                            'border-t border-slate-100',
                                            log.is_mismatch ? 'bg-rose-50' : '',
                                        ].join(' ')}
                                    >
                                        <td className="px-3 py-2">{log.employee_code ?? '—'}</td>
                                        <td className="px-3 py-2 font-medium">{log.driver_name}</td>
                                        <td className="px-3 py-2">{log.date}</td>
                                        <td className="px-3 py-2 tabular-nums">{log.check_in}</td>
                                        <td className="px-3 py-2 tabular-nums">{log.check_out ?? 'Đang trong ca'}</td>
                                        <td className="px-3 py-2 tabular-nums">{formatHours(log.day_hours)}</td>
                                        <td className="px-3 py-2 tabular-nums">{formatHours(log.night_hours)}</td>
                                        <td className="px-3 py-2">{shiftLabel(log.picked)}</td>
                                        <td
                                            className={[
                                                'px-3 py-2 font-semibold',
                                                log.is_mismatch ? 'text-red-600' : '',
                                            ].join(' ')}
                                        >
                                            {log.is_short ? 'Thiếu giờ' : shiftLabel(log.computed)}
                                            {log.is_mismatch && !log.is_short && (
                                                <span className="font-normal"> (lệch ca chọn)</span>
                                            )}
                                        </td>
                                        <td className="px-3 py-2">{log.mismatch_note ?? ''}</td>
                                        <td className="px-3 py-2">{log.plate ?? '—'}</td>
                                    </tr>
                                ))}
                                {filteredLogs.length === 0 && (
                                    <tr>
                                        <td colSpan={11} className="px-3 py-6 text-center text-slate-500">
                                            Không có ca nào.
                                        </td>
                                    </tr>
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            </main>
        </>
    );
}
