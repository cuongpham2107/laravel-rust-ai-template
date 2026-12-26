import { Head, Link } from '@inertiajs/react';

interface DriverOption {
    id: number;
    name: string;
}

interface ShiftRow {
    id: number;
    driver_id: number;
    driver_name: string;
    shift_type: string;
    shift_type_label: string;
    started_at: string;
    ended_at: string | null;
    work_date: string;
    total_km: string;
    loaded_km: string;
    empty_km: string;
    status: string;
    vehicles: string[];
}

interface Props {
    year: number;
    month: number;
    month_label: string;
    prev_url: string;
    next_url: string;
    drivers: DriverOption[];
    shifts: ShiftRow[];
    selected_driver_id: number | null;
    selected_shift_type: string | null;
    table_url: string;
    calendar_url: string;
}

function formatTime(value: string | null): string {
    if (!value) {
        return '—';
    }
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) {
        return value;
    }
    return new Intl.DateTimeFormat('vi-VN', {
        hour: '2-digit',
        minute: '2-digit',
        timeZone: 'Asia/Ho_Chi_Minh',
    }).format(date);
}

export default function DriverShiftCalendar({
    year,
    month,
    month_label,
    prev_url,
    next_url,
    drivers,
    shifts,
    selected_driver_id,
    selected_shift_type,
    table_url,
    calendar_url,
}: Props) {
    const grouped = new Map<string, ShiftRow[]>();
    for (const shift of shifts) {
        const list = grouped.get(shift.work_date) ?? [];
        list.push(shift);
        grouped.set(shift.work_date, list);
    }
    const days = Array.from(grouped.entries()).sort(([left], [right]) => left.localeCompare(right));

    return (
        <>
            <Head title="Lịch ca trực lái xe" />
            <main className="mx-auto max-w-6xl space-y-4 p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Lịch ca trực lái xe</h1>
                        <p className="text-sm text-slate-500">{month_label}</p>
                    </div>
                    <div className="flex items-center gap-3">
                        <a
                            href={table_url}
                            className="rounded border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                        >
                            Xem dạng bảng
                        </a>
                        <Link href={prev_url} className="text-sm text-blue-600 hover:underline">
                            Tháng trước
                        </Link>
                        <Link href={next_url} className="text-sm text-blue-600 hover:underline">
                            Tháng sau
                        </Link>
                    </div>
                </div>

                <form method="get" action={calendar_url.split('?')[0]} className="flex flex-wrap items-end gap-3">
                    <input type="hidden" name="year" value={year} />
                    <input type="hidden" name="month" value={month} />
                    <label className="flex flex-col text-sm text-slate-600">
                        Tài xế
                        <select
                            name="driver_id"
                            defaultValue={selected_driver_id ?? ''}
                            className="mt-1 rounded border border-slate-300 px-2 py-1.5 text-sm"
                        >
                            <option value="">Tất cả tài xế</option>
                            {drivers.map((driver) => (
                                <option key={driver.id} value={driver.id}>
                                    {driver.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex flex-col text-sm text-slate-600">
                        Loại ca
                        <select
                            name="shift_type"
                            defaultValue={selected_shift_type ?? ''}
                            className="mt-1 rounded border border-slate-300 px-2 py-1.5 text-sm"
                        >
                            <option value="">Tất cả loại ca</option>
                            <option value="full">Cả ca</option>
                            <option value="morning_half">Nửa ca sáng</option>
                            <option value="night_half">Nửa ca đêm</option>
                        </select>
                    </label>
                    <button
                        type="submit"
                        className="rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500"
                    >
                        Lọc lịch
                    </button>
                </form>

                <div className="space-y-3">
                    {days.map(([day, dayShifts]) => (
                        <section key={day} className="rounded-lg border border-slate-200 p-3">
                            <h2 className="mb-2 text-sm font-semibold text-slate-700">{day}</h2>
                            <div className="grid gap-2 md:grid-cols-2">
                                {dayShifts.map((shift) => (
                                    <div
                                        key={shift.id}
                                        data-testid={`shift-${shift.id}`}
                                        className={`rounded border p-3 text-sm ${
                                            shift.status === 'active'
                                                ? 'border-amber-300 bg-amber-50'
                                                : 'border-emerald-300 bg-emerald-50'
                                        }`}
                                    >
                                        <div className="font-medium text-slate-900">
                                            {shift.driver_name} · {shift.shift_type_label}
                                        </div>
                                        <div className="text-slate-600">
                                            {formatTime(shift.started_at)} – {formatTime(shift.ended_at)}
                                        </div>
                                        <div className="mt-1 text-xs text-slate-600">
                                            Tổng {shift.total_km} km · Có tải {shift.loaded_km} km · Rỗng{' '}
                                            {shift.empty_km} km
                                        </div>
                                        {shift.vehicles.length > 0 && (
                                            <div className="text-xs text-slate-500">
                                                Xe: {shift.vehicles.join(', ')}
                                            </div>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </section>
                    ))}
                    {days.length === 0 && (
                        <p className="rounded border border-dashed border-slate-300 p-6 text-center text-sm text-slate-500">
                            Chưa có ca trực trong tháng.
                        </p>
                    )}
                </div>
            </main>
        </>
    );
}
