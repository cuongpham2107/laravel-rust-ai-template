import { Form } from '@inertiajs/react';

interface Props {
    action: string;
    year: number;
    month: number;
    station?: string | null;
    plate?: string | null;
}

export default function ReportFilters({ action, year, month, station, plate }: Props) {
    return (
        <Form
            method="get"
            action={action}
            className="flex flex-wrap items-end gap-3 rounded-lg border border-border bg-card p-4 shadow-xs"
        >
            <label className="flex flex-col gap-1 text-xs font-medium text-muted-foreground">
                Năm
                <input
                    type="number"
                    name="year"
                    defaultValue={year}
                    className="h-9 w-24 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
                />
            </label>
            <label className="flex flex-col gap-1 text-xs font-medium text-muted-foreground">
                Tháng
                <input
                    type="number"
                    name="month"
                    min={1}
                    max={12}
                    defaultValue={month}
                    className="h-9 w-20 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
                />
            </label>
            {station !== undefined && (
                <label className="flex flex-col gap-1 text-xs font-medium text-muted-foreground">
                    Ga
                    <input
                        type="text"
                        name="station"
                        defaultValue={station ?? ''}
                        className="h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
                    />
                </label>
            )}
            {plate !== undefined && (
                <label className="flex flex-col gap-1 text-xs font-medium text-muted-foreground">
                    Biển số
                    <input
                        type="text"
                        name="plate"
                        defaultValue={plate ?? ''}
                        placeholder="VD: 29H-12345"
                        className="h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
                    />
                </label>
            )}
            <button
                type="submit"
                className="inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground shadow-xs transition hover:opacity-90"
            >
                Xem báo cáo
            </button>
        </Form>
    );
}
