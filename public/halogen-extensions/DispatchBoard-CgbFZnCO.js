import { errorMessage as e, requestJson as t } from "@halogenhq/core";
import { Dialog as n, DialogContent as r, DialogDescription as i, DialogFooter as a, DialogHeader as o, DialogTitle as s } from "@halogenhq/react";
import { router as c } from "@inertiajs/react";
import { Fragment as ee, useEffect as te, useRef as ne, useState as l } from "react";
import { Fragment as u, jsx as d, jsxs as f } from "react/jsx-runtime";
// resources/js/pages/Admin/DispatchBoard.tsx
var p = "rounded-md border border-border bg-background px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50", m = "rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50", h = "h-9 w-full rounded-md border border-input bg-background px-3 text-sm";
function g(e, t) {
	let n = e.get(t);
	return typeof n == "string" ? n : "";
}
var _ = "rounded-md border border-border bg-background px-2 py-1 text-xs font-medium hover:bg-accent disabled:opacity-50";
function re(e) {
	switch (e) {
		case "arrived_delivery": return "bg-emerald-600 text-white";
		case "delivering": return "bg-blue-600 text-white";
		case "arrived_pickup": return "bg-amber-600 text-white";
		case "started": return "bg-sky-600 text-white";
		case "ready": return "bg-emerald-50 text-emerald-800 ring-1 ring-inset ring-emerald-600/20";
		case "maintenance": return "bg-amber-50 text-amber-800";
		case "off": return "bg-slate-200 text-slate-700";
		case "planned": return "bg-violet-100 text-violet-800";
		default: return "bg-slate-100 text-slate-700";
	}
}
function ie(e) {
	if (e == null || e === "") return "";
	let t = Number(e);
	return Number.isFinite(t) ? `${t.toLocaleString("vi-VN", { maximumFractionDigits: 2 })}T` : String(e);
}
function ae(e) {
	if (!e) return "—";
	let t = /T(\d{2}:\d{2})/.exec(e) ?? /(\d{2}:\d{2})/.exec(e), n = /(\d{4})-(\d{2})-(\d{2})/.exec(e);
	return [t ? t[1] : "", n ? `${n[3]}/${n[2]}` : ""].filter(Boolean).join(" ") || e;
}
function v({ props: v }) {
	let [oe, y] = l(!1), [b, x] = l(null), [S, C] = l(null), [w, T] = l(null), [se, ce] = l(!1), [le, E] = l(null), [ue, D] = l(null), [O, de] = l(v.date), [k, fe] = l(v.statusFilter ?? ""), [A, pe] = l(v.filters.areaId ? String(v.filters.areaId) : ""), [me, he] = l(v.filters.vehicleStatus ?? ""), [ge, _e] = l(v.filters.vehicleType ?? ""), [j, ve] = l(v.filters.ownership ?? ""), [M, ye] = l(v.filters.orderType ?? ""), [N, be] = l(v.filters.customerId ? String(v.filters.customerId) : ""), [P, xe] = l(v.filters.shift ?? ""), [F, Se] = l(v.filters.search ?? ""), [I, Ce] = l("control"), [we, Te] = l(30), [Ee, De] = l(!1), L = ne(!1), [R, z] = l(null), [B, V] = l(null), [H, U] = l(null), [W, G] = l(null), [K, q] = l(null), [J, Y] = l(null), [X, Z] = l(null), Q = async () => {
		c.reload({ only: ["props"] });
	}, $ = async (t) => {
		D(null);
		try {
			await t();
		} catch (t) {
			D(e(t) ?? "Không thực hiện được thao tác.");
		}
	}, Oe = () => {
		L.current || (L.current = !0, De(!0), c.reload({
			only: ["props"],
			onFinish: () => {
				L.current = !1, De(!1), Te(30);
			}
		}));
	};
	te(() => {
		let e = window.setInterval(() => {
			document.hidden || Te((e) => e <= 1 ? (Oe(), 30) : e - 1);
		}, 1e3);
		return () => window.clearInterval(e);
	}, []);
	let ke = async (e = O, t = k) => {
		let n = {};
		e && (n.date = e), t && (n.status = t), A && (n.area_id = A), me && (n.vehicle_status = me), ge && (n.vehicle_type = ge), j && (n.ownership = j), M && (n.order_type = M), N && (n.customer_id = N), P && (n.shift = P), F.trim() && (n.search = F.trim()), c.get(window.location.pathname, n, {
			only: ["props"],
			preserveState: !0,
			preserveScroll: !0
		});
	}, Ae = async (e) => {
		await $(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.vehicleTripModal,
				data: { vehicle_id: e.id }
			});
			V({
				vehicle: e,
				data: n
			});
		});
	}, je = async (e) => {
		await $(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.vehicleGpsModal,
				data: { vehicle_id: e.id }
			});
			z({
				vehicle: e,
				data: n
			});
		});
	}, Me = async (e) => {
		e.tripId ? await $(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.tripTimelineModal,
				data: { trip_id: e.tripId }
			});
			U(n);
		}) : D("Xe chưa có chuyến để xem hành trình.");
	}, Ne = async (e) => {
		e.tripId ? await $(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.tripTimelineModal,
				data: { trip_id: e.tripId }
			});
			G({
				tripId: n.tripId,
				note: n.note ?? "",
				plannedAt: n.plannedAt ?? "",
				checkpoints: n.checkpoints.map((e) => ({
					checkpointId: e.id,
					label: `${e.checkpointTypeLabel}${e.stopLabel ? ` · ${e.stopLabel}` : ""}`,
					adjustedAt: e.adjustedAt ?? "",
					kmReading: e.kmReading ?? ""
				}))
			});
		}) : D("Xe chưa có chuyến để sửa.");
	}, Pe = async (e) => {
		e.preventDefault(), W && await $(async () => {
			await t({
				method: "post",
				url: v.handlers.editTripModal,
				data: {
					trip_id: W.tripId,
					note: W.note,
					planned_at: W.plannedAt.trim() || null,
					checkpoints: W.checkpoints.filter((e) => e.adjustedAt.trim() || e.kmReading.trim()).map((e) => ({
						checkpoint_id: e.checkpointId,
						adjusted_at: e.adjustedAt.trim() || null,
						km_reading: e.kmReading.trim() || null
					}))
				}
			}), G(null), E("Đã cập nhật chuyến và mốc."), await Q();
		});
	}, Fe = async (e) => {
		e.preventDefault(), K && K.vehicle.tripId && await $(async () => {
			await t({
				method: "post",
				url: v.handlers.driverSwapModal,
				data: {
					trip_id: K.vehicle.tripId,
					new_driver_id: Number(K.driverId)
				}
			}), q(null), E("Đã đảo lái chuyến."), await Q();
		});
	}, Ie = async (e) => {
		e.preventDefault(), J && await $(async () => {
			await t({
				method: "post",
				url: v.handlers.assignTransportModal,
				data: {
					order_id: J.orderId,
					vehicle_id: Number(J.vehicleId),
					driver_id: J.driverId ? Number(J.driverId) : null,
					send: !0
				}
			}), Y(null), E("Đã gán xe và gửi lệnh."), await Q();
		});
	}, Le = (e) => {
		let t = e.maintenanceTypes[0] ?? "maintenance", n = t === "repair" ? "repair" : t === "inspection" ? "inspection" : "periodic_maintenance";
		Z({
			mode: "edit",
			tripId: e.tripId,
			vehicleId: e.vehicleId ? String(e.vehicleId) : "",
			driverId: e.driverId ? String(e.driverId) : "",
			jobType: n,
			plannedDate: e.plannedLoadingAt ? e.plannedLoadingAt.slice(0, 10) : v.today,
			note: e.note ?? "",
			startLocationId: "",
			endLocationId: ""
		});
	}, Re = async (e) => {
		if (e.preventDefault(), !X) return;
		let n = X.mode;
		await $(async () => {
			let e = {
				mode: n,
				trip_id: X.tripId,
				vehicle_id: X.vehicleId ? Number(X.vehicleId) : null,
				driver_id: X.driverId ? Number(X.driverId) : null,
				job_type: X.jobType,
				planned_date: X.plannedDate || null,
				note: X.note || null,
				start_location_id: X.startLocationId ? Number(X.startLocationId) : null,
				end_location_id: X.endLocationId ? Number(X.endLocationId) : null
			};
			await t({
				method: "post",
				url: v.handlers.bdscTripModal,
				data: e
			}), Z(null), E(n === "create" ? "Đã tạo chuyến BDSC." : n === "edit" ? "Đã cập nhật chuyến BDSC." : "Đã gán lái chuyến BDSC."), await Q();
		});
	}, ze = async (e) => {
		e.preventDefault();
		let n = new FormData(e.currentTarget), r = {
			area_id: Number(n.get("areaId")),
			customer_id: Number(n.get("customerId")),
			order_type: g(n, "orderType") || "HHHK",
			cargo_name: g(n, "cargoName") || null,
			total_packages: n.get("totalPackages") ? Number(n.get("totalPackages")) : null,
			total_weight: g(n, "totalWeight") || null,
			notes: g(n, "notes") || null,
			pickup_location_id: n.get("pickupLocationId") ? Number(n.get("pickupLocationId")) : null,
			delivery_location_id: n.get("deliveryLocationId") ? Number(n.get("deliveryLocationId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.createOrder,
				data: r
			}), E("Đã tạo đơn hàng."), y(!1), await Q();
		});
	}, Be = async (e) => {
		if (e.preventDefault(), !b) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: b.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.assignOrder,
				data: r
			}), E("Đã gán xe cho đơn."), x(null), await Q();
		});
	}, Ve = async (e) => {
		if (e.preventDefault(), !S) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: S.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.reassignOrder,
				data: r
			}), E("Đã đổi xe và giữ nguyên mã chuyến."), C(null), await Q();
		});
	}, He = async (e) => {
		if (e.preventDefault(), !w) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: w.id,
			area_id: Number(n.get("areaId")),
			customer_id: Number(n.get("customerId")),
			order_type: g(n, "orderType") || "HHHK",
			cargo_name: g(n, "cargoName") || null,
			total_packages: n.get("totalPackages") ? Number(n.get("totalPackages")) : null,
			total_weight: g(n, "totalWeight") || null,
			notes: g(n, "notes") || null
		};
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.updateOrder,
				data: r
			}), E("Đã cập nhật đơn hàng."), T(null), await Q();
		});
	}, Ue = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.sendOrder,
				data: { order_id: e.id }
			}), E("Đã gửi lệnh chuyến."), await Q();
		});
	}, We = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.recallOrder,
				data: { order_id: e.id }
			}), E("Đã thu hồi chuyến về nháp."), await Q();
		});
	}, Ge = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.cancelOrder,
				data: {
					order_id: e.id,
					reason: "Hủy từ bảng điều phối"
				}
			}), E("Đã hủy đơn."), await Q();
		});
	}, Ke = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.deleteDraft,
				data: { order_id: e.id }
			}), E("Đã xóa đơn nháp."), await Q();
		});
	}, qe = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.replicateOrder,
				data: { order_id: e.id }
			}), E("Đã sao chép đơn."), await Q();
		});
	}, Je = async (e) => {
		e.preventDefault();
		let n = new FormData(e.currentTarget), r = {
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null,
			start_location_id: n.get("startLocationId") ? Number(n.get("startLocationId")) : null,
			end_location_id: n.get("endLocationId") ? Number(n.get("endLocationId")) : null,
			note: g(n, "note") || null
		};
		await $(async () => {
			await t({
				method: "post",
				url: v.handlers.createEmptyTrip,
				data: r
			}), E("Đã tạo chuyến rỗng."), ce(!1), await Q();
		});
	}, Ye = [
		{
			key: "control",
			label: "Kiểm soát tình trạng xe",
			count: v.tabCounts.control
		},
		{
			key: "rented",
			label: "Xe thuê",
			count: v.tabCounts.rented
		},
		{
			key: "shifts",
			label: "Tổng hợp ca trực lái xe",
			count: v.tabCounts.shifts
		},
		{
			key: "plan",
			label: "Kế hoạch",
			count: v.tabCounts.plan
		},
		{
			key: "maintenance",
			label: "Kế hoạch BDSC",
			count: v.tabCounts.maintenance
		}
	], Xe = (e) => /* @__PURE__ */ f("div", {
		className: "flex flex-wrap gap-1",
		children: [
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				onClick: () => void Ae(e),
				children: "Chuyến"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				onClick: () => void je(e),
				children: "GPS"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => void Me(e),
				children: "Timeline"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => void Ne(e),
				children: "Sửa chuyến"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => q({
					vehicle: e,
					driverId: ""
				}),
				children: "Đảo lái"
			})
		]
	});
	return /* @__PURE__ */ f("div", {
		className: "space-y-5",
		children: [
			le && /* @__PURE__ */ d("div", {
				className: "rounded-md border border-emerald-300 bg-emerald-50 p-3 text-sm",
				children: le
			}),
			ue && /* @__PURE__ */ d("div", {
				className: "rounded-md border border-red-300 bg-red-50 p-3 text-sm",
				children: ue
			}),
			/* @__PURE__ */ f("div", {
				className: "flex flex-wrap items-center justify-between gap-2",
				children: [/* @__PURE__ */ d("div", {
					className: "inline-flex flex-wrap items-center gap-1 rounded-xl bg-muted/60 p-1 ring-1 ring-border",
					children: Ye.map((e) => /* @__PURE__ */ f("button", {
						type: "button",
						onClick: () => Ce(e.key),
						className: `inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${I === e.key ? e.key === "maintenance" ? "bg-amber-600 text-white shadow-xs" : "bg-primary text-primary-foreground shadow-xs" : e.key === "maintenance" ? "text-amber-700 hover:bg-amber-50" : "text-muted-foreground hover:text-foreground"}`,
						children: [/* @__PURE__ */ d("span", { children: e.label }), e.key === "maintenance" ? e.count > 0 && /* @__PURE__ */ d("span", {
							className: `inline-flex min-w-4 items-center justify-center rounded-full px-1.5 py-0.5 text-[10px] font-bold leading-none ${I === "maintenance" ? "bg-white text-amber-700" : "bg-amber-100 text-amber-800"}`,
							children: e.count
						}) : /* @__PURE__ */ d("span", {
							className: `rounded-full px-1.5 py-0.5 text-[10px] leading-none ${I === e.key ? "bg-white/20" : "bg-background text-muted-foreground"}`,
							children: e.count
						})]
					}, e.key))
				}), /* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center gap-2",
					children: [/* @__PURE__ */ d("button", {
						className: _,
						type: "button",
						onClick: () => Z({
							mode: "create",
							tripId: null,
							vehicleId: "",
							driverId: "",
							jobType: "periodic_maintenance",
							plannedDate: v.today,
							note: "",
							startLocationId: "",
							endLocationId: ""
						}),
						children: "Tạo chuyến BDSC"
					}), /* @__PURE__ */ d("button", {
						className: "inline-flex items-center gap-1.5 rounded-full border bg-background px-3 py-1.5 text-xs font-medium hover:bg-accent disabled:opacity-50",
						type: "button",
						disabled: Ee,
						title: "Bấm để làm mới ngay",
						onClick: Oe,
						children: Ee ? "Đang làm mới…" : `Làm mới sau ${we}s`
					})]
				})]
			}),
			/* @__PURE__ */ d("section", {
				className: "rounded-lg border bg-card p-2.5",
				children: /* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center gap-2",
					children: [
						/* @__PURE__ */ d("input", {
							"aria-label": "Tìm kiếm",
							className: "h-8 min-w-48 flex-1 rounded-md border border-input bg-background px-2.5 text-xs",
							placeholder: "Tìm BSX, lái xe, khách hàng, điểm...",
							value: F,
							onChange: (e) => Se(e.target.value)
						}),
						/* @__PURE__ */ d("input", {
							"aria-label": "Ngày",
							type: "date",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: O,
							onChange: (e) => de(e.target.value)
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Ga / địa điểm",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: A,
							onChange: (e) => pe(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả ga / điểm"
							}), v.options.areas.map((e) => /* @__PURE__ */ f("option", {
								value: e.id,
								children: [
									e.name,
									" (",
									e.code,
									")"
								]
							}, e.id))]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Loại đơn",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: M,
							onChange: (e) => ye(e.target.value),
							children: [
								/* @__PURE__ */ d("option", {
									value: "",
									children: "Tất cả loại đơn"
								}),
								/* @__PURE__ */ d("option", {
									value: "HHHK",
									children: "HHHK"
								}),
								/* @__PURE__ */ d("option", {
									value: "external",
									children: "Hàng ngoài"
								})
							]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Trạng thái đơn",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: k,
							onChange: (e) => fe(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả trạng thái"
							}), v.options.orderStatuses.map((e) => /* @__PURE__ */ d("option", {
								value: e.key,
								children: e.label
							}, e.key))]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Khách hàng",
							className: "h-8 max-w-44 rounded-md border border-input bg-background px-2 text-xs",
							value: N,
							onChange: (e) => be(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả khách hàng"
							}), v.options.customers.map((e) => /* @__PURE__ */ f("option", {
								value: e.id,
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Trực",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: P,
							onChange: (e) => xe(e.target.value),
							children: [
								/* @__PURE__ */ d("option", {
									value: "",
									children: "Tất cả trực"
								}),
								/* @__PURE__ */ d("option", {
									value: "on",
									children: "Có trực (X)"
								}),
								/* @__PURE__ */ d("option", {
									value: "off",
									children: "Không trực"
								})
							]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Trạng thái xe",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: me,
							onChange: (e) => he(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả xe"
							}), v.options.vehicleStatuses.map((e) => /* @__PURE__ */ d("option", {
								value: e.key,
								children: e.label
							}, e.key))]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Loại xe",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: ge,
							onChange: (e) => _e(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả loại xe"
							}), v.options.vehicleTypes.map((e) => /* @__PURE__ */ d("option", {
								value: e.key,
								children: e.label
							}, e.key))]
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Đơn vị xe",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: j,
							onChange: (e) => ve(e.target.value),
							children: [/* @__PURE__ */ d("option", {
								value: "",
								children: "Tất cả đơn vị"
							}), v.options.ownerships.map((e) => /* @__PURE__ */ d("option", {
								value: e.key,
								children: e.label
							}, e.key))]
						}),
						/* @__PURE__ */ d("button", {
							className: "h-8 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground",
							type: "button",
							onClick: () => void ke(O, k),
							children: "Lọc"
						}),
						/* @__PURE__ */ d("button", {
							className: "h-8 rounded-md border border-border bg-background px-3 text-xs font-medium hover:bg-accent",
							type: "button",
							onClick: () => {
								de(v.today), fe(""), pe(""), he(""), _e(""), ve(""), ye(""), be(""), xe(""), Se(""), ke(v.today, "");
							},
							children: "Hôm nay"
						}),
						/* @__PURE__ */ d("span", {
							className: "text-xs text-muted-foreground",
							children: v.dateLabel
						})
					]
				})
			}),
			I === "control" && /* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center justify-between gap-2",
					children: [/* @__PURE__ */ f("div", { children: [/* @__PURE__ */ d("h2", {
						className: "text-lg font-semibold",
						children: "Danh sách xe"
					}), /* @__PURE__ */ d("p", {
						className: "text-xs text-muted-foreground",
						children: "Kiểm soát tình trạng xe công ty theo ga / địa điểm"
					})] }), /* @__PURE__ */ f("span", {
						className: "text-xs text-muted-foreground",
						children: [v.stationGroups.reduce((e, t) => e + t.vehicles.length, 0), " xe công ty"]
					})]
				}), /* @__PURE__ */ d("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ f("table", {
						className: "w-full border-collapse text-left text-xs",
						children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ d("tr", {
							className: "bg-slate-800 text-[11px] uppercase tracking-wide text-white",
							children: [
								"ĐỊA ĐIỂM",
								"BSX",
								"LÁI XE",
								"TRỰC",
								"TRẠNG THÁI",
								"TỔNG THỜI GIAN",
								"XE CHỜ",
								"ĐIỂM ĐI",
								"ĐIỂM ĐẾN",
								"KHÁCH HÀNG",
								"LOẠI ĐƠN",
								"THAO TÁC"
							].map((e) => /* @__PURE__ */ d("th", {
								className: "whitespace-nowrap px-2 py-2 font-semibold",
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [v.stationGroups.map((e) => /* @__PURE__ */ f(ee, { children: [/* @__PURE__ */ d("tr", {
								className: "bg-muted/60",
								children: /* @__PURE__ */ f("td", {
									colSpan: 12,
									className: "px-2 py-1.5 text-xs font-bold text-foreground",
									children: [e.label, /* @__PURE__ */ f("span", {
										className: "ml-1.5 font-normal text-muted-foreground",
										children: [
											"(",
											e.vehicles.length,
											" xe)"
										]
									})]
								})
							}), e.vehicles.map((t) => /* @__PURE__ */ f("tr", {
								className: "hover:bg-muted/20",
								children: [
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 text-muted-foreground",
										children: t.stationLabel ?? e.label
									}),
									/* @__PURE__ */ f("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: [/* @__PURE__ */ d("div", {
											className: "font-bold text-primary",
											children: t.plateNumber
										}), /* @__PURE__ */ d("div", {
											className: "text-[11px] text-muted-foreground",
											children: [ie(t.loadCapacity), t.doorCount == null ? "" : `${t.doorCount} cửa`].filter(Boolean).join(" · ") || "—"
										})]
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: /* @__PURE__ */ f("div", {
											className: "flex items-center gap-1.5",
											children: [(t.stationCode ?? t.driverStation) && /* @__PURE__ */ d("span", {
												className: "inline-flex rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-semibold text-slate-700 ring-1 ring-inset ring-slate-200",
												children: t.stationCode ?? t.driverStation
											}), /* @__PURE__ */ d("span", {
												className: "font-medium",
												children: t.driverName ?? "—"
											})]
										})
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5 text-center font-bold",
										children: t.onDuty ? "X" : "—"
									}),
									/* @__PURE__ */ d("td", {
										className: `px-2 py-1.5 text-center text-[11px] font-bold whitespace-nowrap ${re(t.boardStatus)}`,
										children: t.boardStatusLabel
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 text-center font-medium",
										children: t.totalTimeLabel ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: `whitespace-nowrap px-2 py-1.5 text-center font-medium ${t.waitingAlert ? "font-bold text-red-600" : ""}`,
										children: t.waitingLabel ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 text-center font-medium",
										children: t.pickupName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "max-w-40 truncate px-2 py-1.5",
										title: t.deliveryName ?? "",
										children: t.deliveryName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "max-w-40 truncate px-2 py-1.5",
										title: t.customerName ?? "",
										children: t.customerName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5 text-center",
										children: t.orderTypeLabel ? /* @__PURE__ */ d("span", {
											className: `inline-flex rounded px-1.5 py-0.5 text-[10px] font-semibold ring-1 ring-inset ${t.orderType === "HHHK" ? "bg-blue-50 text-blue-700 ring-blue-600/20" : "bg-amber-50 text-amber-700 ring-amber-600/20"}`,
											children: t.orderTypeLabel
										}) : "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5",
										children: Xe(t)
									})
								]
							}, t.id))] }, e.key)), v.stationGroups.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 12,
								className: "p-4 text-center text-muted-foreground",
								children: "Không có xe công ty khớp bộ lọc."
							}) })]
						})]
					})
				})]
			}),
			I === "rented" && /* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ f("div", {
					className: "flex items-center justify-between",
					children: [/* @__PURE__ */ f("h2", {
						className: "text-lg font-semibold",
						children: [
							"Xe thuê (",
							v.rentedVehicles.length,
							")"
						]
					}), /* @__PURE__ */ d("span", {
						className: "text-xs text-muted-foreground",
						children: "Danh sách xe thuê ngoài"
					})]
				}), /* @__PURE__ */ d("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ f("table", {
						className: "w-full border-collapse text-left text-xs",
						children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ d("tr", {
							className: "bg-slate-800 text-[11px] uppercase tracking-wide text-white",
							children: [
								"BSX",
								"LÁI XE",
								"TRẠNG THÁI",
								"CHUYẾN",
								"ĐIỂM ĐI",
								"ĐIỂM ĐẾN",
								"KHÁCH HÀNG",
								"XE CHỜ",
								"THAO TÁC"
							].map((e) => /* @__PURE__ */ d("th", {
								className: "whitespace-nowrap px-2 py-2 font-semibold",
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [v.rentedVehicles.map((e) => /* @__PURE__ */ f("tr", {
								className: "hover:bg-muted/20",
								children: [
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 font-bold text-primary",
										children: e.plateNumber
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: e.driverName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: `px-2 py-1.5 text-center text-[11px] font-bold whitespace-nowrap ${re(e.boardStatus)}`,
										children: e.boardStatusLabel
									}),
									/* @__PURE__ */ f("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: [e.tripCode ?? "—", e.tripStatusLabel ? ` · ${e.tripStatusLabel}` : ""]
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 text-center",
										children: e.pickupName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "max-w-40 truncate px-2 py-1.5",
										title: e.deliveryName ?? "",
										children: e.deliveryName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "max-w-40 truncate px-2 py-1.5",
										title: e.customerName ?? "",
										children: e.customerName ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: `whitespace-nowrap px-2 py-1.5 text-center ${e.waitingAlert ? "font-bold text-red-600" : ""}`,
										children: e.waitingLabel ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5",
										children: Xe(e)
									})
								]
							}, e.id)), v.rentedVehicles.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 9,
								className: "p-4 text-center text-muted-foreground",
								children: "Không có xe thuê nào khớp bộ lọc."
							}) })]
						})]
					})
				})]
			}),
			I === "shifts" && /* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center justify-between gap-2",
					children: [/* @__PURE__ */ f("div", { children: [/* @__PURE__ */ d("h2", {
						className: "text-lg font-semibold",
						children: "Tổng hợp ca trực lái xe"
					}), /* @__PURE__ */ f("p", {
						className: "text-xs text-muted-foreground",
						children: [
							v.shiftSummary.activeShifts,
							" đang trực / ",
							v.shiftSummary.totalShifts,
							" ca trong ngày"
						]
					})] }), /* @__PURE__ */ f("div", {
						className: "flex gap-2 text-xs",
						children: [/* @__PURE__ */ f("span", {
							className: "rounded-md bg-emerald-50 px-2 py-1 font-semibold text-emerald-700",
							children: ["Đang trực: ", v.shiftSummary.activeShifts]
						}), /* @__PURE__ */ f("span", {
							className: "rounded-md bg-slate-100 px-2 py-1 font-semibold text-slate-700",
							children: ["Tổng ca: ", v.shiftSummary.totalShifts]
						})]
					})]
				}), /* @__PURE__ */ d("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ f("table", {
						className: "w-full border-collapse text-left text-xs",
						children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ d("tr", {
							className: "bg-slate-800 text-[11px] uppercase tracking-wide text-white",
							children: [
								"LÁI XE",
								"GA / TRỰC",
								"LOẠI CA",
								"BẮT ĐẦU",
								"KẾT THÚC",
								"NGÀY",
								"XE",
								"SỐ CHUYẾN",
								"TRẠNG THÁI"
							].map((e) => /* @__PURE__ */ d("th", {
								className: "whitespace-nowrap px-2 py-2 font-semibold",
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [v.shiftSummary.rows.map((e) => /* @__PURE__ */ f("tr", {
								className: "hover:bg-muted/20",
								children: [
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5 font-medium",
										children: e.driverName
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: e.station ? /* @__PURE__ */ d("span", {
											className: "inline-flex rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-semibold text-slate-700",
											children: e.station
										}) : "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: e.shiftTypeLabel
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: ae(e.startedAt)
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: ae(e.endedAt)
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: e.workDate
									}),
									/* @__PURE__ */ d("td", {
										className: "whitespace-nowrap px-2 py-1.5",
										children: e.vehiclePlate ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5 text-center font-semibold",
										children: e.tripCount
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5",
										children: /* @__PURE__ */ d("span", {
											className: `inline-flex rounded px-1.5 py-0.5 text-[10px] font-semibold ${e.isActive ? "bg-emerald-100 text-emerald-700" : "bg-slate-100 text-slate-600"}`,
											children: e.isActive ? "Đang trực" : "Đã kết thúc"
										})
									})
								]
							}, e.id)), v.shiftSummary.rows.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 9,
								className: "p-4 text-center text-muted-foreground",
								children: "Chưa có ca trực nào trong ngày."
							}) })]
						})]
					})
				})]
			}),
			I === "plan" && /* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [
					/* @__PURE__ */ f("div", {
						className: "flex flex-wrap items-center justify-between gap-2",
						children: [/* @__PURE__ */ d("h2", {
							className: "text-lg font-semibold",
							children: "Kế hoạch điều phối"
						}), /* @__PURE__ */ f("div", {
							className: "flex flex-wrap gap-2",
							children: [
								/* @__PURE__ */ d("button", {
									className: m,
									type: "button",
									onClick: () => y(!oe),
									children: "Tạo đơn"
								}),
								/* @__PURE__ */ d("button", {
									className: p,
									type: "button",
									onClick: () => ce(!se),
									children: "Tạo chuyến rỗng"
								}),
								/* @__PURE__ */ d("button", {
									className: m,
									type: "button",
									onClick: () => Z({
										mode: "create",
										tripId: null,
										vehicleId: "",
										driverId: "",
										jobType: "periodic_maintenance",
										plannedDate: v.today,
										note: "",
										startLocationId: "",
										endLocationId: ""
									}),
									children: "Tạo chuyến BDSC"
								})
							]
						})]
					}),
					oe && /* @__PURE__ */ f("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: ze,
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Khu vực" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "areaId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn khu vực"
									}), v.options.areas.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Khách hàng" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "customerId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn khách hàng"
									}), v.options.customers.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Loại đơn" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "orderType",
									defaultValue: "HHHK",
									children: [/* @__PURE__ */ d("option", {
										value: "HHHK",
										children: "HHHK"
									}), /* @__PURE__ */ d("option", {
										value: "external",
										children: "Hàng ngoài"
									})]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Điểm lấy" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "pickupLocationId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn điểm lấy"
									}), v.options.locations.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [e.code ? `${e.code} - ` : "", e.name]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Điểm trả" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "deliveryLocationId",
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: "Không chọn"
									}), v.options.locations.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [e.code ? `${e.code} - ` : "", e.name]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Tên hàng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "cargoName"
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Số kiện" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalPackages",
									type: "number",
									min: 0
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Tổng trọng lượng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalWeight",
									type: "number",
									step: "0.01",
									min: 0
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "notes"
								})]
							}),
							/* @__PURE__ */ f("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: [/* @__PURE__ */ d("button", {
									className: m,
									type: "submit",
									children: "Lưu đơn"
								}), /* @__PURE__ */ d("button", {
									className: p,
									type: "button",
									onClick: () => y(!1),
									children: "Đóng"
								})]
							})
						]
					}),
					se && /* @__PURE__ */ f("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: Je,
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe chuyến rỗng" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), v.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe chuyến rỗng" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "driverId",
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: "Không chọn (xe thuê ngoài)"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú chuyến rỗng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "note"
								})]
							}),
							/* @__PURE__ */ d("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: /* @__PURE__ */ d("button", {
									className: m,
									type: "submit",
									children: "Lưu chuyến rỗng"
								})
							})
						]
					}),
					w && /* @__PURE__ */ f("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: He,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "font-medium md:col-span-3",
								children: ["Sửa đơn ", w.orderCode]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Khu vực" }), /* @__PURE__ */ d("select", {
									className: h,
									name: "areaId",
									defaultValue: w.areaId,
									required: !0,
									children: v.options.areas.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Khách hàng" }), /* @__PURE__ */ d("select", {
									className: h,
									name: "customerId",
									defaultValue: w.customerId,
									required: !0,
									children: v.options.customers.map((e) => /* @__PURE__ */ f("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Loại đơn" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "orderType",
									defaultValue: w.orderType,
									children: [/* @__PURE__ */ d("option", {
										value: "HHHK",
										children: "HHHK"
									}), /* @__PURE__ */ d("option", {
										value: "external",
										children: "Hàng ngoài"
									})]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Tên hàng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "cargoName",
									defaultValue: w.cargoName ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Số kiện" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalPackages",
									type: "number",
									defaultValue: w.totalPackages ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Tổng trọng lượng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalWeight",
									type: "number",
									step: "0.01",
									defaultValue: w.totalWeight ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm md:col-span-3",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "notes",
									defaultValue: w.notes ?? ""
								})]
							}),
							/* @__PURE__ */ f("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: [/* @__PURE__ */ d("button", {
									className: m,
									type: "submit",
									children: "Lưu thay đổi"
								}), /* @__PURE__ */ d("button", {
									className: p,
									type: "button",
									onClick: () => T(null),
									children: "Đóng"
								})]
							})
						]
					}),
					b && /* @__PURE__ */ f("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: Be,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "w-full font-medium",
								children: ["Gán xe cho đơn ", b.orderCode]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), v.options.vehicles.filter((e) => e.isActive && e.availability === "available").map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "driverId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn lái xe"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("button", {
								className: m,
								type: "submit",
								children: "Xác nhận gán"
							}),
							/* @__PURE__ */ d("button", {
								className: p,
								type: "button",
								onClick: () => x(null),
								children: "Hủy bỏ"
							})
						]
					}),
					S && /* @__PURE__ */ f("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: Ve,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "w-full font-medium",
								children: [
									"Đổi xe giữ mã chuyến ",
									S.tripCode ?? "",
									" cho đơn",
									" ",
									S.orderCode
								]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe mới" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), v.options.vehicles.filter((e) => e.isActive && e.availability === "available").map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe mới" }), /* @__PURE__ */ f("select", {
									className: h,
									name: "driverId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ d("option", {
										value: "",
										disabled: !0,
										children: "Chọn lái xe"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("button", {
								className: m,
								type: "submit",
								children: "Xác nhận đổi xe"
							}),
							/* @__PURE__ */ d("button", {
								className: p,
								type: "button",
								onClick: () => C(null),
								children: "Hủy bỏ"
							})
						]
					}),
					/* @__PURE__ */ d("div", {
						className: "overflow-x-auto",
						children: /* @__PURE__ */ f("table", {
							className: "w-full text-left text-sm",
							children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ f("tr", {
								className: "border-b",
								children: [
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Mã đơn"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Khách hàng"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Trạng thái"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Chuyến"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Xe / Lái xe"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Giờ đóng hàng"
									}),
									/* @__PURE__ */ d("th", {
										className: "p-2",
										children: "Thao tác"
									})
								]
							}) }), /* @__PURE__ */ f("tbody", { children: [v.orders.map((e) => /* @__PURE__ */ f("tr", {
								className: "border-b align-top",
								children: [
									/* @__PURE__ */ d("td", {
										className: "p-2 font-medium",
										children: e.orderCode
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: e.customerName ?? e.customerId
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: e.statusLabel
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: e.tripCode ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: [e.vehiclePlate, e.driverName].filter(Boolean).join(" · ") || "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: e.plannedLoadingAt ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "p-2",
										children: /* @__PURE__ */ f("div", {
											className: "flex flex-wrap gap-1",
											children: [
												e.status === "draft" && /* @__PURE__ */ f(u, { children: [/* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => x(e),
													children: "Gán xe"
												}), /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => Y({
														orderId: e.id,
														orderCode: e.orderCode,
														vehicleId: "",
														driverId: ""
													}),
													children: "Gán xe & lái"
												})] }),
												e.status === "assigned" && /* @__PURE__ */ d("button", {
													className: m,
													type: "button",
													onClick: () => void Ue(e),
													children: "Gửi lệnh"
												}),
												(e.status === "assigned" || e.status === "sent") && /* @__PURE__ */ f(u, { children: [/* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => C(e),
													children: "Đổi xe"
												}), /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void We(e),
													children: "Thu hồi"
												})] }),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void Ge(e),
													children: "Hủy"
												}),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => T(e),
													children: "Sửa"
												}),
												e.status === "draft" && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void Ke(e),
													children: "Xóa nháp"
												}),
												/* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void qe(e),
													children: "Sao chép"
												})
											]
										})
									})
								]
							}, e.id)), v.orders.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								className: "p-3 text-muted-foreground",
								colSpan: 7,
								children: "Không có đơn trong ngày."
							}) })] })]
						})
					})
				]
			}),
			I === "maintenance" && /* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center justify-between gap-2",
					children: [/* @__PURE__ */ f("div", { children: [/* @__PURE__ */ f("h2", {
						className: "text-lg font-semibold",
						children: [
							"Kế hoạch xe đi BDSC (",
							v.tabCounts.maintenance,
							")"
						]
					}), /* @__PURE__ */ d("p", {
						className: "text-xs text-muted-foreground",
						children: "Các chuyến bảo dưỡng / sửa chữa / đăng kiểm chưa bắt đầu."
					})] }), /* @__PURE__ */ d("button", {
						className: "rounded-md bg-amber-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-700",
						type: "button",
						onClick: () => Z({
							mode: "create",
							tripId: null,
							vehicleId: "",
							driverId: "",
							jobType: "periodic_maintenance",
							plannedDate: v.today,
							note: "",
							startLocationId: "",
							endLocationId: ""
						}),
						children: "Tạo chuyến đi sửa chữa"
					})]
				}), /* @__PURE__ */ d("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ f("table", {
						className: "w-full text-left text-sm",
						children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ f("tr", {
							className: "border-b",
							children: [
								/* @__PURE__ */ d("th", {
									className: "p-2",
									children: "Biển số"
								}),
								/* @__PURE__ */ d("th", {
									className: "p-2",
									children: "Loại bảo dưỡng"
								}),
								/* @__PURE__ */ d("th", {
									className: "p-2",
									children: "Ngày dự kiến"
								}),
								/* @__PURE__ */ d("th", {
									className: "p-2",
									children: "Ghi chú"
								}),
								/* @__PURE__ */ d("th", {
									className: "p-2",
									children: "Thao tác"
								})
							]
						}) }), /* @__PURE__ */ f("tbody", { children: [v.plans.filter((e) => e.kind === "bdsc_no_driver").map((e) => /* @__PURE__ */ f("tr", {
							className: "border-b align-top",
							children: [
								/* @__PURE__ */ d("td", {
									className: "p-2 font-medium",
									children: e.vehiclePlate ?? `#${e.vehicleId}`
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: e.maintenanceTypes.length > 0 ? e.maintenanceTypes.join(", ") : "BDSC"
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: e.plannedLoadingAt ?? "—"
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: e.note ?? "—"
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: /* @__PURE__ */ f("div", {
										className: "flex flex-wrap gap-1",
										children: [/* @__PURE__ */ d("button", {
											className: p,
											type: "button",
											onClick: () => Le(e),
											children: "Sửa"
										}), /* @__PURE__ */ d("button", {
											className: m,
											type: "button",
											onClick: () => Z({
												mode: "assign_driver",
												tripId: e.tripId,
												vehicleId: e.vehicleId ? String(e.vehicleId) : "",
												driverId: e.driverId ? String(e.driverId) : "",
												jobType: "periodic_maintenance",
												plannedDate: v.today,
												note: e.note ?? "",
												startLocationId: "",
												endLocationId: ""
											}),
											children: "Gán lái"
										})]
									})
								})
							]
						}, `bdsc-${e.id}`)), v.plans.filter((e) => e.kind === "bdsc_no_driver").length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
							className: "p-3 text-muted-foreground",
							colSpan: 5,
							children: "Không có kế hoạch BDSC nào chưa gán lái."
						}) })] })]
					})
				})]
			}),
			/* @__PURE__ */ f("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ d("h2", {
					className: "text-lg font-semibold",
					children: "Việc cần xử lý ngay"
				}), /* @__PURE__ */ f("div", {
					className: "grid gap-4 md:grid-cols-2",
					children: [/* @__PURE__ */ f("div", {
						className: "space-y-2 rounded-md border p-3",
						children: [
							/* @__PURE__ */ f("h3", {
								className: "font-medium",
								children: [
									"Chuyến chờ đổi lái (",
									v.actionRequired.handoverTrips.length,
									")"
								]
							}),
							v.actionRequired.handoverTrips.map((e) => /* @__PURE__ */ f("div", {
								className: "rounded-md border p-2 text-sm",
								children: [
									/* @__PURE__ */ d("div", {
										className: "font-semibold",
										children: e.tripCode
									}),
									/* @__PURE__ */ f("div", { children: [
										e.vehiclePlate ?? e.vehicleId,
										" · ",
										e.statusLabel
									] }),
									e.orderCode && /* @__PURE__ */ f("div", { children: ["Đơn ", e.orderCode] }),
									e.driverName && /* @__PURE__ */ f("div", { children: ["Lái xe: ", e.driverName] })
								]
							}, e.id)),
							v.actionRequired.handoverTrips.length === 0 && /* @__PURE__ */ d("div", {
								className: "text-sm text-muted-foreground",
								children: "Không có chuyến chờ đổi lái."
							})
						]
					}), /* @__PURE__ */ f("div", {
						className: "space-y-2 rounded-md border p-3",
						children: [
							/* @__PURE__ */ f("h3", {
								className: "font-medium",
								children: [
									"Báo sai km đang chờ (",
									v.actionRequired.pendingKmReports.length,
									")"
								]
							}),
							v.actionRequired.pendingKmReports.map((e) => /* @__PURE__ */ f("div", {
								className: "rounded-md border p-2 text-sm",
								children: [
									/* @__PURE__ */ d("div", {
										className: "font-semibold",
										children: e.tripCode ?? `Chuyến #${e.tripId}`
									}),
									/* @__PURE__ */ f("div", { children: [
										"Báo ",
										String(e.reportedKm),
										" km · Hệ thống",
										" ",
										e.systemKm == null ? "—" : String(e.systemKm),
										" km"
									] }),
									e.vehiclePlate && /* @__PURE__ */ f("div", { children: ["Xe ", e.vehiclePlate] }),
									e.note && /* @__PURE__ */ d("div", { children: e.note })
								]
							}, e.id)),
							v.actionRequired.pendingKmReports.length === 0 && /* @__PURE__ */ d("div", {
								className: "text-sm text-muted-foreground",
								children: "Không có báo sai km đang chờ."
							})
						]
					})]
				})]
			}),
			/* @__PURE__ */ d(n, {
				open: B !== null,
				onOpenChange: (e) => !e && V(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Chuyến của xe ", B?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Danh sách chuyến của xe trong ngày." })] }),
						B && /* @__PURE__ */ d("div", {
							className: "overflow-x-auto rounded-md border",
							children: /* @__PURE__ */ f("table", {
								className: "w-full text-left text-sm",
								children: [/* @__PURE__ */ d("thead", { children: /* @__PURE__ */ f("tr", {
									className: "border-b bg-muted/40",
									children: [
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Mã chuyến"
										}),
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Trạng thái"
										}),
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Lái xe"
										}),
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Đơn"
										}),
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Bắt đầu"
										}),
										/* @__PURE__ */ d("th", {
											className: "p-2",
											children: "Ghi chú"
										})
									]
								}) }), /* @__PURE__ */ f("tbody", { children: [B.data.trips.map((e) => /* @__PURE__ */ f("tr", {
									className: "border-b",
									children: [
										/* @__PURE__ */ d("td", {
											className: "p-2 font-medium",
											children: e.tripCode
										}),
										/* @__PURE__ */ d("td", {
											className: "p-2",
											children: e.statusLabel
										}),
										/* @__PURE__ */ d("td", {
											className: "p-2",
											children: e.driverName ?? "—"
										}),
										/* @__PURE__ */ f("td", {
											className: "p-2",
											children: [e.orderCode ?? "—", e.customerName ? ` · ${e.customerName}` : ""]
										}),
										/* @__PURE__ */ d("td", {
											className: "p-2",
											children: e.startedAt ?? e.plannedAt ?? "—"
										}),
										/* @__PURE__ */ d("td", {
											className: "p-2",
											children: e.note ?? "—"
										})
									]
								}, e.id)), B.data.trips.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
									className: "p-3 text-muted-foreground",
									colSpan: 6,
									children: "Xe chưa có chuyến nào."
								}) })] })]
							})
						}),
						/* @__PURE__ */ d(a, { children: /* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => V(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: R !== null,
				onOpenChange: (e) => !e && z(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-w-xl",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Vị trí GPS xe ", R?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Vị trí mới nhất do thiết bị GPS gửi về." })] }),
						R && /* @__PURE__ */ f("div", {
							className: "space-y-2 text-sm",
							children: [
								/* @__PURE__ */ f("div", { children: [
									"Tọa độ:",
									" ",
									R.data.lat != null && R.data.lng != null ? `${R.data.lat.toFixed(6)}, ${R.data.lng.toFixed(6)}` : "Chưa có vị trí"
								] }),
								/* @__PURE__ */ f("div", { children: ["Tốc độ: ", R.data.speed_kmh == null ? "—" : `${R.data.speed_kmh} km/h`] }),
								/* @__PURE__ */ f("div", { children: ["Thời điểm ghi nhận: ", R.data.recorded_at ?? "—"] }),
								R.data.is_stale && /* @__PURE__ */ f("div", {
									className: "rounded-md border border-amber-300 bg-amber-50 p-2 text-amber-800",
									children: [
										"Tín hiệu GPS cũ (> ",
										v.gpsStaleMinutes,
										" phút)."
									]
								})
							]
						}),
						/* @__PURE__ */ d(a, { children: /* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => z(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: H !== null,
				onOpenChange: (e) => !e && U(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Hành trình chuyến ", H?.tripCode ?? ""] }), /* @__PURE__ */ d(i, { children: "Các mốc hành trình và thời gian điều chỉnh của chuyến." })] }),
						H && /* @__PURE__ */ f("div", {
							className: "space-y-3 text-sm",
							children: [/* @__PURE__ */ f("div", { children: [
								"Xe ",
								H.vehiclePlate ?? "—",
								" • Lái xe ",
								H.driverName ?? "—",
								" •",
								" ",
								H.statusLabel
							] }), /* @__PURE__ */ f("ul", {
								className: "space-y-2",
								children: [H.checkpoints.map((e) => /* @__PURE__ */ f("li", {
									className: "rounded-md border p-2",
									children: [
										/* @__PURE__ */ f("div", {
											className: "font-medium",
											children: [e.checkpointTypeLabel, e.stopLabel ? ` · ${e.stopLabel}` : ""]
										}),
										/* @__PURE__ */ f("div", { children: [
											"Gốc: ",
											e.occurredAt,
											e.adjustedAt ? ` • Điều chỉnh: ${e.adjustedAt}` : ""
										] }),
										/* @__PURE__ */ f("div", { children: [
											"Km: ",
											e.kmReading ?? "—",
											e.driverName ? ` • Lái xe: ${e.driverName}` : ""
										] }),
										e.note && /* @__PURE__ */ f("div", { children: ["Ghi chú: ", e.note] })
									]
								}, e.id)), H.checkpoints.length === 0 && /* @__PURE__ */ d("li", {
									className: "text-muted-foreground",
									children: "Chưa có mốc hành trình."
								})]
							})]
						}),
						/* @__PURE__ */ d(a, { children: /* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => U(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: W !== null,
				onOpenChange: (e) => !e && G(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] max-w-3xl overflow-y-auto",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: "Sửa chuyến và mốc" }), /* @__PURE__ */ d(i, { children: "Cập nhật ghi chú, giờ dự kiến và giờ điều chỉnh các mốc." })] }), W && /* @__PURE__ */ f("form", {
						onSubmit: Pe,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Giờ dự kiến" }), /* @__PURE__ */ d("input", {
									className: h,
									placeholder: "2026-12-26T08:00:00+07:00",
									value: W.plannedAt,
									onChange: (e) => G((t) => t && {
										...t,
										plannedAt: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú chuyến" }), /* @__PURE__ */ d("input", {
									className: h,
									value: W.note,
									onChange: (e) => G((t) => t && {
										...t,
										note: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ f("div", {
								className: "space-y-2",
								children: [/* @__PURE__ */ d("div", {
									className: "text-sm font-medium",
									children: "Mốc hành trình"
								}), W.checkpoints.map((e) => /* @__PURE__ */ f("div", {
									className: "grid gap-2 rounded-md border p-2 sm:grid-cols-2",
									children: [
										/* @__PURE__ */ d("div", {
											className: "text-sm font-medium sm:col-span-2",
											children: e.label
										}),
										/* @__PURE__ */ d("input", {
											className: h,
											placeholder: "Giờ điều chỉnh",
											"aria-label": `Giờ điều chỉnh ${e.label}`,
											value: e.adjustedAt,
											onChange: (t) => G((n) => n && {
												...n,
												checkpoints: n.checkpoints.map((n) => n.checkpointId === e.checkpointId ? {
													...n,
													adjustedAt: t.target.value
												} : n)
											})
										}),
										/* @__PURE__ */ d("input", {
											className: h,
											placeholder: "Số km",
											"aria-label": `Số km ${e.label}`,
											value: e.kmReading,
											onChange: (t) => G((n) => n && {
												...n,
												checkpoints: n.checkpoints.map((n) => n.checkpointId === e.checkpointId ? {
													...n,
													kmReading: t.target.value
												} : n)
											})
										})
									]
								}, e.checkpointId))]
							}),
							/* @__PURE__ */ f(a, { children: [/* @__PURE__ */ d("button", {
								className: p,
								type: "button",
								onClick: () => G(null),
								children: "Đóng"
							}), /* @__PURE__ */ d("button", {
								className: m,
								type: "submit",
								children: "Lưu thay đổi"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: K !== null,
				onOpenChange: (e) => !e && q(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-w-lg",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Đảo lái ", K?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Chọn tài xế mới cho chuyến đang chờ đổi lái." })] }), K && /* @__PURE__ */ f("form", {
						onSubmit: Fe,
						className: "space-y-3",
						children: [/* @__PURE__ */ f("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ d("span", { children: "Lái xe mới" }), /* @__PURE__ */ f("select", {
								className: h,
								required: !0,
								value: K.driverId,
								onChange: (e) => q((t) => t && {
									...t,
									driverId: e.target.value
								}),
								children: [/* @__PURE__ */ d("option", {
									value: "",
									children: "Chọn lái xe"
								}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
									value: e.id,
									children: e.name
								}, e.id))]
							})]
						}), /* @__PURE__ */ f(a, { children: [/* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => q(null),
							children: "Hủy"
						}), /* @__PURE__ */ d("button", {
							className: m,
							type: "submit",
							children: "Xác nhận đảo lái"
						})] })]
					})]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: J !== null,
				onOpenChange: (e) => !e && Y(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-w-lg",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: "Gán xe & lái" }), /* @__PURE__ */ f(i, { children: [
						"Gán phương tiện và lái xe cho đơn ",
						J?.orderCode ?? "",
						"."
					] })] }), J && /* @__PURE__ */ f("form", {
						onSubmit: Ie,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: !0,
									value: J.vehicleId,
									onChange: (e) => Y((t) => t && {
										...t,
										vehicleId: e.target.value
									}),
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: "Chọn xe"
									}), v.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: !0,
									value: J.driverId,
									onChange: (e) => Y((t) => t && {
										...t,
										driverId: e.target.value
									}),
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: "Chọn lái xe"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ f(a, { children: [/* @__PURE__ */ d("button", {
								className: p,
								type: "button",
								onClick: () => Y(null),
								children: "Hủy"
							}), /* @__PURE__ */ d("button", {
								className: m,
								type: "submit",
								children: "Gán và gửi"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: X !== null,
				onOpenChange: (e) => !e && Z(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: X?.mode === "create" ? "Tạo chuyến BDSC" : X?.mode === "edit" ? "Sửa chuyến BDSC" : "Gán lái chuyến BDSC" }), /* @__PURE__ */ d(i, { children: "Lập kế hoạch đưa xe đi bảo dưỡng, sửa chữa hoặc đăng kiểm." })] }), X && /* @__PURE__ */ f("form", {
						onSubmit: Re,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							X.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: !0,
									value: X.vehicleId,
									onChange: (e) => Z((t) => t && {
										...t,
										vehicleId: e.target.value
									}),
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: "Chọn xe"
									}), v.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Loại bảo dưỡng" }), /* @__PURE__ */ f("select", {
									className: h,
									value: X.jobType,
									onChange: (e) => Z((t) => t && {
										...t,
										jobType: e.target.value
									}),
									children: [
										/* @__PURE__ */ d("option", {
											value: "periodic_maintenance",
											children: "Bảo dưỡng định kỳ"
										}),
										/* @__PURE__ */ d("option", {
											value: "repair",
											children: "Sửa chữa"
										}),
										/* @__PURE__ */ d("option", {
											value: "inspection",
											children: "Kiểm tra"
										}),
										/* @__PURE__ */ d("option", {
											value: "registration",
											children: "Đăng kiểm"
										}),
										/* @__PURE__ */ d("option", {
											value: "insurance",
											children: "Bảo hiểm"
										})
									]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ngày dự kiến" }), /* @__PURE__ */ d("input", {
									className: h,
									type: "date",
									value: X.plannedDate,
									onChange: (e) => Z((t) => t && {
										...t,
										plannedDate: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: X.mode === "assign_driver",
									value: X.driverId,
									onChange: (e) => Z((t) => t && {
										...t,
										driverId: e.target.value
									}),
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: X.mode === "assign_driver" ? "Chọn lái xe" : "Không chọn"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ f(u, { children: [
								/* @__PURE__ */ f("label", {
									className: "flex flex-col gap-1 text-sm",
									children: [/* @__PURE__ */ d("span", { children: "Điểm đầu" }), /* @__PURE__ */ f("select", {
										className: h,
										value: X.startLocationId,
										onChange: (e) => Z((t) => t && {
											...t,
											startLocationId: e.target.value
										}),
										children: [/* @__PURE__ */ d("option", {
											value: "",
											children: "Không chọn"
										}), v.options.locations.map((e) => /* @__PURE__ */ d("option", {
											value: e.id,
											children: e.name
										}, e.id))]
									})]
								}),
								/* @__PURE__ */ f("label", {
									className: "flex flex-col gap-1 text-sm",
									children: [/* @__PURE__ */ d("span", { children: "Điểm cuối" }), /* @__PURE__ */ f("select", {
										className: h,
										value: X.endLocationId,
										onChange: (e) => Z((t) => t && {
											...t,
											endLocationId: e.target.value
										}),
										children: [/* @__PURE__ */ d("option", {
											value: "",
											children: "Không chọn"
										}), v.options.locations.map((e) => /* @__PURE__ */ d("option", {
											value: e.id,
											children: e.name
										}, e.id))]
									})]
								}),
								/* @__PURE__ */ f("label", {
									className: "flex flex-col gap-1 text-sm sm:col-span-2",
									children: [/* @__PURE__ */ d("span", { children: "Ghi chú" }), /* @__PURE__ */ d("input", {
										className: h,
										value: X.note,
										onChange: (e) => Z((t) => t && {
											...t,
											note: e.target.value
										})
									})]
								})
							] }),
							/* @__PURE__ */ f(a, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ d("button", {
									className: p,
									type: "button",
									onClick: () => Z(null),
									children: "Hủy"
								}), /* @__PURE__ */ d("button", {
									className: m,
									type: "submit",
									children: X.mode === "create" ? "Lưu kế hoạch BDSC" : X.mode === "edit" ? "Lưu thay đổi" : "Gán lái và gửi lệnh"
								})]
							})
						]
					})]
				})
			})
		]
	});
}
export { v as default };
