import { t as e } from "./ReportFilters-DGj5uQoe.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { Fragment as r, jsx as i, jsxs as a } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverDutyReport.tsx
function o(e) {
	return `${e.toFixed(1)} giờ`;
}
function s({ total_shifts: e, total_credit_x: t, total_work_hours: n, total_wait_hours: r, total_km_reports: s }) {
	return /* @__PURE__ */ a("section", {
		"data-testid": "driver-duty-summary-widget",
		className: "rounded-lg border border-slate-200 bg-white p-4",
		children: [/* @__PURE__ */ i("h2", {
			className: "mb-3 text-base font-semibold text-slate-900",
			children: "Tổng hợp ca trực lái xe"
		}), /* @__PURE__ */ a("div", {
			className: "grid gap-3 sm:grid-cols-2 lg:grid-cols-5",
			children: [
				/* @__PURE__ */ a("div", {
					className: "rounded border border-slate-100 p-3",
					children: [/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: "Tổng ca"
					}), /* @__PURE__ */ i("p", {
						className: "text-xl font-semibold text-slate-900",
						children: e
					})]
				}),
				/* @__PURE__ */ a("div", {
					className: "rounded border border-slate-100 p-3",
					children: [/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: "Tổng công X"
					}), /* @__PURE__ */ i("p", {
						className: "text-xl font-semibold text-slate-900",
						children: t
					})]
				}),
				/* @__PURE__ */ a("div", {
					className: "rounded border border-slate-100 p-3",
					children: [/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: "Tổng giờ làm"
					}), /* @__PURE__ */ i("p", {
						className: "text-xl font-semibold text-slate-900",
						children: o(n)
					})]
				}),
				/* @__PURE__ */ a("div", {
					className: "rounded border border-slate-100 p-3",
					children: [/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: "Tổng giờ chờ kho"
					}), /* @__PURE__ */ i("p", {
						className: "text-xl font-semibold text-slate-900",
						children: o(r)
					})]
				}),
				/* @__PURE__ */ a("div", {
					className: "rounded border border-slate-100 p-3",
					children: [/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: "Tổng báo sai km"
					}), /* @__PURE__ */ i("p", {
						className: "text-xl font-semibold text-slate-900",
						children: s
					})]
				})
			]
		})]
	});
}
function c({ year: o, month: c, rows: l, summary: u }) {
	return /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ i(t, { title: "Báo cáo trực ca" }), /* @__PURE__ */ a("main", {
		className: "w-full space-y-4",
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
						c,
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
				month: c
			}),
			/* @__PURE__ */ i(s, { ...u }),
			/* @__PURE__ */ i("div", {
				className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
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
					}), /* @__PURE__ */ a("tbody", { children: [l.map((e) => /* @__PURE__ */ a("tr", {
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
					}, e.shift_id)), l.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 11,
						children: "Chưa có ca trực trong tháng."
					}) })] })]
				})
			})
		]
	})] });
}
export { c as default };
