import { t as e } from "./ReportFilters-C8_ZJd63.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { Fragment as r, jsx as i, jsxs as a } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverTimesheetReport.tsx
function o({ year: o, month: s, station: c, daysInMonth: l, rows: u, exportUrl: d }) {
	let f = Array.from({ length: l }, (e, t) => t + 1);
	return /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ i(t, { title: "Bảng công lái xe" }), /* @__PURE__ */ a("main", {
		className: "mx-auto max-w-full space-y-4 p-6",
		children: [
			/* @__PURE__ */ a("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ a("div", { children: [/* @__PURE__ */ i("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Bảng công lái xe"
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
						href: d,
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
				action: "/admin/driver-timesheet-reports",
				year: o,
				month: s,
				station: c
			}),
			/* @__PURE__ */ i("div", {
				className: "overflow-x-auto rounded-lg border border-slate-200",
				children: /* @__PURE__ */ a("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ i("thead", {
						className: "bg-slate-50 text-center text-slate-600",
						children: /* @__PURE__ */ a("tr", { children: [
							/* @__PURE__ */ i("th", {
								className: "px-2 py-2 text-left",
								children: "Mã NV"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-2 py-2 text-left",
								children: "Lái xe"
							}),
							f.map((e) => /* @__PURE__ */ i("th", {
								className: "px-2 py-2",
								children: e
							}, e)),
							/* @__PURE__ */ i("th", {
								className: "px-2 py-2",
								children: "Tổng công"
							})
						] })
					}), /* @__PURE__ */ a("tbody", { children: [u.map((e) => /* @__PURE__ */ a("tr", {
						"data-testid": `timesheet-row-${e.driver_id}`,
						className: "border-t border-slate-100 text-center",
						children: [
							/* @__PURE__ */ i("td", {
								className: "px-2 py-2 text-left",
								children: e.employee_code ?? ""
							}),
							/* @__PURE__ */ i("td", {
								className: "px-2 py-2 text-left",
								children: e.driver_name
							}),
							e.days.map((e) => /* @__PURE__ */ i("td", {
								className: [
									"px-2 py-2",
									e.is_short ? "bg-amber-50 text-amber-700" : "",
									e.is_mismatch ? "font-semibold text-red-600" : ""
								].join(" "),
								children: e.symbol
							}, e.day)),
							/* @__PURE__ */ i("td", {
								className: "px-2 py-2 font-medium",
								children: e.total_credit
							})
						]
					}, e.driver_id)), u.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: l + 3,
						children: "Chưa có ca trực trong tháng."
					}) })] })]
				})
			}),
			/* @__PURE__ */ i("p", {
				className: "text-xs text-slate-500",
				children: "Ký hiệu: X = đủ ngày, X/2 = nửa ngày, Y/2 = nửa đêm, ! = thiếu giờ."
			})
		]
	})] });
}
export { o as default };
