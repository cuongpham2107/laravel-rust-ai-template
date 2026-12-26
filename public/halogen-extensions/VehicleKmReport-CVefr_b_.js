import { t as e } from "./ReportFilters-DGj5uQoe.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { Fragment as r, jsx as i, jsxs as a } from "react/jsx-runtime";
// resources/js/pages/Admin/VehicleKmReport.tsx
function o({ year: o, month: s, tab: c, search: l, rows: u, findings: d }) {
	let f = c === "audit" ? "km" : c, p = `/admin/vehicle-km-reports?year=${o}&month=${s}&tab=audit`, m = `/admin/vehicle-km-reports?year=${o}&month=${s}&tab=km`;
	return /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ i(t, { title: "Báo cáo km xe" }), /* @__PURE__ */ a("main", {
		className: "w-full space-y-4",
		children: [
			/* @__PURE__ */ a("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ a("div", { children: [/* @__PURE__ */ i("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Báo cáo km xe"
				}), /* @__PURE__ */ a("p", {
					className: "text-sm text-slate-500",
					children: [
						"Tháng ",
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
			/* @__PURE__ */ a("div", {
				className: "flex flex-wrap items-end gap-4",
				children: [/* @__PURE__ */ i(e, {
					action: "/admin/vehicle-km-reports",
					year: o,
					month: s
				}), /* @__PURE__ */ a("nav", {
					className: "flex gap-2",
					"aria-label": "Chế độ báo cáo",
					children: [/* @__PURE__ */ i(n, {
						href: m,
						className: `rounded-md px-3 py-1.5 text-sm font-medium ${f === "km" ? "bg-primary text-primary-foreground" : "bg-secondary text-secondary-foreground"}`,
						children: "Km xe"
					}), /* @__PURE__ */ i(n, {
						href: p,
						className: `rounded-md px-3 py-1.5 text-sm font-medium ${c === "audit" ? "bg-primary text-primary-foreground" : "bg-secondary text-secondary-foreground"}`,
						children: "Rà lỗi km"
					})]
				})]
			}),
			c === "audit" ? /* @__PURE__ */ a(r, { children: [/* @__PURE__ */ a("form", {
				method: "get",
				action: "/admin/vehicle-km-reports",
				className: "flex items-end gap-2",
				children: [
					/* @__PURE__ */ i("input", {
						type: "hidden",
						name: "year",
						value: o
					}),
					/* @__PURE__ */ i("input", {
						type: "hidden",
						name: "month",
						value: s
					}),
					/* @__PURE__ */ i("input", {
						type: "hidden",
						name: "tab",
						value: "audit"
					}),
					/* @__PURE__ */ a("label", {
						className: "flex flex-col text-sm text-slate-600",
						children: ["Tìm biển số", /* @__PURE__ */ i("input", {
							type: "text",
							name: "search",
							defaultValue: l ?? "",
							className: "mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900"
						})]
					}),
					/* @__PURE__ */ i("button", {
						type: "submit",
						className: "rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground",
						children: "Tìm"
					})
				]
			}), /* @__PURE__ */ i("div", {
				className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
				children: /* @__PURE__ */ a("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ i("thead", {
						className: "bg-slate-50 text-left text-slate-600",
						children: /* @__PURE__ */ a("tr", { children: [
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Biển số"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Chuyến"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Nguồn"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Bất thường"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Km"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Phút"
							}),
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Km/h"
							})
						] })
					}), /* @__PURE__ */ a("tbody", { children: [d.map((e, t) => /* @__PURE__ */ a("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.plate_number
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: ["#", e.trip_id]
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.source
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.kind
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.km ?? ""
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.minutes ?? ""
							}),
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.km_per_hour ?? ""
							})
						]
					}, `${e.trip_id}-${t}`)), d.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 7,
						children: "Không phát hiện bất thường km."
					}) })] })]
				})
			})] }) : /* @__PURE__ */ i("div", {
				className: "overflow-x-auto rounded-lg border border-slate-200",
				children: /* @__PURE__ */ a("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ i("thead", {
						className: "bg-slate-50 text-left text-slate-600",
						children: /* @__PURE__ */ a("tr", { children: [
							/* @__PURE__ */ i("th", {
								className: "px-3 py-2",
								children: "Biển số"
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
							})
						] })
					}), /* @__PURE__ */ a("tbody", { children: [u.map((e) => /* @__PURE__ */ a("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ i("td", {
								className: "px-3 py-2",
								children: e.plate_number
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
							})
						]
					}, e.vehicle_id)), u.length === 0 && /* @__PURE__ */ i("tr", { children: /* @__PURE__ */ i("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 5,
						children: "Chưa có km xe trong tháng."
					}) })] })]
				})
			})
		]
	})] });
}
export { o as default };
