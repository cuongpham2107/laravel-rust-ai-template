import { errorMessage as e, requestJson as t } from '@halogenhq/core';
import { router as n } from '@inertiajs/react';
import { useState as r } from 'react';
import { Fragment as i, jsx as a, jsxs as o } from 'react/jsx-runtime';
// resources/js/pages/Admin/DispatchBoard.tsx
var s =
        'rounded-md border border-border bg-background px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50',
    c =
        'rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50',
    l = 'h-9 w-full rounded-md border border-input bg-background px-3 text-sm';
function u(e, t) {
    let n = e.get(t);
    return typeof n == 'string' ? n : '';
}
function d({ props: d }) {
    let [f, p] = r(!1),
        [m, h] = r(null),
        [g, _] = r(null),
        [v, y] = r(null),
        [b, x] = r(!1),
        [S, C] = r(null),
        [w, T] = r(null),
        [E, D] = r(d.date),
        [O, k] = r(d.statusFilter ?? ''),
        A = async () => {
            n.reload({ only: ['props'] });
        },
        j = async (t) => {
            T(null);
            try {
                await t();
            } catch (t) {
                T(e(t) ?? 'Không thực hiện được thao tác.');
            }
        },
        M = async (e, t) => {
            n.get(
                window.location.pathname,
                {
                    date: e || void 0,
                    status: t || void 0,
                },
                {
                    only: ['props'],
                    preserveState: !0,
                    preserveScroll: !0,
                },
            );
        },
        N = async (e) => {
            e.preventDefault();
            let n = new FormData(e.currentTarget),
                r = {
                    area_id: Number(n.get('areaId')),
                    customer_id: Number(n.get('customerId')),
                    order_type: u(n, 'orderType') || 'HHHK',
                    cargo_name: u(n, 'cargoName') || null,
                    total_packages: n.get('totalPackages') ? Number(n.get('totalPackages')) : null,
                    total_weight: u(n, 'totalWeight') || null,
                    notes: u(n, 'notes') || null,
                    pickup_location_id: n.get('pickupLocationId') ? Number(n.get('pickupLocationId')) : null,
                    delivery_location_id: n.get('deliveryLocationId') ? Number(n.get('deliveryLocationId')) : null,
                };
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.createOrder,
                    data: r,
                }),
                    C('Đã tạo đơn hàng.'),
                    p(!1),
                    await A());
            });
        },
        P = async (e) => {
            if ((e.preventDefault(), !m)) return;
            let n = new FormData(e.currentTarget),
                r = {
                    order_id: m.id,
                    vehicle_id: Number(n.get('vehicleId')),
                    driver_id: n.get('driverId') ? Number(n.get('driverId')) : null,
                };
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.assignOrder,
                    data: r,
                }),
                    C('Đã gán xe cho đơn.'),
                    h(null),
                    await A());
            });
        },
        F = async (e) => {
            if ((e.preventDefault(), !g)) return;
            let n = new FormData(e.currentTarget),
                r = {
                    order_id: g.id,
                    vehicle_id: Number(n.get('vehicleId')),
                    driver_id: n.get('driverId') ? Number(n.get('driverId')) : null,
                };
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.reassignOrder,
                    data: r,
                }),
                    C('Đã đổi xe và giữ nguyên mã chuyến.'),
                    _(null),
                    await A());
            });
        },
        I = async (e) => {
            if ((e.preventDefault(), !v)) return;
            let n = new FormData(e.currentTarget),
                r = {
                    order_id: v.id,
                    area_id: Number(n.get('areaId')),
                    customer_id: Number(n.get('customerId')),
                    order_type: u(n, 'orderType') || 'HHHK',
                    cargo_name: u(n, 'cargoName') || null,
                    total_packages: n.get('totalPackages') ? Number(n.get('totalPackages')) : null,
                    total_weight: u(n, 'totalWeight') || null,
                    notes: u(n, 'notes') || null,
                };
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.updateOrder,
                    data: r,
                }),
                    C('Đã cập nhật đơn hàng.'),
                    y(null),
                    await A());
            });
        },
        L = async (e) => {
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.sendOrder,
                    data: { order_id: e.id },
                }),
                    C('Đã gửi lệnh chuyến.'),
                    await A());
            });
        },
        R = async (e) => {
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.recallOrder,
                    data: { order_id: e.id },
                }),
                    C('Đã thu hồi chuyến về nháp.'),
                    await A());
            });
        },
        z = async (e) => {
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.cancelOrder,
                    data: {
                        order_id: e.id,
                        reason: 'Hủy từ bảng điều phối',
                    },
                }),
                    C('Đã hủy đơn.'),
                    await A());
            });
        },
        B = async (e) => {
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.deleteDraft,
                    data: { order_id: e.id },
                }),
                    C('Đã xóa đơn nháp.'),
                    await A());
            });
        },
        V = async (e) => {
            await j(async () => {
                (await t({
                    method: 'post',
                    url: d.handlers.replicateOrder,
                    data: { order_id: e.id },
                }),
                    C('Đã sao chép đơn.'),
                    await A());
            });
        };
    return /* @__PURE__ */ o('div', {
        className: 'space-y-6',
        children: [
            S &&
                /* @__PURE__ */ a('div', {
                    className: 'rounded-md border border-emerald-300 bg-emerald-50 p-3 text-sm',
                    children: S,
                }),
            w &&
                /* @__PURE__ */ a('div', {
                    className: 'rounded-md border border-red-300 bg-red-50 p-3 text-sm',
                    children: w,
                }),
            /* @__PURE__ */ a('section', {
                className: 'rounded-lg border bg-card p-4',
                children: /* @__PURE__ */ o('div', {
                    className: 'flex flex-wrap items-end gap-3',
                    children: [
                        /* @__PURE__ */ o('label', {
                            className: 'flex flex-col gap-1 text-sm',
                            children: [
                                /* @__PURE__ */ a('span', { children: 'Ngày' }),
                                /* @__PURE__ */ a('input', {
                                    className: l,
                                    type: 'date',
                                    value: E,
                                    onChange: (e) => D(e.target.value),
                                }),
                            ],
                        }),
                        /* @__PURE__ */ o('label', {
                            className: 'flex flex-col gap-1 text-sm',
                            children: [
                                /* @__PURE__ */ a('span', { children: 'Trạng thái đơn' }),
                                /* @__PURE__ */ o('select', {
                                    className: l,
                                    value: O,
                                    onChange: (e) => k(e.target.value),
                                    children: [
                                        /* @__PURE__ */ a('option', {
                                            value: '',
                                            children: 'Tất cả',
                                        }),
                                        d.options.orderStatuses.map((e) =>
                                            /* @__PURE__ */ a(
                                                'option',
                                                {
                                                    value: e.key,
                                                    children: e.label,
                                                },
                                                e.key,
                                            ),
                                        ),
                                    ],
                                }),
                            ],
                        }),
                        /* @__PURE__ */ a('button', {
                            className: s,
                            type: 'button',
                            onClick: () => void M(E, O),
                            children: 'Lọc',
                        }),
                        /* @__PURE__ */ a('button', {
                            className: s,
                            type: 'button',
                            onClick: () => {
                                (D(d.today), k(''), M(d.today, ''));
                            },
                            children: 'Hôm nay',
                        }),
                        /* @__PURE__ */ a('span', {
                            className: 'text-sm text-muted-foreground',
                            children: d.dateLabel,
                        }),
                    ],
                }),
            }),
            /* @__PURE__ */ o('section', {
                className: 'space-y-3 rounded-lg border bg-card p-4',
                children: [
                    /* @__PURE__ */ o('div', {
                        className: 'flex flex-wrap items-center justify-between gap-2',
                        children: [
                            /* @__PURE__ */ a('h2', {
                                className: 'text-lg font-semibold',
                                children: 'Kế hoạch đơn',
                            }),
                            /* @__PURE__ */ o('div', {
                                className: 'flex gap-2',
                                children: [
                                    /* @__PURE__ */ a('button', {
                                        className: c,
                                        type: 'button',
                                        onClick: () => p(!f),
                                        children: 'Tạo đơn',
                                    }),
                                    /* @__PURE__ */ a('button', {
                                        className: s,
                                        type: 'button',
                                        onClick: () => x(!b),
                                        children: 'Tạo chuyến rỗng',
                                    }),
                                ],
                            }),
                        ],
                    }),
                    f &&
                        /* @__PURE__ */ o('form', {
                            className: 'grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3',
                            onSubmit: N,
                            children: [
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Khu vực' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'areaId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn khu vực',
                                                }),
                                                d.options.areas.map((e) =>
                                                    /* @__PURE__ */ o(
                                                        'option',
                                                        {
                                                            value: e.id,
                                                            children: [e.code, ' - ', e.name],
                                                        },
                                                        e.id,
                                                    ),
                                                ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Khách hàng' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'customerId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn khách hàng',
                                                }),
                                                d.options.customers.map((e) =>
                                                    /* @__PURE__ */ o(
                                                        'option',
                                                        {
                                                            value: e.id,
                                                            children: [e.code, ' - ', e.name],
                                                        },
                                                        e.id,
                                                    ),
                                                ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Loại đơn' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'orderType',
                                            defaultValue: 'HHHK',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: 'HHHK',
                                                    children: 'HHHK',
                                                }),
                                                /* @__PURE__ */ a('option', {
                                                    value: 'external',
                                                    children: 'Hàng ngoài',
                                                }),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Điểm lấy' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'pickupLocationId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn điểm lấy',
                                                }),
                                                d.options.locations.map((e) =>
                                                    /* @__PURE__ */ o(
                                                        'option',
                                                        {
                                                            value: e.id,
                                                            children: [e.code ? `${e.code} - ` : '', e.name],
                                                        },
                                                        e.id,
                                                    ),
                                                ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Điểm trả' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'deliveryLocationId',
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    children: 'Không chọn',
                                                }),
                                                d.options.locations.map((e) =>
                                                    /* @__PURE__ */ o(
                                                        'option',
                                                        {
                                                            value: e.id,
                                                            children: [e.code ? `${e.code} - ` : '', e.name],
                                                        },
                                                        e.id,
                                                    ),
                                                ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Tên hàng' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'cargoName',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Số kiện' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'totalPackages',
                                            type: 'number',
                                            min: 0,
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Tổng trọng lượng' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'totalWeight',
                                            type: 'number',
                                            step: '0.01',
                                            min: 0,
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Ghi chú' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'notes',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('div', {
                                    className: 'flex items-end gap-2 md:col-span-3',
                                    children: [
                                        /* @__PURE__ */ a('button', {
                                            className: c,
                                            type: 'submit',
                                            children: 'Lưu đơn',
                                        }),
                                        /* @__PURE__ */ a('button', {
                                            className: s,
                                            type: 'button',
                                            onClick: () => p(!1),
                                            children: 'Đóng',
                                        }),
                                    ],
                                }),
                            ],
                        }),
                    b &&
                        /* @__PURE__ */ o('form', {
                            className: 'grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3',
                            onSubmit: async (e) => {
                                e.preventDefault();
                                let n = new FormData(e.currentTarget),
                                    r = {
                                        vehicle_id: Number(n.get('vehicleId')),
                                        driver_id: n.get('driverId') ? Number(n.get('driverId')) : null,
                                        start_location_id: n.get('startLocationId')
                                            ? Number(n.get('startLocationId'))
                                            : null,
                                        end_location_id: n.get('endLocationId') ? Number(n.get('endLocationId')) : null,
                                        note: u(n, 'note') || null,
                                    };
                                await j(async () => {
                                    (await t({
                                        method: 'post',
                                        url: d.handlers.createEmptyTrip,
                                        data: r,
                                    }),
                                        C('Đã tạo chuyến rỗng.'),
                                        x(!1),
                                        await A());
                                });
                            },
                            children: [
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Xe chuyến rỗng' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'vehicleId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn xe',
                                                }),
                                                d.options.vehicles
                                                    .filter((e) => e.isActive)
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.plateNumber,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Lái xe chuyến rỗng' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'driverId',
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    children: 'Không chọn (xe thuê ngoài)',
                                                }),
                                                d.options.drivers
                                                    .filter((e) => e.isActive)
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.name,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Ghi chú chuyến rỗng' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'note',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ a('div', {
                                    className: 'flex items-end gap-2 md:col-span-3',
                                    children: /* @__PURE__ */ a('button', {
                                        className: c,
                                        type: 'submit',
                                        children: 'Lưu chuyến rỗng',
                                    }),
                                }),
                            ],
                        }),
                    v &&
                        /* @__PURE__ */ o('form', {
                            className: 'grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3',
                            onSubmit: I,
                            children: [
                                /* @__PURE__ */ o('h3', {
                                    className: 'font-medium md:col-span-3',
                                    children: ['Sửa đơn ', v.orderCode],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Khu vực' }),
                                        /* @__PURE__ */ a('select', {
                                            className: l,
                                            name: 'areaId',
                                            defaultValue: v.areaId,
                                            required: !0,
                                            children: d.options.areas.map((e) =>
                                                /* @__PURE__ */ o(
                                                    'option',
                                                    {
                                                        value: e.id,
                                                        children: [e.code, ' - ', e.name],
                                                    },
                                                    e.id,
                                                ),
                                            ),
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Khách hàng' }),
                                        /* @__PURE__ */ a('select', {
                                            className: l,
                                            name: 'customerId',
                                            defaultValue: v.customerId,
                                            required: !0,
                                            children: d.options.customers.map((e) =>
                                                /* @__PURE__ */ o(
                                                    'option',
                                                    {
                                                        value: e.id,
                                                        children: [e.code, ' - ', e.name],
                                                    },
                                                    e.id,
                                                ),
                                            ),
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Loại đơn' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'orderType',
                                            defaultValue: v.orderType,
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: 'HHHK',
                                                    children: 'HHHK',
                                                }),
                                                /* @__PURE__ */ a('option', {
                                                    value: 'external',
                                                    children: 'Hàng ngoài',
                                                }),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Tên hàng' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'cargoName',
                                            defaultValue: v.cargoName ?? '',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Số kiện' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'totalPackages',
                                            type: 'number',
                                            defaultValue: v.totalPackages ?? '',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Tổng trọng lượng' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'totalWeight',
                                            type: 'number',
                                            step: '0.01',
                                            defaultValue: v.totalWeight ?? '',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm md:col-span-3',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Ghi chú' }),
                                        /* @__PURE__ */ a('input', {
                                            className: l,
                                            name: 'notes',
                                            defaultValue: v.notes ?? '',
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('div', {
                                    className: 'flex items-end gap-2 md:col-span-3',
                                    children: [
                                        /* @__PURE__ */ a('button', {
                                            className: c,
                                            type: 'submit',
                                            children: 'Lưu thay đổi',
                                        }),
                                        /* @__PURE__ */ a('button', {
                                            className: s,
                                            type: 'button',
                                            onClick: () => y(null),
                                            children: 'Đóng',
                                        }),
                                    ],
                                }),
                            ],
                        }),
                    m &&
                        /* @__PURE__ */ o('form', {
                            className: 'flex flex-wrap items-end gap-3 rounded-md border p-3',
                            onSubmit: P,
                            children: [
                                /* @__PURE__ */ o('h3', {
                                    className: 'w-full font-medium',
                                    children: ['Gán xe cho đơn ', m.orderCode],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Xe' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'vehicleId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn xe',
                                                }),
                                                d.options.vehicles
                                                    .filter((e) => e.isActive && e.availability === 'available')
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.plateNumber,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Lái xe' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'driverId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn lái xe',
                                                }),
                                                d.options.drivers
                                                    .filter((e) => e.isActive)
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.name,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ a('button', {
                                    className: c,
                                    type: 'submit',
                                    children: 'Xác nhận gán',
                                }),
                                /* @__PURE__ */ a('button', {
                                    className: s,
                                    type: 'button',
                                    onClick: () => h(null),
                                    children: 'Hủy bỏ',
                                }),
                            ],
                        }),
                    g &&
                        /* @__PURE__ */ o('form', {
                            className: 'flex flex-wrap items-end gap-3 rounded-md border p-3',
                            onSubmit: F,
                            children: [
                                /* @__PURE__ */ o('h3', {
                                    className: 'w-full font-medium',
                                    children: ['Đổi xe giữ mã chuyến ', g.tripCode ?? '', ' cho đơn ', g.orderCode],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Xe mới' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'vehicleId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn xe',
                                                }),
                                                d.options.vehicles
                                                    .filter((e) => e.isActive && e.availability === 'available')
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.plateNumber,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ o('label', {
                                    className: 'flex flex-col gap-1 text-sm',
                                    children: [
                                        /* @__PURE__ */ a('span', { children: 'Lái xe mới' }),
                                        /* @__PURE__ */ o('select', {
                                            className: l,
                                            name: 'driverId',
                                            required: !0,
                                            defaultValue: '',
                                            children: [
                                                /* @__PURE__ */ a('option', {
                                                    value: '',
                                                    disabled: !0,
                                                    children: 'Chọn lái xe',
                                                }),
                                                d.options.drivers
                                                    .filter((e) => e.isActive)
                                                    .map((e) =>
                                                        /* @__PURE__ */ a(
                                                            'option',
                                                            {
                                                                value: e.id,
                                                                children: e.name,
                                                            },
                                                            e.id,
                                                        ),
                                                    ),
                                            ],
                                        }),
                                    ],
                                }),
                                /* @__PURE__ */ a('button', {
                                    className: c,
                                    type: 'submit',
                                    children: 'Xác nhận đổi xe',
                                }),
                                /* @__PURE__ */ a('button', {
                                    className: s,
                                    type: 'button',
                                    onClick: () => _(null),
                                    children: 'Hủy bỏ',
                                }),
                            ],
                        }),
                    /* @__PURE__ */ a('div', {
                        className: 'overflow-x-auto',
                        children: /* @__PURE__ */ o('table', {
                            className: 'w-full text-left text-sm',
                            children: [
                                /* @__PURE__ */ a('thead', {
                                    children: /* @__PURE__ */ o('tr', {
                                        className: 'border-b',
                                        children: [
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Mã đơn',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Khách hàng',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Trạng thái',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Chuyến',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Xe / Lái xe',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Giờ đóng hàng',
                                            }),
                                            /* @__PURE__ */ a('th', {
                                                className: 'p-2',
                                                children: 'Thao tác',
                                            }),
                                        ],
                                    }),
                                }),
                                /* @__PURE__ */ o('tbody', {
                                    children: [
                                        d.orders.map((e) =>
                                            /* @__PURE__ */ o(
                                                'tr',
                                                {
                                                    className: 'border-b align-top',
                                                    children: [
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2 font-medium',
                                                            children: e.orderCode,
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children: e.customerName ?? e.customerId,
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children: e.statusLabel,
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children: e.tripCode ?? '—',
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children:
                                                                [e.vehiclePlate, e.driverName]
                                                                    .filter(Boolean)
                                                                    .join(' · ') || '—',
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children: e.plannedLoadingAt ?? '—',
                                                        }),
                                                        /* @__PURE__ */ a('td', {
                                                            className: 'p-2',
                                                            children: /* @__PURE__ */ o('div', {
                                                                className: 'flex flex-wrap gap-1',
                                                                children: [
                                                                    e.status === 'draft' &&
                                                                        /* @__PURE__ */ a('button', {
                                                                            className: s,
                                                                            type: 'button',
                                                                            onClick: () => h(e),
                                                                            children: 'Gán xe',
                                                                        }),
                                                                    e.status === 'assigned' &&
                                                                        /* @__PURE__ */ a('button', {
                                                                            className: c,
                                                                            type: 'button',
                                                                            onClick: () => void L(e),
                                                                            children: 'Gửi lệnh',
                                                                        }),
                                                                    (e.status === 'assigned' || e.status === 'sent') &&
                                                                        /* @__PURE__ */ o(i, {
                                                                            children: [
                                                                                /* @__PURE__ */ a('button', {
                                                                                    className: s,
                                                                                    type: 'button',
                                                                                    onClick: () => _(e),
                                                                                    children: 'Đổi xe',
                                                                                }),
                                                                                /* @__PURE__ */ a('button', {
                                                                                    className: s,
                                                                                    type: 'button',
                                                                                    onClick: () => void R(e),
                                                                                    children: 'Thu hồi',
                                                                                }),
                                                                            ],
                                                                        }),
                                                                    !['completed', 'cancelled'].includes(e.status) &&
                                                                        /* @__PURE__ */ a('button', {
                                                                            className: s,
                                                                            type: 'button',
                                                                            onClick: () => void z(e),
                                                                            children: 'Hủy',
                                                                        }),
                                                                    !['completed', 'cancelled'].includes(e.status) &&
                                                                        /* @__PURE__ */ a('button', {
                                                                            className: s,
                                                                            type: 'button',
                                                                            onClick: () => y(e),
                                                                            children: 'Sửa',
                                                                        }),
                                                                    e.status === 'draft' &&
                                                                        /* @__PURE__ */ a('button', {
                                                                            className: s,
                                                                            type: 'button',
                                                                            onClick: () => void B(e),
                                                                            children: 'Xóa nháp',
                                                                        }),
                                                                    /* @__PURE__ */ a('button', {
                                                                        className: s,
                                                                        type: 'button',
                                                                        onClick: () => void V(e),
                                                                        children: 'Sao chép',
                                                                    }),
                                                                ],
                                                            }),
                                                        }),
                                                    ],
                                                },
                                                e.id,
                                            ),
                                        ),
                                        d.orders.length === 0 &&
                                            /* @__PURE__ */ a('tr', {
                                                children: /* @__PURE__ */ a('td', {
                                                    className: 'p-3 text-muted-foreground',
                                                    colSpan: 7,
                                                    children: 'Không có đơn trong ngày.',
                                                }),
                                            }),
                                    ],
                                }),
                            ],
                        }),
                    }),
                ],
            }),
            /* @__PURE__ */ o('section', {
                className: 'space-y-3 rounded-lg border bg-card p-4',
                children: [
                    /* @__PURE__ */ a('h2', {
                        className: 'text-lg font-semibold',
                        children: 'Thẻ xe',
                    }),
                    /* @__PURE__ */ a('div', {
                        className: 'grid gap-4 md:grid-cols-3',
                        children: d.vehicleGroups.map((e) =>
                            /* @__PURE__ */ o(
                                'div',
                                {
                                    className: 'space-y-2 rounded-md border p-3',
                                    children: [
                                        /* @__PURE__ */ o('h3', {
                                            className: 'font-medium',
                                            children: [e.label, ' (', e.vehicles.length, ')'],
                                        }),
                                        e.vehicles.map((e) =>
                                            /* @__PURE__ */ o(
                                                'div',
                                                {
                                                    className: 'rounded-md border p-2 text-sm',
                                                    children: [
                                                        /* @__PURE__ */ a('div', {
                                                            className: 'font-semibold',
                                                            children: e.plateNumber,
                                                        }),
                                                        /* @__PURE__ */ a('div', { children: e.availabilityLabel }),
                                                        e.driverName &&
                                                            /* @__PURE__ */ o('div', {
                                                                children: ['Lái xe: ', e.driverName],
                                                            }),
                                                        e.tripCode &&
                                                            /* @__PURE__ */ o('div', {
                                                                children: [
                                                                    'Chuyến ',
                                                                    e.tripCode,
                                                                    ' · ',
                                                                    e.tripStatusLabel,
                                                                ],
                                                            }),
                                                        e.orderCode &&
                                                            /* @__PURE__ */ o('div', {
                                                                children: ['Đơn ', e.orderCode],
                                                            }),
                                                    ],
                                                },
                                                e.id,
                                            ),
                                        ),
                                        e.vehicles.length === 0 &&
                                            /* @__PURE__ */ a('div', {
                                                className: 'text-sm text-muted-foreground',
                                                children: 'Không có xe.',
                                            }),
                                    ],
                                },
                                e.key,
                            ),
                        ),
                    }),
                ],
            }),
            /* @__PURE__ */ o('section', {
                className: 'space-y-3 rounded-lg border bg-card p-4',
                children: [
                    /* @__PURE__ */ a('h2', {
                        className: 'text-lg font-semibold',
                        children: 'Việc cần xử lý ngay',
                    }),
                    /* @__PURE__ */ o('div', {
                        className: 'grid gap-4 md:grid-cols-2',
                        children: [
                            /* @__PURE__ */ o('div', {
                                className: 'space-y-2 rounded-md border p-3',
                                children: [
                                    /* @__PURE__ */ o('h3', {
                                        className: 'font-medium',
                                        children: ['Chuyến chờ đổi lái (', d.actionRequired.handoverTrips.length, ')'],
                                    }),
                                    d.actionRequired.handoverTrips.map((e) =>
                                        /* @__PURE__ */ o(
                                            'div',
                                            {
                                                className: 'rounded-md border p-2 text-sm',
                                                children: [
                                                    /* @__PURE__ */ a('div', {
                                                        className: 'font-semibold',
                                                        children: e.tripCode,
                                                    }),
                                                    /* @__PURE__ */ o('div', {
                                                        children: [e.vehiclePlate ?? e.vehicleId, ' · ', e.statusLabel],
                                                    }),
                                                    e.orderCode &&
                                                        /* @__PURE__ */ o('div', { children: ['Đơn ', e.orderCode] }),
                                                    e.driverName &&
                                                        /* @__PURE__ */ o('div', {
                                                            children: ['Lái xe: ', e.driverName],
                                                        }),
                                                ],
                                            },
                                            e.id,
                                        ),
                                    ),
                                    d.actionRequired.handoverTrips.length === 0 &&
                                        /* @__PURE__ */ a('div', {
                                            className: 'text-sm text-muted-foreground',
                                            children: 'Không có chuyến chờ đổi lái.',
                                        }),
                                ],
                            }),
                            /* @__PURE__ */ o('div', {
                                className: 'space-y-2 rounded-md border p-3',
                                children: [
                                    /* @__PURE__ */ o('h3', {
                                        className: 'font-medium',
                                        children: [
                                            'Báo sai km đang chờ (',
                                            d.actionRequired.pendingKmReports.length,
                                            ')',
                                        ],
                                    }),
                                    d.actionRequired.pendingKmReports.map((e) =>
                                        /* @__PURE__ */ o(
                                            'div',
                                            {
                                                className: 'rounded-md border p-2 text-sm',
                                                children: [
                                                    /* @__PURE__ */ a('div', {
                                                        className: 'font-semibold',
                                                        children: e.tripCode ?? `Chuyến #${e.tripId}`,
                                                    }),
                                                    /* @__PURE__ */ o('div', {
                                                        children: [
                                                            'Báo ',
                                                            String(e.reportedKm),
                                                            ' km · Hệ thống',
                                                            ' ',
                                                            e.systemKm == null ? '—' : String(e.systemKm),
                                                            ' km',
                                                        ],
                                                    }),
                                                    e.vehiclePlate &&
                                                        /* @__PURE__ */ o('div', { children: ['Xe ', e.vehiclePlate] }),
                                                    e.note && /* @__PURE__ */ a('div', { children: e.note }),
                                                ],
                                            },
                                            e.id,
                                        ),
                                    ),
                                    d.actionRequired.pendingKmReports.length === 0 &&
                                        /* @__PURE__ */ a('div', {
                                            className: 'text-sm text-muted-foreground',
                                            children: 'Không có báo sai km đang chờ.',
                                        }),
                                ],
                            }),
                        ],
                    }),
                ],
            }),
        ],
    });
}
export { d as default };
