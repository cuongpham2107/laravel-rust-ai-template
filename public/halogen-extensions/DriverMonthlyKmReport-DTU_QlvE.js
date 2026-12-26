import { t as e } from "./ReportFilters-DGj5uQoe.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { useState as r } from "react";
import { Fragment as i, jsx as a, jsxs as o } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverMonthlyKmReport.tsx
function s(e) {
	switch (e) {
		case "completed": return "Hoàn thành";
		case "cancelled": return "Đã hủy";
		case "delivering": return "Đang giao";
		case "delivered": return "Đã giao";
		case "started": return "Đã bắt đầu";
		default: return e;
	}
}
function c({ year: c, month: l, rows: u, trips: d, exportUrl: f }) {
	let [p, m] = r(null), [h, g] = r(!1), [_, v] = r(!1), [y, b] = r(null);
	async function x(e) {
		g(!0), m(null), b(null), v(!0);
		try {
			let t = await fetch(`/admin/driver-monthly-km-reports/trips/${e}/timeline`, { headers: { Accept: "application/json" } });
			if (!t.ok) throw Error("Không tải được hành trình chuyến.");
			m(await t.json());
		} catch (e) {
			b(e instanceof Error ? e.message : "Không tải được hành trình chuyến.");
		} finally {
			v(!1);
		}
	}
	return /* @__PURE__ */ o(i, { children: [
		/* @__PURE__ */ a(t, { title: "Km tháng lái xe" }),
		/* @__PURE__ */ o("main", {
			className: "w-full space-y-4",
			children: [
				/* @__PURE__ */ o("div", {
					className: "flex flex-wrap items-center justify-between gap-3",
					children: [/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a("h1", {
						className: "text-xl font-semibold text-slate-900",
						children: "Báo cáo km tháng lái xe"
					}), /* @__PURE__ */ o("p", {
						className: "text-sm text-slate-500",
						children: [
							"Tháng ",
							l,
							"/",
							c
						]
					})] }), /* @__PURE__ */ o("div", {
						className: "flex items-center gap-3",
						children: [/* @__PURE__ */ a("a", {
							href: f,
							className: "rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500",
							children: "Xuất Excel"
						}), /* @__PURE__ */ a(n, {
							href: "/admin",
							className: "text-sm text-blue-600 hover:underline",
							children: "Về bảng điều khiển"
						})]
					})]
				}),
				/* @__PURE__ */ a(e, {
					action: "/admin/driver-monthly-km-reports",
					year: c,
					month: l
				}),
				/* @__PURE__ */ a("div", {
					className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
					children: /* @__PURE__ */ o("table", {
						className: "min-w-full text-sm",
						children: [/* @__PURE__ */ a("thead", {
							className: "bg-slate-50 text-left text-slate-600",
							children: /* @__PURE__ */ o("tr", { children: [
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Lái xe"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Km có hàng"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Km không hàng"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Tổng km"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Số chuyến"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2",
									children: "Chuyến bất thường"
								})
							] })
						}), /* @__PURE__ */ o("tbody", { children: [u.map((e) => /* @__PURE__ */ o("tr", {
							className: "border-t border-slate-100",
							children: [
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.driver_name
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.loaded_km
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.empty_km
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.total_km
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.trip_count
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.anomalous_trip_count
								})
							]
						}, e.driver_id)), u.length === 0 && /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
							className: "px-3 py-6 text-center text-slate-500",
							colSpan: 6,
							children: "Chưa có km trong tháng."
						}) })] })]
					})
				}),
				/* @__PURE__ */ o("section", {
					className: "space-y-2",
					children: [/* @__PURE__ */ a("h2", {
						className: "text-base font-semibold text-slate-900",
						children: "Chuyến trong kỳ"
					}), /* @__PURE__ */ a("div", {
						className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
						children: /* @__PURE__ */ o("table", {
							className: "min-w-full text-sm",
							children: [/* @__PURE__ */ a("thead", {
								className: "bg-slate-50 text-left text-slate-600",
								children: /* @__PURE__ */ o("tr", { children: [
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Mã chuyến"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Lái xe"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Biển số"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Bắt đầu"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Kết thúc"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Tổng km"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Trạng thái"
									}),
									/* @__PURE__ */ a("th", {
										className: "px-3 py-2",
										children: "Hành trình"
									})
								] })
							}), /* @__PURE__ */ o("tbody", { children: [d.map((e) => /* @__PURE__ */ o("tr", {
								className: "border-t border-slate-100",
								children: [
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2 font-medium",
										children: e.trip_code
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: e.driver_name
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: e.plate_number
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: e.started_at ?? ""
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: e.completed_at ?? ""
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: e.total_km
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: s(e.status)
									}),
									/* @__PURE__ */ a("td", {
										className: "px-3 py-2",
										children: /* @__PURE__ */ a("button", {
											type: "button",
											onClick: () => void x(e.trip_id),
											className: "rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50",
											children: "Xem hành trình"
										})
									})
								]
							}, e.trip_id)), d.length === 0 && /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
								className: "px-3 py-6 text-center text-slate-500",
								colSpan: 8,
								children: "Chưa có chuyến trong tháng."
							}) })] })]
						})
					})]
				})
			]
		}),
		h && /* @__PURE__ */ a("div", {
			className: "fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4",
			children: /* @__PURE__ */ o("div", {
				role: "dialog",
				"aria-modal": "true",
				"aria-label": "Hành trình chuyến",
				className: "max-h-[85vh] w-full max-w-3xl overflow-y-auto rounded-lg bg-white p-5 shadow-xl",
				children: [
					/* @__PURE__ */ o("div", {
						className: "mb-4 flex items-start justify-between gap-3",
						children: [/* @__PURE__ */ a("h2", {
							className: "text-lg font-semibold text-slate-900",
							children: p ? `Hành trình — ${p.trip_code} · ${p.plate_number} · ${p.driver_name}` : "Hành trình chuyến"
						}), /* @__PURE__ */ a("button", {
							type: "button",
							onClick: () => g(!1),
							className: "rounded border border-slate-300 px-2 py-1 text-sm text-slate-700 hover:bg-slate-50",
							children: "Đóng"
						})]
					}),
					_ && /* @__PURE__ */ a("p", {
						className: "text-sm text-slate-500",
						children: "Đang tải hành trình…"
					}),
					y && /* @__PURE__ */ a("p", {
						className: "text-sm text-red-600",
						children: y
					}),
					p && /* @__PURE__ */ o("div", {
						className: "space-y-4 text-sm",
						children: [/* @__PURE__ */ o("div", {
							className: "grid gap-2 sm:grid-cols-3",
							children: [
								/* @__PURE__ */ o("p", { children: [
									/* @__PURE__ */ a("span", {
										className: "text-slate-500",
										children: "Tổng km:"
									}),
									" ",
									/* @__PURE__ */ o("span", {
										className: "font-medium",
										children: [p.total_km, " km"]
									})
								] }),
								/* @__PURE__ */ o("p", { children: [
									/* @__PURE__ */ a("span", {
										className: "text-slate-500",
										children: "Có hàng:"
									}),
									" ",
									/* @__PURE__ */ o("span", {
										className: "font-medium",
										children: [p.loaded_km, " km"]
									})
								] }),
								/* @__PURE__ */ o("p", { children: [
									/* @__PURE__ */ a("span", {
										className: "text-slate-500",
										children: "Không hàng:"
									}),
									" ",
									/* @__PURE__ */ o("span", {
										className: "font-medium",
										children: [p.empty_km, " km"]
									})
								] })
							]
						}), p.checkpoints.length === 0 ? /* @__PURE__ */ a("p", {
							className: "text-slate-500",
							children: "Chưa có mốc hành trình."
						}) : /* @__PURE__ */ a("ol", {
							className: "space-y-2",
							children: p.checkpoints.map((e) => /* @__PURE__ */ o("li", {
								className: "rounded border border-slate-200 p-3",
								children: [/* @__PURE__ */ o("div", {
									className: "flex flex-wrap items-center justify-between gap-2",
									children: [/* @__PURE__ */ a("span", {
										className: "font-medium text-slate-900",
										children: e.label
									}), /* @__PURE__ */ a("span", {
										className: "text-slate-500",
										children: e.occurred_at
									})]
								}), /* @__PURE__ */ o("div", {
									className: "mt-1 flex flex-wrap gap-3 text-slate-600",
									children: [
										e.stop_name && /* @__PURE__ */ a("span", { children: e.stop_name }),
										e.km_reading != null && /* @__PURE__ */ o("span", { children: [e.km_reading, " km"] }),
										e.photos.length > 0 && /* @__PURE__ */ o("span", { children: [e.photos.length, " ảnh"] })
									]
								})]
							}, e.id))
						})]
					})
				]
			})
		})
	] });
}
export { c as default };
