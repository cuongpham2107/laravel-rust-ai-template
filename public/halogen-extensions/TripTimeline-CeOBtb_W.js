import { Head as e, Link as t } from "@inertiajs/react";
import { Fragment as n, jsx as r, jsxs as i } from "react/jsx-runtime";
// resources/js/pages/Admin/TripTimeline.tsx
function a({ trip: a, orders: o, checkpoints: s, photos: c, photoZipUrl: l }) {
	return /* @__PURE__ */ i(n, { children: [/* @__PURE__ */ r(e, { title: `Dòng thời gian chuyến ${a.trip_code}` }), /* @__PURE__ */ i("main", {
		"data-testid": "trip-timeline",
		className: "mx-auto max-w-6xl space-y-6 p-6",
		children: [
			/* @__PURE__ */ i("header", {
				className: "flex flex-wrap items-center justify-between gap-4",
				children: [/* @__PURE__ */ i("div", { children: [
					/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-500",
						children: [
							/* @__PURE__ */ r(t, {
								href: "/admin/trips",
								className: "hover:underline",
								children: "Chuyến đi"
							}),
							" ",
							"/ Dòng thời gian"
						]
					}),
					/* @__PURE__ */ i("h1", {
						className: "text-2xl font-semibold text-slate-900",
						children: ["Dòng thời gian chuyến ", a.trip_code]
					}),
					/* @__PURE__ */ i("p", {
						className: "text-sm text-slate-600",
						children: [
							a.status_label,
							" · Xe ",
							a.vehicle_plate,
							" · Lái xe ",
							a.driver_name
						]
					})
				] }), c.length > 0 ? /* @__PURE__ */ r("a", {
					href: l,
					className: "rounded-md bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700",
					children: "Tải tất cả ảnh (.zip)"
				}) : null]
			}),
			/* @__PURE__ */ i("section", {
				className: "rounded-lg border border-slate-200 bg-white p-4",
				children: [/* @__PURE__ */ r("h2", {
					className: "mb-3 text-lg font-semibold text-slate-900",
					children: "Thông tin chuyến"
				}), /* @__PURE__ */ i("dl", {
					className: "grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-4",
					children: [
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Mã chuyến"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.trip_code
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Trạng thái"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.status_label
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Loại chuyến"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.kind
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Biển số xe"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.vehicle_plate
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Lái xe"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.driver_name
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Đơn hàng"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.order_code ?? "—"
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Bắt đầu"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.started_at ?? "—"
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Kết thúc"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.completed_at ?? "—"
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Km bắt đầu"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.start_km ?? "—"
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Km kết thúc"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.end_km ?? "—"
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Quãng đường"
						}), /* @__PURE__ */ i("dd", {
							className: "font-medium",
							children: [a.total_km, " km"]
						})] }),
						/* @__PURE__ */ i("div", { children: [/* @__PURE__ */ r("dt", {
							className: "text-slate-500",
							children: "Ghi chú"
						}), /* @__PURE__ */ r("dd", {
							className: "font-medium",
							children: a.note ?? "—"
						})] })
					]
				})]
			}),
			/* @__PURE__ */ i("section", {
				className: "rounded-lg border border-slate-200 bg-white p-4",
				children: [/* @__PURE__ */ r("h2", {
					className: "mb-3 text-lg font-semibold text-slate-900",
					children: "Đơn hàng trong chuyến"
				}), o.length === 0 ? /* @__PURE__ */ r("p", {
					className: "text-sm text-slate-500",
					children: "Chuyến không gắn đơn hàng"
				}) : /* @__PURE__ */ i("table", {
					className: "min-w-full text-sm",
					children: [/* @__PURE__ */ r("thead", { children: /* @__PURE__ */ i("tr", {
						className: "text-left text-slate-500",
						children: [
							/* @__PURE__ */ r("th", {
								className: "py-2 pr-4",
								children: "Mã đơn"
							}),
							/* @__PURE__ */ r("th", {
								className: "py-2 pr-4",
								children: "Khách hàng"
							}),
							/* @__PURE__ */ r("th", {
								className: "py-2 pr-4",
								children: "Trạng thái"
							}),
							/* @__PURE__ */ r("th", {
								className: "py-2 pr-4",
								children: "Hàng hóa"
							}),
							/* @__PURE__ */ r("th", {
								className: "py-2 pr-4",
								children: "Số kiện"
							}),
							/* @__PURE__ */ r("th", {
								className: "py-2",
								children: "Trọng lượng"
							})
						]
					}) }), /* @__PURE__ */ r("tbody", { children: o.map((e) => /* @__PURE__ */ i("tr", {
						className: "border-t border-slate-100",
						children: [
							/* @__PURE__ */ r("td", {
								className: "py-2 pr-4 font-medium",
								children: e.order_code
							}),
							/* @__PURE__ */ r("td", {
								className: "py-2 pr-4",
								children: e.customer_name
							}),
							/* @__PURE__ */ r("td", {
								className: "py-2 pr-4",
								children: e.status
							}),
							/* @__PURE__ */ r("td", {
								className: "py-2 pr-4",
								children: e.cargo_name ?? "—"
							}),
							/* @__PURE__ */ r("td", {
								className: "py-2 pr-4",
								children: e.total_packages ?? "—"
							}),
							/* @__PURE__ */ r("td", {
								className: "py-2",
								children: e.total_weight ?? "—"
							})
						]
					}, e.id)) })]
				})]
			}),
			/* @__PURE__ */ i("section", {
				className: "rounded-lg border border-slate-200 bg-white p-4",
				children: [/* @__PURE__ */ r("h2", {
					className: "mb-3 text-lg font-semibold text-slate-900",
					children: "Dòng thời gian mốc hành trình"
				}), s.length === 0 ? /* @__PURE__ */ r("p", {
					className: "text-sm text-slate-500",
					children: "Chưa có mốc hành trình"
				}) : /* @__PURE__ */ r("ol", {
					className: "space-y-3",
					children: s.map((e) => /* @__PURE__ */ i("li", {
						"data-testid": "trip-timeline-checkpoint",
						className: "rounded-md border border-slate-100 p-3 text-sm",
						children: [/* @__PURE__ */ i("div", {
							className: "flex flex-wrap items-center justify-between gap-2",
							children: [/* @__PURE__ */ r("span", {
								className: "font-medium text-slate-900",
								children: e.label
							}), /* @__PURE__ */ r("span", {
								className: "text-slate-500",
								children: e.occurred_at
							})]
						}), /* @__PURE__ */ i("p", {
							className: "mt-1 text-slate-600",
							children: [
								"Km: ",
								e.km_reading ?? "—",
								" · GPS xe:",
								" ",
								e.vehicle_geo_status ?? "—",
								" · Geofence điểm:",
								" ",
								e.location_geo_status ?? "—",
								" · Ảnh: ",
								e.photo_count
							]
						})]
					}, e.id))
				})]
			}),
			/* @__PURE__ */ i("section", {
				className: "rounded-lg border border-slate-200 bg-white p-4",
				children: [/* @__PURE__ */ r("h2", {
					className: "mb-3 text-lg font-semibold text-slate-900",
					children: "Ảnh chuyến đi"
				}), c.length === 0 ? /* @__PURE__ */ r("p", {
					className: "text-sm text-slate-500",
					children: "Chưa có ảnh chuyến đi"
				}) : /* @__PURE__ */ r("div", {
					className: "grid gap-4 sm:grid-cols-2 lg:grid-cols-3",
					children: c.map((e) => /* @__PURE__ */ i("figure", {
						className: "overflow-hidden rounded-md border border-slate-200",
						children: [/* @__PURE__ */ r("img", {
							src: e.url,
							alt: e.photo_path,
							className: "h-40 w-full bg-slate-100 object-cover"
						}), /* @__PURE__ */ i("figcaption", {
							className: "space-y-1 p-2 text-xs text-slate-600",
							children: [
								/* @__PURE__ */ r("div", {
									className: "font-medium text-slate-900",
									children: e.checkpoint_label
								}),
								/* @__PURE__ */ r("div", { children: e.occurred_at }),
								/* @__PURE__ */ r("div", {
									className: "truncate",
									children: e.photo_path
								})
							]
						})]
					}, e.id))
				})]
			})
		]
	})] });
}
export { a as default };
