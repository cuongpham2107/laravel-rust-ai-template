import { Form } from '@inertiajs/react';

interface Props {
    action: string;
    year: number;
    month: number;
    station?: string | null;
}

export default function ReportFilters({ action, year, month, station }: Props) {
    return (
        <Form method="get" action={action} className="flex flex-wrap items-end gap-3">
            <label className="flex flex-col text-sm text-slate-600">
                Năm
                <input
                    type="number"
                    name="year"
                    defaultValue={year}
                    className="mt-1 w-24 rounded border border-slate-300 px-2 py-1 text-slate-900"
                />
            </label>
            <label className="flex flex-col text-sm text-slate-600">
                Tháng
                <input
                    type="number"
                    name="month"
                    min={1}
                    max={12}
                    defaultValue={month}
                    className="mt-1 w-20 rounded border border-slate-300 px-2 py-1 text-slate-900"
                />
            </label>
            {station !== undefined && (
                <label className="flex flex-col text-sm text-slate-600">
                    Ga
                    <input
                        type="text"
                        name="station"
                        defaultValue={station ?? ''}
                        className="mt-1 w-40 rounded border border-slate-300 px-2 py-1 text-slate-900"
                    />
                </label>
            )}
            <button type="submit" className="rounded bg-slate-900 px-3 py-1.5 text-sm text-white hover:bg-slate-700">
                Xem báo cáo
            </button>
        </Form>
    );
}
