import { errorMessage as e, requestJson as t } from "@halogenhq/core";
import { Dialog as n, DialogContent as r, DialogDescription as i, DialogFooter as a, DialogHeader as o, DialogTitle as s } from "@halogenhq/react";
import { router as ee } from "@inertiajs/react";
import { useState as c } from "react";
import { Fragment as l, jsx as u, jsxs as d } from "react/jsx-runtime";
// resources/js/pages/Admin/DispatchBoard.tsx
var f = "rounded-md border border-border bg-background px-3 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50", p = "rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50", m = "h-9 w-full rounded-md border border-input bg-background px-3 text-sm";
function h(e, t) {
	let n = e.get(t);
	return typeof n == "string" ? n : "";
}
function g({ props: g }) {
	let [_, v] = c(!1), [y, b] = c(null), [x, S] = c(null), [C, w] = c(null), [T, te] = c(!1), [ne, E] = c(null), [re, D] = c(null), [O, ie] = c(g.date), [k, A] = c(g.statusFilter ?? ""), [j, M] = c(g.filters.areaId ? String(g.filters.areaId) : ""), [N, ae] = c(g.filters.vehicleStatus ?? ""), [P, oe] = c(g.filters.vehicleType ?? ""), [F, se] = c(g.filters.ownership ?? ""), [I, L] = c(g.filters.search ?? ""), [R, z] = c(null), [B, V] = c(null), [H, U] = c(null), [W, G] = c(null), [K, q] = c(null), [J, Y] = c(null), [X, Z] = c(null), Q = async () => {
		ee.reload({ only: ["props"] });
	}, $ = async (t) => {
		D(null);
		try {
			await t();
		} catch (t) {
			D(e(t) ?? "Không thực hiện được thao tác.");
		}
	}, ce = async (e = O, t = k) => {
		let n = {};
		e && (n.date = e), t && (n.status = t), j && (n.area_id = j), N && (n.vehicle_status = N), P && (n.vehicle_type = P), F && (n.ownership = F), I.trim() && (n.search = I.trim()), ee.get(window.location.pathname, n, {
			only: ["props"],
			preserveState: !0,
			preserveScroll: !0
		});
	}, le = async (e) => {
		await $(async () => {
			let n = await t({
				method: "post",
				url: g.handlers.vehicleTripModal,
				data: { vehicle_id: e.id }
			});
			V({
				vehicle: e,
				data: n
			});
		});
	}, ue = async (e) => {
		await $(async () => {
			let n = await t({
				method: "post",
				url: g.handlers.vehicleGpsModal,
				data: { vehicle_id: e.id }
			});
			z({
				vehicle: e,
				data: n
			});
		});
	}, de = async (e) => {
		e.tripId ? await $(async () => {
			let n = await t({
				method: "post",
				url: g.handlers.tripTimelineModal,
				data: { trip_id: e.tripId }
			});
			U(n);
		}) : D("Xe chưa có chuyến để xem hành trình.");
	}, fe = async (e) => {
		e.tripId ? await $(async () => {
			let n = await t({
				method: "post",
				url: g.handlers.tripTimelineModal,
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
	}, pe = async (e) => {
		e.preventDefault(), W && await $(async () => {
			await t({
				method: "post",
				url: g.handlers.editTripModal,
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
	}, me = async (e) => {
		e.preventDefault(), K && K.vehicle.tripId && await $(async () => {
			await t({
				method: "post",
				url: g.handlers.driverSwapModal,
				data: {
					trip_id: K.vehicle.tripId,
					new_driver_id: Number(K.driverId)
				}
			}), q(null), E("Đã đảo lái chuyến."), await Q();
		});
	}, he = async (e) => {
		e.preventDefault(), J && await $(async () => {
			await t({
				method: "post",
				url: g.handlers.assignTransportModal,
				data: {
					order_id: J.orderId,
					vehicle_id: Number(J.vehicleId),
					driver_id: J.driverId ? Number(J.driverId) : null,
					send: !0
				}
			}), Y(null), E("Đã gán xe và gửi lệnh."), await Q();
		});
	}, ge = (e) => {
		let t = e.maintenanceTypes[0] ?? "maintenance", n = t === "repair" ? "repair" : t === "inspection" ? "inspection" : "periodic_maintenance";
		Z({
			mode: "edit",
			tripId: e.tripId,
			vehicleId: e.vehicleId ? String(e.vehicleId) : "",
			driverId: e.driverId ? String(e.driverId) : "",
			jobType: n,
			plannedDate: e.plannedLoadingAt ? e.plannedLoadingAt.slice(0, 10) : g.today,
			note: e.note ?? "",
			startLocationId: "",
			endLocationId: ""
		});
	}, _e = async (e) => {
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
				url: g.handlers.bdscTripModal,
				data: e
			}), Z(null), E(n === "create" ? "Đã tạo chuyến BDSC." : n === "edit" ? "Đã cập nhật chuyến BDSC." : "Đã gán lái chuyến BDSC."), await Q();
		});
	}, ve = async (e) => {
		e.preventDefault();
		let n = new FormData(e.currentTarget), r = {
			area_id: Number(n.get("areaId")),
			customer_id: Number(n.get("customerId")),
			order_type: h(n, "orderType") || "HHHK",
			cargo_name: h(n, "cargoName") || null,
			total_packages: n.get("totalPackages") ? Number(n.get("totalPackages")) : null,
			total_weight: h(n, "totalWeight") || null,
			notes: h(n, "notes") || null,
			pickup_location_id: n.get("pickupLocationId") ? Number(n.get("pickupLocationId")) : null,
			delivery_location_id: n.get("deliveryLocationId") ? Number(n.get("deliveryLocationId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.createOrder,
				data: r
			}), E("Đã tạo đơn hàng."), v(!1), await Q();
		});
	}, ye = async (e) => {
		if (e.preventDefault(), !y) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: y.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.assignOrder,
				data: r
			}), E("Đã gán xe cho đơn."), b(null), await Q();
		});
	}, be = async (e) => {
		if (e.preventDefault(), !x) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: x.id,
			vehicle_id: Number(n.get("vehicleId")),
			driver_id: n.get("driverId") ? Number(n.get("driverId")) : null
		};
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.reassignOrder,
				data: r
			}), E("Đã đổi xe và giữ nguyên mã chuyến."), S(null), await Q();
		});
	}, xe = async (e) => {
		if (e.preventDefault(), !C) return;
		let n = new FormData(e.currentTarget), r = {
			order_id: C.id,
			area_id: Number(n.get("areaId")),
			customer_id: Number(n.get("customerId")),
			order_type: h(n, "orderType") || "HHHK",
			cargo_name: h(n, "cargoName") || null,
			total_packages: n.get("totalPackages") ? Number(n.get("totalPackages")) : null,
			total_weight: h(n, "totalWeight") || null,
			notes: h(n, "notes") || null
		};
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.updateOrder,
				data: r
			}), E("Đã cập nhật đơn hàng."), w(null), await Q();
		});
	}, Se = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.sendOrder,
				data: { order_id: e.id }
			}), E("Đã gửi lệnh chuyến."), await Q();
		});
	}, Ce = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.recallOrder,
				data: { order_id: e.id }
			}), E("Đã thu hồi chuyến về nháp."), await Q();
		});
	}, we = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.cancelOrder,
				data: {
					order_id: e.id,
					reason: "Hủy từ bảng điều phối"
				}
			}), E("Đã hủy đơn."), await Q();
		});
	}, Te = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.deleteDraft,
				data: { order_id: e.id }
			}), E("Đã xóa đơn nháp."), await Q();
		});
	}, Ee = async (e) => {
		await $(async () => {
			await t({
				method: "post",
				url: g.handlers.replicateOrder,
				data: { order_id: e.id }
			}), E("Đã sao chép đơn."), await Q();
		});
	};
	return /* @__PURE__ */ d("div", {
		className: "space-y-6",
		children: [
			ne && /* @__PURE__ */ u("div", {
				className: "rounded-md border border-emerald-300 bg-emerald-50 p-3 text-sm",
				children: ne
			}),
			re && /* @__PURE__ */ u("div", {
				className: "rounded-md border border-red-300 bg-red-50 p-3 text-sm",
				children: re
			}),
			/* @__PURE__ */ u("section", {
				className: "rounded-lg border bg-card p-4",
				children: /* @__PURE__ */ d("div", {
					className: "flex flex-wrap items-end gap-3",
					children: [
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Ngày" }), /* @__PURE__ */ u("input", {
								className: m,
								type: "date",
								value: O,
								onChange: (e) => ie(e.target.value)
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Trạng thái đơn" }), /* @__PURE__ */ d("select", {
								className: m,
								value: k,
								onChange: (e) => A(e.target.value),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Tất cả"
								}), g.options.orderStatuses.map((e) => /* @__PURE__ */ u("option", {
									value: e.key,
									children: e.label
								}, e.key))]
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Khu vực lọc" }), /* @__PURE__ */ d("select", {
								className: m,
								value: j,
								onChange: (e) => M(e.target.value),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Tất cả khu vực"
								}), g.options.areas.map((e) => /* @__PURE__ */ d("option", {
									value: e.id,
									children: [
										e.code,
										" - ",
										e.name
									]
								}, e.id))]
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Trạng thái xe" }), /* @__PURE__ */ d("select", {
								className: m,
								value: N,
								onChange: (e) => ae(e.target.value),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Tất cả"
								}), g.options.vehicleStatuses.map((e) => /* @__PURE__ */ u("option", {
									value: e.key,
									children: e.label
								}, e.key))]
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Loại xe" }), /* @__PURE__ */ d("select", {
								className: m,
								value: P,
								onChange: (e) => oe(e.target.value),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Tất cả"
								}), g.options.vehicleTypes.map((e) => /* @__PURE__ */ u("option", {
									value: e.key,
									children: e.label
								}, e.key))]
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Đơn vị xe" }), /* @__PURE__ */ d("select", {
								className: m,
								value: F,
								onChange: (e) => se(e.target.value),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Tất cả"
								}), g.options.ownerships.map((e) => /* @__PURE__ */ u("option", {
									value: e.key,
									children: e.label
								}, e.key))]
							})]
						}),
						/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Tìm kiếm" }), /* @__PURE__ */ u("input", {
								className: m,
								placeholder: "Biển số, lái xe, mã chuyến...",
								value: I,
								onChange: (e) => L(e.target.value)
							})]
						}),
						/* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => void ce(O, k),
							children: "Lọc"
						}),
						/* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => {
								ie(g.today), A(""), M(""), ae(""), oe(""), se(""), L(""), ce(g.today, "");
							},
							children: "Hôm nay"
						}),
						/* @__PURE__ */ u("span", {
							className: "text-sm text-muted-foreground",
							children: g.dateLabel
						})
					]
				})
			}),
			/* @__PURE__ */ d("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ u("h2", {
					className: "text-lg font-semibold",
					children: "Danh sách xe"
				}), /* @__PURE__ */ u("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ d("table", {
						className: "w-full text-left text-sm",
						children: [/* @__PURE__ */ u("thead", { children: /* @__PURE__ */ d("tr", {
							className: "border-b",
							children: [
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Biển số"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Loại xe"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Đơn vị xe"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Lái xe"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Trạng thái"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Chuyến"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Vị trí GPS"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Tốc độ"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Thao tác"
								})
							]
						}) }), /* @__PURE__ */ d("tbody", { children: [g.vehicles.map((e) => /* @__PURE__ */ d("tr", {
							className: "border-b align-top",
							children: [
								/* @__PURE__ */ u("td", {
									className: "p-2 font-medium",
									children: e.plateNumber
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.vehicleTypeLabel
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.ownershipLabel
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.driverName ?? "—"
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.statusLabel
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: [
										e.tripCode ?? "—",
										e.tripStatusLabel ? ` · ${e.tripStatusLabel}` : "",
										e.orderCode ? ` · Đơn ${e.orderCode}` : ""
									]
								}),
								/* @__PURE__ */ d("td", {
									className: "p-2",
									children: [e.gpsLat != null && e.gpsLng != null ? `${e.gpsLat.toFixed(5)}, ${e.gpsLng.toFixed(5)}` : "—", e.isGpsStale && /* @__PURE__ */ u("span", {
										className: "ml-1 rounded bg-amber-100 px-1.5 py-0.5 text-xs text-amber-800",
										children: "GPS cũ"
									})]
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.gpsSpeed == null ? "—" : `${e.gpsSpeed} km/h`
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: /* @__PURE__ */ d("div", {
										className: "flex flex-wrap gap-1",
										children: [
											/* @__PURE__ */ u("button", {
												className: f,
												type: "button",
												onClick: () => void le(e),
												children: "Chuyến"
											}),
											/* @__PURE__ */ u("button", {
												className: f,
												type: "button",
												onClick: () => void ue(e),
												children: "GPS"
											}),
											/* @__PURE__ */ u("button", {
												className: f,
												type: "button",
												disabled: !e.tripId,
												onClick: () => void de(e),
												children: "Timeline"
											}),
											/* @__PURE__ */ u("button", {
												className: f,
												type: "button",
												disabled: !e.tripId,
												onClick: () => void fe(e),
												children: "Sửa chuyến"
											}),
											/* @__PURE__ */ u("button", {
												className: f,
												type: "button",
												disabled: !e.tripId,
												onClick: () => q({
													vehicle: e,
													driverId: ""
												}),
												children: "Đảo lái"
											})
										]
									})
								})
							]
						}, e.id)), g.vehicles.length === 0 && /* @__PURE__ */ u("tr", { children: /* @__PURE__ */ u("td", {
							className: "p-3 text-muted-foreground",
							colSpan: 9,
							children: "Không có xe khớp bộ lọc."
						}) })] })]
					})
				})]
			}),
			/* @__PURE__ */ d("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [
					/* @__PURE__ */ d("div", {
						className: "flex flex-wrap items-center justify-between gap-2",
						children: [/* @__PURE__ */ u("h2", {
							className: "text-lg font-semibold",
							children: "Kế hoạch điều phối"
						}), /* @__PURE__ */ d("div", {
							className: "flex gap-2",
							children: [
								/* @__PURE__ */ u("button", {
									className: p,
									type: "button",
									onClick: () => v(!_),
									children: "Tạo đơn"
								}),
								/* @__PURE__ */ u("button", {
									className: f,
									type: "button",
									onClick: () => te(!T),
									children: "Tạo chuyến rỗng"
								}),
								/* @__PURE__ */ u("button", {
									className: p,
									type: "button",
									onClick: () => Z({
										mode: "create",
										tripId: null,
										vehicleId: "",
										driverId: "",
										jobType: "periodic_maintenance",
										plannedDate: g.today,
										note: "",
										startLocationId: "",
										endLocationId: ""
									}),
									children: "Tạo chuyến BDSC"
								})
							]
						})]
					}),
					_ && /* @__PURE__ */ d("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: ve,
						children: [
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Khu vực" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "areaId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn khu vực"
									}), g.options.areas.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Khách hàng" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "customerId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn khách hàng"
									}), g.options.customers.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Loại đơn" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "orderType",
									defaultValue: "HHHK",
									children: [/* @__PURE__ */ u("option", {
										value: "HHHK",
										children: "HHHK"
									}), /* @__PURE__ */ u("option", {
										value: "external",
										children: "Hàng ngoài"
									})]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Điểm lấy" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "pickupLocationId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn điểm lấy"
									}), g.options.locations.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [e.code ? `${e.code} - ` : "", e.name]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Điểm trả" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "deliveryLocationId",
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: "Không chọn"
									}), g.options.locations.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [e.code ? `${e.code} - ` : "", e.name]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Tên hàng" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "cargoName"
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Số kiện" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "totalPackages",
									type: "number",
									min: 0
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Tổng trọng lượng" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "totalWeight",
									type: "number",
									step: "0.01",
									min: 0
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Ghi chú" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "notes"
								})]
							}),
							/* @__PURE__ */ d("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: [/* @__PURE__ */ u("button", {
									className: p,
									type: "submit",
									children: "Lưu đơn"
								}), /* @__PURE__ */ u("button", {
									className: f,
									type: "button",
									onClick: () => v(!1),
									children: "Đóng"
								})]
							})
						]
					}),
					T && /* @__PURE__ */ d("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: async (e) => {
							e.preventDefault();
							let n = new FormData(e.currentTarget), r = {
								vehicle_id: Number(n.get("vehicleId")),
								driver_id: n.get("driverId") ? Number(n.get("driverId")) : null,
								start_location_id: n.get("startLocationId") ? Number(n.get("startLocationId")) : null,
								end_location_id: n.get("endLocationId") ? Number(n.get("endLocationId")) : null,
								note: h(n, "note") || null
							};
							await $(async () => {
								await t({
									method: "post",
									url: g.handlers.createEmptyTrip,
									data: r
								}), E("Đã tạo chuyến rỗng."), te(!1), await Q();
							});
						},
						children: [
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Xe chuyến rỗng" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), g.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Lái xe chuyến rỗng" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "driverId",
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: "Không chọn (xe thuê ngoài)"
									}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Ghi chú chuyến rỗng" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "note"
								})]
							}),
							/* @__PURE__ */ u("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: /* @__PURE__ */ u("button", {
									className: p,
									type: "submit",
									children: "Lưu chuyến rỗng"
								})
							})
						]
					}),
					C && /* @__PURE__ */ d("form", {
						className: "grid grid-cols-1 gap-3 rounded-md border p-3 md:grid-cols-3",
						onSubmit: xe,
						children: [
							/* @__PURE__ */ d("h3", {
								className: "font-medium md:col-span-3",
								children: ["Sửa đơn ", C.orderCode]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Khu vực" }), /* @__PURE__ */ u("select", {
									className: m,
									name: "areaId",
									defaultValue: C.areaId,
									required: !0,
									children: g.options.areas.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Khách hàng" }), /* @__PURE__ */ u("select", {
									className: m,
									name: "customerId",
									defaultValue: C.customerId,
									required: !0,
									children: g.options.customers.map((e) => /* @__PURE__ */ d("option", {
										value: e.id,
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Loại đơn" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "orderType",
									defaultValue: C.orderType,
									children: [/* @__PURE__ */ u("option", {
										value: "HHHK",
										children: "HHHK"
									}), /* @__PURE__ */ u("option", {
										value: "external",
										children: "Hàng ngoài"
									})]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Tên hàng" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "cargoName",
									defaultValue: C.cargoName ?? ""
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Số kiện" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "totalPackages",
									type: "number",
									defaultValue: C.totalPackages ?? ""
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Tổng trọng lượng" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "totalWeight",
									type: "number",
									step: "0.01",
									defaultValue: C.totalWeight ?? ""
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm md:col-span-3",
								children: [/* @__PURE__ */ u("span", { children: "Ghi chú" }), /* @__PURE__ */ u("input", {
									className: m,
									name: "notes",
									defaultValue: C.notes ?? ""
								})]
							}),
							/* @__PURE__ */ d("div", {
								className: "flex items-end gap-2 md:col-span-3",
								children: [/* @__PURE__ */ u("button", {
									className: p,
									type: "submit",
									children: "Lưu thay đổi"
								}), /* @__PURE__ */ u("button", {
									className: f,
									type: "button",
									onClick: () => w(null),
									children: "Đóng"
								})]
							})
						]
					}),
					y && /* @__PURE__ */ d("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: ye,
						children: [
							/* @__PURE__ */ d("h3", {
								className: "w-full font-medium",
								children: ["Gán xe cho đơn ", y.orderCode]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Xe" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), g.options.vehicles.filter((e) => e.isActive && e.availability === "available").map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Lái xe" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "driverId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn lái xe"
									}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ u("button", {
								className: p,
								type: "submit",
								children: "Xác nhận gán"
							}),
							/* @__PURE__ */ u("button", {
								className: f,
								type: "button",
								onClick: () => b(null),
								children: "Hủy bỏ"
							})
						]
					}),
					x && /* @__PURE__ */ d("form", {
						className: "flex flex-wrap items-end gap-3 rounded-md border p-3",
						onSubmit: be,
						children: [
							/* @__PURE__ */ d("h3", {
								className: "w-full font-medium",
								children: [
									"Đổi xe giữ mã chuyến ",
									x.tripCode ?? "",
									" cho đơn ",
									x.orderCode
								]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Xe mới" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "vehicleId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn xe"
									}), g.options.vehicles.filter((e) => e.isActive && e.availability === "available").map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Lái xe mới" }), /* @__PURE__ */ d("select", {
									className: m,
									name: "driverId",
									required: !0,
									defaultValue: "",
									children: [/* @__PURE__ */ u("option", {
										value: "",
										disabled: !0,
										children: "Chọn lái xe"
									}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ u("button", {
								className: p,
								type: "submit",
								children: "Xác nhận đổi xe"
							}),
							/* @__PURE__ */ u("button", {
								className: f,
								type: "button",
								onClick: () => S(null),
								children: "Hủy bỏ"
							})
						]
					}),
					/* @__PURE__ */ u("div", {
						className: "overflow-x-auto",
						children: /* @__PURE__ */ d("table", {
							className: "w-full text-left text-sm",
							children: [/* @__PURE__ */ u("thead", { children: /* @__PURE__ */ d("tr", {
								className: "border-b",
								children: [
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Mã đơn"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Khách hàng"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Trạng thái"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Chuyến"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Xe / Lái xe"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Giờ đóng hàng"
									}),
									/* @__PURE__ */ u("th", {
										className: "p-2",
										children: "Thao tác"
									})
								]
							}) }), /* @__PURE__ */ d("tbody", { children: [g.orders.map((e) => /* @__PURE__ */ d("tr", {
								className: "border-b align-top",
								children: [
									/* @__PURE__ */ u("td", {
										className: "p-2 font-medium",
										children: e.orderCode
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: e.customerName ?? e.customerId
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: e.statusLabel
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: e.tripCode ?? "—"
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: [e.vehiclePlate, e.driverName].filter(Boolean).join(" · ") || "—"
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: e.plannedLoadingAt ?? "—"
									}),
									/* @__PURE__ */ u("td", {
										className: "p-2",
										children: /* @__PURE__ */ d("div", {
											className: "flex flex-wrap gap-1",
											children: [
												e.status === "draft" && /* @__PURE__ */ d(l, { children: [/* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => b(e),
													children: "Gán xe"
												}), /* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => Y({
														orderId: e.id,
														orderCode: e.orderCode,
														vehicleId: "",
														driverId: ""
													}),
													children: "Gán xe & lái"
												})] }),
												e.status === "assigned" && /* @__PURE__ */ u("button", {
													className: p,
													type: "button",
													onClick: () => void Se(e),
													children: "Gửi lệnh"
												}),
												(e.status === "assigned" || e.status === "sent") && /* @__PURE__ */ d(l, { children: [/* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => S(e),
													children: "Đổi xe"
												}), /* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => void Ce(e),
													children: "Thu hồi"
												})] }),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => void we(e),
													children: "Hủy"
												}),
												!["completed", "cancelled"].includes(e.status) && /* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => w(e),
													children: "Sửa"
												}),
												e.status === "draft" && /* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => void Te(e),
													children: "Xóa nháp"
												}),
												/* @__PURE__ */ u("button", {
													className: f,
													type: "button",
													onClick: () => void Ee(e),
													children: "Sao chép"
												})
											]
										})
									})
								]
							}, e.id)), g.orders.length === 0 && /* @__PURE__ */ u("tr", { children: /* @__PURE__ */ u("td", {
								className: "p-3 text-muted-foreground",
								colSpan: 7,
								children: "Không có đơn trong ngày."
							}) })] })]
						})
					})
				]
			}),
			/* @__PURE__ */ d("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ u("h2", {
					className: "text-lg font-semibold",
					children: "Kế hoạch BDSC"
				}), /* @__PURE__ */ u("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ d("table", {
						className: "w-full text-left text-sm",
						children: [/* @__PURE__ */ u("thead", { children: /* @__PURE__ */ d("tr", {
							className: "border-b",
							children: [
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Biển số"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Loại bảo dưỡng"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Ngày dự kiến"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Ghi chú"
								}),
								/* @__PURE__ */ u("th", {
									className: "p-2",
									children: "Thao tác"
								})
							]
						}) }), /* @__PURE__ */ d("tbody", { children: [g.plans.filter((e) => e.kind === "bdsc_no_driver").map((e) => /* @__PURE__ */ d("tr", {
							className: "border-b align-top",
							children: [
								/* @__PURE__ */ u("td", {
									className: "p-2 font-medium",
									children: e.vehiclePlate ?? `#${e.vehicleId}`
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.maintenanceTypes.length > 0 ? e.maintenanceTypes.join(", ") : "BDSC"
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.plannedLoadingAt ?? "—"
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: e.note ?? "—"
								}),
								/* @__PURE__ */ u("td", {
									className: "p-2",
									children: /* @__PURE__ */ d("div", {
										className: "flex flex-wrap gap-1",
										children: [/* @__PURE__ */ u("button", {
											className: f,
											type: "button",
											onClick: () => ge(e),
											children: "Sửa"
										}), /* @__PURE__ */ u("button", {
											className: p,
											type: "button",
											onClick: () => Z({
												mode: "assign_driver",
												tripId: e.tripId,
												vehicleId: e.vehicleId ? String(e.vehicleId) : "",
												driverId: e.driverId ? String(e.driverId) : "",
												jobType: "periodic_maintenance",
												plannedDate: g.today,
												note: e.note ?? "",
												startLocationId: "",
												endLocationId: ""
											}),
											children: "Gán lái"
										})]
									})
								})
							]
						}, `bdsc-${e.id}`)), g.plans.filter((e) => e.kind === "bdsc_no_driver").length === 0 && /* @__PURE__ */ u("tr", { children: /* @__PURE__ */ u("td", {
							className: "p-3 text-muted-foreground",
							colSpan: 5,
							children: "Không có kế hoạch BDSC nào chưa gán lái."
						}) })] })]
					})
				})]
			}),
			/* @__PURE__ */ d("section", {
				className: "space-y-3 rounded-lg border bg-card p-4",
				children: [/* @__PURE__ */ u("h2", {
					className: "text-lg font-semibold",
					children: "Việc cần xử lý ngay"
				}), /* @__PURE__ */ d("div", {
					className: "grid gap-4 md:grid-cols-2",
					children: [/* @__PURE__ */ d("div", {
						className: "space-y-2 rounded-md border p-3",
						children: [
							/* @__PURE__ */ d("h3", {
								className: "font-medium",
								children: [
									"Chuyến chờ đổi lái (",
									g.actionRequired.handoverTrips.length,
									")"
								]
							}),
							g.actionRequired.handoverTrips.map((e) => /* @__PURE__ */ d("div", {
								className: "rounded-md border p-2 text-sm",
								children: [
									/* @__PURE__ */ u("div", {
										className: "font-semibold",
										children: e.tripCode
									}),
									/* @__PURE__ */ d("div", { children: [
										e.vehiclePlate ?? e.vehicleId,
										" · ",
										e.statusLabel
									] }),
									e.orderCode && /* @__PURE__ */ d("div", { children: ["Đơn ", e.orderCode] }),
									e.driverName && /* @__PURE__ */ d("div", { children: ["Lái xe: ", e.driverName] })
								]
							}, e.id)),
							g.actionRequired.handoverTrips.length === 0 && /* @__PURE__ */ u("div", {
								className: "text-sm text-muted-foreground",
								children: "Không có chuyến chờ đổi lái."
							})
						]
					}), /* @__PURE__ */ d("div", {
						className: "space-y-2 rounded-md border p-3",
						children: [
							/* @__PURE__ */ d("h3", {
								className: "font-medium",
								children: [
									"Báo sai km đang chờ (",
									g.actionRequired.pendingKmReports.length,
									")"
								]
							}),
							g.actionRequired.pendingKmReports.map((e) => /* @__PURE__ */ d("div", {
								className: "rounded-md border p-2 text-sm",
								children: [
									/* @__PURE__ */ u("div", {
										className: "font-semibold",
										children: e.tripCode ?? `Chuyến #${e.tripId}`
									}),
									/* @__PURE__ */ d("div", { children: [
										"Báo ",
										String(e.reportedKm),
										" km · Hệ thống",
										" ",
										e.systemKm == null ? "—" : String(e.systemKm),
										" km"
									] }),
									e.vehiclePlate && /* @__PURE__ */ d("div", { children: ["Xe ", e.vehiclePlate] }),
									e.note && /* @__PURE__ */ u("div", { children: e.note })
								]
							}, e.id)),
							g.actionRequired.pendingKmReports.length === 0 && /* @__PURE__ */ u("div", {
								className: "text-sm text-muted-foreground",
								children: "Không có báo sai km đang chờ."
							})
						]
					})]
				})]
			}),
			/* @__PURE__ */ u(n, {
				open: B !== null,
				onOpenChange: (e) => !e && V(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: [
						/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ d(s, { children: ["Chuyến của xe ", B?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ u(i, { children: "Danh sách chuyến của xe trong ngày." })] }),
						B && /* @__PURE__ */ u("div", {
							className: "overflow-x-auto rounded-md border",
							children: /* @__PURE__ */ d("table", {
								className: "w-full text-left text-sm",
								children: [/* @__PURE__ */ u("thead", { children: /* @__PURE__ */ d("tr", {
									className: "border-b bg-muted/40",
									children: [
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Mã chuyến"
										}),
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Trạng thái"
										}),
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Lái xe"
										}),
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Đơn"
										}),
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Bắt đầu"
										}),
										/* @__PURE__ */ u("th", {
											className: "p-2",
											children: "Ghi chú"
										})
									]
								}) }), /* @__PURE__ */ d("tbody", { children: [B.data.trips.map((e) => /* @__PURE__ */ d("tr", {
									className: "border-b",
									children: [
										/* @__PURE__ */ u("td", {
											className: "p-2 font-medium",
											children: e.tripCode
										}),
										/* @__PURE__ */ u("td", {
											className: "p-2",
											children: e.statusLabel
										}),
										/* @__PURE__ */ u("td", {
											className: "p-2",
											children: e.driverName ?? "—"
										}),
										/* @__PURE__ */ d("td", {
											className: "p-2",
											children: [e.orderCode ?? "—", e.customerName ? ` · ${e.customerName}` : ""]
										}),
										/* @__PURE__ */ u("td", {
											className: "p-2",
											children: e.startedAt ?? e.plannedAt ?? "—"
										}),
										/* @__PURE__ */ u("td", {
											className: "p-2",
											children: e.note ?? "—"
										})
									]
								}, e.id)), B.data.trips.length === 0 && /* @__PURE__ */ u("tr", { children: /* @__PURE__ */ u("td", {
									className: "p-3 text-muted-foreground",
									colSpan: 6,
									children: "Xe chưa có chuyến nào."
								}) })] })]
							})
						}),
						/* @__PURE__ */ u(a, { children: /* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => V(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: R !== null,
				onOpenChange: (e) => !e && z(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-w-xl",
					children: [
						/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ d(s, { children: ["Vị trí GPS xe ", R?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ u(i, { children: "Vị trí mới nhất do thiết bị GPS gửi về." })] }),
						R && /* @__PURE__ */ d("div", {
							className: "space-y-2 text-sm",
							children: [
								/* @__PURE__ */ d("div", { children: [
									"Tọa độ:",
									" ",
									R.data.lat != null && R.data.lng != null ? `${R.data.lat.toFixed(6)}, ${R.data.lng.toFixed(6)}` : "Chưa có vị trí"
								] }),
								/* @__PURE__ */ d("div", { children: ["Tốc độ: ", R.data.speed_kmh == null ? "—" : `${R.data.speed_kmh} km/h`] }),
								/* @__PURE__ */ d("div", { children: ["Thời điểm ghi nhận: ", R.data.recorded_at ?? "—"] }),
								R.data.is_stale && /* @__PURE__ */ d("div", {
									className: "rounded-md border border-amber-300 bg-amber-50 p-2 text-amber-800",
									children: [
										"Tín hiệu GPS cũ (> ",
										g.gpsStaleMinutes,
										" phút)."
									]
								})
							]
						}),
						/* @__PURE__ */ u(a, { children: /* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => z(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: H !== null,
				onOpenChange: (e) => !e && U(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: [
						/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ d(s, { children: ["Hành trình chuyến ", H?.tripCode ?? ""] }), /* @__PURE__ */ u(i, { children: "Các mốc hành trình và thời gian điều chỉnh của chuyến." })] }),
						H && /* @__PURE__ */ d("div", {
							className: "space-y-3 text-sm",
							children: [/* @__PURE__ */ d("div", { children: [
								"Xe ",
								H.vehiclePlate ?? "—",
								" • Lái xe ",
								H.driverName ?? "—",
								" •",
								" ",
								H.statusLabel
							] }), /* @__PURE__ */ d("ul", {
								className: "space-y-2",
								children: [H.checkpoints.map((e) => /* @__PURE__ */ d("li", {
									className: "rounded-md border p-2",
									children: [
										/* @__PURE__ */ d("div", {
											className: "font-medium",
											children: [e.checkpointTypeLabel, e.stopLabel ? ` · ${e.stopLabel}` : ""]
										}),
										/* @__PURE__ */ d("div", { children: [
											"Gốc: ",
											e.occurredAt,
											e.adjustedAt ? ` • Điều chỉnh: ${e.adjustedAt}` : ""
										] }),
										/* @__PURE__ */ d("div", { children: [
											"Km: ",
											e.kmReading ?? "—",
											e.driverName ? ` • Lái xe: ${e.driverName}` : ""
										] }),
										e.note && /* @__PURE__ */ d("div", { children: ["Ghi chú: ", e.note] })
									]
								}, e.id)), H.checkpoints.length === 0 && /* @__PURE__ */ u("li", {
									className: "text-muted-foreground",
									children: "Chưa có mốc hành trình."
								})]
							})]
						}),
						/* @__PURE__ */ u(a, { children: /* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => U(null),
							children: "Đóng"
						}) })
					]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: W !== null,
				onOpenChange: (e) => !e && G(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-h-[90vh] max-w-3xl overflow-y-auto",
					children: [/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ u(s, { children: "Sửa chuyến và mốc" }), /* @__PURE__ */ u(i, { children: "Cập nhật ghi chú, giờ dự kiến và giờ điều chỉnh các mốc." })] }), W && /* @__PURE__ */ d("form", {
						onSubmit: pe,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Giờ dự kiến" }), /* @__PURE__ */ u("input", {
									className: m,
									placeholder: "2026-12-26T08:00:00+07:00",
									value: W.plannedAt,
									onChange: (e) => G((t) => t && {
										...t,
										plannedAt: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Ghi chú chuyến" }), /* @__PURE__ */ u("input", {
									className: m,
									value: W.note,
									onChange: (e) => G((t) => t && {
										...t,
										note: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ d("div", {
								className: "space-y-2",
								children: [/* @__PURE__ */ u("div", {
									className: "text-sm font-medium",
									children: "Mốc hành trình"
								}), W.checkpoints.map((e) => /* @__PURE__ */ d("div", {
									className: "grid gap-2 rounded-md border p-2 sm:grid-cols-2",
									children: [
										/* @__PURE__ */ u("div", {
											className: "text-sm font-medium sm:col-span-2",
											children: e.label
										}),
										/* @__PURE__ */ u("input", {
											className: m,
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
										/* @__PURE__ */ u("input", {
											className: m,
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
							/* @__PURE__ */ d(a, { children: [/* @__PURE__ */ u("button", {
								className: f,
								type: "button",
								onClick: () => G(null),
								children: "Đóng"
							}), /* @__PURE__ */ u("button", {
								className: p,
								type: "submit",
								children: "Lưu thay đổi"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: K !== null,
				onOpenChange: (e) => !e && q(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-w-lg",
					children: [/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ d(s, { children: ["Đảo lái ", K?.vehicle.plateNumber ?? ""] }), /* @__PURE__ */ u(i, { children: "Chọn tài xế mới cho chuyến đang chờ đổi lái." })] }), K && /* @__PURE__ */ d("form", {
						onSubmit: me,
						className: "space-y-3",
						children: [/* @__PURE__ */ d("label", {
							className: "flex flex-col gap-1 text-sm",
							children: [/* @__PURE__ */ u("span", { children: "Lái xe mới" }), /* @__PURE__ */ d("select", {
								className: m,
								required: !0,
								value: K.driverId,
								onChange: (e) => q((t) => t && {
									...t,
									driverId: e.target.value
								}),
								children: [/* @__PURE__ */ u("option", {
									value: "",
									children: "Chọn lái xe"
								}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
									value: e.id,
									children: e.name
								}, e.id))]
							})]
						}), /* @__PURE__ */ d(a, { children: [/* @__PURE__ */ u("button", {
							className: f,
							type: "button",
							onClick: () => q(null),
							children: "Hủy"
						}), /* @__PURE__ */ u("button", {
							className: p,
							type: "submit",
							children: "Xác nhận đảo lái"
						})] })]
					})]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: J !== null,
				onOpenChange: (e) => !e && Y(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-w-lg",
					children: [/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ u(s, { children: "Gán xe & lái" }), /* @__PURE__ */ d(i, { children: [
						"Gán phương tiện và lái xe cho đơn ",
						J?.orderCode ?? "",
						"."
					] })] }), J && /* @__PURE__ */ d("form", {
						onSubmit: he,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Xe" }), /* @__PURE__ */ d("select", {
									className: m,
									required: !0,
									value: J.vehicleId,
									onChange: (e) => Y((t) => t && {
										...t,
										vehicleId: e.target.value
									}),
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: "Chọn xe"
									}), g.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Lái xe" }), /* @__PURE__ */ d("select", {
									className: m,
									required: !0,
									value: J.driverId,
									onChange: (e) => Y((t) => t && {
										...t,
										driverId: e.target.value
									}),
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: "Chọn lái xe"
									}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ d(a, { children: [/* @__PURE__ */ u("button", {
								className: f,
								type: "button",
								onClick: () => Y(null),
								children: "Hủy"
							}), /* @__PURE__ */ u("button", {
								className: p,
								type: "submit",
								children: "Gán và gửi"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ u(n, {
				open: X !== null,
				onOpenChange: (e) => !e && Z(null),
				children: /* @__PURE__ */ d(r, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ d(o, { children: [/* @__PURE__ */ u(s, { children: X?.mode === "create" ? "Tạo chuyến BDSC" : X?.mode === "edit" ? "Sửa chuyến BDSC" : "Gán lái chuyến BDSC" }), /* @__PURE__ */ u(i, { children: "Lập kế hoạch đưa xe đi bảo dưỡng, sửa chữa hoặc đăng kiểm." })] }), X && /* @__PURE__ */ d("form", {
						onSubmit: _e,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							X.mode !== "assign_driver" && /* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Xe" }), /* @__PURE__ */ d("select", {
									className: m,
									required: !0,
									value: X.vehicleId,
									onChange: (e) => Z((t) => t && {
										...t,
										vehicleId: e.target.value
									}),
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: "Chọn xe"
									}), g.options.vehicles.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.plateNumber
									}, e.id))]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Loại bảo dưỡng" }), /* @__PURE__ */ d("select", {
									className: m,
									value: X.jobType,
									onChange: (e) => Z((t) => t && {
										...t,
										jobType: e.target.value
									}),
									children: [
										/* @__PURE__ */ u("option", {
											value: "periodic_maintenance",
											children: "Bảo dưỡng định kỳ"
										}),
										/* @__PURE__ */ u("option", {
											value: "repair",
											children: "Sửa chữa"
										}),
										/* @__PURE__ */ u("option", {
											value: "inspection",
											children: "Kiểm tra"
										}),
										/* @__PURE__ */ u("option", {
											value: "registration",
											children: "Đăng kiểm"
										}),
										/* @__PURE__ */ u("option", {
											value: "insurance",
											children: "Bảo hiểm"
										})
									]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Ngày dự kiến" }), /* @__PURE__ */ u("input", {
									className: m,
									type: "date",
									value: X.plannedDate,
									onChange: (e) => Z((t) => t && {
										...t,
										plannedDate: e.target.value
									})
								})]
							}),
							/* @__PURE__ */ d("label", {
								className: "flex flex-col gap-1 text-sm",
								children: [/* @__PURE__ */ u("span", { children: "Lái xe" }), /* @__PURE__ */ d("select", {
									className: m,
									required: X.mode === "assign_driver",
									value: X.driverId,
									onChange: (e) => Z((t) => t && {
										...t,
										driverId: e.target.value
									}),
									children: [/* @__PURE__ */ u("option", {
										value: "",
										children: X.mode === "assign_driver" ? "Chọn lái xe" : "Không chọn"
									}), g.options.drivers.filter((e) => e.isActive).map((e) => /* @__PURE__ */ u("option", {
										value: e.id,
										children: e.name
									}, e.id))]
								})]
							}),
							X.mode !== "assign_driver" && /* @__PURE__ */ d(l, { children: [
								/* @__PURE__ */ d("label", {
									className: "flex flex-col gap-1 text-sm",
									children: [/* @__PURE__ */ u("span", { children: "Điểm đầu" }), /* @__PURE__ */ d("select", {
										className: m,
										value: X.startLocationId,
										onChange: (e) => Z((t) => t && {
											...t,
											startLocationId: e.target.value
										}),
										children: [/* @__PURE__ */ u("option", {
											value: "",
											children: "Không chọn"
										}), g.options.locations.map((e) => /* @__PURE__ */ u("option", {
											value: e.id,
											children: e.name
										}, e.id))]
									})]
								}),
								/* @__PURE__ */ d("label", {
									className: "flex flex-col gap-1 text-sm",
									children: [/* @__PURE__ */ u("span", { children: "Điểm cuối" }), /* @__PURE__ */ d("select", {
										className: m,
										value: X.endLocationId,
										onChange: (e) => Z((t) => t && {
											...t,
											endLocationId: e.target.value
										}),
										children: [/* @__PURE__ */ u("option", {
											value: "",
											children: "Không chọn"
										}), g.options.locations.map((e) => /* @__PURE__ */ u("option", {
											value: e.id,
											children: e.name
										}, e.id))]
									})]
								}),
								/* @__PURE__ */ d("label", {
									className: "flex flex-col gap-1 text-sm sm:col-span-2",
									children: [/* @__PURE__ */ u("span", { children: "Ghi chú" }), /* @__PURE__ */ u("input", {
										className: m,
										value: X.note,
										onChange: (e) => Z((t) => t && {
											...t,
											note: e.target.value
										})
									})]
								})
							] }),
							/* @__PURE__ */ d(a, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ u("button", {
									className: f,
									type: "button",
									onClick: () => Z(null),
									children: "Hủy"
								}), /* @__PURE__ */ u("button", {
									className: p,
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
export { g as default };
