import { t as e } from "./ReportFilters-C8_ZJd63.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { Fragment as r, jsx as i, jsxs as a } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverMonthlyKmReport.tsx
function o({ year: o, month: s, rows: c, exportUrl: l }) {
	return /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ i(t, { title: "Km tháng lái xe" }), /* @__PURE__ */ a("main", {
		className: "mx-auto max-w-6xl space-y-4 p-6",
		children: [
			/* @__PURE__ */ a("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ a("div", { children: [/* @__PURE__ */ i("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Báo cáo km tháng lái xe"
				}), /* @__PURE__ */ a("p", {
					className: "text-sm text-slate-500",
					children: [
						"Tháng ",
						s,
						"/",
						o
					]
				})] }), /* @__PURE__ */ a("div", {
					className: "flex items-center gap-3",
					children: [/* @__PURE__ */ i("a", {
						href: l,
						className: "rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500",
						children: "Xuất Excel"
					}), /* @__PURE__ */ i(n, {
						href: "/admin",
						className: "text-sm text-blue-600 hover:underline",
						children: "Về bảng điều khiển"
					})]
				})]
			}),
			/* @__PURE__ */ i(e, {
				action: "/admin/driver-monthly-km-reports",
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
								children: "Lái xe"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Km có hàng"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Km không hàng"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Tổng km"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Số chuyến"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Chuyến bất thường"
							})
						] })
					}), /* @__PURE__ */ a("tbody", { children: [c.map((e) => /* @__PURE__ */ a("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.driver_name
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.loaded_km
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.empty_km
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.total_km
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.trip_count
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.anomalous_trip_count
							})
						]
					}, e.driver_id)), c.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 6,
						children: "Chưa có km trong tháng."
					}) })] })]
				})
			})
		]
	})] });
}
export { o as default };
