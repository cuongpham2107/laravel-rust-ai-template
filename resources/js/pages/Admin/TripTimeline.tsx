import { Head, Link } from '@inertiajs/react';

interface TimelineTrip {
    id: number;
    trip_code: string;
    kind: string;
    status: string;
    status_label: string;
    vehicle_plate: string;
    driver_name: string;
    order_code: string | null;
    planned_at: string | null;
    started_at: string | null;
    completed_at: string | null;
    note: string | null;
    start_km: string | null;
    end_km: string | null;
    total_km: string;
}

interface TimelineOrder {
    id: number;
    order_code: string;
    customer_name: string;
    status: string;
    cargo_name: string | null;
    total_packages: number | null;
    total_weight: string | null;
}

interface TimelineCheckpoint {
    id: number;
    checkpoint_type: string;
    label: string;
    occurred_at: string;
    km_reading: string | null;
    vehicle_geo_status: string | null;
    location_geo_status: string | null;
    photo_count: number;
}

interface TimelinePhoto {
    id: number;
    checkpoint_id: number;
    checkpoint_label: string;
    occurred_at: string;
    photo_path: string;
    url: string;
}

interface Props {
    trip: TimelineTrip;
    orders: TimelineOrder[];
    checkpoints: TimelineCheckpoint[];
    photos: TimelinePhoto[];
    photoZipUrl: string;
}

export default function TripTimeline({ trip, orders, checkpoints, photos, photoZipUrl }: Props) {
    return (
        <>
            <Head title={`Dòng thời gian chuyến ${trip.trip_code}`} />
            <main data-testid="trip-timeline" className="mx-auto max-w-6xl space-y-6 p-6">
                <header className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <p className="text-sm text-slate-500">
                            <Link href="/admin/trips" className="hover:underline">
                                Chuyến đi
                            </Link>{' '}
                            / Dòng thời gian
                        </p>
                        <h1 className="text-2xl font-semibold text-slate-900">
                            Dòng thời gian chuyến {trip.trip_code}
                        </h1>
                        <p className="text-sm text-slate-600">
                            {trip.status_label} · Xe {trip.vehicle_plate} · Lái xe {trip.driver_name}
                        </p>
                    </div>
                    {photos.length > 0 ? (
                        <a
                            href={photoZipUrl}
                            className="rounded-md bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
                        >
                            Tải tất cả ảnh (.zip)
                        </a>
                    ) : null}
                </header>

                <section className="rounded-lg border border-slate-200 bg-white p-4">
                    <h2 className="mb-3 text-lg font-semibold text-slate-900">Thông tin chuyến</h2>
                    <dl className="grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-4">
                        <div>
                            <dt className="text-slate-500">Mã chuyến</dt>
                            <dd className="font-medium">{trip.trip_code}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Trạng thái</dt>
                            <dd className="font-medium">{trip.status_label}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Loại chuyến</dt>
                            <dd className="font-medium">{trip.kind}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Biển số xe</dt>
                            <dd className="font-medium">{trip.vehicle_plate}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Lái xe</dt>
                            <dd className="font-medium">{trip.driver_name}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Đơn hàng</dt>
                            <dd className="font-medium">{trip.order_code ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Bắt đầu</dt>
                            <dd className="font-medium">{trip.started_at ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Kết thúc</dt>
                            <dd className="font-medium">{trip.completed_at ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Km bắt đầu</dt>
                            <dd className="font-medium">{trip.start_km ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Km kết thúc</dt>
                            <dd className="font-medium">{trip.end_km ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Quãng đường</dt>
                            <dd className="font-medium">{trip.total_km} km</dd>
                        </div>
                        <div>
                            <dt className="text-slate-500">Ghi chú</dt>
                            <dd className="font-medium">{trip.note ?? '—'}</dd>
                        </div>
                    </dl>
                </section>

                <section className="rounded-lg border border-slate-200 bg-white p-4">
                    <h2 className="mb-3 text-lg font-semibold text-slate-900">Đơn hàng trong chuyến</h2>
                    {orders.length === 0 ? (
                        <p className="text-sm text-slate-500">Chuyến không gắn đơn hàng</p>
                    ) : (
                        <table className="min-w-full text-sm">
                            <thead>
                                <tr className="text-left text-slate-500">
                                    <th className="py-2 pr-4">Mã đơn</th>
                                    <th className="py-2 pr-4">Khách hàng</th>
                                    <th className="py-2 pr-4">Trạng thái</th>
                                    <th className="py-2 pr-4">Hàng hóa</th>
                                    <th className="py-2 pr-4">Số kiện</th>
                                    <th className="py-2">Trọng lượng</th>
                                </tr>
                            </thead>
                            <tbody>
                                {orders.map((order) => (
                                    <tr key={order.id} className="border-t border-slate-100">
                                        <td className="py-2 pr-4 font-medium">{order.order_code}</td>
                                        <td className="py-2 pr-4">{order.customer_name}</td>
                                        <td className="py-2 pr-4">{order.status}</td>
                                        <td className="py-2 pr-4">{order.cargo_name ?? '—'}</td>
                                        <td className="py-2 pr-4">{order.total_packages ?? '—'}</td>
                                        <td className="py-2">{order.total_weight ?? '—'}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}
                </section>

                <section className="rounded-lg border border-slate-200 bg-white p-4">
                    <h2 className="mb-3 text-lg font-semibold text-slate-900">Dòng thời gian mốc hành trình</h2>
                    {checkpoints.length === 0 ? (
                        <p className="text-sm text-slate-500">Chưa có mốc hành trình</p>
                    ) : (
                        <ol className="space-y-3">
                            {checkpoints.map((checkpoint) => (
                                <li
                                    key={checkpoint.id}
                                    data-testid="trip-timeline-checkpoint"
                                    className="rounded-md border border-slate-100 p-3 text-sm"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className="font-medium text-slate-900">{checkpoint.label}</span>
                                        <span className="text-slate-500">{checkpoint.occurred_at}</span>
                                    </div>
                                    <p className="mt-1 text-slate-600">
                                        Km: {checkpoint.km_reading ?? '—'} · GPS xe:{' '}
                                        {checkpoint.vehicle_geo_status ?? '—'} · Geofence điểm:{' '}
                                        {checkpoint.location_geo_status ?? '—'} · Ảnh: {checkpoint.photo_count}
                                    </p>
                                </li>
                            ))}
                        </ol>
                    )}
                </section>

                <section className="rounded-lg border border-slate-200 bg-white p-4">
                    <h2 className="mb-3 text-lg font-semibold text-slate-900">Ảnh chuyến đi</h2>
                    {photos.length === 0 ? (
                        <p className="text-sm text-slate-500">Chưa có ảnh chuyến đi</p>
                    ) : (
                        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            {photos.map((photo) => (
                                <figure key={photo.id} className="overflow-hidden rounded-md border border-slate-200">
                                    <img
                                        src={photo.url}
                                        alt={photo.photo_path}
                                        className="h-40 w-full bg-slate-100 object-cover"
                                    />
                                    <figcaption className="space-y-1 p-2 text-xs text-slate-600">
                                        <div className="font-medium text-slate-900">{photo.checkpoint_label}</div>
                                        <div>{photo.occurred_at}</div>
                                        <div className="truncate">{photo.photo_path}</div>
                                    </figcaption>
                                </figure>
                            ))}
                        </div>
                    )}
                </section>
            </main>
        </>
    );
}
