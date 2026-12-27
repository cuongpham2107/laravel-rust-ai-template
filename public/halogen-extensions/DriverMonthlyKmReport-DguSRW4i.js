import { t as e } from "./ReportFilters-Bp5W_S-K.js";
import { Head as t, Link as n } from "@inertiajs/react";
import { useState as r } from "react";
import { Fragment as i, jsx as a, jsxs as o } from "react/jsx-runtime";
// resources/js/pages/Admin/DriverMonthlyKmReport.tsx
function s({ year: e, month: t, plate: n, page: r, perPage: i }) {
	let a = new URLSearchParams({
		year: String(e),
		month: String(t)
	});
	return n?.trim() && a.set("plate", n.trim()), r > 1 && a.set("page", String(r)), i !== 25 && a.set("per_page", String(i)), `/admin/driver-monthly-km-reports?${a.toString()}`;
}
function c(e, t) {
	let n = URL.createObjectURL(e), r = document.createElement("a");
	r.href = n, r.download = t, document.body.appendChild(r), r.click(), r.remove(), URL.revokeObjectURL(n);
}
function l(e, t) {
	if (!e) return t;
	let n = /filename\*?=(?:UTF-8''|")?([^";]+)/i.exec(e);
	return n?.[1] ? decodeURIComponent(n[1].replaceAll("\"", "")) : t;
}
function u(e) {
	switch (e) {
		case "completed": return "Hoàn thành";
		case "cancelled": return "Đã hủy";
		case "delivering": return "Đang giao";
		case "delivered": return "Đã giao";
		case "started": return "Đã bắt đầu";
		default: return e;
	}
}
function d({ year: d, month: f, plate: p, rows: m, trips: h, page: g, perPage: _, totalTrips: v, lastPage: y, exportUrl: b }) {
	let [x, S] = r(null), [C, w] = r(!1), [T, E] = r(!1), [D, O] = r(null), [k, A] = r(!1), [j, M] = r(null), [N, P] = r(null), [F, I] = r(null), [L, R] = r(null);
	async function z(e) {
		for (let t = 0; t < 120; t += 1) {
			await new Promise((e) => window.setTimeout(e, 1e3));
			let t = await fetch(e, { headers: { Accept: "application/json" } });
			if (!t.ok) throw Error("Không kiểm tra được trạng thái xuất Excel.");
			let n = await t.json();
			if (n.status === "completed" && n.download_url) {
				I(n.download_url), R(n.filename ?? null), M("Tệp Excel đã sẵn sàng để tải về.");
				return;
			}
			if (n.status === "failed") throw Error("Xuất Excel thất bại, vui lòng thử lại.");
		}
		throw Error("Xuất Excel mất quá nhiều thời gian, vui lòng thử lại.");
	}
	async function B() {
		A(!0), P(null), I(null), R(null), M("Đang chuẩn bị tệp Excel…");
		try {
			let e = await fetch(b, { headers: { Accept: "application/json, application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" } });
			if (!e.ok) throw Error("Không xuất được file Excel.");
			if ((e.headers.get("content-type") ?? "").includes("application/json")) {
				let t = await e.json();
				M(t.message ?? "Đang tạo tệp Excel trong nền…"), await z(t.status_url);
				return;
			}
			c(await e.blob(), l(e.headers.get("content-disposition"), `km-lai-xe-${d}-${f}.xlsx`)), M("Đã tải file Excel.");
		} catch (e) {
			M(null), P(e instanceof Error ? e.message : "Không xuất được file Excel.");
		} finally {
			A(!1);
		}
	}
	async function V(e) {
		w(!0), S(null), O(null), E(!0);
		try {
			let t = await fetch(`/admin/driver-monthly-km-reports/trips/${e}/timeline`, { headers: { Accept: "application/json" } });
			if (!t.ok) throw Error("Không tải được hành trình chuyến.");
			S(await t.json());
		} catch (e) {
			O(e instanceof Error ? e.message : "Không tải được hành trình chuyến.");
		} finally {
			E(!1);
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
							f,
							"/",
							d
						]
					})] }), /* @__PURE__ */ o("div", {
						className: "flex items-center gap-3",
						children: [/* @__PURE__ */ a("button", {
							type: "button",
							onClick: () => void B(),
							disabled: k,
							className: "rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-60",
							children: k ? "Đang xuất…" : "Xuất Excel"
						}), /* @__PURE__ */ a(n, {
							href: "/admin",
							className: "text-sm text-blue-600 hover:underline",
							children: "Về bảng điều khiển"
						})]
					})]
				}),
				/* @__PURE__ */ a(e, {
					action: "/admin/driver-monthly-km-reports",
					year: d,
					month: f,
					plate: p
				}),
				j && /* @__PURE__ */ a("p", {
					className: "text-sm text-slate-600",
					children: j
				}),
				N && /* @__PURE__ */ a("p", {
					className: "text-sm text-red-600",
					children: N
				}),
				F && /* @__PURE__ */ o("a", {
					href: F,
					className: "inline-flex text-sm font-medium text-blue-600 hover:underline",
					download: L ?? void 0,
					children: ["Tải file Excel ", L ? `(${L})` : ""]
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
						}), /* @__PURE__ */ o("tbody", { children: [m.map((e) => /* @__PURE__ */ o("tr", {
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
						}, e.driver_id)), m.length === 0 && /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
							className: "px-3 py-6 text-center text-slate-500",
							colSpan: 6,
							children: "Chưa có km trong tháng."
						}) })] })]
					})
				}),
				/* @__PURE__ */ o("section", {
					className: "space-y-2",
					children: [
						/* @__PURE__ */ a("h2", {
							className: "text-base font-semibold text-slate-900",
							children: "Chuyến trong kỳ"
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
								}), /* @__PURE__ */ o("tbody", { children: [h.map((e) => /* @__PURE__ */ o("tr", {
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
											children: u(e.status)
										}),
										/* @__PURE__ */ a("td", {
											className: "px-3 py-2",
											children: /* @__PURE__ */ a("button", {
												type: "button",
												onClick: () => void V(e.trip_id),
												className: "rounded border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50",
												children: "Xem hành trình"
											})
										})
									]
								}, e.trip_id)), h.length === 0 && /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
									className: "px-3 py-6 text-center text-slate-500",
									colSpan: 8,
									children: "Chưa có chuyến trong tháng."
								}) })] })]
							})
						}),
						/* @__PURE__ */ o("div", {
							className: "flex flex-wrap items-center justify-between gap-3 text-sm text-slate-600",
							children: [/* @__PURE__ */ o("span", { children: [
								"Hiển thị ",
								h.length,
								" / ",
								v,
								" chuyến · Trang ",
								g,
								"/",
								y
							] }), /* @__PURE__ */ o("div", {
								className: "flex items-center gap-2",
								children: [
									g > 1 && /* @__PURE__ */ a(n, {
										href: s({
											year: d,
											month: f,
											plate: p,
											page: g - 1,
											perPage: _
										}),
										className: "rounded border border-slate-300 px-2 py-1 hover:bg-slate-50",
										children: "Trang trước"
									}),
									g < y && /* @__PURE__ */ a(n, {
										href: s({
											year: d,
											month: f,
											plate: p,
											page: g + 1,
											perPage: _
										}),
										className: "rounded border border-slate-300 px-2 py-1 hover:bg-slate-50",
										children: "Trang sau"
									}),
									/* @__PURE__ */ o("label", {
										className: "flex items-center gap-1",
										children: ["Mỗi trang", /* @__PURE__ */ a("select", {
											value: _,
											onChange: (e) => window.location.assign(s({
												year: d,
												month: f,
												plate: p,
												page: 1,
												perPage: Number(e.target.value)
											})),
											className: "h-8 rounded border border-slate-300 bg-white px-1",
											children: [
												25,
												50,
												100
											].map((e) => /* @__PURE__ */ a("option", {
												value: e,
												children: e
											}, e))
										})]
									})
								]
							})]
						})
					]
				})
			]
		}),
		C && /* @__PURE__ */ a("div", {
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
							children: x ? `Hành trình — ${x.trip_code} · ${x.plate_number} · ${x.driver_name}` : "Hành trình chuyến"
						}), /* @__PURE__ */ a("button", {
							type: "button",
							onClick: () => w(!1),
							className: "rounded border border-slate-300 px-2 py-1 text-sm text-slate-700 hover:bg-slate-50",
							children: "Đóng"
						})]
					}),
					T && /* @__PURE__ */ a("p", {
						className: "text-sm text-slate-500",
						children: "Đang tải hành trình…"
					}),
					D && /* @__PURE__ */ a("p", {
						className: "text-sm text-red-600",
						children: D
					}),
					x && /* @__PURE__ */ o("div", {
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
										children: [x.total_km, " km"]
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
										children: [x.loaded_km, " km"]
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
										children: [x.empty_km, " km"]
									})
								] })
							]
						}), x.checkpoints.length === 0 ? /* @__PURE__ */ a("p", {
							className: "text-slate-500",
							children: "Chưa có mốc hành trình."
						}) : /* @__PURE__ */ a("ol", {
							className: "space-y-2",
							children: x.checkpoints.map((e) => /* @__PURE__ */ o("li", {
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
export { d as default };
