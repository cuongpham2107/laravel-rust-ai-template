import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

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

interface FlashProps {
    flash?: { message?: string };
}

export default function VehicleKmCycleReport({ year, month, rows }: Props) {
    const { flash } = usePage() as unknown as FlashProps;
    const [importOpen, setImportOpen] = useState(false);
    const [editRow, setEditRow] = useState<CycleRow | null>(null);
    const importForm = useForm<{ year: number; month: number; file: File | null }>({
        year,
        month,
        file: null,
    });
    const editForm = useForm<{ km_limit: number }>({ km_limit: 0 });

    useEffect(() => {
        importForm.setData({ year, month });
    }, [year, month]);

    function openEditModal(row: CycleRow) {
        editForm.clearErrors();
        editForm.setData('km_limit', row.km_limit);
        setEditRow(row);
    }

    function submitEdit(event: React.FormEvent) {
        event.preventDefault();
        if (!editRow) return;
        editForm.post(`/admin/vehicle-km-cycle-reports/${editRow.id}/limit`, {
            preserveScroll: true,
            onSuccess: () => setEditRow(null),
        });
    }

    return (
        <>
            <Head title="Kỳ km xe" />
            <main className="w-full space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-xl font-semibold text-slate-900">Kỳ km xe</h1>
                        <p className="text-sm text-slate-500">
                            Chu kỳ từ 12:00 ngày 23 tháng trước đến 12:00 ngày 23 tháng này · Tháng {month}/{year}
                        </p>
                    </div>
                    <div className="flex items-center gap-3">
                        <button
                            type="button"
                            onClick={() => setImportOpen(true)}
                            className="rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500"
                        >
                            Import km đầu kỳ
                        </button>
                        <Link href="/admin" className="text-sm text-blue-600 hover:underline">
                            Về bảng điều khiển
                        </Link>
                    </div>
                </div>
                {flash?.message && (
                    <p className="rounded border border-emerald-200 bg-emerald-50 px-3 py-2 text-sm text-emerald-700">
                        {flash.message}
                    </p>
                )}
                <ReportFilters action="/admin/vehicle-km-cycle-reports" year={year} month={month} />

                <div className="overflow-x-auto rounded-lg border border-border bg-card shadow-xs">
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
                                <th className="px-3 py-2">Thao tác</th>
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
                                    <td className="px-3 py-2">
                                        {row.tracks_km_over && (
                                            <button
                                                type="button"
                                                onClick={() => openEditModal(row)}
                                                className="rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
                                            >
                                                Sửa định mức
                                            </button>
                                        )}
                                    </td>
                                </tr>
                            ))}
                            {rows.length === 0 && (
                                <tr>
                                    <td className="px-3 py-6 text-center text-slate-500" colSpan={10}>
                                        Chưa có kỳ km trong tháng.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </main>

            {editRow && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4">
                    <form
                        role="dialog"
                        aria-modal="true"
                        aria-label="Sửa km định mức"
                        onSubmit={submitEdit}
                        className="w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl"
                    >
                        <div>
                            <h2 className="text-lg font-semibold text-slate-900">
                                Sửa km định mức xe {editRow.plate_number}
                            </h2>
                            <p className="mt-1 text-sm text-slate-500">
                                Km vượt và tiền vượt của kỳ được tính lại theo số này.
                            </p>
                        </div>
                        <label className="flex flex-col text-sm text-slate-700">
                            Km định mức
                            <input
                                type="number"
                                min={1000}
                                max={100000}
                                value={editForm.data.km_limit}
                                onChange={(event) => editForm.setData('km_limit', Number(event.target.value))}
                                className="mt-1 rounded border border-slate-300 px-3 py-1.5 text-slate-900"
                            />
                        </label>
                        {editForm.errors.km_limit && <p className="text-sm text-red-600">{editForm.errors.km_limit}</p>}
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setEditRow(null)}
                                className="rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50"
                            >
                                Hủy
                            </button>
                            <button
                                type="submit"
                                disabled={editForm.processing}
                                className="rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50"
                            >
                                Lưu
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {importOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4">
                    <form
                        role="dialog"
                        aria-modal="true"
                        aria-label="Import km đầu kỳ"
                        className="w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl"
                        onSubmit={(event) => {
                            event.preventDefault();
                            importForm.post('/admin/vehicle-km-cycle-reports/import', { forceFormData: true });
                        }}
                    >
                        <div>
                            <h2 className="text-lg font-semibold text-slate-900">Import km đầu kỳ</h2>
                            <p className="mt-1 text-sm text-slate-500">
                                Tháng {month}/{year}. Cập nhật km đầu kỳ đã chốt với kế toán.
                            </p>
                        </div>
                        <label className="flex flex-col text-sm text-slate-700">
                            Tệp Excel km đầu kỳ
                            <input
                                type="file"
                                accept=".xlsx"
                                onChange={(event) => importForm.setData('file', event.target.files?.[0] ?? null)}
                                className="mt-1 text-slate-900"
                            />
                        </label>
                        {importForm.errors.file && <p className="text-sm text-red-600">{importForm.errors.file}</p>}
                        <div className="flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setImportOpen(false)}
                                className="rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50"
                            >
                                Hủy
                            </button>
                            <button
                                type="submit"
                                disabled={importForm.processing || !importForm.data.file}
                                className="rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50"
                            >
                                Nhập km đầu kỳ
                            </button>
                        </div>
                    </form>
                </div>
            )}
        </>
    );
}
