import { t as e } from "./ReportFilters-DGj5uQoe.js";
import { Head as t, Link as n, useForm as r, usePage as i } from "@inertiajs/react";
import { useEffect as a, useState as o } from "react";
import { Fragment as s, jsx as c, jsxs as l } from "react/jsx-runtime";
// resources/js/pages/Admin/VehicleKmCycleReport.tsx
function u({ year: u, month: d, rows: f }) {
	let { flash: p } = i(), [m, h] = o(!1), [g, _] = o(null), v = r({
		year: u,
		month: d,
		file: null
	}), y = r({ km_limit: 0 });
	a(() => {
		v.setData({
			year: u,
			month: d
		});
	}, [u, d]);
	function b(e) {
		y.clearErrors(), y.setData("km_limit", e.km_limit), _(e);
	}
	function x(e) {
		e.preventDefault(), g && y.post(`/admin/vehicle-km-cycle-reports/${g.id}/limit`, {
			preserveScroll: !0,
			onSuccess: () => _(null)
		});
	}
	return /* @__PURE__ */ l(s, { children: [
		/* @__PURE__ */ c(t, { title: "Kỳ km xe" }),
		/* @__PURE__ */ l("main", {
			className: "w-full space-y-4",
			children: [
				/* @__PURE__ */ l("div", {
					className: "flex flex-wrap items-center justify-between gap-3",
					children: [/* @__PURE__ */ l("div", { children: [/* @__PURE__ */ c("h1", {
						className: "text-xl font-semibold text-slate-900",
						children: "Kỳ km xe"
					}), /* @__PURE__ */ l("p", {
						className: "text-sm text-slate-500",
						children: [
							"Chu kỳ từ 12:00 ngày 23 tháng trước đến 12:00 ngày 23 tháng này · Tháng ",
							d,
							"/",
							u
						]
					})] }), /* @__PURE__ */ l("div", {
						className: "flex items-center gap-3",
						children: [/* @__PURE__ */ c("button", {
							type: "button",
							onClick: () => h(!0),
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500",
							children: "Import km đầu kỳ"
						}), /* @__PURE__ */ c(n, {
							href: "/admin",
							className: "text-sm text-blue-600 hover:underline",
							children: "Về bảng điều khiển"
						})]
					})]
				}),
				p?.message && /* @__PURE__ */ c("p", {
					className: "rounded border border-emerald-200 bg-emerald-50 px-3 py-2 text-sm text-emerald-700",
					children: p.message
				}),
				/* @__PURE__ */ c(e, {
					action: "/admin/vehicle-km-cycle-reports",
					year: u,
					month: d
				}),
				/* @__PURE__ */ c("div", {
					className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
					children: /* @__PURE__ */ l("table", {
						className: "min-w-full text-sm",
						children: [/* @__PURE__ */ c("thead", {
							className: "bg-slate-50 text-left text-slate-600",
							children: /* @__PURE__ */ l("tr", { children: [
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Biển số"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Bắt đầu kỳ"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Kết thúc kỳ"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Km đầu"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Km cuối"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Km chạy"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Định mức"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Vượt km"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Phí vượt"
								}),
								/* @__PURE__ */ c("th", {
									className: "px-3 py-2",
									children: "Thao tác"
								})
							] })
						}), /* @__PURE__ */ l("tbody", { children: [f.map((e) => /* @__PURE__ */ l("tr", {
							className: "border-t border-slate-100",
							children: [
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2 font-medium",
									children: e.plate_number
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.cycle_start
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.cycle_end ?? ""
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.start_km
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.end_km ?? ""
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.km_run ?? ""
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.km_limit
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.over_km
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.over_fee
								}),
								/* @__PURE__ */ c("td", {
									className: "px-3 py-2",
									children: e.tracks_km_over && /* @__PURE__ */ c("button", {
										type: "button",
										onClick: () => b(e),
										className: "rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50",
										children: "Sửa định mức"
									})
								})
							]
						}, e.id)), f.length === 0 && /* @__PURE__ */ c("tr", { children: /* @__PURE__ */ c("td", {
							className: "px-3 py-6 text-center text-slate-500",
							colSpan: 10,
							children: "Chưa có kỳ km trong tháng."
						}) })] })]
					})
				})
			]
		}),
		g && /* @__PURE__ */ c("div", {
			className: "fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4",
			children: /* @__PURE__ */ l("form", {
				role: "dialog",
				"aria-modal": "true",
				"aria-label": "Sửa km định mức",
				onSubmit: x,
				className: "w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl",
				children: [
					/* @__PURE__ */ l("div", { children: [/* @__PURE__ */ l("h2", {
						className: "text-lg font-semibold text-slate-900",
						children: ["Sửa km định mức xe ", g.plate_number]
					}), /* @__PURE__ */ c("p", {
						className: "mt-1 text-sm text-slate-500",
						children: "Km vượt và tiền vượt của kỳ được tính lại theo số này."
					})] }),
					/* @__PURE__ */ l("label", {
						className: "flex flex-col text-sm text-slate-700",
						children: ["Km định mức", /* @__PURE__ */ c("input", {
							type: "number",
							min: 1e3,
							max: 1e5,
							value: y.data.km_limit,
							onChange: (e) => y.setData("km_limit", Number(e.target.value)),
							className: "mt-1 rounded border border-slate-300 px-3 py-1.5 text-slate-900"
						})]
					}),
					y.errors.km_limit && /* @__PURE__ */ c("p", {
						className: "text-sm text-red-600",
						children: y.errors.km_limit
					}),
					/* @__PURE__ */ l("div", {
						className: "flex justify-end gap-2",
						children: [/* @__PURE__ */ c("button", {
							type: "button",
							onClick: () => _(null),
							className: "rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50",
							children: "Hủy"
						}), /* @__PURE__ */ c("button", {
							type: "submit",
							disabled: y.processing,
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50",
							children: "Lưu"
						})]
					})
				]
			})
		}),
		m && /* @__PURE__ */ c("div", {
			className: "fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4",
			children: /* @__PURE__ */ l("form", {
				role: "dialog",
				"aria-modal": "true",
				"aria-label": "Import km đầu kỳ",
				className: "w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl",
				onSubmit: (e) => {
					e.preventDefault(), v.post("/admin/vehicle-km-cycle-reports/import", { forceFormData: !0 });
				},
				children: [
					/* @__PURE__ */ l("div", { children: [/* @__PURE__ */ c("h2", {
						className: "text-lg font-semibold text-slate-900",
						children: "Import km đầu kỳ"
					}), /* @__PURE__ */ l("p", {
						className: "mt-1 text-sm text-slate-500",
						children: [
							"Tháng ",
							d,
							"/",
							u,
							". Cập nhật km đầu kỳ đã chốt với kế toán."
						]
					})] }),
					/* @__PURE__ */ l("label", {
						className: "flex flex-col text-sm text-slate-700",
						children: ["Tệp Excel km đầu kỳ", /* @__PURE__ */ c("input", {
							type: "file",
							accept: ".xlsx",
							onChange: (e) => v.setData("file", e.target.files?.[0] ?? null),
							className: "mt-1 text-slate-900"
						})]
					}),
					v.errors.file && /* @__PURE__ */ c("p", {
						className: "text-sm text-red-600",
						children: v.errors.file
					}),
					/* @__PURE__ */ l("div", {
						className: "flex justify-end gap-2",
						children: [/* @__PURE__ */ c("button", {
							type: "button",
							onClick: () => h(!1),
							className: "rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50",
							children: "Hủy"
						}), /* @__PURE__ */ c("button", {
							type: "submit",
							disabled: v.processing || !v.data.file,
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50",
							children: "Nhập km đầu kỳ"
						})]
					})
				]
			})
		})
	] });
}
export { u as default };
