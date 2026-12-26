import { t as e } from "./ReportFilters-C8_ZJd63.js";
import { Head as t, Link as n, useForm as r, usePage as i } from "@inertiajs/react";
import { useState as a } from "react";
import { Fragment as o, jsx as s, jsxs as c } from "react/jsx-runtime";
// resources/js/pages/Admin/VehicleKmCycleReport.tsx
function l({ year: l, month: u, rows: d }) {
	let { flash: f } = i(), [p, m] = a(!1), [h, g] = a(null), _ = r({
		year: l,
		month: u,
		file: null
	}), v = r({ km_limit: 0 });
	function y(e) {
		v.clearErrors(), v.setData("km_limit", e.km_limit), g(e);
	}
	function b(e) {
		e.preventDefault(), h && v.post(`/admin/vehicle-km-cycle-reports/${h.id}/limit`, {
			preserveScroll: !0,
			onSuccess: () => g(null)
		});
	}
	return /* @__PURE__ */ c(o, { children: [
		/* @__PURE__ */ s(t, { title: "Kỳ km xe" }),
		/* @__PURE__ */ c("main", {
			className: "mx-auto max-w-6xl space-y-4 p-6",
			children: [
				/* @__PURE__ */ c("div", {
					className: "flex flex-wrap items-center justify-between gap-3",
					children: [/* @__PURE__ */ c("div", { children: [/* @__PURE__ */ s("h1", {
						className: "text-xl font-semibold text-slate-900",
						children: "Kỳ km xe"
					}), /* @__PURE__ */ c("p", {
						className: "text-sm text-slate-500",
						children: [
							"Chu kỳ từ 12:00 ngày 23 tháng trước đến 12:00 ngày 23 tháng này · Tháng ",
							u,
							"/",
							l
						]
					})] }), /* @__PURE__ */ c("div", {
						className: "flex items-center gap-3",
						children: [/* @__PURE__ */ s("button", {
							type: "button",
							onClick: () => m(!0),
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500",
							children: "Import km đầu kỳ"
						}), /* @__PURE__ */ s(n, {
							href: "/admin",
							className: "text-sm text-blue-600 hover:underline",
							children: "Về bảng điều khiển"
						})]
					})]
				}),
				f?.message && /* @__PURE__ */ s("p", {
					className: "rounded border border-emerald-200 bg-emerald-50 px-3 py-2 text-sm text-emerald-700",
					children: f.message
				}),
				/* @__PURE__ */ s(e, {
					action: "/admin/vehicle-km-cycle-reports",
					year: l,
					month: u
				}),
				/* @__PURE__ */ s("div", {
					className: "overflow-x-auto rounded-lg border border-slate-200",
					children: /* @__PURE__ */ c("table", {
						className: "min-w-full text-sm",
						children: [/* @__PURE__ */ s("thead", {
							className: "bg-slate-50 text-left text-slate-600",
							children: /* @__PURE__ */ c("tr", { children: [
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Biển số"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Bắt đầu kỳ"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Kết thúc kỳ"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Km đầu"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Km cuối"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Km chạy"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Định mức"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Vượt km"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Phí vượt"
								}),
								/* @__PURE__ */ s("th", {
									className: "px-3 py-2",
									children: "Thao tác"
								})
							] })
						}), /* @__PURE__ */ c("tbody", { children: [d.map((e) => /* @__PURE__ */ c("tr", {
							className: "border-t border-slate-100",
							children: [
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2 font-medium",
									children: e.plate_number
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.cycle_start
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.cycle_end ?? ""
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.start_km
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.end_km ?? ""
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.km_run ?? ""
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.km_limit
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.over_km
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.over_fee
								}),
								/* @__PURE__ */ s("td", {
									className: "px-3 py-2",
									children: e.tracks_km_over && /* @__PURE__ */ s("button", {
										type: "button",
										onClick: () => y(e),
										className: "rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50",
										children: "Sửa định mức"
									})
								})
							]
						}, e.id)), d.length === 0 && /* @__PURE__ */ s("tr", { children: /* @__PURE__ */ s("td", {
							className: "px-3 py-6 text-center text-slate-500",
							colSpan: 10,
							children: "Chưa có kỳ km trong tháng."
						}) })] })]
					})
				})
			]
		}),
		h && /* @__PURE__ */ s("div", {
			className: "fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4",
			children: /* @__PURE__ */ c("form", {
				role: "dialog",
				"aria-modal": "true",
				"aria-label": "Sửa km định mức",
				onSubmit: b,
				className: "w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl",
				children: [
					/* @__PURE__ */ c("div", { children: [/* @__PURE__ */ c("h2", {
						className: "text-lg font-semibold text-slate-900",
						children: ["Sửa km định mức xe ", h.plate_number]
					}), /* @__PURE__ */ s("p", {
						className: "mt-1 text-sm text-slate-500",
						children: "Km vượt và tiền vượt của kỳ được tính lại theo số này."
					})] }),
					/* @__PURE__ */ c("label", {
						className: "flex flex-col text-sm text-slate-700",
						children: ["Km định mức", /* @__PURE__ */ s("input", {
							type: "number",
							min: 1e3,
							max: 1e5,
							value: v.data.km_limit,
							onChange: (e) => v.setData("km_limit", Number(e.target.value)),
							className: "mt-1 rounded border border-slate-300 px-3 py-1.5 text-slate-900"
						})]
					}),
					v.errors.km_limit && /* @__PURE__ */ s("p", {
						className: "text-sm text-red-600",
						children: v.errors.km_limit
					}),
					/* @__PURE__ */ c("div", {
						className: "flex justify-end gap-2",
						children: [/* @__PURE__ */ s("button", {
							type: "button",
							onClick: () => g(null),
							className: "rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50",
							children: "Hủy"
						}), /* @__PURE__ */ s("button", {
							type: "submit",
							disabled: v.processing,
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50",
							children: "Lưu"
						})]
					})
				]
			})
		}),
		p && /* @__PURE__ */ s("div", {
			className: "fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4",
			children: /* @__PURE__ */ c("form", {
				role: "dialog",
				"aria-modal": "true",
				"aria-label": "Import km đầu kỳ",
				className: "w-full max-w-md space-y-4 rounded-lg bg-white p-5 shadow-xl",
				onSubmit: (e) => {
					e.preventDefault(), _.post("/admin/vehicle-km-cycle-reports/import", { forceFormData: !0 });
				},
				children: [
					/* @__PURE__ */ c("div", { children: [/* @__PURE__ */ s("h2", {
						className: "text-lg font-semibold text-slate-900",
						children: "Import km đầu kỳ"
					}), /* @__PURE__ */ c("p", {
						className: "mt-1 text-sm text-slate-500",
						children: [
							"Tháng ",
							u,
							"/",
							l,
							". Cập nhật km đầu kỳ đã chốt với kế toán."
						]
					})] }),
					/* @__PURE__ */ c("label", {
						className: "flex flex-col text-sm text-slate-700",
						children: ["Tệp Excel km đầu kỳ", /* @__PURE__ */ s("input", {
							type: "file",
							accept: ".xlsx",
							onChange: (e) => _.setData("file", e.target.files?.[0] ?? null),
							className: "mt-1 text-slate-900"
						})]
					}),
					_.errors.file && /* @__PURE__ */ s("p", {
						className: "text-sm text-red-600",
						children: _.errors.file
					}),
					/* @__PURE__ */ c("div", {
						className: "flex justify-end gap-2",
						children: [/* @__PURE__ */ s("button", {
							type: "button",
							onClick: () => m(!1),
							className: "rounded border border-slate-300 px-3 py-1.5 text-sm text-slate-700 hover:bg-slate-50",
							children: "Hủy"
						}), /* @__PURE__ */ s("button", {
							type: "submit",
							disabled: _.processing || !_.data.file,
							className: "rounded bg-blue-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50",
							children: "Nhập km đầu kỳ"
						})]
					})
				]
			})
		})
	] });
}
export { l as default };
