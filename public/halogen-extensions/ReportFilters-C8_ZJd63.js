import { Form as e } from "@inertiajs/react";
import { jsx as t, jsxs as n } from "react/jsx-runtime";
// resources/js/components/ReportFilters.tsx
function r({ action: r, year: i, month: a, station: o }) {
	return /* @__PURE__ */ n(e, {
		method: "get",
		action: r,
		className: "flex flex-wrap items-end gap-3",
		children: [
			/* @__PURE__ */ n("label", {
				className: "flex flex-col text-sm text-slate-600",
				children: ["Năm", /* @__PURE__ */ t("input", {
					type: "number",
					name: "year",
					defaultValue: i,
					className: "mt-1 w-24 rounded border border-slate-300 px-2 py-1 text-slate-900"
				})]
			}),
			/* @__PURE__ */ n("label", {
				className: "flex flex-col text-sm text-slate-600",
				children: ["Tháng", /* @__PURE__ */ t("input", {
					type: "number",
					name: "month",
					min: 1,
					max: 12,
					defaultValue: a,
					className: "mt-1 w-20 rounded border border-slate-300 px-2 py-1 text-slate-900"
				})]
			}),
			o !== void 0 && /* @__PURE__ */ n("label", {
				className: "flex flex-col text-sm text-slate-600",
				children: ["Ga", /* @__PURE__ */ t("input", {
					type: "text",
					name: "station",
					defaultValue: o ?? "",
					className: "mt-1 w-40 rounded border border-slate-300 px-2 py-1 text-slate-900"
				})]
			}),
			/* @__PURE__ */ t("button", {
				type: "submit",
				className: "rounded bg-slate-900 px-3 py-1.5 text-sm text-white hover:bg-slate-700",
				children: "Xem báo cáo"
			})
		]
	});
}
export { r as t };
