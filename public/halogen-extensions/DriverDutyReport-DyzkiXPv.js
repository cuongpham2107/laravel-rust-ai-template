import { t as e } from "./ReportFilters-C8_ZJd63.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { Fragment as r, jsx as i, jsxs as a } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverDutyReport.tsx
function o({ year: o, month: s, rows: c }) {
	return /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ i(t, { title: "Báo cáo trực ca" }), /* @__PURE__ */ a("main", {
		className: "mx-auto max-w-7xl space-y-4 p-6",
		children: [
			/* @__PURE__ */ a("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ a("div", { children: [/* @__PURE__ */ i("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Báo cáo trực ca"
				}), /* @__PURE__ */ a("p", {
					className: "text-sm text-slate-500",
					children: [
						"KPI ca tháng ",
						s,
						"/",
						o
					]
				})] }), /* @__PURE__ */ i(n, {
					href: "/admin",
					className: "text-sm text-blue-600 hover:underline",
					children: "Về bảng điều khiển"
				})]
			}),
			/* @__PURE__ */ i(e, {
				action: "/admin/driver-duty-reports",
				year: o,
				month: s
			}),
			/* @__PURE__ */ i("div", {
				className: "overflow-x-auto rounded-lg border border-slate-200",
				children: /* @__PURE__ */ a("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ i("thead", {
						className: "bg-slate-50 text-left text-slate-600",
						children: /* @__PURE__ */ a("tr", { children: [
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Ngày"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Lái xe"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Mã NV"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Ca"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Bắt đầu"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Kết thúc"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Phút ngày"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Phút đêm"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Công"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Km"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Chuyến"
							})
						] })
					}), /* @__PURE__ */ a("tbody", { children: [c.map((e) => /* @__PURE__ */ a("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.work_date
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.driver_name
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.employee_code ?? ""
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.shift_type
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.started_at
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.ended_at ?? ""
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.day_minutes
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.night_minutes
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.credit ?? "!"
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.km_total
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.trip_count
							})
						]
					}, e.shift_id)), c.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 11,
						children: "Chưa có ca trực trong tháng."
					}) })] })]
				})
			})
		]
	})] });
}
export { o as default };
