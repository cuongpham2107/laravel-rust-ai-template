import { Form as e } from "@inertiajs/react";
import { jsx as t, jsxs as n } from "react/jsx-runtime";
// resources/js/components/ReportFilters.tsx
function r({ action: r, year: i, month: a, station: o, plate: s }) {
	return /* @__PURE__ */ n(e, {
		method: "get",
		action: r,
		className: "flex flex-wrap items-end gap-3 rounded-lg border border-border bg-card p-4 shadow-xs",
		children: [
			/* @__PURE__ */ n("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Năm", /* @__PURE__ */ t("input", {
					type: "number",
					name: "year",
					defaultValue: i,
					className: "h-9 w-24 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			/* @__PURE__ */ n("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Tháng", /* @__PURE__ */ t("input", {
					type: "number",
					name: "month",
					min: 1,
					max: 12,
					defaultValue: a,
					className: "h-9 w-20 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			o !== void 0 && /* @__PURE__ */ n("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Ga", /* @__PURE__ */ t("input", {
					type: "text",
					name: "station",
					defaultValue: o ?? "",
					className: "h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			s !== void 0 && /* @__PURE__ */ n("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Biển số", /* @__PURE__ */ t("input", {
					type: "text",
					name: "plate",
					defaultValue: s ?? "",
					placeholder: "VD: 29H-12345",
					className: "h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			/* @__PURE__ */ t("button", {
				type: "submit",
				className: "inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground shadow-xs transition hover:opacity-90",
				children: "Xem báo cáo"
			})
		]
	});
}
export { r as t };
