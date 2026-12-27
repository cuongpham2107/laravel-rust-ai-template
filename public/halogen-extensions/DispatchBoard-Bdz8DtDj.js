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
		case "completed": return "bg-emerald-100 text-emerald-800";
		case "cancelled": return "bg-rose-100 text-rose-700";
		case "waiting": return "bg-slate-100 text-slate-700";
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
	let [oe, se] = l(!1), [y, ce] = l(null), [b, x] = l(null), [S, C] = l(null), [le, ue] = l(!1), [de, w] = l(null), [fe, T] = l(null), [E, pe] = l(v.date), [D, me] = l(v.statusFilter ?? ""), [O, he] = l(v.filters.areaId ? String(v.filters.areaId) : ""), [ge, _e] = l(v.filters.vehicleStatus ?? ""), [ve, ye] = l(v.filters.vehicleType ?? ""), [k, be] = l(v.filters.ownership ?? ""), [A, xe] = l(v.filters.orderType ?? ""), [j, Se] = l(v.filters.customerId ? String(v.filters.customerId) : ""), [M, Ce] = l(v.filters.shift ?? ""), [N, we] = l(v.filters.search ?? ""), [P, Te] = l(""), [F, Ee] = l("control"), [De, Oe] = l(30), [ke, Ae] = l(!1), I = ne(!1), [L, R] = l(null), [z, B] = l(null), [V, H] = l(null), [U, W] = l(null), [G, K] = l(null), [q, J] = l(null), [Y, X] = l(null), Z = async () => {
		c.reload({ only: ["props"] });
	}, Q = async (t) => {
		T(null);
		try {
			await t();
		} catch (t) {
			T(e(t) ?? "Không thực hiện được thao tác.");
		}
	}, je = () => {
		I.current || (I.current = !0, Ae(!0), c.reload({
			only: ["props"],
			onFinish: () => {
				I.current = !1, Ae(!1), Oe(30);
			}
		}));
	};
	te(() => {
		let e = window.setInterval(() => {
			document.hidden || Oe((e) => e <= 1 ? (je(), 30) : e - 1);
		}, 1e3);
		return () => window.clearInterval(e);
	}, []);
	let Me = async (e = E, t = D) => {
		let n = {};
		e && (n.date = e), t && (n.status = t), O && (n.area_id = O), ge && (n.vehicle_status = ge), ve && (n.vehicle_type = ve), k && (n.ownership = k), A && (n.order_type = A), j && (n.customer_id = j), M && (n.shift = M), N.trim() && (n.search = N.trim()), c.get(window.location.pathname, n, {
			only: ["props"],
			preserveState: !0,
			preserveScroll: !0
		});
	}, Ne = async (e) => {
		await Q(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.vehicleTripModal,
				data: { vehicle_id: e.id }
			});
			B({
				vehicle: e,
				data: n
			});
		});
	}, Pe = async (e) => {
		await Q(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.vehicleGpsModal,
				data: { vehicle_id: e.id }
			});
			R({
				vehicle: e,
				data: n
			});
		});
	}, Fe = async (e) => {
		e.tripId ? await Q(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.tripTimelineModal,
				data: { trip_id: e.tripId }
			});
			H(n);
		}) : T("Xe chưa có chuyến để xem hành trình.");
	}, Ie = async (e) => {
		e.tripId ? await Q(async () => {
			let n = await t({
				method: "post",
				url: v.handlers.tripTimelineModal,
				data: { trip_id: e.tripId }
			});
			W({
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
		}) : T("Xe chưa có chuyến để sửa.");
	}, Le = async (e) => {
		e.preventDefault(), U && await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.editTripModal,
				data: {
					trip_id: U.tripId,
					note: U.note,
					planned_at: U.plannedAt.trim() || null,
					checkpoints: U.checkpoints.filter((e) => e.adjustedAt.trim() || e.kmReading.trim()).map((e) => ({
						checkpoint_id: e.checkpointId,
						adjusted_at: e.adjustedAt.trim() || null,
						km_reading: e.kmReading.trim() || null
					}))
				}
			}), W(null), w("Đã cập nhật chuyến và mốc."), await Z();
		});
	}, Re = async (e) => {
		e.preventDefault(), G && G.vehicle.tripId && await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.driverSwapModal,
				data: {
					trip_id: G.vehicle.tripId,
					new_driver_id: Number(G.driverId)
				}
			}), K(null), w("Đã đảo lái chuyến."), await Z();
		});
	}, ze = async (e) => {
		e.preventDefault(), q && await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.assignTransportModal,
				data: {
					order_id: q.orderId,
					vehicle_id: Number(q.vehicleId),
					driver_id: q.driverId ? Number(q.driverId) : null,
					send: !0
				}
			}), J(null), w("Đã gán xe và gửi lệnh."), await Z();
		});
	}, Be = (e) => {
		let t = e.maintenanceTypes[0] ?? "maintenance", n = t === "repair" ? "repair" : t === "inspection" ? "inspection" : "periodic_maintenance";
		X({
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
	}, Ve = async (e) => {
		if (e.preventDefault(), !Y) return;
		let n = Y.mode;
		await Q(async () => {
			let e = {
				mode: n,
				trip_id: Y.tripId,
				vehicle_id: Y.vehicleId ? Number(Y.vehicleId) : null,
				driver_id: Y.driverId ? Number(Y.driverId) : null,
				job_type: Y.jobType,
				planned_date: Y.plannedDate || null,
				note: Y.note || null,
				start_location_id: Y.startLocationId ? Number(Y.startLocationId) : null,
				end_location_id: Y.endLocationId ? Number(Y.endLocationId) : null
			};
			await t({
				method: "post",
				url: v.handlers.bdscTripModal,
				data: e
			}), X(null), w(n === "create" ? "Đã tạo chuyến BDSC." : n === "edit" ? "Đã cập nhật chuyến BDSC." : "Đã gán lái chuyến BDSC."), await Z();
		});
	}, He = async (e) => {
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
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.createOrder,
				data: r
			}), w("Đã tạo đơn hàng."), se(!1), await Z();
		});
	}, Ue = async (e) => {
		if (e.preventDefault(), !y) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: y.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.assignOrder,
				data: r
			}), w("Đã gán xe cho đơn."), ce(null), await Z();
		});
	}, We = async (e) => {
		if (e.preventDefault(), !b) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: b.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.reassignOrder,
				data: r
			}), w("Đã đổi xe và giữ nguyên mã chuyến."), x(null), await Z();
		});
	}, Ge = async (e) => {
		if (e.preventDefault(), !S) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: S.id,
			area_id: Number(n.get("areaId")),
			customer_id: Number(n.get("customerId")),
			order_type: g(n, "orderType") || "HHHK",
			cargo_name: g(n, "cargoName") || null,
			total_packages: n.get("totalPackages") ? Number(n.get("totalPackages")) : null,
			total_weight: g(n, "totalWeight") || null,
			notes: g(n, "notes") || null
		};
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.updateOrder,
				data: r
			}), w("Đã cập nhật đơn hàng."), C(null), await Z();
		});
	}, Ke = async (e) => {
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.sendOrder,
				data: { order_id: e.id }
			}), w("Đã gửi lệnh chuyến."), await Z();
		});
	}, qe = async (e) => {
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.recallOrder,
				data: { order_id: e.id }
			}), w("Đã thu hồi chuyến về nháp."), await Z();
		});
	}, Je = async (e) => {
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.cancelOrder,
				data: {
					order_id: e.id,
					reason: "Hủy từ bảng điều phối"
				}
			}), w("Đã hủy đơn."), await Z();
		});
	}, Ye = async (e) => {
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.deleteDraft,
				data: { order_id: e.id }
			}), w("Đã xóa đơn nháp."), await Z();
		});
	}, Xe = async (e) => {
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.replicateOrder,
				data: { order_id: e.id }
			}), w("Đã sao chép đơn."), await Z();
		});
	}, Ze = async (e) => {
		e.preventDefault();
		let n = new FormData(e.currentTarget), r = {
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null,
			start_location_id: n.get("startLocationId") ? Number(n.get("startLocationId")) : null,
			end_location_id: n.get("endLocationId") ? Number(n.get("endLocationId")) : null,
			note: g(n, "note") || null
		};
		await Q(async () => {
			await t({
				method: "post",
				url: v.handlers.createEmptyTrip,
				data: r
			}), w("Đã tạo chuyến rỗng."), ue(!1), await Z();
		});
	}, Qe = P.trim().toLowerCase(), $e = v.shiftSummary.rows.filter((e) => !Qe || [
		e.driverName,
		e.vehiclePlate ?? "",
		e.station ?? "",
		e.shiftTypeLabel,
		e.workDate,
		e.startedAt,
		e.endedAt ?? ""
	].join(" ").toLowerCase().includes(Qe)), $ = [];
	for (let e of v.rentedVehicles) {
		let t = e.stationLabel ?? "Chưa phân ga", n = e.stationCode ?? t, r = $[$.length - 1];
		r && r.key === n ? r.rows.push(e) : $.push({
			key: n,
			label: t,
			rows: [e]
		});
	}
	let et = [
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
	], tt = (e) => /* @__PURE__ */ f("div", {
		className: "flex flex-wrap gap-1",
		children: [
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				onClick: () => void Ne(e),
				children: "Chuyến"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				onClick: () => void Pe(e),
				children: "GPS"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => void Fe(e),
				children: "Timeline"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => void Ie(e),
				children: "Sửa chuyến"
			}),
			/* @__PURE__ */ d("button", {
				className: _,
				type: "button",
				disabled: !e.tripId,
				onClick: () => K({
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
			de && /* @__PURE__ */ d("div", {
				className: "rounded-md border border-emerald-300 bg-emerald-50 p-3 text-sm",
				children: de
			}),
			fe && /* @__PURE__ */ d("div", {
				className: "rounded-md border border-red-300 bg-red-50 p-3 text-sm",
				children: fe
			}),
			/* @__PURE__ */ f("div", {
				className: "flex flex-wrap items-center justify-between gap-2",
				children: [/* @__PURE__ */ d("div", {
					className: "inline-flex flex-wrap items-center gap-1 rounded-xl bg-muted/60 p-1 ring-1 ring-border",
					children: et.map((e) => /* @__PURE__ */ f("button", {
						type: "button",
						onClick: () => Ee(e.key),
						className: `inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${F === e.key ? e.key === "maintenance" ? "bg-amber-600 text-white shadow-xs" : "bg-primary text-primary-foreground shadow-xs" : e.key === "maintenance" ? "text-amber-700 hover:bg-amber-50" : "text-muted-foreground hover:text-foreground"}`,
						children: [/* @__PURE__ */ d("span", { children: e.label }), e.key === "maintenance" ? e.count > 0 && /* @__PURE__ */ d("span", {
							className: `inline-flex min-w-4 items-center justify-center rounded-full px-1.5 py-0.5 text-[10px] font-bold leading-none ${F === "maintenance" ? "bg-white text-amber-700" : "bg-amber-100 text-amber-800"}`,
							children: e.count
						}) : /* @__PURE__ */ d("span", {
							className: `rounded-full px-1.5 py-0.5 text-[10px] leading-none ${F === e.key ? "bg-white/20" : "bg-background text-muted-foreground"}`,
							children: e.count
						})]
					}, e.key))
				}), /* @__PURE__ */ f("div", {
					className: "flex flex-wrap items-center gap-2",
					children: [/* @__PURE__ */ d("button", {
						className: _,
						type: "button",
						onClick: () => X({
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
						disabled: ke,
						title: "Bấm để làm mới ngay",
						onClick: je,
						children: ke ? "Đang làm mới…" : `Làm mới sau ${De}s`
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
							value: N,
							onChange: (e) => we(e.target.value)
						}),
						/* @__PURE__ */ d("input", {
							"aria-label": "Ngày",
							type: "date",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: E,
							onChange: (e) => pe(e.target.value)
						}),
						/* @__PURE__ */ f("select", {
							"aria-label": "Ga / địa điểm",
							className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
							value: O,
							onChange: (e) => he(e.target.value),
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
							value: A,
							onChange: (e) => xe(e.target.value),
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
							value: D,
							onChange: (e) => me(e.target.value),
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
							value: j,
							onChange: (e) => Se(e.target.value),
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
							value: M,
							onChange: (e) => Ce(e.target.value),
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
							value: ge,
							onChange: (e) => _e(e.target.value),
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
							value: ve,
							onChange: (e) => ye(e.target.value),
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
							value: k,
							onChange: (e) => be(e.target.value),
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
							onClick: () => void Me(E, D),
							children: "Lọc"
						}),
						/* @__PURE__ */ d("button", {
							className: "h-8 rounded-md border border-border bg-background px-3 text-xs font-medium hover:bg-accent",
							type: "button",
							onClick: () => {
								pe(v.today), me(""), he(""), _e(""), ye(""), be(""), xe(""), Se(""), Ce(""), we(""), Me(v.today, "");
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
			F === "control" && /* @__PURE__ */ f("section", {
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
								"CHỜ LÁI XE",
								"XE CHỜ",
								"ĐIỂM ĐI",
								"ĐIỂM ĐẾN",
								"KHÁCH HÀNG",
								"LOẠI ĐƠN",
								"THAO TÁC"
							].map((e) => /* @__PURE__ */ d("th", {
								className: `whitespace-nowrap px-2 py-2 font-semibold ${e === "BSX" ? "sticky left-0 z-20 bg-slate-800" : ""}`,
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [v.stationGroups.map((e) => /* @__PURE__ */ f(ee, { children: [/* @__PURE__ */ d("tr", {
								className: "bg-muted/60",
								children: /* @__PURE__ */ f("td", {
									colSpan: 13,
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
										className: "sticky left-0 z-10 whitespace-nowrap bg-card px-2 py-1.5",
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
											children: [/* @__PURE__ */ d("span", {
												className: "inline-flex w-9 shrink-0 justify-center",
												children: (t.stationCode ?? t.driverStation) && /* @__PURE__ */ d("span", {
													className: "inline-flex w-full justify-center rounded bg-slate-100 px-1 py-0.5 text-[10px] font-semibold text-slate-700 ring-1 ring-inset ring-slate-200",
													children: t.stationCode ?? t.driverStation
												})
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
										className: `whitespace-nowrap px-2 py-1.5 text-center font-medium ${t.driverWaitMinutes != null && t.driverWaitMinutes > 60 ? "font-bold text-red-600" : ""}`,
										children: t.driverWaitLabel ?? "—"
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
										children: tt(t)
									})
								]
							}, t.id))] }, e.key)), v.stationGroups.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 13,
								className: "p-4 text-center text-muted-foreground",
								children: "Không có xe công ty khớp bộ lọc."
							}) })]
						})]
					})
				})]
			}),
			F === "rented" && /* @__PURE__ */ f("section", {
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
						children: "Danh sách xe thuê ngoài, mỗi chuyến một dòng"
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
								"THỜI GIAN DỰ KIẾN",
								"GHI CHÚ",
								"XE CHỜ",
								"THAO TÁC"
							].map((e) => /* @__PURE__ */ d("th", {
								className: `whitespace-nowrap px-2 py-2 font-semibold ${e === "BSX" ? "sticky left-0 z-20 bg-slate-800" : ""}`,
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [$.map((e) => /* @__PURE__ */ f(ee, { children: [/* @__PURE__ */ d("tr", {
								className: "bg-muted/60",
								children: /* @__PURE__ */ f("td", {
									colSpan: 11,
									className: "px-2 py-1.5 text-xs font-bold text-foreground",
									children: [e.label, /* @__PURE__ */ f("span", {
										className: "ml-1.5 font-normal text-muted-foreground",
										children: [
											"(",
											e.rows.length,
											" chuyến)"
										]
									})]
								})
							}), e.rows.map((e) => /* @__PURE__ */ f("tr", {
								className: "hover:bg-muted/20",
								children: [
									/* @__PURE__ */ d("td", {
										className: "sticky left-0 z-10 whitespace-nowrap bg-card px-2 py-1.5 font-bold text-primary",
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
										className: "whitespace-nowrap px-2 py-1.5 text-center",
										children: ae(e.plannedLoadingAt)
									}),
									/* @__PURE__ */ d("td", {
										className: "max-w-48 truncate px-2 py-1.5",
										title: e.note ?? "",
										children: e.note ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: `whitespace-nowrap px-2 py-1.5 text-center ${e.waitingAlert ? "font-bold text-red-600" : ""}`,
										children: e.waitingLabel ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5",
										children: tt(e)
									})
								]
							}, e.rowKey))] }, `rent-group-${e.key}`)), v.rentedVehicles.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 11,
								className: "p-4 text-center text-muted-foreground",
								children: "Không có xe thuê nào khớp bộ lọc."
							}) })]
						})]
					})
				})]
			}),
			F === "shifts" && /* @__PURE__ */ f("section", {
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
						className: "flex flex-wrap items-center gap-2",
						children: [/* @__PURE__ */ d("input", {
							"aria-label": "Tìm kiếm ca trực",
							className: "h-8 w-64 rounded-md border border-input bg-background px-2.5 text-xs",
							placeholder: "Tìm tên lái xe, BSX, SĐT...",
							value: P,
							onChange: (e) => Te(e.target.value)
						}), /* @__PURE__ */ f("div", {
							className: "flex gap-2 text-xs",
							children: [/* @__PURE__ */ f("span", {
								className: "rounded-md bg-emerald-50 px-2 py-1 font-semibold text-emerald-700",
								children: ["Đang trực: ", v.shiftSummary.activeShifts]
							}), /* @__PURE__ */ f("span", {
								className: "rounded-md bg-slate-100 px-2 py-1 font-semibold text-slate-700",
								children: ["Tổng ca: ", v.shiftSummary.totalShifts]
							})]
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
								"CHỜ LÁI XE",
								"TRẠNG THÁI"
							].map((e) => /* @__PURE__ */ d("th", {
								className: "whitespace-nowrap px-2 py-2 font-semibold",
								children: e
							}, e))
						}) }), /* @__PURE__ */ f("tbody", {
							className: "divide-y divide-border",
							children: [$e.map((e) => /* @__PURE__ */ f("tr", {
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
										className: `whitespace-nowrap px-2 py-1.5 text-center font-medium ${e.driverWaitMinutes != null && e.driverWaitMinutes > 60 ? "font-bold text-red-600" : ""}`,
										children: e.driverWaitLabel ?? "—"
									}),
									/* @__PURE__ */ d("td", {
										className: "px-2 py-1.5",
										children: /* @__PURE__ */ d("span", {
											className: `inline-flex rounded px-1.5 py-0.5 text-[10px] font-semibold ${e.isActive ? "bg-emerald-100 text-emerald-700" : "bg-slate-100 text-slate-600"}`,
											children: e.isActive ? "Đang trực" : "Đã kết thúc"
										})
									})
								]
							}, e.id)), $e.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
								colSpan: 10,
								className: "p-4 text-center text-muted-foreground",
								children: P.trim() === "" ? "Chưa có ca trực nào trong ngày." : "Không tìm thấy lái xe phù hợp với từ khóa."
							}) })]
						})]
					})
				})]
			}),
			F === "plan" && /* @__PURE__ */ f("section", {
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
									onClick: () => se(!oe),
									children: "Tạo đơn"
								}),
								/* @__PURE__ */ d("button", {
									className: p,
									type: "button",
									onClick: () => ue(!le),
									children: "Tạo chuyến rỗng"
								}),
								/* @__PURE__ */ d("button", {
									className: m,
									type: "button",
									onClick: () => X({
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
						onSubmit: He,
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
									onClick: () => se(!1),
									children: "Đóng"
								})]
							})
						]
					}),
					le && /* @__PURE__ */ f("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: Ze,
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
					S && /* @__PURE__ */ f("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: Ge,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "font-medium md:col-span-3",
								children: ["Sửa đơn ", S.orderCode]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Khu vực" }), /* @__PURE__ */ d("select", {
									className: h,
									name: "areaId",
									defaultValue: S.areaId,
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
									defaultValue: S.customerId,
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
									defaultValue: S.orderType,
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
									defaultValue: S.cargoName ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Số kiện" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalPackages",
									type: "number",
									defaultValue: S.totalPackages ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Tổng trọng lượng" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "totalWeight",
									type: "number",
									step: "0.01",
									defaultValue: S.totalWeight ?? ""
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm md:col-span-3",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú" }), /* @__PURE__ */ d("input", {
									className: h,
									name: "notes",
									defaultValue: S.notes ?? ""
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
									onClick: () => C(null),
									children: "Đóng"
								})]
							})
						]
					}),
					y && /* @__PURE__ */ f("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: Ue,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "w-full font-medium",
								children: ["Gán xe cho đơn ", y.orderCode]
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
								onClick: () => ce(null),
								children: "Hủy bỏ"
							})
						]
					}),
					b && /* @__PURE__ */ f("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: We,
						children: [
							/* @__PURE__ */ f("h3", {
								className: "w-full font-medium",
								children: [
									"Đổi xe giữ mã chuyến ",
									b.tripCode ?? "",
									" cho đơn",
									" ",
									b.orderCode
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
								onClick: () => x(null),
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
													onClick: () => ce(e),
													children: "Gán xe"
												}), /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => J({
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
													onClick: () => void Ke(e),
													children: "Gửi lệnh"
												}),
												(e.status === "assigned" || e.status === "sent") && /* @__PURE__ */ f(u, { children: [/* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => x(e),
													children: "Đổi xe"
												}), /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void qe(e),
													children: "Thu hồi"
												})] }),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void Je(e),
													children: "Hủy"
												}),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => C(e),
													children: "Sửa"
												}),
												e.status === "draft" && /* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void Ye(e),
													children: "Xóa nháp"
												}),
												/* @__PURE__ */ d("button", {
													className: p,
													type: "button",
													onClick: () => void Xe(e),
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
			F === "maintenance" && /* @__PURE__ */ f("section", {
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
						onClick: () => X({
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
											onClick: () => Be(e),
											children: "Sửa"
										}), /* @__PURE__ */ d("button", {
											className: m,
											type: "button",
											onClick: () => X({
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
				open: z !== null,
				onOpenChange: (e) => !e && B(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-5xl",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Chuyến của xe ", z?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Danh sách chuyến của xe trong ngày." })] }),
						z && /* @__PURE__ */ d("div", {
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
								}) }), /* @__PURE__ */ f("tbody", { children: [z.data.trips.map((e) => /* @__PURE__ */ f("tr", {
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
								}, e.id)), z.data.trips.length === 0 && /* @__PURE__ */ d("tr", { children: /* @__PURE__ */ d("td", {
									className: "p-3 text-muted-foreground",
									colSpan: 6,
									children: "Xe chưa có chuyến nào."
								}) })] })]
							})
						}),
						/* @__PURE__ */ d(a, { children: /* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => B(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: L !== null,
				onOpenChange: (e) => !e && R(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Vị trí GPS xe ", L?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Vị trí mới nhất do thiết bị GPS gửi về." })] }),
						L && /* @__PURE__ */ f("div", {
							className: "space-y-2 text-sm",
							children: [
								/* @__PURE__ */ f("div", { children: [
									"Tọa độ:",
									" ",
									L.data.lat != null && L.data.lng != null ? `${L.data.lat.toFixed(6)}, ${L.data.lng.toFixed(6)}` : "Chưa có vị trí"
								] }),
								/* @__PURE__ */ f("div", { children: ["Tốc độ: ", L.data.speed_kmh == null ? "—" : `${L.data.speed_kmh} km/h`] }),
								/* @__PURE__ */ f("div", { children: ["Thời điểm ghi nhận: ", L.data.recorded_at ?? "—"] }),
								L.data.is_stale && /* @__PURE__ */ f("div", {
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
							onClick: () => R(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: V !== null,
				onOpenChange: (e) => !e && H(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-5xl",
					children: [
						/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Hành trình chuyến ", V?.tripCode ?? ""] }), /* @__PURE__ */ d(i, { children: "Các mốc hành trình và thời gian điều chỉnh của chuyến." })] }),
						V && /* @__PURE__ */ f("div", {
							className: "space-y-3 text-sm",
							children: [/* @__PURE__ */ f("div", { children: [
								"Xe ",
								V.vehiclePlate ?? "—",
								" • Lái xe ",
								V.driverName ?? "—",
								" •",
								" ",
								V.statusLabel
							] }), /* @__PURE__ */ f("ul", {
								className: "space-y-2",
								children: [V.checkpoints.map((e) => /* @__PURE__ */ f("li", {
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
								}, e.id)), V.checkpoints.length === 0 && /* @__PURE__ */ d("li", {
									className: "text-muted-foreground",
									children: "Chưa có mốc hành trình."
								})]
							})]
						}),
						/* @__PURE__ */ d(a, { children: /* @__PURE__ */ d("button", {
							className: p,
							type: "button",
							onClick: () => H(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ d(n, {
				open: U !== null,
				onOpenChange: (e) => !e && W(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: "Sửa chuyến và mốc" }), /* @__PURE__ */ d(i, { children: "Cập nhật ghi chú, giờ dự kiến và giờ điều chỉnh các mốc." })] }), U && /* @__PURE__ */ f("form", {
						onSubmit: Le,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Giờ dự kiến" }), /* @__PURE__ */ d("input", {
									className: h,
									placeholder: "2026-12-26T08:00:00+07:00",
									value: U.plannedAt,
									onChange: (e) => W((t) => t && {
										...t,
										plannedAt: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ghi chú chuyến" }), /* @__PURE__ */ d("input", {
									className: h,
									value: U.note,
									onChange: (e) => W((t) => t && {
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
								}), U.checkpoints.map((e) => /* @__PURE__ */ f("div", {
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
											onChange: (t) => W((n) => n && {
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
											onChange: (t) => W((n) => n && {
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
								onClick: () => W(null),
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
				open: G !== null,
				onOpenChange: (e) => !e && K(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ f(s, { children: ["Đảo lái ", G?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ d(i, { children: "Chọn tài xế mới cho chuyến đang chờ đổi lái." })] }), G && /* @__PURE__ */ f("form", {
						onSubmit: Re,
						className: "space-y-3",
						children: [/* @__PURE__ */ f("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ d("span", { children: "Lái xe mới" }), /* @__PURE__ */ f("select", {
								className: h,
								required: !0,
								value: G.driverId,
								onChange: (e) => K((t) => t && {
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
							onClick: () => K(null),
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
				open: q !== null,
				onOpenChange: (e) => !e && J(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: "Gán xe & lái" }), /* @__PURE__ */ f(i, { children: [
						"Gán phương tiện và lái xe cho đơn ",
						q?.orderCode ?? "",
						"."
					] })] }), q && /* @__PURE__ */ f("form", {
						onSubmit: ze,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: !0,
									value: q.vehicleId,
									onChange: (e) => J((t) => t && {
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
									value: q.driverId,
									onChange: (e) => J((t) => t && {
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
								onClick: () => J(null),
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
				open: Y !== null,
				onOpenChange: (e) => !e && X(null),
				children: /* @__PURE__ */ f(r, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ f(o, { children: [/* @__PURE__ */ d(s, { children: Y?.mode === "create" ? "Tạo chuyến BDSC" : Y?.mode === "edit" ? "Sửa chuyến BDSC" : "Gán lái chuyến BDSC" }), /* @__PURE__ */ d(i, { children: "Lập kế hoạch đưa xe đi bảo dưỡng, sửa chữa hoặc đăng kiểm." })] }), Y && /* @__PURE__ */ f("form", {
						onSubmit: Ve,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							Y.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: !0,
									value: Y.vehicleId,
									onChange: (e) => X((t) => t && {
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
							Y.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Loại bảo dưỡng" }), /* @__PURE__ */ f("select", {
									className: h,
									value: Y.jobType,
									onChange: (e) => X((t) => t && {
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
							Y.mode !== "assign_driver" && /* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Ngày dự kiến" }), /* @__PURE__ */ d("input", {
									className: h,
									type: "date",
									value: Y.plannedDate,
									onChange: (e) => X((t) => t && {
										...t,
										plannedDate: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ f("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ d("span", { children: "Lái xe" }), /* @__PURE__ */ f("select", {
									className: h,
									required: Y.mode === "assign_driver",
									value: Y.driverId,
									onChange: (e) => X((t) => t && {
										...t,
										driverId: e.target.value
									}),
									children: [/* @__PURE__ */ d("option", {
										value: "",
										children: Y.mode === "assign_driver" ? "Chọn lái xe" : "Không chọn"
									}), v.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							Y.mode !== "assign_driver" && /* @__PURE__ */ f(u, { children: [
								/* @__PURE__ */ f("label", {
									className: "flex flex-col gap-1 text-sm",
									children: [/* @__PURE__ */ d("span", { children: "Điểm đầu" }), /* @__PURE__ */ f("select", {
										className: h,
										value: Y.startLocationId,
										onChange: (e) => X((t) => t && {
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
										value: Y.endLocationId,
										onChange: (e) => X((t) => t && {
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
										value: Y.note,
										onChange: (e) => X((t) => t && {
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
									onClick: () => X(null),
									children: "Hủy"
								}), /* @__PURE__ */ d("button", {
									className: m,
									type: "submit",
									children: Y.mode === "create" ? "Lưu kế hoạch BDSC" : Y.mode === "edit" ? "Lưu thay đổi" : "Gán lái và gửi lệnh"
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
