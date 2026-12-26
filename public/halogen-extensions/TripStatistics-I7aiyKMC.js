import { Alert as e, AlertDescription as t, AlertTitle as n, Button as r, Card as i, CardContent as a, CardHeader as o, CardTitle as s, Dialog as c, DialogContent as l, DialogDescription as u, DialogFooter as d, DialogHeader as f, DialogTitle as p, Input as m, Label as h, StatusBadge as g, Tabs as ee, TabsContent as _, TabsList as te, TabsTrigger as v, toast as y } from "@halogenhq/react";
import { router as ne } from "@inertiajs/react";
import { useEffect as re, useRef as ie, useState as b } from "react";
import { Fragment as ae, jsx as x, jsxs as S } from "react/jsx-runtime";
// resources/js/pages/Admin/TripStatistics.tsx
var C = "h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50";
function w() {
	let e = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
	return e?.[1] ? decodeURIComponent(e[1]) : void 0;
}
async function T(e, t) {
	let n = await e.text(), r = `${t} (${e.status})`;
	try {
		let e = JSON.parse(n);
		e.message ? r = e.message : e.error && (r = e.error);
	} catch {
		n.trim() && (r = n);
	}
	return r;
}
async function E(e, t) {
	let n = w(), r = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			"Content-Type": "application/json",
			...n ? { "X-XSRF-TOKEN": n } : {}
		},
		body: JSON.stringify(t)
	});
	if (!r.ok) throw Error(await T(r, "Yêu cầu thất bại"));
	return await r.json();
}
async function oe(e, t, n, r) {
	let i = w(), a = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json",
			"Content-Type": "application/json",
			...i ? { "X-XSRF-TOKEN": i } : {}
		},
		body: JSON.stringify(t)
	});
	if (!a.ok) throw Error(await T(a, r));
	let o = await a.blob(), s = URL.createObjectURL(o), c = document.createElement("a");
	c.href = s, c.download = n, document.body.appendChild(c), c.click(), c.remove(), URL.revokeObjectURL(s);
}
async function se(e, t, n) {
	let r = w(), i = new FormData();
	i.append("file", t);
	let a = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			...r ? { "X-XSRF-TOKEN": r } : {}
		},
		body: i
	});
	if (!a.ok) throw Error(await T(a, n));
	return await a.json();
}
function D(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function ce(e) {
	return e === "settled" ? /* @__PURE__ */ x(g, {
		color: "success",
		children: "Đã chốt"
	}) : e === "voided" ? /* @__PURE__ */ x(g, {
		color: "warning",
		children: "Đã hủy chốt"
	}) : /* @__PURE__ */ x(g, {
		color: "gray",
		children: "Chưa chốt"
	});
}
function le(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function ue({ props: w }) {
	let [T, ue] = b(w.filters.preset), [de, fe] = b(w.filters.date_from ?? ""), [pe, me] = b(w.filters.date_to ?? ""), [O, he] = b(w.filters.customer_id ? String(w.filters.customer_id) : ""), [ge, _e] = b(w.filters.area_id ? String(w.filters.area_id) : ""), [ve, ye] = b(w.filters.order_type ?? ""), [be, xe] = b(w.filters.settlement_status), [Se, Ce] = b(w.filters.search), [k, we] = b([]), [Te, Ee] = b(w.filters.customer_id ? String(w.filters.customer_id) : w.options.customers[0] ? String(w.options.customers[0].id) : ""), [De, Oe] = b(w.options.templates[0]?.key ?? "ASGL"), [ke, A] = b(null), [j, M] = b(!1), [Ae, je] = b(!1), [N, Me] = b(null), [Ne, Pe] = b("waits"), [Fe, Ie] = b(w.options.fee_types[0] ? String(w.options.fee_types[0].id) : ""), [P, Le] = b(""), [F, Re] = b("1"), [I, ze] = b(""), [Be, Ve] = b(""), [He, Ue] = b(""), [We, L] = b([]), [Ge, Ke] = b(""), [qe, Je] = b(""), [Ye, Xe] = b(""), [Ze, Qe] = b(""), [$e, et] = b(""), [tt, R] = b(null), [nt, rt] = b(""), [it, at] = b(""), [ot, st] = b(""), [ct, z] = b(null), [lt, ut] = b(""), [dt, B] = b(!1), [ft, pt] = b(null), [V, mt] = b(null), [ht, gt] = b(""), [_t, H] = b(!1), [vt, yt] = b([]), [bt, U] = b(!1), [W, G] = b({
		name: "",
		code: "",
		phone: "",
		email: "",
		address: "",
		contact_person: "",
		tax_code: "",
		fuel_adjustment_percent: "",
		cancel_trip_percent: ""
	}), [xt, K] = b(!1), [q, J] = b({
		cargo_name: "",
		cargo_type: "GCR",
		total_packages: "",
		total_weight: "",
		chargeable_weight: "",
		planned_loading_at: "",
		notes: ""
	}), [Y, X] = b(null), St = ie(null), Ct = ie(null);
	re(() => {
		ue(w.filters.preset), fe(w.filters.date_from ?? ""), me(w.filters.date_to ?? ""), he(w.filters.customer_id ? String(w.filters.customer_id) : ""), _e(w.filters.area_id ? String(w.filters.area_id) : ""), ye(w.filters.order_type ?? ""), xe(w.filters.settlement_status), Ce(w.filters.search);
	}, [w.filters]);
	function Z(e) {
		Me(e), L(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), Ke(e.charge?.base_price ?? ""), Je(e.charge?.fuel_adjustment_percent ?? "0"), Xe(e.charge?.adjusted_price ?? ""), Qe(e.charge?.vat_percent ?? "0"), et(e.charge?.note ?? ""), Le(""), Ve(""), ze(""), Ue("");
	}
	function Q() {
		ne.reload({ only: ["props"] });
	}
	function wt(e) {
		e.preventDefault();
		let t = {
			preset: T,
			settlement_status: be
		};
		T === "custom" && (de && (t.date_from = de), pe && (t.date_to = pe)), O && (t.customer_id = O), ge && (t.area_id = ge), ve && (t.order_type = ve), Se.trim() && (t.search = Se.trim()), ne.get("/admin/trip-statistics", t, {
			preserveState: !0,
			replace: !0
		});
	}
	function Tt(e) {
		we(e ? w.rows.map((e) => e.trip_id) : []);
	}
	function Et(e, t) {
		we((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function Dt(e) {
		M(!0), A(null);
		try {
			let t = await E(w.urls.trip_detail, { trip_id: e });
			Z(t), Pe(t.waits.length > 0 ? "waits" : "fees"), je(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			A(t), y({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function Ot(e) {
		M(!0), A(null);
		try {
			let t = await E(w.urls.trip_detail, { trip_id: e });
			if (Z(t), !t.freight_context) {
				A("Chuyến thiếu thông tin tuyến để thêm bảng giá.");
				return;
			}
			pt(e), mt(t.freight_context), gt(""), B(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được thông tin bảng giá.";
			A(t), y({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function kt(e) {
		if (e.preventDefault(), ft && V) {
			if (!V.origin_zone_id || !V.destination_zone_id) A("Chuyến chưa đủ vùng đi/vùng đến để thêm bảng giá.");
			else {
				M(!0), A(null);
				try {
					Z(await E(w.urls.add_freight_rate, {
						trip_id: ft,
						customer_id: V.customer_id,
						origin_zone_id: V.origin_zone_id,
						destination_zone_id: V.destination_zone_id,
						vehicle_type: V.vehicle_type,
						unit_price: ht.trim(),
						effective_from: V.effective_from ?? ""
					})), B(!1), Q(), y({
						title: "Đã lưu bảng giá và tính lại cước.",
						status: "success"
					});
				} catch (e) {
					let t = e instanceof Error ? e.message : "Không thể thêm bảng giá cước.";
					A(t), y({
						title: t,
						status: "danger"
					});
				} finally {
					M(!1);
				}
			}
		}
	}
	function At() {
		N && (yt(N.checkpoints.map((e) => ({
			checkpoint_id: e.id,
			label: `${e.checkpoint_type}${e.stop_label ? ` · ${e.stop_label}` : ""}`,
			adjusted_at: e.adjusted_at ?? "",
			km_reading: e.km_reading ?? ""
		}))), H(!0));
	}
	async function jt(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				let e = vt.filter((e) => e.adjusted_at.trim() || e.km_reading.trim()).map((e) => ({
					checkpoint_id: e.checkpoint_id,
					adjusted_at: e.adjusted_at.trim() || null,
					km_reading: e.km_reading.trim() || null
				}));
				Z(await E(w.urls.save_timestamps, {
					trip_id: N.row.trip_id,
					checkpoints: e
				})), H(!1), Q(), y({
					title: "Đã lưu giờ mốc hành trình.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu giờ mốc.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function Mt() {
		N?.customer && (G({
			name: N.customer.name,
			code: N.customer.code,
			phone: N.customer.phone ?? "",
			email: N.customer.email ?? "",
			address: N.customer.address ?? "",
			contact_person: N.customer.contact_person ?? "",
			tax_code: N.customer.tax_code ?? "",
			fuel_adjustment_percent: N.customer.fuel_adjustment_percent,
			cancel_trip_percent: N.customer.cancel_trip_percent
		}), U(!0));
	}
	async function Nt(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.edit_customer, {
					trip_id: N.row.trip_id,
					customer_id: N.customer?.id ?? null,
					code: W.code.trim(),
					name: W.name.trim(),
					phone: W.phone.trim() || null,
					email: W.email.trim() || null,
					address: W.address.trim() || null,
					contact_person: W.contact_person.trim() || null,
					tax_code: W.tax_code.trim() || null,
					fuel_adjustment_percent: W.fuel_adjustment_percent.trim() || null,
					cancel_trip_percent: W.cancel_trip_percent.trim() || null
				})), U(!1), Q(), y({
					title: "Đã lưu thông tin khách hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa khách hàng.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function Pt() {
		N?.order && (J({
			cargo_name: N.order.cargo_name ?? "",
			cargo_type: N.order.cargo_type === "DGR" ? "DGR" : "GCR",
			total_packages: N.order.total_packages == null ? "" : String(N.order.total_packages),
			total_weight: N.order.total_weight ?? "",
			chargeable_weight: N.order.chargeable_weight ?? "",
			planned_loading_at: N.order.planned_loading_at ?? "",
			notes: N.order.notes ?? ""
		}), K(!0));
	}
	async function Ft(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.edit_order, {
					trip_id: N.row.trip_id,
					order_id: N.order?.id ?? null,
					cargo_name: q.cargo_name.trim() || null,
					cargo_type: q.cargo_type,
					total_packages: q.total_packages.trim() ? Number(q.total_packages) : null,
					total_weight: q.total_weight.trim() || null,
					chargeable_weight: q.chargeable_weight.trim() || null,
					planned_loading_at: q.planned_loading_at.trim() || null,
					notes: q.notes.trim() || null
				})), K(!1), Q(), y({
					title: "Đã lưu thông tin đơn hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa đơn hàng.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function It(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			M(!0), A(null);
			try {
				let e = await se(w.urls.import_packages, t, "Nhập cân kiện đơn hàng thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					A(t);
				}
				y({
					title: `Đã cập nhật cân kiện cho ${e.succeeded} đơn.`,
					status: e.errors.length > 0 ? "warning" : "success"
				}), Q();
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập cân kiện đơn hàng.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Lt(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			M(!0), A(null);
			try {
				let e = await se(w.urls.preview_completed_trips, t, "Xem trước chuyến hoàn thành thất bại");
				X({
					file: t,
					preview: e
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xem trước chuyến hoàn thành.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Rt() {
		if (Y) {
			M(!0), A(null);
			try {
				let e = await se(w.urls.import_trips, Y.file, "Nhập chuyến hoàn thành thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					A(t);
				}
				X(null), Q(), y({
					title: `Đã nhập ${e.succeeded} chuyến hoàn thành.`,
					status: e.errors.length > 0 ? "warning" : "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập chuyến hoàn thành.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function zt(e, t) {
		if (t) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Q(), y({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Bt(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.save_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: null,
					fee_type_id: Number(Fe),
					stop_id: P ? Number(P) : null,
					quantity: F.trim() ? F.trim() : null,
					unit_price: I.trim() ? I.trim() : null,
					amount: Be.trim() || "0",
					note: He.trim() || null
				})), Q(), y({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Vt(e) {
		if (N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.delete_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: e
				})), Q(), y({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Ht(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.save_notes, {
					trip_id: N.row.trip_id,
					notes: We.map((e) => ({
						number: e.number.trim() || null,
						actual_kg: e.actual_kg.trim() || null,
						chargeable_kg: e.chargeable_kg.trim() || null
					}))
				})), Q(), y({
					title: "Đã lưu phiếu giao hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phiếu giao hàng.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Ut(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				Z(await E(w.urls.override_amounts, {
					trip_id: N.row.trip_id,
					base_price: Ge.trim() || null,
					fuel_adjustment_percent: qe.trim() || null,
					adjusted_price: Ye.trim() || null,
					vat_percent: Ze.trim() || null,
					note: $e.trim() || null
				})), Q(), y({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Wt(e) {
		M(!0), A(null);
		try {
			Z(await E(w.urls.recalculate, { trip_id: e })), Q(), y({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			A(t), y({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function Gt(e) {
		if (e.length !== 0) {
			M(!0), A(null);
			try {
				let t = await E(w.urls.settle_batch, { trip_ids: e });
				if (Q(), N && e.includes(N.row.trip_id) && Z(await E(w.urls.trip_detail, { trip_id: N.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					A(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), y({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else y({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function Kt(e) {
		e.active_settlement_id && (R(e.active_settlement_id), rt(e.invoice_symbol ?? ""), at(e.invoice_number ?? ""), st(e.invoice_date ?? w.filters.date_to ?? "2026-12-25"));
	}
	async function qt(e) {
		if (e.preventDefault(), tt) {
			M(!0), A(null);
			try {
				await E(w.urls.attach_invoice, {
					settlement_id: tt,
					invoice_symbol: nt.trim() || null,
					invoice_number: it.trim(),
					invoice_date: ot
				}), R(null), Q(), y({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function Jt(e) {
		e.active_settlement_id && (z(e.active_settlement_id), ut(""));
	}
	async function Yt(e) {
		if (e.preventDefault(), ct) {
			M(!0), A(null);
			try {
				await E(w.urls.void_settlement, {
					settlement_id: ct,
					reason: lt
				}), z(null), Q(), y({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Xt() {
		let e = Te ? Number(Te) : w.rows.find((e) => k.includes(e.trip_id))?.customer_id;
		if (!e) A("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (k.length === 0) A("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			M(!0), A(null);
			try {
				await oe(w.urls.export_statement, {
					customer_id: e,
					template: De,
					trip_ids: k
				}, `bang-ke-${De.toLowerCase()}.xlsx`, "Xuất bảng kê thất bại"), y({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Zt() {
		if (k.length === 0) A("Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.");
		else {
			M(!0), A(null);
			try {
				await oe(w.urls.export_trips, { trip_ids: k }, "tong-hop-chuyen.xlsx", "Xuất tổng hợp chuyến thất bại"), y({
					title: "Đã tải xuống file tổng hợp chuyến .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất tổng hợp chuyến.";
				A(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	let $ = !N || N.row.is_settled || !w.permissions.can_edit, Qt = w.rows.length > 0 && k.length === w.rows.length;
	return /* @__PURE__ */ S("div", {
		className: "space-y-6",
		children: [
			ke && /* @__PURE__ */ S(e, {
				variant: "destructive",
				children: [/* @__PURE__ */ x(n, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ x(t, { children: ke })]
			}),
			/* @__PURE__ */ S("div", {
				className: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
				children: [
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng số chuyến"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: w.summary.total_trips
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Chưa chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: w.summary.unsettled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Đã chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: w.summary.settled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng tiền"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: D(w.summary.total_amount)
					}) })] })
				]
			}),
			/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, { children: /* @__PURE__ */ x(s, {
				className: "text-base",
				children: "Bộ lọc & Thao tác kế toán"
			}) }), /* @__PURE__ */ S(a, {
				className: "space-y-4",
				children: [/* @__PURE__ */ S("form", {
					onSubmit: wt,
					className: "grid gap-3 md:grid-cols-4 lg:grid-cols-7",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-preset",
							children: "Khoảng thời gian"
						}), /* @__PURE__ */ S("select", {
							id: "filter-preset",
							className: C,
							value: T,
							onChange: (e) => ue(e.target.value),
							children: [
								/* @__PURE__ */ x("option", {
									value: "this_month",
									children: "Tháng này"
								}),
								/* @__PURE__ */ x("option", {
									value: "today",
									children: "Hôm nay"
								}),
								/* @__PURE__ */ x("option", {
									value: "last_month",
									children: "Tháng trước"
								}),
								/* @__PURE__ */ x("option", {
									value: "all",
									children: "Tất cả"
								}),
								/* @__PURE__ */ x("option", {
									value: "custom",
									children: "Tùy chọn"
								})
							]
						})] }),
						T === "custom" && /* @__PURE__ */ S(ae, { children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-date-from",
							children: "Từ ngày"
						}), /* @__PURE__ */ x(m, {
							id: "filter-date-from",
							type: "date",
							value: de,
							onChange: (e) => fe(e.target.value)
						})] }), /* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-date-to",
							children: "Đến ngày"
						}), /* @__PURE__ */ x(m, {
							id: "filter-date-to",
							type: "date",
							value: pe,
							onChange: (e) => me(e.target.value)
						})] })] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-customer",
							children: "Khách hàng"
						}), /* @__PURE__ */ S("select", {
							id: "filter-customer",
							className: C,
							value: O,
							onChange: (e) => he(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khách hàng"
							}), w.options.customers.map((e) => /* @__PURE__ */ S("option", {
								value: String(e.id),
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-area",
							children: "Khu vực"
						}), /* @__PURE__ */ S("select", {
							id: "filter-area",
							className: C,
							value: ge,
							onChange: (e) => _e(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khu vực"
							}), w.options.areas.map((e) => /* @__PURE__ */ x("option", {
								value: String(e.id),
								children: e.name
							}, e.id))]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-order-type",
							children: "Loại đơn"
						}), /* @__PURE__ */ S("select", {
							id: "filter-order-type",
							className: C,
							value: ve,
							onChange: (e) => ye(e.target.value),
							children: [
								/* @__PURE__ */ x("option", {
									value: "",
									children: "Tất cả loại đơn"
								}),
								/* @__PURE__ */ x("option", {
									value: "HHHK",
									children: "HHHK"
								}),
								/* @__PURE__ */ x("option", {
									value: "external",
									children: "Hàng ngoài"
								})
							]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-settlement-status",
							children: "Trạng thái chốt"
						}), /* @__PURE__ */ S("select", {
							id: "filter-settlement-status",
							className: C,
							value: be,
							onChange: (e) => xe(e.target.value),
							children: [
								/* @__PURE__ */ x("option", {
									value: "all",
									children: "Tất cả"
								}),
								/* @__PURE__ */ x("option", {
									value: "unsettled",
									children: "Chưa chốt"
								}),
								/* @__PURE__ */ x("option", {
									value: "settled",
									children: "Đã chốt"
								}),
								/* @__PURE__ */ x("option", {
									value: "voided",
									children: "Đã hủy chốt"
								})
							]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-search",
							children: "Tìm kiếm"
						}), /* @__PURE__ */ x(m, {
							id: "filter-search",
							placeholder: "Mã đơn, biển số, khách hàng...",
							value: Se,
							onChange: (e) => Ce(e.target.value)
						})] }),
						/* @__PURE__ */ x("div", {
							className: "flex items-end",
							children: /* @__PURE__ */ x(r, {
								type: "submit",
								disabled: j,
								children: "Lọc"
							})
						})
					]
				}), /* @__PURE__ */ S("div", {
					className: "flex flex-wrap items-end gap-3 border-t pt-4",
					children: [
						w.permissions.can_settle && /* @__PURE__ */ S(r, {
							type: "button",
							disabled: j || k.length === 0,
							onClick: () => void Gt(k),
							children: [
								"Chốt cước đã chọn (",
								k.length,
								")"
							]
						}),
						/* @__PURE__ */ S("div", {
							className: "w-56",
							children: [/* @__PURE__ */ x(h, {
								htmlFor: "export-customer",
								children: "Khách hàng xuất bảng kê"
							}), /* @__PURE__ */ S("select", {
								id: "export-customer",
								className: C,
								value: Te,
								onChange: (e) => Ee(e.target.value),
								children: [/* @__PURE__ */ x("option", {
									value: "",
									children: "Chọn khách hàng"
								}), w.options.customers.map((e) => /* @__PURE__ */ S("option", {
									value: String(e.id),
									children: [
										e.code,
										" - ",
										e.name
									]
								}, e.id))]
							})]
						}),
						/* @__PURE__ */ S("div", {
							className: "w-48",
							children: [/* @__PURE__ */ x(h, {
								htmlFor: "export-template",
								children: "Mẫu bảng kê"
							}), /* @__PURE__ */ x("select", {
								id: "export-template",
								className: C,
								value: De,
								onChange: (e) => Oe(e.target.value),
								children: w.options.templates.map((e) => /* @__PURE__ */ x("option", {
									value: e.key,
									children: e.label
								}, e.key))
							})]
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: j || k.length === 0,
							onClick: () => void Xt(),
							children: "Xuất bảng kê (.xlsx)"
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: j || k.length === 0,
							onClick: () => void Zt(),
							children: "Xuất tổng hợp chuyến (.xlsx)"
						}),
						w.permissions.can_edit && /* @__PURE__ */ S(ae, { children: [
							/* @__PURE__ */ x("input", {
								ref: St,
								type: "file",
								accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
								className: "hidden",
								"aria-label": "Tệp Excel cân kiện",
								onChange: (e) => void It(e)
							}),
							/* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								disabled: j,
								onClick: () => St.current?.click(),
								children: "Import cân kiện"
							}),
							/* @__PURE__ */ x("input", {
								ref: Ct,
								type: "file",
								accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
								className: "hidden",
								"aria-label": "Tệp Excel chuyến hoàn thành",
								onChange: (e) => void Lt(e)
							}),
							/* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								disabled: j,
								onClick: () => Ct.current?.click(),
								children: "Nhập chuyến hoàn thành"
							})
						] })
					]
				})]
			})] }),
			/* @__PURE__ */ x(i, { children: /* @__PURE__ */ x(a, {
				className: "p-0",
				children: /* @__PURE__ */ x("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ S("table", {
						className: "w-full border-collapse text-sm",
						children: [/* @__PURE__ */ x("thead", { children: /* @__PURE__ */ S("tr", {
							className: "border-b bg-muted/40 text-left",
							children: [
								/* @__PURE__ */ x("th", {
									className: "sticky left-0 z-20 bg-muted/40 px-3 py-2.5",
									children: /* @__PURE__ */ x("input", {
										type: "checkbox",
										"aria-label": "Chọn tất cả chuyến",
										checked: Qt,
										onChange: (e) => Tt(e.target.checked)
									})
								}),
								/* @__PURE__ */ x("th", {
									className: "sticky left-9 z-20 bg-muted/40 px-3 py-2.5 font-medium",
									children: "Mã đơn / Chuyến"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Ngày chạy"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Biển số"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Khách hàng"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Khu vực"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Cước gốc"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Sau NL"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Phí chờ"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Phí khác"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "VAT"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Tổng cộng"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Trạng thái chốt"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Hóa đơn"
								}),
								/* @__PURE__ */ x("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Thao tác"
								})
							]
						}) }), /* @__PURE__ */ x("tbody", { children: w.rows.length === 0 ? /* @__PURE__ */ x("tr", { children: /* @__PURE__ */ x("td", {
							colSpan: 15,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : w.rows.map((e) => /* @__PURE__ */ S("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ x("td", {
									className: "sticky left-0 z-10 bg-card px-3 py-2",
									children: /* @__PURE__ */ x("input", {
										type: "checkbox",
										"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
										checked: k.includes(e.trip_id),
										onChange: (t) => Et(e.trip_id, t.target.checked)
									})
								}),
								/* @__PURE__ */ S("td", {
									className: "sticky left-9 z-10 bg-card px-3 py-2 font-medium",
									children: [/* @__PURE__ */ x("div", { children: e.order_code ?? e.trip_code }), /* @__PURE__ */ x("div", {
										className: "text-xs text-muted-foreground",
										children: e.trip_code
									})]
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: e.run_date ?? "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: e.plate_number ?? "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2",
									children: e.customer_name
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2",
									children: e.area_name ?? "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: e.base_price ? D(e.base_price) : "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: e.adjusted_price ? D(e.adjusted_price) : "-"
								}),
								/* @__PURE__ */ S("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: [/* @__PURE__ */ x("div", { children: D(e.waiting_fee) }), e.missing_waiting_mode_count > 0 && !e.is_settled && /* @__PURE__ */ x("span", {
										className: "text-xs text-amber-600",
										children: "Thiếu kiểu chờ"
									})]
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: D(e.other_fees_total)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: D(e.vat_amount)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right font-semibold whitespace-nowrap",
									children: D(e.total)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: ce(e.settlement_status)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-xs whitespace-nowrap",
									children: e.invoice_number ? `${e.invoice_symbol ? `${e.invoice_symbol}/` : ""}${e.invoice_number}` : "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: /* @__PURE__ */ S("div", {
										className: "flex justify-end gap-1.5",
										children: [
											/* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => void Dt(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && w.permissions.can_edit && e.missing_freight_rate && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												disabled: j,
												onClick: () => void Ot(e.trip_id),
												children: "Thêm bảng giá"
											}),
											!e.is_settled && w.permissions.can_settle && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												disabled: j,
												onClick: () => void Gt([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && w.permissions.can_attach_invoice && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => Kt(e),
												children: "Hóa đơn"
											}),
											e.is_settled && w.permissions.can_void && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "destructive",
												onClick: () => Jt(e),
												children: "Hủy chốt"
											})
										]
									})
								})
							]
						}, e.trip_id)) })]
					})
				})
			}) }),
			/* @__PURE__ */ x(c, {
				open: Ae,
				onOpenChange: je,
				children: /* @__PURE__ */ x(l, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: N && /* @__PURE__ */ S(ae, { children: [
						/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ S(p, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ S("span", { children: ["Chi tiết cước chuyến ", N.row.order_code ?? N.row.trip_code] }), ce(N.row.settlement_status)]
						}), /* @__PURE__ */ S(u, { children: [
							N.row.customer_name,
							" • Biển số ",
							N.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							D(N.row.total)
						] })] }),
						/* @__PURE__ */ S("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ S("div", { children: [
								/* @__PURE__ */ S("span", { children: ["Cước điều chỉnh: ", D(N.charge?.adjusted_price)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí chờ: ", D(N.charge?.waiting_fee)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí khác: ", D(N.charge?.other_fees_total)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", D(N.charge?.total)]
								})
							] }), /* @__PURE__ */ S("div", {
								className: "flex flex-wrap items-center justify-end gap-2",
								children: [
									/* @__PURE__ */ x(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: At,
										children: "Sửa giờ mốc"
									}),
									/* @__PURE__ */ x(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $ || !N.customer,
										onClick: Mt,
										children: "Sửa khách hàng"
									}),
									/* @__PURE__ */ x(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $ || !N.order,
										onClick: Pt,
										children: "Sửa đơn hàng"
									}),
									N.row.missing_freight_rate && /* @__PURE__ */ x(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: () => void Ot(N.row.trip_id),
										children: "Thêm bảng giá"
									}),
									/* @__PURE__ */ x(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: () => void Wt(N.row.trip_id),
										children: "Tính lại cước"
									})
								]
							})]
						}),
						/* @__PURE__ */ S(ee, {
							value: Ne,
							onValueChange: (e) => e && Pe(e),
							children: [
								/* @__PURE__ */ S(te, { children: [
									/* @__PURE__ */ S(v, {
										value: "waits",
										children: [
											"Giờ chờ (",
											N.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ S(v, {
										value: "fees",
										children: [
											"Phí khác (",
											N.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ S(v, {
										value: "notes",
										children: [
											"Phiếu giao (",
											N.notes.length,
											")"
										]
									}),
									/* @__PURE__ */ x(v, {
										value: "override",
										children: "Sửa tay giá"
									}),
									/* @__PURE__ */ S(v, {
										value: "settlements",
										children: [
											"Lịch sử chốt (",
											N.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ x(_, {
									value: "waits",
									className: "space-y-3 pt-3",
									children: N.waits.length === 0 ? /* @__PURE__ */ x("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có dữ liệu giờ chờ."
									}) : N.waits.map((e) => /* @__PURE__ */ S("div", {
										className: "flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-sm",
										children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x("div", {
											className: "font-medium",
											children: e.stop_label
										}), /* @__PURE__ */ S("div", {
											className: "text-xs text-muted-foreground",
											children: [
												"Tại điểm: ",
												e.service_minutes,
												"p • Xếp hàng:",
												" ",
												e.queue_minutes,
												"p • Miễn: ",
												e.free_minutes,
												"p • Tính phí:",
												" ",
												e.billable_minutes,
												"p • Đơn giá:",
												" ",
												e.unit_price ? D(e.unit_price) : "-"
											]
										})] }), /* @__PURE__ */ S("div", {
											className: "w-48",
											children: [/* @__PURE__ */ S(h, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ S("select", {
												id: `wait-mode-${e.id}`,
												className: C,
												disabled: j || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void zt(e.id, t.target.value),
												children: [
													/* @__PURE__ */ x("option", {
														value: "",
														children: "-- Chọn kiểu chờ --"
													}),
													/* @__PURE__ */ x("option", {
														value: "normal",
														children: "Thông thường"
													}),
													/* @__PURE__ */ x("option", {
														value: "engine_on",
														children: "Nổ máy"
													}),
													/* @__PURE__ */ x("option", {
														value: "engine_off",
														children: "Không nổ máy"
													})
												]
											})]
										})]
									}, e.id))
								}),
								/* @__PURE__ */ S(_, {
									value: "fees",
									className: "space-y-4 pt-3",
									children: [/* @__PURE__ */ x("div", {
										className: "space-y-2",
										children: N.fees.map((e) => /* @__PURE__ */ S("div", {
											className: "flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm",
											children: [/* @__PURE__ */ S("div", { children: [
												/* @__PURE__ */ x("span", {
													className: "font-medium",
													children: e.fee_type_name
												}),
												" ",
												/* @__PURE__ */ x(g, {
													color: e.is_auto ? "info" : "gray",
													children: e.is_auto ? "Tự động" : "Nhập tay"
												}),
												e.stop_label && /* @__PURE__ */ S("span", {
													className: "ml-2 text-xs text-muted-foreground",
													children: [
														"(",
														e.stop_label,
														")"
													]
												}),
												e.note && /* @__PURE__ */ x("div", {
													className: "text-xs text-muted-foreground",
													children: e.note
												})
											] }), /* @__PURE__ */ S("div", {
												className: "flex items-center gap-2",
												children: [/* @__PURE__ */ x("span", {
													className: "font-medium",
													children: D(e.amount)
												}), !e.is_auto && /* @__PURE__ */ x(r, {
													type: "button",
													size: "sm",
													variant: "destructive",
													disabled: j || $,
													onClick: () => void Vt(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ S("form", {
										onSubmit: Bt,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ x("select", {
												id: "manual-fee-type",
												className: C,
												disabled: j || $,
												value: Fe,
												onChange: (e) => Ie(e.target.value),
												children: w.options.fee_types.map((e) => /* @__PURE__ */ x("option", {
													value: String(e.id),
													children: e.name
												}, e.id))
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-stop",
												children: "Điểm dừng"
											}), /* @__PURE__ */ S("select", {
												id: "manual-fee-stop",
												className: C,
												disabled: j || $,
												value: P,
												onChange: (e) => Le(e.target.value),
												children: [/* @__PURE__ */ x("option", {
													value: "",
													children: "Toàn chuyến"
												}), N.stops.map((e) => /* @__PURE__ */ x("option", {
													value: String(e.id),
													children: e.label
												}, e.id))]
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-qty",
												children: "Số lượng"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-qty",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: F,
												onChange: (e) => Re(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: j || $,
												value: I,
												onChange: (e) => ze(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: j || $,
												value: Be,
												onChange: (e) => Ve(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-note",
												disabled: j || $,
												value: He,
												onChange: (e) => Ue(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ x(r, {
													type: "submit",
													disabled: j || $ || !Fe,
													children: "Thêm phí tay"
												})
											})
										]
									})]
								}),
								/* @__PURE__ */ x(_, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: Ht,
										className: "space-y-3",
										children: [We.map((e, t) => /* @__PURE__ */ S("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ S(h, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ x(m, {
													id: `note-num-${t}`,
													disabled: j || $,
													value: e.number,
													onChange: (e) => L((n) => n.map((n, r) => r === t ? {
														...n,
														number: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
													htmlFor: `note-actual-${t}`,
													children: "Kg thực tế"
												}), /* @__PURE__ */ x(m, {
													id: `note-actual-${t}`,
													type: "number",
													step: "0.01",
													disabled: j || $,
													value: e.actual_kg,
													onChange: (e) => L((n) => n.map((n, r) => r === t ? {
														...n,
														actual_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
													htmlFor: `note-charge-${t}`,
													children: "Kg tính cước"
												}), /* @__PURE__ */ x(m, {
													id: `note-charge-${t}`,
													type: "number",
													step: "0.01",
													disabled: j || $,
													value: e.chargeable_kg,
													onChange: (e) => L((n) => n.map((n, r) => r === t ? {
														...n,
														chargeable_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ x("div", {
													className: "flex items-end",
													children: /* @__PURE__ */ x(r, {
														type: "button",
														variant: "destructive",
														size: "sm",
														disabled: j || $,
														onClick: () => L((e) => e.filter((e, n) => n !== t)),
														children: "Bỏ dòng"
													})
												})
											]
										}, t)), /* @__PURE__ */ S("div", {
											className: "flex gap-2",
											children: [/* @__PURE__ */ x(r, {
												type: "button",
												variant: "outline",
												disabled: j || $,
												onClick: () => L((e) => [...e, {
													number: "",
													actual_kg: "",
													chargeable_kg: ""
												}]),
												children: "Thêm dòng phiếu"
											}), /* @__PURE__ */ x(r, {
												type: "submit",
												disabled: j || $,
												children: "Lưu phiếu giao"
											})]
										})]
									})
								}),
								/* @__PURE__ */ x(_, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: Ut,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ x(m, {
												id: "override-base",
												type: "number",
												disabled: j || $,
												value: Ge,
												onChange: (e) => Ke(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ x(m, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: qe,
												onChange: (e) => Je(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ x(m, {
												id: "override-adjusted",
												type: "number",
												disabled: j || $,
												value: Ye,
												onChange: (e) => Xe(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ x(m, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: Ze,
												onChange: (e) => Qe(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ x(h, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ x(m, {
													id: "override-note",
													disabled: j || $,
													value: $e,
													onChange: (e) => et(e.target.value)
												})]
											}),
											/* @__PURE__ */ x("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ x(r, {
													type: "submit",
													disabled: j || $,
													children: "Lưu điều chỉnh tay"
												})
											})
										]
									})
								}),
								/* @__PURE__ */ x(_, {
									value: "settlements",
									className: "space-y-3 pt-3",
									children: N.settlements.length === 0 ? /* @__PURE__ */ x("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có bản chốt nào."
									}) : N.settlements.map((e) => /* @__PURE__ */ S("div", {
										className: "space-y-2 rounded-md border p-3 text-sm",
										children: [
											/* @__PURE__ */ S("div", {
												className: "flex flex-wrap items-center justify-between gap-2",
												children: [/* @__PURE__ */ S("div", {
													className: "font-medium",
													children: [
														"Bản chốt #",
														e.id,
														" • ",
														D(e.total)
													]
												}), /* @__PURE__ */ x(g, {
													color: e.voided_at ? "warning" : "success",
													children: e.voided_at ? "Đã hủy" : "Hiệu lực"
												})]
											}),
											/* @__PURE__ */ S("div", {
												className: "text-xs text-muted-foreground",
												children: [
													"Chốt lúc: ",
													e.settled_at,
													e.settled_by_name ? ` bởi ${e.settled_by_name}` : "",
													e.invoice_number ? ` • Hóa đơn: ${e.invoice_symbol ?? ""}/${e.invoice_number} (${e.invoice_date ?? ""})` : "",
													e.void_reason ? ` • Lý do hủy: ${e.void_reason}` : ""
												]
											}),
											/* @__PURE__ */ x("ul", {
												className: "list-disc pl-5 text-xs",
												children: e.items.map((e) => /* @__PURE__ */ S("li", { children: [
													e.description,
													e.waiting_mode ? ` (${le(e.waiting_mode)})` : "",
													": ",
													D(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ S(d, { children: [!N.row.is_settled && w.permissions.can_settle && /* @__PURE__ */ x(r, {
							type: "button",
							disabled: j,
							onClick: () => void Gt([N.row.trip_id]),
							children: "Chốt cước chuyến này"
						}), /* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							onClick: () => je(!1),
							children: "Đóng"
						})] })
					] })
				})
			}),
			/* @__PURE__ */ x(c, {
				open: tt !== null,
				onOpenChange: (e) => !e && R(null),
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ x(u, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ S("form", {
					onSubmit: qt,
					className: "space-y-3",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-symbol",
							children: "Ký hiệu hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-symbol",
							value: nt,
							onChange: (e) => rt(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-number",
							children: "Số hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-number",
							required: !0,
							value: it,
							onChange: (e) => at(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-date",
							children: "Ngày hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-date",
							type: "date",
							required: !0,
							value: ot,
							onChange: (e) => st(e.target.value)
						})] }),
						/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							onClick: () => R(null),
							children: "Hủy"
						}), /* @__PURE__ */ x(r, {
							type: "submit",
							disabled: j,
							children: "Lưu hóa đơn"
						})] })
					]
				})] })
			}),
			/* @__PURE__ */ x(c, {
				open: ct !== null,
				onOpenChange: (e) => !e && z(null),
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ x(u, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ S("form", {
					onSubmit: Yt,
					className: "space-y-3",
					children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
						htmlFor: "void-reason",
						children: "Lý do hủy bản chốt"
					}), /* @__PURE__ */ x(m, {
						id: "void-reason",
						required: !0,
						value: lt,
						onChange: (e) => ut(e.target.value)
					})] }), /* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
						type: "button",
						variant: "outline",
						onClick: () => z(null),
						children: "Đóng"
					}), /* @__PURE__ */ x(r, {
						type: "submit",
						variant: "destructive",
						disabled: j,
						children: "Xác nhận hủy chốt"
					})] })]
				})] })
			}),
			/* @__PURE__ */ x(c, {
				open: dt,
				onOpenChange: B,
				children: /* @__PURE__ */ S(l, {
					className: "max-w-xl",
					children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Thêm nhanh bảng giá cước" }), /* @__PURE__ */ x(u, { children: "Lưu bảng giá cho tuyến của chuyến và tính lại cước tạm tính ngay." })] }), /* @__PURE__ */ S("form", {
						onSubmit: kt,
						className: "space-y-3",
						children: [
							V && /* @__PURE__ */ S("div", {
								className: "grid gap-1 rounded-md border bg-muted/30 p-3 text-sm",
								children: [
									/* @__PURE__ */ S("div", { children: ["Khách hàng #", V.customer_id] }),
									/* @__PURE__ */ S("div", { children: [
										"Tuyến: vùng ",
										V.origin_zone_id ?? "—",
										" → vùng",
										" ",
										V.destination_zone_id ?? "—"
									] }),
									/* @__PURE__ */ S("div", { children: [
										"Loại xe: ",
										V.vehicle_type,
										" • Tải trọng: ",
										V.tonnage ?? "—",
										" ",
										"tấn • Loại hàng: ",
										V.cargo_type
									] })
								]
							}),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "add-rate-price",
								children: "Đơn giá"
							}), /* @__PURE__ */ x(m, {
								id: "add-rate-price",
								type: "number",
								min: 0,
								required: !0,
								value: ht,
								onChange: (e) => gt(e.target.value)
							})] }),
							/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								onClick: () => B(!1),
								children: "Đóng"
							}), /* @__PURE__ */ x(r, {
								type: "submit",
								disabled: j || !ht.trim(),
								children: "Lưu đơn giá"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ x(c, {
				open: _t,
				onOpenChange: H,
				children: /* @__PURE__ */ S(l, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Chỉnh giờ mốc hành trình" }), /* @__PURE__ */ x(u, { children: "Nhập giờ điều chỉnh cho từng mốc cần sửa." })] }), /* @__PURE__ */ S("form", {
						onSubmit: jt,
						className: "space-y-3",
						children: [
							vt.map((e, t) => /* @__PURE__ */ S("div", {
								className: "grid gap-2 rounded-md border p-3 sm:grid-cols-2",
								children: [
									/* @__PURE__ */ x("div", {
										className: "text-sm font-medium sm:col-span-2",
										children: e.label
									}),
									/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
										htmlFor: `checkpoint-adjusted-${e.checkpoint_id}`,
										children: "Giờ điều chỉnh"
									}), /* @__PURE__ */ x(m, {
										id: `checkpoint-adjusted-${e.checkpoint_id}`,
										placeholder: "2026-12-10T08:00:00+07:00",
										value: e.adjusted_at,
										onChange: (e) => yt((n) => n.map((n, r) => r === t ? {
											...n,
											adjusted_at: e.target.value
										} : n))
									})] }),
									/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
										htmlFor: `checkpoint-km-${e.checkpoint_id}`,
										children: "Số km"
									}), /* @__PURE__ */ x(m, {
										id: `checkpoint-km-${e.checkpoint_id}`,
										value: e.km_reading,
										onChange: (e) => yt((n) => n.map((n, r) => r === t ? {
											...n,
											km_reading: e.target.value
										} : n))
									})] })
								]
							}, e.checkpoint_id)),
							vt.length === 0 && /* @__PURE__ */ x("div", {
								className: "text-sm text-muted-foreground",
								children: "Chuyến chưa có mốc hành trình."
							}),
							/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								onClick: () => H(!1),
								children: "Đóng"
							}), /* @__PURE__ */ x(r, {
								type: "submit",
								disabled: j,
								children: "Lưu giờ mốc"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ x(c, {
				open: bt,
				onOpenChange: U,
				children: /* @__PURE__ */ S(l, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ S(p, { children: ["Sửa khách hàng ", N?.customer?.name ?? ""] }), /* @__PURE__ */ x(u, { children: "Cập nhật nhanh thông tin khách hàng của chuyến." })] }), /* @__PURE__ */ S("form", {
						onSubmit: Nt,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-name",
								children: "Tên khách hàng"
							}), /* @__PURE__ */ x(m, {
								id: "customer-name",
								required: !0,
								value: W.name,
								onChange: (e) => G((t) => ({
									...t,
									name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-code",
								children: "Mã khách hàng"
							}), /* @__PURE__ */ x(m, {
								id: "customer-code",
								required: !0,
								value: W.code,
								onChange: (e) => G((t) => ({
									...t,
									code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-phone",
								children: "Điện thoại"
							}), /* @__PURE__ */ x(m, {
								id: "customer-phone",
								value: W.phone,
								onChange: (e) => G((t) => ({
									...t,
									phone: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-email",
								children: "Email"
							}), /* @__PURE__ */ x(m, {
								id: "customer-email",
								value: W.email,
								onChange: (e) => G((t) => ({
									...t,
									email: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ x(h, {
									htmlFor: "customer-address",
									children: "Địa chỉ"
								}), /* @__PURE__ */ x(m, {
									id: "customer-address",
									value: W.address,
									onChange: (e) => G((t) => ({
										...t,
										address: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-contact",
								children: "Người liên hệ"
							}), /* @__PURE__ */ x(m, {
								id: "customer-contact",
								value: W.contact_person,
								onChange: (e) => G((t) => ({
									...t,
									contact_person: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-tax",
								children: "Mã số thuế"
							}), /* @__PURE__ */ x(m, {
								id: "customer-tax",
								value: W.tax_code,
								onChange: (e) => G((t) => ({
									...t,
									tax_code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-fuel",
								children: "Phụ phí nhiên liệu (%)"
							}), /* @__PURE__ */ x(m, {
								id: "customer-fuel",
								type: "number",
								step: "0.01",
								value: W.fuel_adjustment_percent,
								onChange: (e) => G((t) => ({
									...t,
									fuel_adjustment_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "customer-cancel",
								children: "Hủy chuyến (%)"
							}), /* @__PURE__ */ x(m, {
								id: "customer-cancel",
								type: "number",
								step: "0.01",
								value: W.cancel_trip_percent,
								onChange: (e) => G((t) => ({
									...t,
									cancel_trip_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S(d, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ x(r, {
									type: "button",
									variant: "outline",
									onClick: () => U(!1),
									children: "Đóng"
								}), /* @__PURE__ */ x(r, {
									type: "submit",
									disabled: j,
									children: "Lưu khách hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ x(c, {
				open: xt,
				onOpenChange: K,
				children: /* @__PURE__ */ S(l, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ S(p, { children: ["Sửa đơn hàng ", N?.order?.order_code ?? ""] }), /* @__PURE__ */ x(u, { children: "Cập nhật nhanh thông tin đơn hàng của chuyến." })] }), /* @__PURE__ */ S("form", {
						onSubmit: Ft,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-cargo-name",
								children: "Tên hàng"
							}), /* @__PURE__ */ x(m, {
								id: "order-cargo-name",
								value: q.cargo_name,
								onChange: (e) => J((t) => ({
									...t,
									cargo_name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-cargo-type",
								children: "Loại hàng"
							}), /* @__PURE__ */ S("select", {
								id: "order-cargo-type",
								className: C,
								value: q.cargo_type,
								onChange: (e) => J((t) => ({
									...t,
									cargo_type: e.target.value
								})),
								children: [/* @__PURE__ */ x("option", {
									value: "GCR",
									children: "GCR"
								}), /* @__PURE__ */ x("option", {
									value: "DGR",
									children: "DGR"
								})]
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-packages",
								children: "Số kiện"
							}), /* @__PURE__ */ x(m, {
								id: "order-packages",
								type: "number",
								min: 0,
								value: q.total_packages,
								onChange: (e) => J((t) => ({
									...t,
									total_packages: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-weight",
								children: "Tổng trọng lượng"
							}), /* @__PURE__ */ x(m, {
								id: "order-weight",
								type: "number",
								step: "0.01",
								value: q.total_weight,
								onChange: (e) => J((t) => ({
									...t,
									total_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-chargeable",
								children: "Trọng tải tính cước"
							}), /* @__PURE__ */ x(m, {
								id: "order-chargeable",
								type: "number",
								step: "0.01",
								value: q.chargeable_weight,
								onChange: (e) => J((t) => ({
									...t,
									chargeable_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
								htmlFor: "order-planned",
								children: "Giờ đóng hàng"
							}), /* @__PURE__ */ x(m, {
								id: "order-planned",
								value: q.planned_loading_at,
								onChange: (e) => J((t) => ({
									...t,
									planned_loading_at: e.target.value
								}))
							})] }),
							/* @__PURE__ */ S("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ x(h, {
									htmlFor: "order-notes",
									children: "Ghi chú"
								}), /* @__PURE__ */ x(m, {
									id: "order-notes",
									value: q.notes,
									onChange: (e) => J((t) => ({
										...t,
										notes: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ S(d, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ x(r, {
									type: "button",
									variant: "outline",
									onClick: () => K(!1),
									children: "Đóng"
								}), /* @__PURE__ */ x(r, {
									type: "submit",
									disabled: j,
									children: "Lưu đơn hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ x(c, {
				open: Y !== null,
				onOpenChange: (e) => !e && X(null),
				children: /* @__PURE__ */ S(l, {
					className: "max-h-[90vh] max-w-3xl overflow-y-auto",
					children: [
						/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Xem trước nhập chuyến hoàn thành" }), /* @__PURE__ */ x(u, { children: "Kiểm tra dòng hợp lệ và dòng lỗi trước khi xác nhận ghi dữ liệu." })] }),
						Y && /* @__PURE__ */ S("div", {
							className: "space-y-3",
							children: [/* @__PURE__ */ S("div", {
								className: "text-sm",
								children: [
									"Tổng: ",
									Y.preview.total_rows,
									" dòng • Hợp lệ:",
									" ",
									Y.preview.valid_count,
									" • Lỗi: ",
									Y.preview.error_count
								]
							}), /* @__PURE__ */ x("div", {
								className: "overflow-x-auto rounded-md border",
								children: /* @__PURE__ */ S("table", {
									className: "w-full text-left text-sm",
									children: [/* @__PURE__ */ x("thead", { children: /* @__PURE__ */ S("tr", {
										className: "border-b bg-muted/40",
										children: [
											/* @__PURE__ */ x("th", {
												className: "p-2",
												children: "Dòng"
											}),
											/* @__PURE__ */ x("th", {
												className: "p-2",
												children: "Biển số"
											}),
											/* @__PURE__ */ x("th", {
												className: "p-2",
												children: "Khách hàng"
											}),
											/* @__PURE__ */ x("th", {
												className: "p-2",
												children: "Kết quả"
											})
										]
									}) }), /* @__PURE__ */ x("tbody", { children: Y.preview.rows.map((e) => /* @__PURE__ */ S("tr", {
										className: "border-b",
										children: [
											/* @__PURE__ */ x("td", {
												className: "p-2",
												children: e.row_number
											}),
											/* @__PURE__ */ x("td", {
												className: "p-2",
												children: e.plate_number
											}),
											/* @__PURE__ */ x("td", {
												className: "p-2",
												children: e.customer_code
											}),
											/* @__PURE__ */ x("td", {
												className: "p-2",
												children: e.valid ? "Hợp lệ" : `Lỗi: ${e.error ?? "Không hợp lệ"}`
											})
										]
									}, e.row_number)) })]
								})
							})]
						}),
						/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							onClick: () => X(null),
							children: "Đóng"
						}), /* @__PURE__ */ S(r, {
							type: "button",
							disabled: j || !Y || Y.preview.valid_count === 0,
							onClick: () => void Rt(),
							children: [
								"Xác nhận nhập ",
								Y?.preview.valid_count ?? 0,
								" chuyến"
							]
						})] })
					]
				})
			})
		]
	});
}
export { ue as default };
