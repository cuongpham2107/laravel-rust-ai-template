import { Head, Link, useForm } from '@inertiajs/react';

import ReportFilters from '../../components/ReportFilters';

interface CycleRow {
    id: number;
    vehicle_id: number;
    plate_number: string;
    cycle_start: string;
    cycle_end?: string | null;
    start_km: number;
    end_km?: number | null;
    km_run?: number | null;
    tracks_km_over: boolean;
    km_limit: number;
    over_km: number;
    over_fee: number;
    over_fee_per_km: number;
}

interface Props {
    year: number;
    month: number;
    rows: CycleRow[];
}

export default function VehicleKmCycleReport({ year, month, rows }: Props) {
    const importForm = useForm<{ year: number; month: number; file: File | null }>({
        year,
        month,
        file: null,
    });

    return (
        <>
            <Head title="Kỳ km xe" />
            <main className="mx-auto max-w-6xl space-y-4 p-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Kỳ km xe</h1>
                        <p className="text-sm text-slate-500">
                            Chu kỳ từ 12:00 ngày 23 tháng trước đến 12:00 ngày 23 tháng này · Tháng {month}/{year}
                        </p>
                    </div>
                    <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                        Về bảng điều khiển
                    </Link>
                </div>
                <ReportFilters action="/admin/vehicle-km-cycle-reports" year={year} month={month} />

                <form
                    className="flex flex-wrap items-end gap-3 rounded-lg border border-slate-200 bg-slate-50 p-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        importForm.post('/admin/vehicle-km-cycle-reports/import', { forceFormData: true });
                    }}
                >
                    <label className="flex flex-col text-sm text-slate-600">
                        Tệp Excel km đầu kỳ
                        <input
                            type="file"
                            accept=".xlsx"
                            onChange={(event) => importForm.setData('file', event.target.files?.[0] ?? null)}
                            className="mt-1 text-slate-900"
                        />
                    </label>
                    <button
                        type="submit"
                        disabled={importForm.processing || !importForm.data.file}
                        className="rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50"
                    >
                        Import km đầu kỳ
                    </button>
                </form>

                <div className="overflow-x-auto rounded-lg border border-slate-200">
                    <table className="min-w-full text-sm">
                        <thead className="bg-slate-50 text-left text-slate-600">
                            <tr>
                                <th className="px-3 py-2">Biển số</th>
                                <th className="px-3 py-2">Bắt đầu kỳ</th>
                                <th className="px-3 py-2">Kết thúc kỳ</th>
                                <th className="px-3 py-2">Km đầu</th>
                                <th className="px-3 py-2">Km cuối</th>
                                <th className="px-3 py-2">Km chạy</th>
                                <th className="px-3 py-2">Định mức</th>
                                <th className="px-3 py-2">Vượt km</th>
                                <th className="px-3 py-2">Phí vượt</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr key={row.id} className="border-t border-slate-100">
                                    <td className="px-3 py-2 font-medium">{row.plate_number}</td>
                                    <td className="px-3 py-2">{row.cycle_start}</td>
                                    <td className="px-3 py-2">{row.cycle_end ?? ''}</td>
                                    <td className="px-3 py-2">{row.start_km}</td>
                                    <td className="px-3 py-2">{row.end_km ?? ''}</td>
                                    <td className="px-3 py-2">{row.km_run ?? ''}</td>
                                    <td className="px-3 py-2">{row.km_limit}</td>
                                    <td className="px-3 py-2">{row.over_km}</td>
                                    <td className="px-3 py-2">{row.over_fee}</td>
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr>
                                    <td className="px-3 py-6 text-center text-slate-500" colSpan={9}>
                                        Chưa có kỳ km trong tháng.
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
