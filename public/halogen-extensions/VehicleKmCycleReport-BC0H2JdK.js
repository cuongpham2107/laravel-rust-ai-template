import { t as e } from "./ReportFilters-C8_ZJd63.js";
import { Head as t, Link as n, useForm as r } from "@inertiajs/react";
import { Fragment as i, jsx as a, jsxs as o } from "react/jsx-runtime";
// resources/js/pages/Admin/VehicleKmCycleReport.tsx
function s({ year: s, month: c, rows: l }) {
	let u = r({
		year: s,
		month: c,
		file: null
	});
	return /* @__PURE__ */ o(i, { children: [/* @__PURE__ */ a(t, { title: "Kỳ km xe" }), /* @__PURE__ */ o("main", {
		className: "mx-auto max-w-6xl space-y-4 p-6",
		children: [
			/* @__PURE__ */ o("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Kỳ km xe"
				}), /* @__PURE__ */ o("p", {
					className: "text-sm text-slate-500",
					children: [
						"Chu kỳ từ 12:00 ngày 23 tháng trước đến 12:00 ngày 23 tháng này · Tháng ",
						c,
						"/",
						s
					]
				})] }), /* @__PURE__ */ a(n, {
					href: "/admin",
					className: "text-sm text-blue-600 hover:underline",
					children: "Về bảng điều khiển"
				})]
			}),
			/* @__PURE__ */ a(e, {
				action: "/admin/vehicle-km-cycle-reports",
				year: s,
				month: c
			}),
			/* @__PURE__ */ o("form", {
				className: "flex flex-wrap items-end gap-3 rounded-lg border border-slate-200 bg-slate-50 p-4",
				onSubmit: (e) => {
					e.preventDefault(), u.post("/admin/vehicle-km-cycle-reports/import", { forceFormData: !0 });
				},
				children: [/* @__PURE__ */ o("label", {
					className: "flex flex-col text-sm text-slate-600",
					children: ["Tệp Excel km đầu kỳ", /* @__PURE__ */ a("input", {
						type: "file",
						accept: ".xlsx",
						onChange: (e) => u.setData("file", e.target.files?.[0] ?? null),
						className: "mt-1 text-slate-900"
					})]
				}), /* @__PURE__ */ a("button", {
					type: "submit",
					disabled: u.processing || !u.data.file,
					className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50",
					children: "Import km đầu kỳ"
				})]
			}),
			/* @__PURE__ */ a("div", {
				className: "overflow-x-auto rounded-lg border border-slate-200",
				children: /* @__PURE__ */ o("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ a("thead", {
						className: "bg-slate-50 text-left text-slate-600",
						children: /* @__PURE__ */ o("tr", { children: [
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Biển số"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Bắt đầu kỳ"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Kết thúc kỳ"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Km đầu"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Km cuối"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Km chạy"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Định mức"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Vượt km"
							}),
							/* @__PURE__ */ a("th", {
								className: "px-3 py-2",
								children: "Phí vượt"
							})
						] })
					}), /* @__PURE__ */ o("tbody", { children: [l.map((e) => /* @__PURE__ */ o("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2 font-medium",
								children: e.plate_number
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.cycle_start
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.cycle_end ?? ""
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.start_km
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.end_km ?? ""
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.km_run ?? ""
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.km_limit
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.over_km
							}),
							/* @__PURE__ */ a("td", {
								className: "px-3 py-2",
								children: e.over_fee
							})
						]
					}, e.id)), l.length === 0 && /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
						className: "px-3 py-6 text-center text-slate-500",
						colSpan: 9,
						children: "Chưa có kỳ km trong tháng."
					}) })] })]
				})
			})
		]
	})] });
}
export { s as default };
