import { Head as e, Link as t } from "@inertiajs/react";
import { Fragment as n, jsx as r, jsxs as i } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverShiftCalendar.tsx
function a(e) {
	if (!e) return "—";
	let t = new Date(e);
	return Number.isNaN(t.getTime()) ? e : new Intl.DateTimeFormat("vi-VN", {
		hour: "2-digit",
		minute: "2-digit",
		timeZone: "Asia/Ho_Chi_Minh"
	}).format(t);
}
function o({ year: o, month: s, month_label: c, prev_url: l, next_url: u, drivers: d, shifts: f, selected_driver_id: p, selected_shift_type: m, table_url: h, calendar_url: g }) {
	let _ = /* @__PURE__ */ new Map();
	for (let e of f) {
		let t = _.get(e.work_date) ?? [];
		t.push(e), _.set(e.work_date, t);
	}
	let v = Array.from(_.entries()).sort(([e], [t]) => e.localeCompare(t));
	return /* @__PURE__ */ i(n, { children: [/* @__PURE__ */ r(e, { title: "Lịch ca trực lái xe" }), /* @__PURE__ */ i("main", {
		className: "mx-auto max-w-6xl space-y-4 p-6",
		children: [
			/* @__PURE__ */ i("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Lịch ca trực lái xe"
				}), /* @__PURE__ */ r("p", {
					className: "text-sm text-slate-500",
					children: c
				})] }), /* @__PURE__ */ i("div", {
					className: "flex items-center gap-3",
					children: [
						/* @__PURE__ */ r("a", {
							href: h,
							className: "rounded border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-50",
							children: "Xem dạng bảng"
						}),
						/* @__PURE__ */ r(t, {
							href: l,
							className: "text-sm text-blue-600 hover:underline",
							children: "Tháng trước"
						}),
						/* @__PURE__ */ r(t, {
							href: u,
							className: "text-sm text-blue-600 hover:underline",
							children: "Tháng sau"
						})
					]
				})]
			}),
			/* @__PURE__ */ i("form", {
				method: "get",
				action: g.split("?")[0],
				className: "flex flex-wrap items-end gap-3",
				children: [
					/* @__PURE__ */ r("input", {
						type: "hidden",
						name: "year",
						value: o
					}),
					/* @__PURE__ */ r("input", {
						type: "hidden",
						name: "month",
						value: s
					}),
					/* @__PURE__ */ i("label", {
						className: "flex flex-col text-sm text-slate-600",
						children: ["Tài xế", /* @__PURE__ */ i("select", {
							name: "driver_id",
							defaultValue: p ?? "",
							className: "mt-1 rounded border border-slate-300 px-2 py-1.5 text-sm",
							children: [/* @__PURE__ */ r("option", {
								value: "",
								children: "Tất cả tài xế"
							}), d.map((e) => /* @__PURE__ */ r("option", {
								value: e.id,
								children: e.name
							}, e.id))]
						})]
					}),
					/* @__PURE__ */ i("label", {
						className: "flex flex-col text-sm text-slate-600",
						children: ["Loại ca", /* @__PURE__ */ i("select", {
							name: "shift_type",
							defaultValue: m ?? "",
							className: "mt-1 rounded border border-slate-300 px-2 py-1.5 text-sm",
							children: [
								/* @__PURE__ */ r("option", {
									value: "",
									children: "Tất cả loại ca"
								}),
								/* @__PURE__ */ r("option", {
									value: "full",
									children: "Cả ca"
								}),
								/* @__PURE__ */ r("option", {
									value: "morning_half",
									children: "Nửa ca sáng"
								}),
								/* @__PURE__ */ r("option", {
									value: "night_half",
									children: "Nửa ca đêm"
								})
							]
						})]
					}),
					/* @__PURE__ */ r("button", {
						type: "submit",
						className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500",
						children: "Lọc lịch"
					})
				]
			}),
			/* @__PURE__ */ i("div", {
				className: "space-y-3",
				children: [v.map(([e, t]) => /* @__PURE__ */ i("section", {
					className: "rounded-lg border border-slate-200 p-3",
					children: [/* @__PURE__ */ r("h2", {
						className: "mb-2 text-sm font-semibold text-slate-700",
						children: e
					}), /* @__PURE__ */ r("div", {
						className: "grid gap-2 md:grid-cols-2",
						children: t.map((e) => /* @__PURE__ */ i("div", {
							"data-testid": `shift-${e.id}`,
							className: `rounded border p-3 text-sm ${e.status === "active" ? "border-amber-300 bg-amber-50" : "border-emerald-300 bg-emerald-50"}`,
							children: [
								/* @__PURE__ */ i("div", {
									className: "font-medium text-slate-900",
									children: [
										e.driver_name,
										" · ",
										e.shift_type_label
									]
								}),
								/* @__PURE__ */ i("div", {
									className: "text-slate-600",
									children: [
										a(e.started_at),
										" – ",
										a(e.ended_at)
									]
								}),
								/* @__PURE__ */ i("div", {
									className: "mt-1 text-xs text-slate-600",
									children: [
										"Tổng ",
										e.total_km,
										" km · Có tải ",
										e.loaded_km,
										" km · Rỗng",
										" ",
										e.empty_km,
										" km"
									]
								}),
								e.vehicles.length > 0 && /* @__PURE__ */ i("div", {
									className: "text-xs text-slate-500",
									children: ["Xe: ", e.vehicles.join(", ")]
								})
							]
						}, e.id))
					})]
				}, e)), v.length === 0 && /* @__PURE__ */ r("p", {
					className: "rounded border border-dashed border-slate-300 p-6 text-center text-sm text-slate-500",
					children: "Chưa có ca trực trong tháng."
				})]
			})
		]
	})] });
}
export { o as default };
