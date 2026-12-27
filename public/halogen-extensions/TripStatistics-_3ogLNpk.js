import { Alert as e, AlertDescription as t, AlertTitle as n, Button as r, Card as i, CardContent as a, Dialog as o, DialogContent as s, DialogDescription as c, DialogFooter as l, DialogHeader as u, DialogTitle as d, Input as f, Label as p, StatusBadge as m, Tabs as ee, TabsContent as h, TabsList as te, TabsTrigger as g, toast as _ } from "@halogenhq/react";
import { router as ne } from "@inertiajs/react";
import { useEffect as re, useRef as ie, useState as v } from "react";
import { Fragment as y, jsx as b, jsxs as x } from "react/jsx-runtime";
// resources/js/pages/Admin/TripStatistics.tsx
var S = "h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50";
function C() {
	let e = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
	return e?.[1] ? decodeURIComponent(e[1]) : void 0;
}
async function w(e, t) {
	let n = await e.text(), r = `${t} (${e.status})`;
	try {
		let e = JSON.parse(n);
		e.message ? r = e.message : e.error && (r = e.error);
	} catch {
		n.trim() && (r = n);
	}
	return r;
}
async function T(e, t) {
	let n = C(), r = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			"Content-Type": "application/json",
			...n ? { "X-XSRF-TOKEN": n } : {}
		},
		body: JSON.stringify(t)
	});
	if (!r.ok) throw Error(await w(r, "Yêu cầu thất bại"));
	return await r.json();
}
async function ae(e, t) {
	let n = new URLSearchParams();
	Object.entries(t).forEach(([e, t]) => {
		t !== void 0 && t !== "" && n.set(e, String(t));
	});
	let r = n.toString(), i = await fetch(r ? `${e}?${r}` : e, {
		credentials: "same-origin",
		headers: { Accept: "application/json" }
	});
	if (!i.ok) throw Error(await w(i, "Không tải được bảng giá cước."));
	return await i.json();
}
async function oe(e, t, n, r) {
	let i = C(), a = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json",
			"Content-Type": "application/json",
			...i ? { "X-XSRF-TOKEN": i } : {}
		},
		body: JSON.stringify(t)
	});
	if (!a.ok) throw Error(await w(a, r));
	let o = await a.blob(), s = URL.createObjectURL(o), c = document.createElement("a");
	c.href = s, c.download = n, document.body.appendChild(c), c.click(), c.remove(), URL.revokeObjectURL(s);
}
async function se(e, t, n) {
	let r = C(), i = new FormData();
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
	if (!a.ok) throw Error(await w(a, n));
	return await a.json();
}
function E(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function ce(e) {
	let t = Number(e ?? 0);
	return Number.isFinite(t) ? `${t.toLocaleString("vi-VN", { maximumFractionDigits: 1 })} km` : String(e ?? "0");
}
function D(e) {
	if (!e) return "—";
	let t = /T(\d{2}:\d{2})/.exec(e)?.[1] ?? /(\d{2}:\d{2})/.exec(e)?.[1] ?? "", n = /(\d{4})-(\d{2})-(\d{2})/.exec(e);
	return [t, n ? `${n[3]}/${n[2]}` : ""].filter(Boolean).join(" ") || e;
}
function le(e, t) {
	let n = [...new Set([
		1,
		t,
		e - 1,
		e,
		e + 1
	].filter((e) => e >= 1 && e <= t))].sort((e, t) => e - t), r = [];
	return n.forEach((e, t) => {
		t > 0 && e - n[t - 1] > 1 && r.push(null), r.push(e);
	}), r;
}
function ue(e) {
	return e === "settled" ? /* @__PURE__ */ b(m, {
		color: "success",
		children: "Đã chốt"
	}) : e === "voided" ? /* @__PURE__ */ b(m, {
		color: "warning",
		children: "Đã hủy chốt"
	}) : /* @__PURE__ */ b(m, {
		color: "gray",
		children: "Chưa chốt"
	});
}
function de(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function fe({ props: C }) {
	let [w, fe] = v(C.filters.preset), [pe, me] = v(C.filters.date_from ?? ""), [he, ge] = v(C.filters.date_to ?? ""), [_e, ve] = v(C.filters.customer_id ? String(C.filters.customer_id) : ""), [ye, be] = v(C.filters.area_id ? String(C.filters.area_id) : ""), [xe, Se] = v(C.filters.order_type ?? ""), [Ce, we] = v(C.filters.settlement_status), [Te, Ee] = v(C.filters.search), [O, k] = v([]), [De, Oe] = v(C.filters.customer_id ? String(C.filters.customer_id) : C.options.customers[0] ? String(C.options.customers[0].id) : ""), [ke, Ae] = v(C.options.templates[0]?.key ?? "ASGL"), [je, A] = v(null), [j, M] = v(!1), [Me, Ne] = v(!1), [N, Pe] = v(null), [Fe, Ie] = v("waits"), [Le, Re] = v(C.options.fee_types[0] ? String(C.options.fee_types[0].id) : ""), [ze, Be] = v(""), [Ve, He] = v("1"), [Ue, We] = v(""), [Ge, Ke] = v(""), [qe, Je] = v(""), [Ye, P] = v([]), [Xe, Ze] = v(""), [Qe, $e] = v(""), [et, tt] = v(""), [nt, rt] = v(""), [it, at] = v(""), [ot, F] = v(null), [st, ct] = v(""), [lt, ut] = v(""), [dt, ft] = v(""), [pt, I] = v(null), [mt, ht] = v(""), [gt, L] = v(!1), [_t, vt] = v(null), [R, yt] = v(null), [bt, xt] = v(""), [z, St] = v(""), [B, Ct] = v(""), [V, wt] = v("GCR"), [H, Tt] = v(""), [U, Et] = v(null), [Dt, Ot] = v(!1), [kt, At] = v(!1), [jt, Mt] = v(""), [Nt, Pt] = v(!1), [Ft, It] = v(""), [Lt, Rt] = v(!1), [zt, Bt] = v([]), [Vt, Ht] = v(!1), [W, G] = v({
		name: "",
		code: "",
		phone: "",
		email: "",
		address: "",
		contact_person: "",
		tax_code: "",
		fuel_adjustment_percent: "",
		cancel_trip_percent: ""
	}), [Ut, Wt] = v(!1), [K, q] = v({
		cargo_name: "",
		cargo_type: "GCR",
		total_packages: "",
		total_weight: "",
		chargeable_weight: "",
		planned_loading_at: "",
		notes: ""
	}), [J, Y] = v(null), Gt = ie(null), Kt = ie(null);
	re(() => {
		fe(C.filters.preset), me(C.filters.date_from ?? ""), ge(C.filters.date_to ?? ""), ve(C.filters.customer_id ? String(C.filters.customer_id) : ""), be(C.filters.area_id ? String(C.filters.area_id) : ""), Se(C.filters.order_type ?? ""), we(C.filters.settlement_status), Ee(C.filters.search);
	}, [C.filters]), re(() => {
		if (!gt || !R) return;
		let e = z ? Number(z) : R.origin_zone_id, t = B ? Number(B) : R.destination_zone_id;
		if (!e || !t) {
			Et(null);
			return;
		}
		let n = !1;
		return Ot(!0), ae(C.urls.route_rate_preview, {
			customer_id: R.customer_id,
			origin_zone_id: e,
			destination_zone_id: t,
			cargo_type: V,
			rate_type: H,
			vehicle_type: R.vehicle_type
		}).then((e) => {
			n || Et(e);
		}).catch(() => {
			n || Et(null);
		}).finally(() => {
			n || Ot(!1);
		}), () => {
			n = !0;
		};
	}, [
		gt,
		R,
		z,
		B,
		V,
		H,
		C.urls.route_rate_preview
	]);
	function X(e) {
		Pe(e), P(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), Ze(e.charge?.base_price ?? ""), $e(e.charge?.fuel_adjustment_percent ?? "0"), tt(e.charge?.adjusted_price ?? ""), rt(e.charge?.vat_percent ?? "0"), at(e.charge?.note ?? ""), Be(""), Ke(""), We(""), Je("");
	}
	function Z() {
		ne.reload({ only: ["props"] });
	}
	function qt(e = {}) {
		let t = (t, n) => {
			if (t in e) {
				let n = e[t];
				return n === void 0 ? "" : String(n);
			}
			return n;
		}, n = t("preset", w) || "this_month", r = {
			preset: n,
			settlement_status: t("settlement_status", Ce),
			page: t("page", "1") || "1",
			per_page: t("per_page", String(C.pagination.per_page)) || "50"
		};
		if (n === "custom") {
			let e = t("date_from", pe), n = t("date_to", he);
			e && (r.date_from = e), n && (r.date_to = n);
		}
		let i = t("customer_id", _e);
		i && (r.customer_id = i);
		let a = t("area_id", ye);
		a && (r.area_id = a);
		let o = t("order_type", xe);
		o && (r.order_type = o);
		let s = t("search", Te).trim();
		return s && (r.search = s), r;
	}
	function Q(e = {}) {
		ne.get("/admin/trip-statistics", qt(e), {
			preserveState: !0,
			replace: !0
		});
	}
	function Jt(e) {
		e.preventDefault(), Q({ page: 1 });
	}
	function Yt(e) {
		fe(e), e !== "custom" && Q({
			preset: e,
			page: 1
		});
	}
	function Xt(e) {
		Se(e), Q({
			order_type: e,
			page: 1
		});
	}
	function Zt(e) {
		be(e), Q({
			area_id: e,
			page: 1
		});
	}
	function Qt(e) {
		Q({ page: e });
	}
	function $t(e) {
		Q({
			per_page: e,
			page: 1
		});
	}
	function en(e) {
		k(e ? C.rows.map((e) => e.trip_id) : []);
	}
	function tn(e, t) {
		k((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function nn(e) {
		M(!0), A(null);
		try {
			let t = await T(C.urls.trip_detail, { trip_id: e });
			X(t), Ie(t.waits.length > 0 ? "waits" : "fees"), Ne(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			A(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function rn(e) {
		M(!0), A(null);
		try {
			let t = await T(C.urls.trip_detail, { trip_id: e });
			if (X(t), !t.freight_context) {
				A("Chuyến thiếu thông tin tuyến để thêm bảng giá.");
				return;
			}
			vt(e), yt(t.freight_context), St(t.freight_context.origin_zone_id ? String(t.freight_context.origin_zone_id) : ""), Ct(t.freight_context.destination_zone_id ? String(t.freight_context.destination_zone_id) : ""), wt(t.freight_context.cargo_type === "DGR" ? "DGR" : "GCR"), Tt(t.freight_context.rate_type ?? ""), xt(""), Et(null), L(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được thông tin bảng giá.";
			A(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function an(e) {
		if (e.preventDefault(), !_t || !R) return;
		let t = z ? Number(z) : R.origin_zone_id, n = B ? Number(B) : R.destination_zone_id;
		if (!t || !n) A("Chuyến chưa đủ vùng đi/vùng đến để thêm bảng giá.");
		else {
			M(!0), A(null);
			try {
				X(await T(C.urls.add_freight_rate, {
					trip_id: _t,
					customer_id: R.customer_id,
					origin_zone_id: t,
					destination_zone_id: n,
					vehicle_type: R.vehicle_type,
					cargo_type: V,
					rate_type: H,
					unit_price: bt.trim(),
					effective_from: R.effective_from ?? ""
				})), L(!1), Z(), _({
					title: "Đã lưu bảng giá và tính lại cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể thêm bảng giá cước.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function on(e) {
		if (e.preventDefault(), jt) {
			M(!0), A(null);
			try {
				let e = await T(C.urls.bulk_update_area, {
					area_id: Number(jt),
					trip_ids: O
				});
				At(!1), k([]), Z(), _({
					title: e.message,
					status: e.skipped_settled ? "warning" : "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể đổi khu vực hàng loạt.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function sn(e) {
		if (e.preventDefault(), Ft) {
			M(!0), A(null);
			try {
				let e = await T(C.urls.bulk_update_customer, {
					customer_id: Number(Ft),
					trip_ids: O
				});
				Pt(!1), k([]), Z(), _({
					title: e.message,
					status: e.missing_price || e.skipped_settled ? "warning" : "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể đổi khách hàng hàng loạt.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function cn() {
		N && (Bt(N.checkpoints.map((e) => ({
			checkpoint_id: e.id,
			label: `${e.checkpoint_type}${e.stop_label ? ` · ${e.stop_label}` : ""}`,
			adjusted_at: e.adjusted_at ?? "",
			km_reading: e.km_reading ?? ""
		}))), Rt(!0));
	}
	async function ln(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				let e = zt.filter((e) => e.adjusted_at.trim() || e.km_reading.trim()).map((e) => ({
					checkpoint_id: e.checkpoint_id,
					adjusted_at: e.adjusted_at.trim() || null,
					km_reading: e.km_reading.trim() || null
				}));
				X(await T(C.urls.save_timestamps, {
					trip_id: N.row.trip_id,
					checkpoints: e
				})), Rt(!1), Z(), _({
					title: "Đã lưu giờ mốc hành trình.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu giờ mốc.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function un() {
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
		}), Ht(!0));
	}
	async function dn(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.edit_customer, {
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
				})), Ht(!1), Z(), _({
					title: "Đã lưu thông tin khách hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa khách hàng.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function fn() {
		N?.order && (q({
			cargo_name: N.order.cargo_name ?? "",
			cargo_type: N.order.cargo_type === "DGR" ? "DGR" : "GCR",
			total_packages: N.order.total_packages == null ? "" : String(N.order.total_packages),
			total_weight: N.order.total_weight ?? "",
			chargeable_weight: N.order.chargeable_weight ?? "",
			planned_loading_at: N.order.planned_loading_at ?? "",
			notes: N.order.notes ?? ""
		}), Wt(!0));
	}
	async function pn(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.edit_order, {
					trip_id: N.row.trip_id,
					order_id: N.order?.id ?? null,
					cargo_name: K.cargo_name.trim() || null,
					cargo_type: K.cargo_type,
					total_packages: K.total_packages.trim() ? Number(K.total_packages) : null,
					total_weight: K.total_weight.trim() || null,
					chargeable_weight: K.chargeable_weight.trim() || null,
					planned_loading_at: K.planned_loading_at.trim() || null,
					notes: K.notes.trim() || null
				})), Wt(!1), Z(), _({
					title: "Đã lưu thông tin đơn hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa đơn hàng.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function mn(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			M(!0), A(null);
			try {
				let e = await se(C.urls.import_packages, t, "Nhập cân kiện đơn hàng thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					A(t);
				}
				_({
					title: `Đã cập nhật cân kiện cho ${e.succeeded} đơn.`,
					status: e.errors.length > 0 ? "warning" : "success"
				}), Z();
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập cân kiện đơn hàng.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function hn(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			M(!0), A(null);
			try {
				let e = await se(C.urls.preview_completed_trips, t, "Xem trước chuyến hoàn thành thất bại");
				Y({
					file: t,
					preview: e
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xem trước chuyến hoàn thành.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function gn() {
		if (J) {
			M(!0), A(null);
			try {
				let e = await se(C.urls.import_trips, J.file, "Nhập chuyến hoàn thành thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					A(t);
				}
				Y(null), Z(), _({
					title: `Đã nhập ${e.succeeded} chuyến hoàn thành.`,
					status: e.errors.length > 0 ? "warning" : "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập chuyến hoàn thành.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function _n(e, t) {
		if (t) {
			M(!0), A(null);
			try {
				X(await T(C.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Z(), _({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function vn(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.save_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: null,
					fee_type_id: Number(Le),
					stop_id: ze ? Number(ze) : null,
					quantity: Ve.trim() ? Ve.trim() : null,
					unit_price: Ue.trim() ? Ue.trim() : null,
					amount: Ge.trim() || "0",
					note: qe.trim() || null
				})), Z(), _({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function yn(e) {
		if (N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.delete_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: e
				})), Z(), _({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function bn(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.save_notes, {
					trip_id: N.row.trip_id,
					notes: Ye.map((e) => ({
						number: e.number.trim() || null,
						actual_kg: e.actual_kg.trim() || null,
						chargeable_kg: e.chargeable_kg.trim() || null
					}))
				})), Z(), _({
					title: "Đã lưu phiếu giao hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phiếu giao hàng.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function xn(e) {
		if (e.preventDefault(), N) {
			M(!0), A(null);
			try {
				X(await T(C.urls.override_amounts, {
					trip_id: N.row.trip_id,
					base_price: Xe.trim() || null,
					fuel_adjustment_percent: Qe.trim() || null,
					adjusted_price: et.trim() || null,
					vat_percent: nt.trim() || null,
					note: it.trim() || null
				})), Z(), _({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function Sn(e) {
		M(!0), A(null);
		try {
			X(await T(C.urls.recalculate, { trip_id: e })), Z(), _({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			A(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			M(!1);
		}
	}
	async function Cn(e) {
		if (e.length !== 0) {
			M(!0), A(null);
			try {
				let t = await T(C.urls.settle_batch, { trip_ids: e });
				if (Z(), N && e.includes(N.row.trip_id) && X(await T(C.urls.trip_detail, { trip_id: N.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					A(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), _({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else _({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function wn(e) {
		e.active_settlement_id && (F(e.active_settlement_id), ct(e.invoice_symbol ?? ""), ut(e.invoice_number ?? ""), ft(e.invoice_date ?? C.filters.date_to ?? "2026-12-25"));
	}
	async function Tn(e) {
		if (e.preventDefault(), ot) {
			M(!0), A(null);
			try {
				await T(C.urls.attach_invoice, {
					settlement_id: ot,
					invoice_symbol: st.trim() || null,
					invoice_number: lt.trim(),
					invoice_date: dt
				}), F(null), Z(), _({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	function En(e) {
		e.active_settlement_id && (I(e.active_settlement_id), ht(""));
	}
	async function Dn(e) {
		if (e.preventDefault(), pt) {
			M(!0), A(null);
			try {
				await T(C.urls.void_settlement, {
					settlement_id: pt,
					reason: mt
				}), I(null), Z(), _({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function On() {
		let e = De ? Number(De) : C.rows.find((e) => O.includes(e.trip_id))?.customer_id;
		if (!e) A("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (O.length === 0) A("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			M(!0), A(null);
			try {
				await oe(C.urls.export_statement, {
					customer_id: e,
					template: ke,
					trip_ids: O
				}, `bang-ke-${ke.toLowerCase()}.xlsx`, "Xuất bảng kê thất bại"), _({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	async function kn() {
		if (O.length === 0) A("Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.");
		else {
			M(!0), A(null);
			try {
				await oe(C.urls.export_trips, { trip_ids: O }, "tong-hop-chuyen.xlsx", "Xuất tổng hợp chuyến thất bại"), _({
					title: "Đã tải xuống file tổng hợp chuyến .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất tổng hợp chuyến.";
				A(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				M(!1);
			}
		}
	}
	let $ = !N || N.row.is_settled || !C.permissions.can_edit, An = C.rows.length > 0 && O.length === C.rows.length;
	return /* @__PURE__ */ x("div", {
		className: "space-y-5",
		children: [
			je && /* @__PURE__ */ x(e, {
				variant: "destructive",
				children: [/* @__PURE__ */ b(n, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ b(t, { children: je })]
			}),
			/* @__PURE__ */ b(i, { children: /* @__PURE__ */ x(a, {
				className: "space-y-3 p-4",
				children: [
					/* @__PURE__ */ x("div", {
						className: "flex flex-wrap items-center justify-between gap-3",
						children: [/* @__PURE__ */ b("div", {
							className: "flex flex-wrap items-center gap-1.5",
							children: [
								{
									key: "today",
									label: "Hôm nay"
								},
								{
									key: "yesterday",
									label: "Hôm qua"
								},
								{
									key: "last7days",
									label: "7 ngày qua"
								},
								{
									key: "this_month",
									label: "Tháng này"
								},
								{
									key: "last_month",
									label: "Tháng trước"
								},
								{
									key: "custom",
									label: "Chọn ngày"
								}
							].map((e) => /* @__PURE__ */ b("button", {
								type: "button",
								onClick: () => Yt(e.key),
								className: `rounded-full px-3 py-1 text-xs font-medium transition ${w === e.key ? "bg-primary text-primary-foreground shadow-xs" : "border border-border bg-background text-muted-foreground hover:text-foreground"}`,
								children: e.label
							}, e.key))
						}), /* @__PURE__ */ x("div", {
							className: "flex flex-wrap items-center gap-3 text-xs text-muted-foreground",
							children: [
								/* @__PURE__ */ x("span", { children: [
									/* @__PURE__ */ b("b", {
										className: "font-semibold text-foreground",
										children: C.summary.total_trips.toLocaleString("vi-VN")
									}),
									" ",
									"chuyến"
								] }),
								/* @__PURE__ */ b("span", { children: /* @__PURE__ */ b("b", {
									className: "font-semibold text-foreground",
									children: ce(C.summary.total_km)
								}) }),
								/* @__PURE__ */ x("span", { children: [
									"Chưa chốt:",
									" ",
									/* @__PURE__ */ b("b", {
										className: "font-semibold text-foreground",
										children: C.summary.unsettled_count
									})
								] }),
								/* @__PURE__ */ x("span", { children: [
									"Tổng cước:",
									" ",
									/* @__PURE__ */ b("b", {
										className: "font-semibold text-sky-700",
										children: E(C.summary.total_amount)
									})
								] })
							]
						})]
					}),
					/* @__PURE__ */ b("div", {
						className: "flex flex-wrap items-center gap-2 border-t pt-3",
						children: [
							{
								key: "HHHK",
								label: "HHHK (Hàng không)",
								count: C.tab_counts.HHHK ?? 0
							},
							{
								key: "external",
								label: "Hàng ngoài",
								count: C.tab_counts.external ?? 0
							},
							{
								key: "empty",
								label: "Xe không hàng",
								count: C.tab_counts.empty ?? 0
							}
						].map((e) => /* @__PURE__ */ x("button", {
							type: "button",
							onClick: () => Xt(e.key),
							className: `inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${xe === e.key ? "bg-slate-800 text-white shadow-xs" : "bg-muted/60 text-muted-foreground hover:text-foreground"}`,
							children: [/* @__PURE__ */ b("span", { children: e.label }), /* @__PURE__ */ b("span", {
								className: `rounded-full px-1.5 py-0.5 text-[10px] leading-none ${xe === e.key ? "bg-white/20" : "bg-background"}`,
								children: e.count.toLocaleString("vi-VN")
							})]
						}, e.key))
					}),
					C.area_counts.length > 0 && /* @__PURE__ */ x("div", {
						className: "flex flex-wrap items-center gap-2 text-xs",
						children: [/* @__PURE__ */ b("span", {
							className: "text-muted-foreground",
							children: "Khu vực:"
						}), C.area_counts.map((e) => {
							let t = ye === String(e.id);
							return /* @__PURE__ */ x("button", {
								type: "button",
								title: t ? "Bỏ lọc khu vực" : `Chỉ hiện chuyến khu vực ${e.label}`,
								onClick: () => Zt(t ? "" : String(e.id)),
								className: `inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-xs font-medium transition ${t ? "bg-sky-100 text-sky-800 ring-1 ring-sky-500" : "bg-muted/60 text-muted-foreground hover:text-foreground"}`,
								children: [/* @__PURE__ */ b("span", { children: e.label }), /* @__PURE__ */ b("span", {
									className: "rounded-full bg-background px-1.5 py-0.5 text-[10px] leading-none text-muted-foreground",
									children: e.count
								})]
							}, e.id);
						})]
					}),
					/* @__PURE__ */ x("form", {
						onSubmit: Jt,
						className: "grid gap-2 border-t pt-3 md:grid-cols-3 lg:grid-cols-6",
						children: [
							w === "custom" && /* @__PURE__ */ x(y, { children: [/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-date-from",
								children: "Từ ngày"
							}), /* @__PURE__ */ b(f, {
								id: "filter-date-from",
								type: "date",
								value: pe,
								onChange: (e) => me(e.target.value)
							})] }), /* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-date-to",
								children: "Đến ngày"
							}), /* @__PURE__ */ b(f, {
								id: "filter-date-to",
								type: "date",
								value: he,
								onChange: (e) => ge(e.target.value)
							})] })] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-customer",
								children: "Khách hàng"
							}), /* @__PURE__ */ x("select", {
								id: "filter-customer",
								className: S,
								value: _e,
								onChange: (e) => ve(e.target.value),
								children: [/* @__PURE__ */ b("option", {
									value: "",
									children: "Tất cả khách hàng"
								}), C.options.customers.map((e) => /* @__PURE__ */ x("option", {
									value: String(e.id),
									children: [
										e.code,
										" - ",
										e.name
									]
								}, e.id))]
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-area",
								children: "Khu vực"
							}), /* @__PURE__ */ x("select", {
								id: "filter-area",
								className: S,
								value: ye,
								onChange: (e) => be(e.target.value),
								children: [/* @__PURE__ */ b("option", {
									value: "",
									children: "Tất cả khu vực"
								}), C.options.areas.map((e) => /* @__PURE__ */ b("option", {
									value: String(e.id),
									children: e.name
								}, e.id))]
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-settlement-status",
								children: "Trạng thái chốt"
							}), /* @__PURE__ */ x("select", {
								id: "filter-settlement-status",
								className: S,
								value: Ce,
								onChange: (e) => we(e.target.value),
								children: [
									/* @__PURE__ */ b("option", {
										value: "all",
										children: "Tất cả"
									}),
									/* @__PURE__ */ b("option", {
										value: "unsettled",
										children: "Chưa chốt"
									}),
									/* @__PURE__ */ b("option", {
										value: "settled",
										children: "Đã chốt"
									}),
									/* @__PURE__ */ b("option", {
										value: "voided",
										children: "Đã hủy chốt"
									})
								]
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "filter-search",
								children: "Tìm kiếm"
							}), /* @__PURE__ */ b(f, {
								id: "filter-search",
								placeholder: "Mã đơn, biển số, khách hàng...",
								value: Te,
								onChange: (e) => Ee(e.target.value)
							})] }),
							/* @__PURE__ */ b("div", {
								className: "flex items-end",
								children: /* @__PURE__ */ b(r, {
									type: "submit",
									disabled: j,
									children: "Lọc"
								})
							})
						]
					}),
					/* @__PURE__ */ x("div", {
						className: "flex flex-wrap items-end gap-3 border-t pt-4",
						children: [
							C.permissions.can_settle && /* @__PURE__ */ x(r, {
								type: "button",
								disabled: j || O.length === 0,
								onClick: () => void Cn(O),
								children: [
									"Chốt cước đã chọn (",
									O.length,
									")"
								]
							}),
							C.permissions.can_edit_orders && /* @__PURE__ */ x(y, { children: [/* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								disabled: j || O.length === 0,
								onClick: () => At(!0),
								children: [
									"Đổi khu vực hàng loạt (",
									O.length,
									")"
								]
							}), /* @__PURE__ */ x(r, {
								type: "button",
								variant: "outline",
								disabled: j || O.length === 0,
								onClick: () => Pt(!0),
								children: [
									"Đổi khách hàng hàng loạt (",
									O.length,
									")"
								]
							})] }),
							/* @__PURE__ */ x("div", {
								className: "w-56",
								children: [/* @__PURE__ */ b(p, {
									htmlFor: "export-customer",
									children: "Khách hàng xuất bảng kê"
								}), /* @__PURE__ */ x("select", {
									id: "export-customer",
									className: S,
									value: De,
									onChange: (e) => Oe(e.target.value),
									children: [/* @__PURE__ */ b("option", {
										value: "",
										children: "Chọn khách hàng"
									}), C.options.customers.map((e) => /* @__PURE__ */ x("option", {
										value: String(e.id),
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ x("div", {
								className: "w-48",
								children: [/* @__PURE__ */ b(p, {
									htmlFor: "export-template",
									children: "Mẫu bảng kê"
								}), /* @__PURE__ */ b("select", {
									id: "export-template",
									className: S,
									value: ke,
									onChange: (e) => Ae(e.target.value),
									children: C.options.templates.map((e) => /* @__PURE__ */ b("option", {
										value: e.key,
										children: e.label
									}, e.key))
								})]
							}),
							/* @__PURE__ */ b(r, {
								type: "button",
								variant: "outline",
								disabled: j || O.length === 0,
								onClick: () => void On(),
								children: "Xuất bảng kê (.xlsx)"
							}),
							/* @__PURE__ */ b(r, {
								type: "button",
								variant: "outline",
								disabled: j || O.length === 0,
								onClick: () => void kn(),
								children: "Xuất tổng hợp chuyến (.xlsx)"
							}),
							C.permissions.can_edit && /* @__PURE__ */ x(y, { children: [
								/* @__PURE__ */ b("input", {
									ref: Gt,
									type: "file",
									accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
									className: "hidden",
									"aria-label": "Tệp Excel cân kiện",
									onChange: (e) => void mn(e)
								}),
								/* @__PURE__ */ b(r, {
									type: "button",
									variant: "outline",
									disabled: j,
									onClick: () => Gt.current?.click(),
									children: "Import cân kiện"
								}),
								/* @__PURE__ */ b("input", {
									ref: Kt,
									type: "file",
									accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
									className: "hidden",
									"aria-label": "Tệp Excel chuyến hoàn thành",
									onChange: (e) => void hn(e)
								}),
								/* @__PURE__ */ b(r, {
									type: "button",
									variant: "outline",
									disabled: j,
									onClick: () => Kt.current?.click(),
									children: "Nhập chuyến hoàn thành"
								})
							] })
						]
					})
				]
			}) }),
			/* @__PURE__ */ b(i, { children: /* @__PURE__ */ x(a, {
				className: "p-0",
				children: [/* @__PURE__ */ b("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ x("table", {
						className: "w-full min-w-[1400px] border-collapse text-xs",
						children: [/* @__PURE__ */ x("thead", { children: [/* @__PURE__ */ x("tr", {
							className: "bg-slate-800 text-[10px] font-bold uppercase tracking-wide text-white",
							children: [
								/* @__PURE__ */ b("th", {
									colSpan: 8,
									className: "border-r border-white/20 px-2 py-1.5 text-center",
									children: "1. THÔNG TIN CHUYẾN & HÀNH TRÌNH"
								}),
								/* @__PURE__ */ b("th", {
									colSpan: 4,
									className: "border-r border-white/20 px-2 py-1.5 text-center",
									children: "2. 4 MỐC THỜI GIAN THỰC TẾ"
								}),
								/* @__PURE__ */ b("th", {
									colSpan: 9,
									className: "px-2 py-1.5 text-center",
									children: "3. CƯỚC & CHỐT BẢNG KÊ"
								})
							]
						}), /* @__PURE__ */ x("tr", {
							className: "whitespace-nowrap border-b bg-muted/50 text-left text-[11px] font-semibold uppercase tracking-wide",
							children: [
								/* @__PURE__ */ b("th", {
									className: "cursor-pointer select-none px-2 py-1.5",
									onClick: () => en(!An),
									children: /* @__PURE__ */ x("span", {
										className: "inline-flex items-center gap-1.5",
										children: [/* @__PURE__ */ b("input", {
											type: "checkbox",
											"aria-label": "Chọn tất cả chuyến",
											checked: An,
											onClick: (e) => e.stopPropagation(),
											onChange: (e) => en(e.target.checked)
										}), /* @__PURE__ */ b("span", { children: "STT" })]
									})
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Mã đơn / Chuyến"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "BSX"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Ngày"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Hành trình"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "Loại hàng"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "Khu vực"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Khách hàng"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG đóng hàng (A)"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG xe chạy (B)"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG đến (C)"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG hạ hàng (D)"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Cước gốc"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Sau NL"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Phí chờ"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Phí khác"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "VAT"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Tổng cộng"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Trạng thái chốt"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5",
									children: "Hóa đơn"
								}),
								/* @__PURE__ */ b("th", {
									className: "px-2 py-1.5 text-right",
									children: "Thao tác"
								})
							]
						})] }), /* @__PURE__ */ b("tbody", { children: C.rows.length === 0 ? /* @__PURE__ */ b("tr", { children: /* @__PURE__ */ b("td", {
							colSpan: 21,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : C.rows.map((e, t) => /* @__PURE__ */ x("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ b("td", {
									className: "cursor-pointer select-none px-2 py-1.5 whitespace-nowrap",
									onClick: () => tn(e.trip_id, !O.includes(e.trip_id)),
									children: /* @__PURE__ */ x("span", {
										className: "flex items-center gap-1.5",
										children: [/* @__PURE__ */ b("input", {
											type: "checkbox",
											"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
											checked: O.includes(e.trip_id),
											onClick: (e) => e.stopPropagation(),
											onChange: (t) => tn(e.trip_id, t.target.checked)
										}), /* @__PURE__ */ b("span", {
											className: "font-mono text-muted-foreground",
											children: C.pagination.from + t
										})]
									})
								}),
								/* @__PURE__ */ x("td", {
									className: "px-2 py-1.5 font-medium whitespace-nowrap",
									children: [/* @__PURE__ */ b("div", { children: e.order_code ?? e.trip_code }), e.order_code && /* @__PURE__ */ b("div", {
										className: "text-[10px] text-muted-foreground",
										children: e.trip_code
									})]
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 font-mono whitespace-nowrap",
									children: e.plate_number ?? "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 whitespace-nowrap",
									children: e.run_date ?? "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "max-w-48 truncate px-2 py-1.5",
									title: e.journey ?? "",
									children: e.journey ?? "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center",
									children: e.cargo_type === "DGR" ? /* @__PURE__ */ b(m, {
										color: "danger",
										children: "DGR"
									}) : e.cargo_type === "GCR" ? /* @__PURE__ */ b(m, {
										color: "success",
										children: "GCR"
									}) : "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center",
									children: e.area_name ? /* @__PURE__ */ b(m, {
										color: "info",
										children: e.area_name
									}) : "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "max-w-36 truncate px-2 py-1.5 font-medium",
									title: e.customer_name,
									children: e.customer_name || "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_a ?? "",
									children: D(e.time_a)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_b ?? "",
									children: D(e.time_b)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_c ?? "",
									children: D(e.time_c)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_d ?? "",
									children: D(e.time_d)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: e.base_price ? E(e.base_price) : "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: e.adjusted_price ? E(e.adjusted_price) : "—"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: [/* @__PURE__ */ b("div", { children: E(e.waiting_fee) }), e.missing_waiting_mode_count > 0 && !e.is_settled && /* @__PURE__ */ b("span", {
										className: "text-[10px] text-amber-600",
										children: "Thiếu kiểu chờ"
									})]
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: E(e.other_fees_total)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: E(e.vat_amount)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono font-bold whitespace-nowrap",
									children: E(e.total)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 whitespace-nowrap",
									children: ue(e.settlement_status)
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-[11px] whitespace-nowrap",
									children: e.invoice_number ? `${e.invoice_symbol ? `${e.invoice_symbol}/` : ""}${e.invoice_number}` : "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right whitespace-nowrap",
									children: /* @__PURE__ */ x("div", {
										className: "flex justify-end gap-1",
										children: [
											/* @__PURE__ */ b(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => void nn(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && C.permissions.can_edit && e.missing_freight_rate && /* @__PURE__ */ b(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												disabled: j,
												onClick: () => void rn(e.trip_id),
												children: "Thêm bảng giá"
											}),
											!e.is_settled && C.permissions.can_settle && /* @__PURE__ */ b(r, {
												type: "button",
												size: "sm",
												disabled: j,
												onClick: () => void Cn([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && C.permissions.can_attach_invoice && /* @__PURE__ */ b(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => wn(e),
												children: "Hóa đơn"
											}),
											e.is_settled && C.permissions.can_void && /* @__PURE__ */ b(r, {
												type: "button",
												size: "sm",
												variant: "destructive",
												onClick: () => En(e),
												children: "Hủy chốt"
											})
										]
									})
								})
							]
						}, e.trip_id)) })]
					})
				}), C.pagination.total > 0 && /* @__PURE__ */ x("div", {
					className: "flex flex-wrap items-center justify-between gap-2 border-t px-3 py-2 text-xs text-muted-foreground",
					children: [/* @__PURE__ */ x("span", { children: [
						"Hiển thị ",
						C.pagination.from,
						"–",
						C.pagination.to,
						" /",
						" ",
						/* @__PURE__ */ b("b", {
							className: "font-semibold text-foreground",
							children: C.pagination.total.toLocaleString("vi-VN")
						}),
						" ",
						"chuyến"
					] }), /* @__PURE__ */ x("div", {
						className: "flex flex-wrap items-center gap-1.5",
						children: [
							/* @__PURE__ */ b("select", {
								"aria-label": "Số dòng mỗi trang",
								className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
								value: C.pagination.per_page,
								onChange: (e) => $t(Number(e.target.value)),
								children: [
									25,
									50,
									100,
									200
								].map((e) => /* @__PURE__ */ x("option", {
									value: e,
									children: [e, " / trang"]
								}, e))
							}),
							/* @__PURE__ */ b("button", {
								type: "button",
								className: "rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40",
								disabled: C.pagination.current_page <= 1,
								onClick: () => Qt(C.pagination.current_page - 1),
								children: "Trước"
							}),
							le(C.pagination.current_page, C.pagination.last_page).map((e, t) => e === null ? /* @__PURE__ */ b("span", {
								className: "px-1",
								children: "…"
							}, `gap-${t}`) : /* @__PURE__ */ b("button", {
								type: "button",
								className: `min-w-7 rounded-md px-2 py-1 font-mono text-xs transition ${e === C.pagination.current_page ? "bg-primary font-semibold text-primary-foreground" : "border border-border bg-background hover:bg-accent"}`,
								onClick: () => Qt(e),
								children: e
							}, e)),
							/* @__PURE__ */ b("button", {
								type: "button",
								className: "rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40",
								disabled: C.pagination.current_page >= C.pagination.last_page,
								onClick: () => Qt(C.pagination.current_page + 1),
								children: "Sau"
							})
						]
					})]
				})]
			}) }),
			/* @__PURE__ */ b(o, {
				open: Me,
				onOpenChange: Ne,
				children: /* @__PURE__ */ b(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-5xl",
					children: N && /* @__PURE__ */ x(y, { children: [
						/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ x(d, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ x("span", { children: ["Chi tiết cước chuyến ", N.row.order_code ?? N.row.trip_code] }), ue(N.row.settlement_status)]
						}), /* @__PURE__ */ x(c, { children: [
							N.row.customer_name,
							" • Biển số ",
							N.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							E(N.row.total)
						] })] }),
						/* @__PURE__ */ x("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ x("div", { children: [
								/* @__PURE__ */ x("span", { children: ["Cước điều chỉnh: ", E(N.charge?.adjusted_price)] }),
								/* @__PURE__ */ b("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ x("span", { children: ["Phí chờ: ", E(N.charge?.waiting_fee)] }),
								/* @__PURE__ */ b("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ x("span", { children: ["Phí khác: ", E(N.charge?.other_fees_total)] }),
								/* @__PURE__ */ b("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ x("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", E(N.charge?.total)]
								})
							] }), /* @__PURE__ */ x("div", {
								className: "flex flex-wrap items-center justify-end gap-2",
								children: [
									/* @__PURE__ */ b(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: cn,
										children: "Sửa giờ mốc"
									}),
									/* @__PURE__ */ b(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $ || !N.customer,
										onClick: un,
										children: "Sửa khách hàng"
									}),
									/* @__PURE__ */ b(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $ || !N.order,
										onClick: fn,
										children: "Sửa đơn hàng"
									}),
									N.row.missing_freight_rate && /* @__PURE__ */ b(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: () => void rn(N.row.trip_id),
										children: "Thêm bảng giá"
									}),
									/* @__PURE__ */ b(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: j || $,
										onClick: () => void Sn(N.row.trip_id),
										children: "Tính lại cước"
									})
								]
							})]
						}),
						/* @__PURE__ */ x(ee, {
							value: Fe,
							onValueChange: (e) => e && Ie(e),
							children: [
								/* @__PURE__ */ x(te, { children: [
									/* @__PURE__ */ x(g, {
										value: "waits",
										children: [
											"Giờ chờ (",
											N.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ x(g, {
										value: "fees",
										children: [
											"Phí khác (",
											N.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ x(g, {
										value: "notes",
										children: [
											"Phiếu giao (",
											N.notes.length,
											")"
										]
									}),
									/* @__PURE__ */ b(g, {
										value: "override",
										children: "Sửa tay giá"
									}),
									/* @__PURE__ */ x(g, {
										value: "settlements",
										children: [
											"Lịch sử chốt (",
											N.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ b(h, {
									value: "waits",
									className: "space-y-3 pt-3",
									children: N.waits.length === 0 ? /* @__PURE__ */ b("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có dữ liệu giờ chờ."
									}) : N.waits.map((e) => /* @__PURE__ */ x("div", {
										className: "flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-sm",
										children: [/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b("div", {
											className: "font-medium",
											children: e.stop_label
										}), /* @__PURE__ */ x("div", {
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
												e.unit_price ? E(e.unit_price) : "-"
											]
										})] }), /* @__PURE__ */ x("div", {
											className: "w-48",
											children: [/* @__PURE__ */ x(p, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ x("select", {
												id: `wait-mode-${e.id}`,
												className: S,
												disabled: j || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void _n(e.id, t.target.value),
												children: [
													/* @__PURE__ */ b("option", {
														value: "",
														children: "-- Chọn kiểu chờ --"
													}),
													/* @__PURE__ */ b("option", {
														value: "normal",
														children: "Thông thường"
													}),
													/* @__PURE__ */ b("option", {
														value: "engine_on",
														children: "Nổ máy"
													}),
													/* @__PURE__ */ b("option", {
														value: "engine_off",
														children: "Không nổ máy"
													})
												]
											})]
										})]
									}, e.id))
								}),
								/* @__PURE__ */ x(h, {
									value: "fees",
									className: "space-y-4 pt-3",
									children: [/* @__PURE__ */ b("div", {
										className: "space-y-2",
										children: N.fees.map((e) => /* @__PURE__ */ x("div", {
											className: "flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm",
											children: [/* @__PURE__ */ x("div", { children: [
												/* @__PURE__ */ b("span", {
													className: "font-medium",
													children: e.fee_type_name
												}),
												" ",
												/* @__PURE__ */ b(m, {
													color: e.is_auto ? "info" : "gray",
													children: e.is_auto ? "Tự động" : "Nhập tay"
												}),
												e.stop_label && /* @__PURE__ */ x("span", {
													className: "ml-2 text-xs text-muted-foreground",
													children: [
														"(",
														e.stop_label,
														")"
													]
												}),
												e.note && /* @__PURE__ */ b("div", {
													className: "text-xs text-muted-foreground",
													children: e.note
												})
											] }), /* @__PURE__ */ x("div", {
												className: "flex items-center gap-2",
												children: [/* @__PURE__ */ b("span", {
													className: "font-medium",
													children: E(e.amount)
												}), !e.is_auto && /* @__PURE__ */ b(r, {
													type: "button",
													size: "sm",
													variant: "destructive",
													disabled: j || $,
													onClick: () => void yn(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ x("form", {
										onSubmit: vn,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ b("select", {
												id: "manual-fee-type",
												className: S,
												disabled: j || $,
												value: Le,
												onChange: (e) => Re(e.target.value),
												children: C.options.fee_types.map((e) => /* @__PURE__ */ b("option", {
													value: String(e.id),
													children: e.name
												}, e.id))
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-stop",
												children: "Điểm dừng"
											}), /* @__PURE__ */ x("select", {
												id: "manual-fee-stop",
												className: S,
												disabled: j || $,
												value: ze,
												onChange: (e) => Be(e.target.value),
												children: [/* @__PURE__ */ b("option", {
													value: "",
													children: "Toàn chuyến"
												}), N.stops.map((e) => /* @__PURE__ */ b("option", {
													value: String(e.id),
													children: e.label
												}, e.id))]
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-qty",
												children: "Số lượng"
											}), /* @__PURE__ */ b(f, {
												id: "manual-fee-qty",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: Ve,
												onChange: (e) => He(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ b(f, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: j || $,
												value: Ue,
												onChange: (e) => We(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ b(f, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: j || $,
												value: Ge,
												onChange: (e) => Ke(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ b(f, {
												id: "manual-fee-note",
												disabled: j || $,
												value: qe,
												onChange: (e) => Je(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ b(r, {
													type: "submit",
													disabled: j || $ || !Le,
													children: "Thêm phí tay"
												})
											})
										]
									})]
								}),
								/* @__PURE__ */ b(h, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ x("form", {
										onSubmit: bn,
										className: "space-y-3",
										children: [Ye.map((e, t) => /* @__PURE__ */ x("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ x(p, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ b(f, {
													id: `note-num-${t}`,
													disabled: j || $,
													value: e.number,
													onChange: (e) => P((n) => n.map((n, r) => r === t ? {
														...n,
														number: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
													htmlFor: `note-actual-${t}`,
													children: "Kg thực tế"
												}), /* @__PURE__ */ b(f, {
													id: `note-actual-${t}`,
													type: "number",
													step: "0.01",
													disabled: j || $,
													value: e.actual_kg,
													onChange: (e) => P((n) => n.map((n, r) => r === t ? {
														...n,
														actual_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
													htmlFor: `note-charge-${t}`,
													children: "Kg tính cước"
												}), /* @__PURE__ */ b(f, {
													id: `note-charge-${t}`,
													type: "number",
													step: "0.01",
													disabled: j || $,
													value: e.chargeable_kg,
													onChange: (e) => P((n) => n.map((n, r) => r === t ? {
														...n,
														chargeable_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ b("div", {
													className: "flex items-end",
													children: /* @__PURE__ */ b(r, {
														type: "button",
														variant: "destructive",
														size: "sm",
														disabled: j || $,
														onClick: () => P((e) => e.filter((e, n) => n !== t)),
														children: "Bỏ dòng"
													})
												})
											]
										}, t)), /* @__PURE__ */ x("div", {
											className: "flex gap-2",
											children: [/* @__PURE__ */ b(r, {
												type: "button",
												variant: "outline",
												disabled: j || $,
												onClick: () => P((e) => [...e, {
													number: "",
													actual_kg: "",
													chargeable_kg: ""
												}]),
												children: "Thêm dòng phiếu"
											}), /* @__PURE__ */ b(r, {
												type: "submit",
												disabled: j || $,
												children: "Lưu phiếu giao"
											})]
										})]
									})
								}),
								/* @__PURE__ */ b(h, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ x("form", {
										onSubmit: xn,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ b(f, {
												id: "override-base",
												type: "number",
												disabled: j || $,
												value: Xe,
												onChange: (e) => Ze(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ b(f, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: Qe,
												onChange: (e) => $e(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ b(f, {
												id: "override-adjusted",
												type: "number",
												disabled: j || $,
												value: et,
												onChange: (e) => tt(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ b(f, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: j || $,
												value: nt,
												onChange: (e) => rt(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ b(p, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ b(f, {
													id: "override-note",
													disabled: j || $,
													value: it,
													onChange: (e) => at(e.target.value)
												})]
											}),
											/* @__PURE__ */ b("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ b(r, {
													type: "submit",
													disabled: j || $,
													children: "Lưu điều chỉnh tay"
												})
											})
										]
									})
								}),
								/* @__PURE__ */ b(h, {
									value: "settlements",
									className: "space-y-3 pt-3",
									children: N.settlements.length === 0 ? /* @__PURE__ */ b("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có bản chốt nào."
									}) : N.settlements.map((e) => /* @__PURE__ */ x("div", {
										className: "space-y-2 rounded-md border p-3 text-sm",
										children: [
											/* @__PURE__ */ x("div", {
												className: "flex flex-wrap items-center justify-between gap-2",
												children: [/* @__PURE__ */ x("div", {
													className: "font-medium",
													children: [
														"Bản chốt #",
														e.id,
														" • ",
														E(e.total)
													]
												}), /* @__PURE__ */ b(m, {
													color: e.voided_at ? "warning" : "success",
													children: e.voided_at ? "Đã hủy" : "Hiệu lực"
												})]
											}),
											/* @__PURE__ */ x("div", {
												className: "text-xs text-muted-foreground",
												children: [
													"Chốt lúc: ",
													e.settled_at,
													e.settled_by_name ? ` bởi ${e.settled_by_name}` : "",
													e.invoice_number ? ` • Hóa đơn: ${e.invoice_symbol ?? ""}/${e.invoice_number} (${e.invoice_date ?? ""})` : "",
													e.void_reason ? ` • Lý do hủy: ${e.void_reason}` : ""
												]
											}),
											/* @__PURE__ */ b("ul", {
												className: "list-disc pl-5 text-xs",
												children: e.items.map((e) => /* @__PURE__ */ x("li", { children: [
													e.description,
													e.waiting_mode ? ` (${de(e.waiting_mode)})` : "",
													": ",
													E(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ x(l, { children: [!N.row.is_settled && C.permissions.can_settle && /* @__PURE__ */ b(r, {
							type: "button",
							disabled: j,
							onClick: () => void Cn([N.row.trip_id]),
							children: "Chốt cước chuyến này"
						}), /* @__PURE__ */ b(r, {
							type: "button",
							variant: "outline",
							onClick: () => Ne(!1),
							children: "Đóng"
						})] })
					] })
				})
			}),
			/* @__PURE__ */ b(o, {
				open: ot !== null,
				onOpenChange: (e) => !e && F(null),
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ b(c, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ x("form", {
						onSubmit: Tn,
						className: "space-y-3",
						children: [
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "invoice-symbol",
								children: "Ký hiệu hóa đơn"
							}), /* @__PURE__ */ b(f, {
								id: "invoice-symbol",
								value: st,
								onChange: (e) => ct(e.target.value)
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "invoice-number",
								children: "Số hóa đơn"
							}), /* @__PURE__ */ b(f, {
								id: "invoice-number",
								required: !0,
								value: lt,
								onChange: (e) => ut(e.target.value)
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "invoice-date",
								children: "Ngày hóa đơn"
							}), /* @__PURE__ */ b(f, {
								id: "invoice-date",
								type: "date",
								required: !0,
								value: dt,
								onChange: (e) => ft(e.target.value)
							})] }),
							/* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
								type: "button",
								variant: "outline",
								onClick: () => F(null),
								children: "Hủy"
							}), /* @__PURE__ */ b(r, {
								type: "submit",
								disabled: j,
								children: "Lưu hóa đơn"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: pt !== null,
				onOpenChange: (e) => !e && I(null),
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ b(c, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ x("form", {
						onSubmit: Dn,
						className: "space-y-3",
						children: [/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
							htmlFor: "void-reason",
							children: "Lý do hủy bản chốt"
						}), /* @__PURE__ */ b(f, {
							id: "void-reason",
							required: !0,
							value: mt,
							onChange: (e) => ht(e.target.value)
						})] }), /* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
							type: "button",
							variant: "outline",
							onClick: () => I(null),
							children: "Đóng"
						}), /* @__PURE__ */ b(r, {
							type: "submit",
							variant: "destructive",
							disabled: j,
							children: "Xác nhận hủy chốt"
						})] })]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: gt,
				onOpenChange: L,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Thêm nhanh bảng giá cước" }), /* @__PURE__ */ b(c, { children: "Lưu bảng giá cho tuyến của chuyến và tính lại cước tạm tính ngay." })] }), /* @__PURE__ */ x("form", {
						onSubmit: an,
						className: "space-y-3",
						children: [
							R && /* @__PURE__ */ x("div", {
								className: "grid gap-1 rounded-md border bg-muted/30 p-3 text-sm",
								children: [/* @__PURE__ */ x("div", { children: ["Khách hàng #", R.customer_id] }), /* @__PURE__ */ x("div", { children: [
									"Loại xe: ",
									R.vehicle_type,
									" • Tải trọng: ",
									R.tonnage ?? "—",
									" ",
									"tấn"
								] })]
							}),
							/* @__PURE__ */ x("div", {
								className: "grid gap-3 sm:grid-cols-2",
								children: [
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: "add-rate-origin",
										children: "Vùng đi"
									}), /* @__PURE__ */ x("select", {
										id: "add-rate-origin",
										className: S,
										value: z,
										onChange: (e) => St(e.target.value),
										children: [/* @__PURE__ */ b("option", {
											value: "",
											children: "Chọn vùng đi"
										}), C.options.zones.map((e) => /* @__PURE__ */ b("option", {
											value: String(e.id),
											children: e.name
										}, e.id))]
									})] }),
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: "add-rate-destination",
										children: "Vùng đến"
									}), /* @__PURE__ */ x("select", {
										id: "add-rate-destination",
										className: S,
										value: B,
										onChange: (e) => Ct(e.target.value),
										children: [/* @__PURE__ */ b("option", {
											value: "",
											children: "Chọn vùng đến"
										}), C.options.zones.map((e) => /* @__PURE__ */ b("option", {
											value: String(e.id),
											children: e.name
										}, e.id))]
									})] }),
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: "add-rate-cargo-type",
										children: "Loại hàng"
									}), /* @__PURE__ */ x("select", {
										id: "add-rate-cargo-type",
										className: S,
										value: V,
										onChange: (e) => wt(e.target.value),
										children: [/* @__PURE__ */ b("option", {
											value: "GCR",
											children: "GCR (Hàng thường)"
										}), /* @__PURE__ */ b("option", {
											value: "DGR",
											children: "DGR (Hàng nguy hiểm)"
										})]
									})] }),
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: "add-rate-rate-type",
										children: "Loại hình tính cước"
									}), /* @__PURE__ */ b(f, {
										id: "add-rate-rate-type",
										placeholder: "Chuẩn",
										value: H,
										onChange: (e) => Tt(e.target.value)
									})] })
								]
							}),
							Dt && /* @__PURE__ */ b("div", {
								className: "text-xs text-muted-foreground",
								children: "Đang tải bậc giá hiện có..."
							}),
							!Dt && U?.found && /* @__PURE__ */ x("div", {
								className: "rounded-md border bg-muted/30 p-3 text-sm",
								children: [
									/* @__PURE__ */ b("div", {
										className: "font-medium",
										children: "Bậc giá hiện có của tuyến"
									}),
									/* @__PURE__ */ b("ul", {
										className: "mt-1 space-y-1 text-xs",
										children: U.tiers.map((e) => /* @__PURE__ */ x("li", { children: [
											e.vehicle_type ?? "Mọi loại xe",
											" •",
											" ",
											e.tonnage ? `${e.tonnage} tấn` : `${e.from_ton ?? "0"}–${e.to_ton ?? "…"} tấn`,
											" ",
											": ",
											E(e.price)
										] }, e.id))
									}),
									U.notes && /* @__PURE__ */ b("div", {
										className: "mt-1 text-xs text-muted-foreground",
										children: U.notes
									})
								]
							}),
							!Dt && U && !U.found && /* @__PURE__ */ b("div", {
								className: "text-xs text-muted-foreground",
								children: "Chưa có bảng giá hiện có cho tuyến, loại hàng và loại hình này."
							}),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "add-rate-price",
								children: "Đơn giá"
							}), /* @__PURE__ */ b(f, {
								id: "add-rate-price",
								type: "number",
								min: 0,
								required: !0,
								value: bt,
								onChange: (e) => xt(e.target.value)
							})] }),
							/* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
								type: "button",
								variant: "outline",
								onClick: () => L(!1),
								children: "Đóng"
							}), /* @__PURE__ */ b(r, {
								type: "submit",
								disabled: j || !bt.trim(),
								children: "Lưu đơn giá"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: kt,
				onOpenChange: At,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Đổi khu vực hàng loạt" }), /* @__PURE__ */ x(c, { children: [
						"Đổi khu vực cho ",
						O.length,
						" chuyến đang chọn; chuyến đã chốt được giữ nguyên."
					] })] }), /* @__PURE__ */ x("form", {
						onSubmit: on,
						className: "space-y-3",
						children: [/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
							htmlFor: "bulk-area-id",
							children: "Khu vực mới"
						}), /* @__PURE__ */ x("select", {
							id: "bulk-area-id",
							className: S,
							required: !0,
							value: jt,
							onChange: (e) => Mt(e.target.value),
							children: [/* @__PURE__ */ b("option", {
								value: "",
								children: "Chọn khu vực"
							}), C.options.areas.map((e) => /* @__PURE__ */ x("option", {
								value: String(e.id),
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						})] }), /* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
							type: "button",
							variant: "outline",
							onClick: () => At(!1),
							children: "Hủy"
						}), /* @__PURE__ */ b(r, {
							type: "submit",
							disabled: j || !jt || O.length === 0,
							children: "Lưu khu vực"
						})] })]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: Nt,
				onOpenChange: Pt,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Đổi khách hàng hàng loạt" }), /* @__PURE__ */ x(c, { children: [
						"Đổi khách hàng cho ",
						O.length,
						" chuyến đang chọn; đơn hàng ngoài được tính lại cước theo khách mới, chuyến đã chốt được giữ nguyên."
					] })] }), /* @__PURE__ */ x("form", {
						onSubmit: sn,
						className: "space-y-3",
						children: [/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
							htmlFor: "bulk-customer-id",
							children: "Khách hàng mới"
						}), /* @__PURE__ */ x("select", {
							id: "bulk-customer-id",
							className: S,
							required: !0,
							value: Ft,
							onChange: (e) => It(e.target.value),
							children: [/* @__PURE__ */ b("option", {
								value: "",
								children: "Chọn khách hàng"
							}), C.options.bulk_customers.map((e) => /* @__PURE__ */ x("option", {
								value: String(e.id),
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						})] }), /* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
							type: "button",
							variant: "outline",
							onClick: () => Pt(!1),
							children: "Hủy"
						}), /* @__PURE__ */ b(r, {
							type: "submit",
							disabled: j || !Ft || O.length === 0,
							children: "Lưu khách hàng"
						})] })]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: Lt,
				onOpenChange: Rt,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Chỉnh giờ mốc hành trình" }), /* @__PURE__ */ b(c, { children: "Nhập giờ điều chỉnh cho từng mốc cần sửa." })] }), /* @__PURE__ */ x("form", {
						onSubmit: ln,
						className: "space-y-3",
						children: [
							zt.map((e, t) => /* @__PURE__ */ x("div", {
								className: "grid gap-2 rounded-md border p-3 sm:grid-cols-2",
								children: [
									/* @__PURE__ */ b("div", {
										className: "text-sm font-medium sm:col-span-2",
										children: e.label
									}),
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: `checkpoint-adjusted-${e.checkpoint_id}`,
										children: "Giờ điều chỉnh"
									}), /* @__PURE__ */ b(f, {
										id: `checkpoint-adjusted-${e.checkpoint_id}`,
										placeholder: "2026-12-10T08:00:00+07:00",
										value: e.adjusted_at,
										onChange: (e) => Bt((n) => n.map((n, r) => r === t ? {
											...n,
											adjusted_at: e.target.value
										} : n))
									})] }),
									/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
										htmlFor: `checkpoint-km-${e.checkpoint_id}`,
										children: "Số km"
									}), /* @__PURE__ */ b(f, {
										id: `checkpoint-km-${e.checkpoint_id}`,
										value: e.km_reading,
										onChange: (e) => Bt((n) => n.map((n, r) => r === t ? {
											...n,
											km_reading: e.target.value
										} : n))
									})] })
								]
							}, e.checkpoint_id)),
							zt.length === 0 && /* @__PURE__ */ b("div", {
								className: "text-sm text-muted-foreground",
								children: "Chuyến chưa có mốc hành trình."
							}),
							/* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
								type: "button",
								variant: "outline",
								onClick: () => Rt(!1),
								children: "Đóng"
							}), /* @__PURE__ */ b(r, {
								type: "submit",
								disabled: j,
								children: "Lưu giờ mốc"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: Vt,
				onOpenChange: Ht,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ x(d, { children: ["Sửa khách hàng ", N?.customer?.name ?? ""] }), /* @__PURE__ */ b(c, { children: "Cập nhật nhanh thông tin khách hàng của chuyến." })] }), /* @__PURE__ */ x("form", {
						onSubmit: dn,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-name",
								children: "Tên khách hàng"
							}), /* @__PURE__ */ b(f, {
								id: "customer-name",
								required: !0,
								value: W.name,
								onChange: (e) => G((t) => ({
									...t,
									name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-code",
								children: "Mã khách hàng"
							}), /* @__PURE__ */ b(f, {
								id: "customer-code",
								required: !0,
								value: W.code,
								onChange: (e) => G((t) => ({
									...t,
									code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-phone",
								children: "Điện thoại"
							}), /* @__PURE__ */ b(f, {
								id: "customer-phone",
								value: W.phone,
								onChange: (e) => G((t) => ({
									...t,
									phone: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-email",
								children: "Email"
							}), /* @__PURE__ */ b(f, {
								id: "customer-email",
								value: W.email,
								onChange: (e) => G((t) => ({
									...t,
									email: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ b(p, {
									htmlFor: "customer-address",
									children: "Địa chỉ"
								}), /* @__PURE__ */ b(f, {
									id: "customer-address",
									value: W.address,
									onChange: (e) => G((t) => ({
										...t,
										address: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-contact",
								children: "Người liên hệ"
							}), /* @__PURE__ */ b(f, {
								id: "customer-contact",
								value: W.contact_person,
								onChange: (e) => G((t) => ({
									...t,
									contact_person: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-tax",
								children: "Mã số thuế"
							}), /* @__PURE__ */ b(f, {
								id: "customer-tax",
								value: W.tax_code,
								onChange: (e) => G((t) => ({
									...t,
									tax_code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-fuel",
								children: "Phụ phí nhiên liệu (%)"
							}), /* @__PURE__ */ b(f, {
								id: "customer-fuel",
								type: "number",
								step: "0.01",
								value: W.fuel_adjustment_percent,
								onChange: (e) => G((t) => ({
									...t,
									fuel_adjustment_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "customer-cancel",
								children: "Hủy chuyến (%)"
							}), /* @__PURE__ */ b(f, {
								id: "customer-cancel",
								type: "number",
								step: "0.01",
								value: W.cancel_trip_percent,
								onChange: (e) => G((t) => ({
									...t,
									cancel_trip_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x(l, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ b(r, {
									type: "button",
									variant: "outline",
									onClick: () => Ht(!1),
									children: "Đóng"
								}), /* @__PURE__ */ b(r, {
									type: "submit",
									disabled: j,
									children: "Lưu khách hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: Ut,
				onOpenChange: Wt,
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ x(d, { children: ["Sửa đơn hàng ", N?.order?.order_code ?? ""] }), /* @__PURE__ */ b(c, { children: "Cập nhật nhanh thông tin đơn hàng của chuyến." })] }), /* @__PURE__ */ x("form", {
						onSubmit: pn,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-cargo-name",
								children: "Tên hàng"
							}), /* @__PURE__ */ b(f, {
								id: "order-cargo-name",
								value: K.cargo_name,
								onChange: (e) => q((t) => ({
									...t,
									cargo_name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-cargo-type",
								children: "Loại hàng"
							}), /* @__PURE__ */ x("select", {
								id: "order-cargo-type",
								className: S,
								value: K.cargo_type,
								onChange: (e) => q((t) => ({
									...t,
									cargo_type: e.target.value
								})),
								children: [/* @__PURE__ */ b("option", {
									value: "GCR",
									children: "GCR"
								}), /* @__PURE__ */ b("option", {
									value: "DGR",
									children: "DGR"
								})]
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-packages",
								children: "Số kiện"
							}), /* @__PURE__ */ b(f, {
								id: "order-packages",
								type: "number",
								min: 0,
								value: K.total_packages,
								onChange: (e) => q((t) => ({
									...t,
									total_packages: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-weight",
								children: "Tổng trọng lượng"
							}), /* @__PURE__ */ b(f, {
								id: "order-weight",
								type: "number",
								step: "0.01",
								value: K.total_weight,
								onChange: (e) => q((t) => ({
									...t,
									total_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-chargeable",
								children: "Trọng tải tính cước"
							}), /* @__PURE__ */ b(f, {
								id: "order-chargeable",
								type: "number",
								step: "0.01",
								value: K.chargeable_weight,
								onChange: (e) => q((t) => ({
									...t,
									chargeable_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", { children: [/* @__PURE__ */ b(p, {
								htmlFor: "order-planned",
								children: "Giờ đóng hàng"
							}), /* @__PURE__ */ b(f, {
								id: "order-planned",
								value: K.planned_loading_at,
								onChange: (e) => q((t) => ({
									...t,
									planned_loading_at: e.target.value
								}))
							})] }),
							/* @__PURE__ */ x("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ b(p, {
									htmlFor: "order-notes",
									children: "Ghi chú"
								}), /* @__PURE__ */ b(f, {
									id: "order-notes",
									value: K.notes,
									onChange: (e) => q((t) => ({
										...t,
										notes: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ x(l, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ b(r, {
									type: "button",
									variant: "outline",
									onClick: () => Wt(!1),
									children: "Đóng"
								}), /* @__PURE__ */ b(r, {
									type: "submit",
									disabled: j,
									children: "Lưu đơn hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ b(o, {
				open: J !== null,
				onOpenChange: (e) => !e && Y(null),
				children: /* @__PURE__ */ x(s, {
					className: "max-h-[90vh] overflow-y-auto sm:max-w-4xl",
					children: [
						/* @__PURE__ */ x(u, { children: [/* @__PURE__ */ b(d, { children: "Xem trước nhập chuyến hoàn thành" }), /* @__PURE__ */ b(c, { children: "Kiểm tra dòng hợp lệ và dòng lỗi trước khi xác nhận ghi dữ liệu." })] }),
						J && /* @__PURE__ */ x("div", {
							className: "space-y-3",
							children: [/* @__PURE__ */ x("div", {
								className: "text-sm",
								children: [
									"Tổng: ",
									J.preview.total_rows,
									" dòng • Hợp lệ:",
									" ",
									J.preview.valid_count,
									" • Lỗi: ",
									J.preview.error_count
								]
							}), /* @__PURE__ */ b("div", {
								className: "overflow-x-auto rounded-md border",
								children: /* @__PURE__ */ x("table", {
									className: "w-full text-left text-sm",
									children: [/* @__PURE__ */ b("thead", { children: /* @__PURE__ */ x("tr", {
										className: "border-b bg-muted/40",
										children: [
											/* @__PURE__ */ b("th", {
												className: "p-2",
												children: "Dòng"
											}),
											/* @__PURE__ */ b("th", {
												className: "p-2",
												children: "Biển số"
											}),
											/* @__PURE__ */ b("th", {
												className: "p-2",
												children: "Khách hàng"
											}),
											/* @__PURE__ */ b("th", {
												className: "p-2",
												children: "Kết quả"
											})
										]
									}) }), /* @__PURE__ */ b("tbody", { children: J.preview.rows.map((e) => /* @__PURE__ */ x("tr", {
										className: "border-b",
										children: [
											/* @__PURE__ */ b("td", {
												className: "p-2",
												children: e.row_number
											}),
											/* @__PURE__ */ b("td", {
												className: "p-2",
												children: e.plate_number
											}),
											/* @__PURE__ */ b("td", {
												className: "p-2",
												children: e.customer_code
											}),
											/* @__PURE__ */ b("td", {
												className: "p-2",
												children: e.valid ? "Hợp lệ" : `Lỗi: ${e.error ?? "Không hợp lệ"}`
											})
										]
									}, e.row_number)) })]
								})
							})]
						}),
						/* @__PURE__ */ x(l, { children: [/* @__PURE__ */ b(r, {
							type: "button",
							variant: "outline",
							onClick: () => Y(null),
							children: "Đóng"
						}), /* @__PURE__ */ x(r, {
							type: "button",
							disabled: j || !J || J.preview.valid_count === 0,
							onClick: () => void gn(),
							children: [
								"Xác nhận nhập ",
								J?.preview.valid_count ?? 0,
								" chuyến"
							]
						})] })
					]
				})
			})
		]
	});
}
export { fe as default };
