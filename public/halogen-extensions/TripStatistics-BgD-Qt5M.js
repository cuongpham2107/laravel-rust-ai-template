import { Alert as e, AlertDescription as t, AlertTitle as n, Button as r, Card as i, CardContent as a, Dialog as o, DialogContent as s, DialogDescription as c, DialogFooter as l, DialogHeader as u, DialogTitle as d, Input as f, Label as p, StatusBadge as m, Tabs as ee, TabsContent as h, TabsList as te, TabsTrigger as g, toast as _ } from "@halogenhq/react";
import { router as ne } from "@inertiajs/react";
import { useEffect as re, useRef as ie, useState as v } from "react";
import { Fragment as ae, jsx as y, jsxs as b } from "react/jsx-runtime";
// resources/js/pages/Admin/TripStatistics.tsx
var x = "h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50";
function S() {
	let e = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
	return e?.[1] ? decodeURIComponent(e[1]) : void 0;
}
async function C(e, t) {
	let n = await e.text(), r = `${t} (${e.status})`;
	try {
		let e = JSON.parse(n);
		e.message ? r = e.message : e.error && (r = e.error);
	} catch {
		n.trim() && (r = n);
	}
	return r;
}
async function w(e, t) {
	let n = S(), r = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			"Content-Type": "application/json",
			...n ? { "X-XSRF-TOKEN": n } : {}
		},
		body: JSON.stringify(t)
	});
	if (!r.ok) throw Error(await C(r, "Yêu cầu thất bại"));
	return await r.json();
}
async function oe(e, t, n, r) {
	let i = S(), a = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json",
			"Content-Type": "application/json",
			...i ? { "X-XSRF-TOKEN": i } : {}
		},
		body: JSON.stringify(t)
	});
	if (!a.ok) throw Error(await C(a, r));
	let o = await a.blob(), s = URL.createObjectURL(o), c = document.createElement("a");
	c.href = s, c.download = n, document.body.appendChild(c), c.click(), c.remove(), URL.revokeObjectURL(s);
}
async function se(e, t, n) {
	let r = S(), i = new FormData();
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
	if (!a.ok) throw Error(await C(a, n));
	return await a.json();
}
function T(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function ce(e) {
	let t = Number(e ?? 0);
	return Number.isFinite(t) ? `${t.toLocaleString("vi-VN", { maximumFractionDigits: 1 })} km` : String(e ?? "0");
}
function E(e) {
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
	return e === "settled" ? /* @__PURE__ */ y(m, {
		color: "success",
		children: "Đã chốt"
	}) : e === "voided" ? /* @__PURE__ */ y(m, {
		color: "warning",
		children: "Đã hủy chốt"
	}) : /* @__PURE__ */ y(m, {
		color: "gray",
		children: "Chưa chốt"
	});
}
function de(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function D({ props: S }) {
	let [C, D] = v(S.filters.preset), [fe, pe] = v(S.filters.date_from ?? ""), [me, he] = v(S.filters.date_to ?? ""), [ge, _e] = v(S.filters.customer_id ? String(S.filters.customer_id) : ""), [ve, ye] = v(S.filters.area_id ? String(S.filters.area_id) : ""), [be, xe] = v(S.filters.order_type ?? ""), [Se, Ce] = v(S.filters.settlement_status), [we, Te] = v(S.filters.search), [O, Ee] = v([]), [De, Oe] = v(S.filters.customer_id ? String(S.filters.customer_id) : S.options.customers[0] ? String(S.options.customers[0].id) : ""), [ke, Ae] = v(S.options.templates[0]?.key ?? "ASGL"), [je, k] = v(null), [A, j] = v(!1), [Me, M] = v(!1), [N, Ne] = v(null), [Pe, Fe] = v("waits"), [Ie, Le] = v(S.options.fee_types[0] ? String(S.options.fee_types[0].id) : ""), [Re, ze] = v(""), [P, Be] = v("1"), [F, Ve] = v(""), [He, Ue] = v(""), [We, Ge] = v(""), [Ke, I] = v([]), [qe, Je] = v(""), [Ye, Xe] = v(""), [Ze, Qe] = v(""), [$e, et] = v(""), [tt, nt] = v(""), [rt, L] = v(null), [it, at] = v(""), [ot, st] = v(""), [ct, lt] = v(""), [ut, R] = v(null), [dt, ft] = v(""), [pt, z] = v(!1), [mt, ht] = v(null), [B, gt] = v(null), [_t, vt] = v(""), [yt, V] = v(!1), [bt, xt] = v([]), [St, H] = v(!1), [U, W] = v({
		name: "",
		code: "",
		phone: "",
		email: "",
		address: "",
		contact_person: "",
		tax_code: "",
		fuel_adjustment_percent: "",
		cancel_trip_percent: ""
	}), [Ct, G] = v(!1), [K, q] = v({
		cargo_name: "",
		cargo_type: "GCR",
		total_packages: "",
		total_weight: "",
		chargeable_weight: "",
		planned_loading_at: "",
		notes: ""
	}), [J, Y] = v(null), wt = ie(null), Tt = ie(null);
	re(() => {
		D(S.filters.preset), pe(S.filters.date_from ?? ""), he(S.filters.date_to ?? ""), _e(S.filters.customer_id ? String(S.filters.customer_id) : ""), ye(S.filters.area_id ? String(S.filters.area_id) : ""), xe(S.filters.order_type ?? ""), Ce(S.filters.settlement_status), Te(S.filters.search);
	}, [S.filters]);
	function X(e) {
		Ne(e), I(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), Je(e.charge?.base_price ?? ""), Xe(e.charge?.fuel_adjustment_percent ?? "0"), Qe(e.charge?.adjusted_price ?? ""), et(e.charge?.vat_percent ?? "0"), nt(e.charge?.note ?? ""), ze(""), Ue(""), Ve(""), Ge("");
	}
	function Z() {
		ne.reload({ only: ["props"] });
	}
	function Et(e = {}) {
		let t = (t, n) => {
			if (t in e) {
				let n = e[t];
				return n === void 0 ? "" : String(n);
			}
			return n;
		}, n = t("preset", C) || "this_month", r = {
			preset: n,
			settlement_status: t("settlement_status", Se),
			page: t("page", "1") || "1",
			per_page: t("per_page", String(S.pagination.per_page)) || "50"
		};
		if (n === "custom") {
			let e = t("date_from", fe), n = t("date_to", me);
			e && (r.date_from = e), n && (r.date_to = n);
		}
		let i = t("customer_id", ge);
		i && (r.customer_id = i);
		let a = t("area_id", ve);
		a && (r.area_id = a);
		let o = t("order_type", be);
		o && (r.order_type = o);
		let s = t("search", we).trim();
		return s && (r.search = s), r;
	}
	function Q(e = {}) {
		ne.get("/admin/trip-statistics", Et(e), {
			preserveState: !0,
			replace: !0
		});
	}
	function Dt(e) {
		e.preventDefault(), Q({ page: 1 });
	}
	function Ot(e) {
		D(e), e !== "custom" && Q({
			preset: e,
			page: 1
		});
	}
	function kt(e) {
		xe(e), Q({
			order_type: e,
			page: 1
		});
	}
	function At(e) {
		ye(e), Q({
			area_id: e,
			page: 1
		});
	}
	function jt(e) {
		Q({ page: e });
	}
	function Mt(e) {
		Q({
			per_page: e,
			page: 1
		});
	}
	function Nt(e) {
		Ee(e ? S.rows.map((e) => e.trip_id) : []);
	}
	function Pt(e, t) {
		Ee((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function Ft(e) {
		j(!0), k(null);
		try {
			let t = await w(S.urls.trip_detail, { trip_id: e });
			X(t), Fe(t.waits.length > 0 ? "waits" : "fees"), M(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			k(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			j(!1);
		}
	}
	async function It(e) {
		j(!0), k(null);
		try {
			let t = await w(S.urls.trip_detail, { trip_id: e });
			if (X(t), !t.freight_context) {
				k("Chuyến thiếu thông tin tuyến để thêm bảng giá.");
				return;
			}
			ht(e), gt(t.freight_context), vt(""), z(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được thông tin bảng giá.";
			k(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			j(!1);
		}
	}
	async function Lt(e) {
		if (e.preventDefault(), mt && B) {
			if (!B.origin_zone_id || !B.destination_zone_id) k("Chuyến chưa đủ vùng đi/vùng đến để thêm bảng giá.");
			else {
				j(!0), k(null);
				try {
					X(await w(S.urls.add_freight_rate, {
						trip_id: mt,
						customer_id: B.customer_id,
						origin_zone_id: B.origin_zone_id,
						destination_zone_id: B.destination_zone_id,
						vehicle_type: B.vehicle_type,
						unit_price: _t.trim(),
						effective_from: B.effective_from ?? ""
					})), z(!1), Z(), _({
						title: "Đã lưu bảng giá và tính lại cước.",
						status: "success"
					});
				} catch (e) {
					let t = e instanceof Error ? e.message : "Không thể thêm bảng giá cước.";
					k(t), _({
						title: t,
						status: "danger"
					});
				} finally {
					j(!1);
				}
			}
		}
	}
	function Rt() {
		N && (xt(N.checkpoints.map((e) => ({
			checkpoint_id: e.id,
			label: `${e.checkpoint_type}${e.stop_label ? ` · ${e.stop_label}` : ""}`,
			adjusted_at: e.adjusted_at ?? "",
			km_reading: e.km_reading ?? ""
		}))), V(!0));
	}
	async function zt(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				let e = bt.filter((e) => e.adjusted_at.trim() || e.km_reading.trim()).map((e) => ({
					checkpoint_id: e.checkpoint_id,
					adjusted_at: e.adjusted_at.trim() || null,
					km_reading: e.km_reading.trim() || null
				}));
				X(await w(S.urls.save_timestamps, {
					trip_id: N.row.trip_id,
					checkpoints: e
				})), V(!1), Z(), _({
					title: "Đã lưu giờ mốc hành trình.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu giờ mốc.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	function Bt() {
		N?.customer && (W({
			name: N.customer.name,
			code: N.customer.code,
			phone: N.customer.phone ?? "",
			email: N.customer.email ?? "",
			address: N.customer.address ?? "",
			contact_person: N.customer.contact_person ?? "",
			tax_code: N.customer.tax_code ?? "",
			fuel_adjustment_percent: N.customer.fuel_adjustment_percent,
			cancel_trip_percent: N.customer.cancel_trip_percent
		}), H(!0));
	}
	async function Vt(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.edit_customer, {
					trip_id: N.row.trip_id,
					customer_id: N.customer?.id ?? null,
					code: U.code.trim(),
					name: U.name.trim(),
					phone: U.phone.trim() || null,
					email: U.email.trim() || null,
					address: U.address.trim() || null,
					contact_person: U.contact_person.trim() || null,
					tax_code: U.tax_code.trim() || null,
					fuel_adjustment_percent: U.fuel_adjustment_percent.trim() || null,
					cancel_trip_percent: U.cancel_trip_percent.trim() || null
				})), H(!1), Z(), _({
					title: "Đã lưu thông tin khách hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa khách hàng.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	function Ht() {
		N?.order && (q({
			cargo_name: N.order.cargo_name ?? "",
			cargo_type: N.order.cargo_type === "DGR" ? "DGR" : "GCR",
			total_packages: N.order.total_packages == null ? "" : String(N.order.total_packages),
			total_weight: N.order.total_weight ?? "",
			chargeable_weight: N.order.chargeable_weight ?? "",
			planned_loading_at: N.order.planned_loading_at ?? "",
			notes: N.order.notes ?? ""
		}), G(!0));
	}
	async function Ut(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.edit_order, {
					trip_id: N.row.trip_id,
					order_id: N.order?.id ?? null,
					cargo_name: K.cargo_name.trim() || null,
					cargo_type: K.cargo_type,
					total_packages: K.total_packages.trim() ? Number(K.total_packages) : null,
					total_weight: K.total_weight.trim() || null,
					chargeable_weight: K.chargeable_weight.trim() || null,
					planned_loading_at: K.planned_loading_at.trim() || null,
					notes: K.notes.trim() || null
				})), G(!1), Z(), _({
					title: "Đã lưu thông tin đơn hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa đơn hàng.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Wt(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			j(!0), k(null);
			try {
				let e = await se(S.urls.import_packages, t, "Nhập cân kiện đơn hàng thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					k(t);
				}
				_({
					title: `Đã cập nhật cân kiện cho ${e.succeeded} đơn.`,
					status: e.errors.length > 0 ? "warning" : "success"
				}), Z();
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập cân kiện đơn hàng.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Gt(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			j(!0), k(null);
			try {
				let e = await se(S.urls.preview_completed_trips, t, "Xem trước chuyến hoàn thành thất bại");
				Y({
					file: t,
					preview: e
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xem trước chuyến hoàn thành.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Kt() {
		if (J) {
			j(!0), k(null);
			try {
				let e = await se(S.urls.import_trips, J.file, "Nhập chuyến hoàn thành thất bại");
				if (e.errors.length > 0) {
					let t = e.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					k(t);
				}
				Y(null), Z(), _({
					title: `Đã nhập ${e.succeeded} chuyến hoàn thành.`,
					status: e.errors.length > 0 ? "warning" : "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập chuyến hoàn thành.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function qt(e, t) {
		if (t) {
			j(!0), k(null);
			try {
				X(await w(S.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Z(), _({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Jt(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.save_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: null,
					fee_type_id: Number(Ie),
					stop_id: Re ? Number(Re) : null,
					quantity: P.trim() ? P.trim() : null,
					unit_price: F.trim() ? F.trim() : null,
					amount: He.trim() || "0",
					note: We.trim() || null
				})), Z(), _({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Yt(e) {
		if (N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.delete_manual_fee, {
					trip_id: N.row.trip_id,
					fee_id: e
				})), Z(), _({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Xt(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.save_notes, {
					trip_id: N.row.trip_id,
					notes: Ke.map((e) => ({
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
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Zt(e) {
		if (e.preventDefault(), N) {
			j(!0), k(null);
			try {
				X(await w(S.urls.override_amounts, {
					trip_id: N.row.trip_id,
					base_price: qe.trim() || null,
					fuel_adjustment_percent: Ye.trim() || null,
					adjusted_price: Ze.trim() || null,
					vat_percent: $e.trim() || null,
					note: tt.trim() || null
				})), Z(), _({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function Qt(e) {
		j(!0), k(null);
		try {
			X(await w(S.urls.recalculate, { trip_id: e })), Z(), _({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			k(t), _({
				title: t,
				status: "danger"
			});
		} finally {
			j(!1);
		}
	}
	async function $t(e) {
		if (e.length !== 0) {
			j(!0), k(null);
			try {
				let t = await w(S.urls.settle_batch, { trip_ids: e });
				if (Z(), N && e.includes(N.row.trip_id) && X(await w(S.urls.trip_detail, { trip_id: N.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					k(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), _({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else _({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	function en(e) {
		e.active_settlement_id && (L(e.active_settlement_id), at(e.invoice_symbol ?? ""), st(e.invoice_number ?? ""), lt(e.invoice_date ?? S.filters.date_to ?? "2026-12-25"));
	}
	async function tn(e) {
		if (e.preventDefault(), rt) {
			j(!0), k(null);
			try {
				await w(S.urls.attach_invoice, {
					settlement_id: rt,
					invoice_symbol: it.trim() || null,
					invoice_number: ot.trim(),
					invoice_date: ct
				}), L(null), Z(), _({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	function nn(e) {
		e.active_settlement_id && (R(e.active_settlement_id), ft(""));
	}
	async function rn(e) {
		if (e.preventDefault(), ut) {
			j(!0), k(null);
			try {
				await w(S.urls.void_settlement, {
					settlement_id: ut,
					reason: dt
				}), R(null), Z(), _({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function an() {
		let e = De ? Number(De) : S.rows.find((e) => O.includes(e.trip_id))?.customer_id;
		if (!e) k("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (O.length === 0) k("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			j(!0), k(null);
			try {
				await oe(S.urls.export_statement, {
					customer_id: e,
					template: ke,
					trip_ids: O
				}, `bang-ke-${ke.toLowerCase()}.xlsx`, "Xuất bảng kê thất bại"), _({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	async function on() {
		if (O.length === 0) k("Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.");
		else {
			j(!0), k(null);
			try {
				await oe(S.urls.export_trips, { trip_ids: O }, "tong-hop-chuyen.xlsx", "Xuất tổng hợp chuyến thất bại"), _({
					title: "Đã tải xuống file tổng hợp chuyến .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất tổng hợp chuyến.";
				k(t), _({
					title: t,
					status: "danger"
				});
			} finally {
				j(!1);
			}
		}
	}
	let $ = !N || N.row.is_settled || !S.permissions.can_edit, sn = S.rows.length > 0 && O.length === S.rows.length;
	return /* @__PURE__ */ b("div", {
		className: "space-y-5",
		children: [
			je && /* @__PURE__ */ b(e, {
				variant: "destructive",
				children: [/* @__PURE__ */ y(n, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ y(t, { children: je })]
			}),
			/* @__PURE__ */ y(i, { children: /* @__PURE__ */ b(a, {
				className: "space-y-3 p-4",
				children: [
					/* @__PURE__ */ b("div", {
						className: "flex flex-wrap items-center justify-between gap-3",
						children: [/* @__PURE__ */ y("div", {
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
							].map((e) => /* @__PURE__ */ y("button", {
								type: "button",
								onClick: () => Ot(e.key),
								className: `rounded-full px-3 py-1 text-xs font-medium transition ${C === e.key ? "bg-primary text-primary-foreground shadow-xs" : "border border-border bg-background text-muted-foreground hover:text-foreground"}`,
								children: e.label
							}, e.key))
						}), /* @__PURE__ */ b("div", {
							className: "flex flex-wrap items-center gap-3 text-xs text-muted-foreground",
							children: [
								/* @__PURE__ */ b("span", { children: [
									/* @__PURE__ */ y("b", {
										className: "font-semibold text-foreground",
										children: S.summary.total_trips.toLocaleString("vi-VN")
									}),
									" ",
									"chuyến"
								] }),
								/* @__PURE__ */ y("span", { children: /* @__PURE__ */ y("b", {
									className: "font-semibold text-foreground",
									children: ce(S.summary.total_km)
								}) }),
								/* @__PURE__ */ b("span", { children: [
									"Chưa chốt:",
									" ",
									/* @__PURE__ */ y("b", {
										className: "font-semibold text-foreground",
										children: S.summary.unsettled_count
									})
								] }),
								/* @__PURE__ */ b("span", { children: [
									"Tổng cước:",
									" ",
									/* @__PURE__ */ y("b", {
										className: "font-semibold text-sky-700",
										children: T(S.summary.total_amount)
									})
								] })
							]
						})]
					}),
					/* @__PURE__ */ y("div", {
						className: "flex flex-wrap items-center gap-2 border-t pt-3",
						children: [
							{
								key: "HHHK",
								label: "HHHK (Hàng không)",
								count: S.tab_counts.HHHK ?? 0
							},
							{
								key: "external",
								label: "Hàng ngoài",
								count: S.tab_counts.external ?? 0
							},
							{
								key: "empty",
								label: "Xe không hàng",
								count: S.tab_counts.empty ?? 0
							}
						].map((e) => /* @__PURE__ */ b("button", {
							type: "button",
							onClick: () => kt(e.key),
							className: `inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition ${be === e.key ? "bg-slate-800 text-white shadow-xs" : "bg-muted/60 text-muted-foreground hover:text-foreground"}`,
							children: [/* @__PURE__ */ y("span", { children: e.label }), /* @__PURE__ */ y("span", {
								className: `rounded-full px-1.5 py-0.5 text-[10px] leading-none ${be === e.key ? "bg-white/20" : "bg-background"}`,
								children: e.count.toLocaleString("vi-VN")
							})]
						}, e.key))
					}),
					S.area_counts.length > 0 && /* @__PURE__ */ b("div", {
						className: "flex flex-wrap items-center gap-2 text-xs",
						children: [/* @__PURE__ */ y("span", {
							className: "text-muted-foreground",
							children: "Khu vực:"
						}), S.area_counts.map((e) => {
							let t = ve === String(e.id);
							return /* @__PURE__ */ b("button", {
								type: "button",
								title: t ? "Bỏ lọc khu vực" : `Chỉ hiện chuyến khu vực ${e.label}`,
								onClick: () => At(t ? "" : String(e.id)),
								className: `inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-xs font-medium transition ${t ? "bg-sky-100 text-sky-800 ring-1 ring-sky-500" : "bg-muted/60 text-muted-foreground hover:text-foreground"}`,
								children: [/* @__PURE__ */ y("span", { children: e.label }), /* @__PURE__ */ y("span", {
									className: "rounded-full bg-background px-1.5 py-0.5 text-[10px] leading-none text-muted-foreground",
									children: e.count
								})]
							}, e.id);
						})]
					}),
					/* @__PURE__ */ b("form", {
						onSubmit: Dt,
						className: "grid gap-2 border-t pt-3 md:grid-cols-3 lg:grid-cols-6",
						children: [
							C === "custom" && /* @__PURE__ */ b(ae, { children: [/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-date-from",
								children: "Từ ngày"
							}), /* @__PURE__ */ y(f, {
								id: "filter-date-from",
								type: "date",
								value: fe,
								onChange: (e) => pe(e.target.value)
							})] }), /* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-date-to",
								children: "Đến ngày"
							}), /* @__PURE__ */ y(f, {
								id: "filter-date-to",
								type: "date",
								value: me,
								onChange: (e) => he(e.target.value)
							})] })] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-customer",
								children: "Khách hàng"
							}), /* @__PURE__ */ b("select", {
								id: "filter-customer",
								className: x,
								value: ge,
								onChange: (e) => _e(e.target.value),
								children: [/* @__PURE__ */ y("option", {
									value: "",
									children: "Tất cả khách hàng"
								}), S.options.customers.map((e) => /* @__PURE__ */ b("option", {
									value: String(e.id),
									children: [
										e.code,
										" - ",
										e.name
									]
								}, e.id))]
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-area",
								children: "Khu vực"
							}), /* @__PURE__ */ b("select", {
								id: "filter-area",
								className: x,
								value: ve,
								onChange: (e) => ye(e.target.value),
								children: [/* @__PURE__ */ y("option", {
									value: "",
									children: "Tất cả khu vực"
								}), S.options.areas.map((e) => /* @__PURE__ */ y("option", {
									value: String(e.id),
									children: e.name
								}, e.id))]
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-settlement-status",
								children: "Trạng thái chốt"
							}), /* @__PURE__ */ b("select", {
								id: "filter-settlement-status",
								className: x,
								value: Se,
								onChange: (e) => Ce(e.target.value),
								children: [
									/* @__PURE__ */ y("option", {
										value: "all",
										children: "Tất cả"
									}),
									/* @__PURE__ */ y("option", {
										value: "unsettled",
										children: "Chưa chốt"
									}),
									/* @__PURE__ */ y("option", {
										value: "settled",
										children: "Đã chốt"
									}),
									/* @__PURE__ */ y("option", {
										value: "voided",
										children: "Đã hủy chốt"
									})
								]
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "filter-search",
								children: "Tìm kiếm"
							}), /* @__PURE__ */ y(f, {
								id: "filter-search",
								placeholder: "Mã đơn, biển số, khách hàng...",
								value: we,
								onChange: (e) => Te(e.target.value)
							})] }),
							/* @__PURE__ */ y("div", {
								className: "flex items-end",
								children: /* @__PURE__ */ y(r, {
									type: "submit",
									disabled: A,
									children: "Lọc"
								})
							})
						]
					}),
					/* @__PURE__ */ b("div", {
						className: "flex flex-wrap items-end gap-3 border-t pt-4",
						children: [
							S.permissions.can_settle && /* @__PURE__ */ b(r, {
								type: "button",
								disabled: A || O.length === 0,
								onClick: () => void $t(O),
								children: [
									"Chốt cước đã chọn (",
									O.length,
									")"
								]
							}),
							/* @__PURE__ */ b("div", {
								className: "w-56",
								children: [/* @__PURE__ */ y(p, {
									htmlFor: "export-customer",
									children: "Khách hàng xuất bảng kê"
								}), /* @__PURE__ */ b("select", {
									id: "export-customer",
									className: x,
									value: De,
									onChange: (e) => Oe(e.target.value),
									children: [/* @__PURE__ */ y("option", {
										value: "",
										children: "Chọn khách hàng"
									}), S.options.customers.map((e) => /* @__PURE__ */ b("option", {
										value: String(e.id),
										children: [
											e.code,
											" - ",
											e.name
										]
									}, e.id))]
								})]
							}),
							/* @__PURE__ */ b("div", {
								className: "w-48",
								children: [/* @__PURE__ */ y(p, {
									htmlFor: "export-template",
									children: "Mẫu bảng kê"
								}), /* @__PURE__ */ y("select", {
									id: "export-template",
									className: x,
									value: ke,
									onChange: (e) => Ae(e.target.value),
									children: S.options.templates.map((e) => /* @__PURE__ */ y("option", {
										value: e.key,
										children: e.label
									}, e.key))
								})]
							}),
							/* @__PURE__ */ y(r, {
								type: "button",
								variant: "outline",
								disabled: A || O.length === 0,
								onClick: () => void an(),
								children: "Xuất bảng kê (.xlsx)"
							}),
							/* @__PURE__ */ y(r, {
								type: "button",
								variant: "outline",
								disabled: A || O.length === 0,
								onClick: () => void on(),
								children: "Xuất tổng hợp chuyến (.xlsx)"
							}),
							S.permissions.can_edit && /* @__PURE__ */ b(ae, { children: [
								/* @__PURE__ */ y("input", {
									ref: wt,
									type: "file",
									accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
									className: "hidden",
									"aria-label": "Tệp Excel cân kiện",
									onChange: (e) => void Wt(e)
								}),
								/* @__PURE__ */ y(r, {
									type: "button",
									variant: "outline",
									disabled: A,
									onClick: () => wt.current?.click(),
									children: "Import cân kiện"
								}),
								/* @__PURE__ */ y("input", {
									ref: Tt,
									type: "file",
									accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
									className: "hidden",
									"aria-label": "Tệp Excel chuyến hoàn thành",
									onChange: (e) => void Gt(e)
								}),
								/* @__PURE__ */ y(r, {
									type: "button",
									variant: "outline",
									disabled: A,
									onClick: () => Tt.current?.click(),
									children: "Nhập chuyến hoàn thành"
								})
							] })
						]
					})
				]
			}) }),
			/* @__PURE__ */ y(i, { children: /* @__PURE__ */ b(a, {
				className: "p-0",
				children: [/* @__PURE__ */ y("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ b("table", {
						className: "w-full min-w-[1400px] border-collapse text-xs",
						children: [/* @__PURE__ */ b("thead", { children: [/* @__PURE__ */ b("tr", {
							className: "bg-slate-800 text-[10px] font-bold uppercase tracking-wide text-white",
							children: [
								/* @__PURE__ */ y("th", {
									colSpan: 7,
									className: "border-r border-white/20 px-2 py-1.5 text-center",
									children: "1. THÔNG TIN CHUYẾN & HÀNH TRÌNH"
								}),
								/* @__PURE__ */ y("th", {
									colSpan: 4,
									className: "border-r border-white/20 px-2 py-1.5 text-center",
									children: "2. 4 MỐC THỜI GIAN THỰC TẾ"
								}),
								/* @__PURE__ */ y("th", {
									colSpan: 9,
									className: "px-2 py-1.5 text-center",
									children: "3. CƯỚC & CHỐT BẢNG KÊ"
								})
							]
						}), /* @__PURE__ */ b("tr", {
							className: "whitespace-nowrap border-b bg-muted/50 text-left text-[11px] font-semibold uppercase tracking-wide",
							children: [
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: /* @__PURE__ */ b("label", {
										className: "inline-flex items-center gap-1.5",
										children: [/* @__PURE__ */ y("input", {
											type: "checkbox",
											"aria-label": "Chọn tất cả chuyến",
											checked: sn,
											onChange: (e) => Nt(e.target.checked)
										}), /* @__PURE__ */ y("span", { children: "STT" })]
									})
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Mã đơn / Chuyến"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "BSX"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Ngày"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Hành trình"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-center",
									children: "Khu vực"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Khách hàng"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG đóng hàng (A)"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG xe chạy (B)"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG đến (C)"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-center",
									children: "TG hạ hàng (D)"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Cước gốc"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Sau NL"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Phí chờ"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Phí khác"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "VAT"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Tổng cộng"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Trạng thái chốt"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5",
									children: "Hóa đơn"
								}),
								/* @__PURE__ */ y("th", {
									className: "px-2 py-1.5 text-right",
									children: "Thao tác"
								})
							]
						})] }), /* @__PURE__ */ y("tbody", { children: S.rows.length === 0 ? /* @__PURE__ */ y("tr", { children: /* @__PURE__ */ y("td", {
							colSpan: 20,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : S.rows.map((e, t) => /* @__PURE__ */ b("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 whitespace-nowrap",
									children: /* @__PURE__ */ b("div", {
										className: "flex items-center gap-1.5",
										children: [/* @__PURE__ */ y("input", {
											type: "checkbox",
											"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
											checked: O.includes(e.trip_id),
											onChange: (t) => Pt(e.trip_id, t.target.checked)
										}), /* @__PURE__ */ y("span", {
											className: "font-mono text-muted-foreground",
											children: S.pagination.from + t
										})]
									})
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 font-medium whitespace-nowrap",
									children: [/* @__PURE__ */ y("div", { children: e.order_code ?? e.trip_code }), e.order_code && /* @__PURE__ */ y("div", {
										className: "text-[10px] text-muted-foreground",
										children: e.trip_code
									})]
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 font-mono whitespace-nowrap",
									children: e.plate_number ?? "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 whitespace-nowrap",
									children: e.run_date ?? "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "max-w-48 truncate px-2 py-1.5",
									title: e.journey ?? "",
									children: e.journey ?? "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-center",
									children: e.area_name ? /* @__PURE__ */ y(m, {
										color: "info",
										children: e.area_name
									}) : "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "max-w-36 truncate px-2 py-1.5 font-medium",
									title: e.customer_name,
									children: e.customer_name || "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_a ?? "",
									children: E(e.time_a)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_b ?? "",
									children: E(e.time_b)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_c ?? "",
									children: E(e.time_c)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-center font-mono text-[11px] whitespace-nowrap",
									title: e.time_d ?? "",
									children: E(e.time_d)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: e.base_price ? T(e.base_price) : "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: e.adjusted_price ? T(e.adjusted_price) : "—"
								}),
								/* @__PURE__ */ b("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: [/* @__PURE__ */ y("div", { children: T(e.waiting_fee) }), e.missing_waiting_mode_count > 0 && !e.is_settled && /* @__PURE__ */ y("span", {
										className: "text-[10px] text-amber-600",
										children: "Thiếu kiểu chờ"
									})]
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: T(e.other_fees_total)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right font-mono whitespace-nowrap",
									children: T(e.vat_amount)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right font-mono font-bold whitespace-nowrap",
									children: T(e.total)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 whitespace-nowrap",
									children: ue(e.settlement_status)
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-[11px] whitespace-nowrap",
									children: e.invoice_number ? `${e.invoice_symbol ? `${e.invoice_symbol}/` : ""}${e.invoice_number}` : "—"
								}),
								/* @__PURE__ */ y("td", {
									className: "px-2 py-1.5 text-right whitespace-nowrap",
									children: /* @__PURE__ */ b("div", {
										className: "flex justify-end gap-1",
										children: [
											/* @__PURE__ */ y(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => void Ft(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && S.permissions.can_edit && e.missing_freight_rate && /* @__PURE__ */ y(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												disabled: A,
												onClick: () => void It(e.trip_id),
												children: "Thêm bảng giá"
											}),
											!e.is_settled && S.permissions.can_settle && /* @__PURE__ */ y(r, {
												type: "button",
												size: "sm",
												disabled: A,
												onClick: () => void $t([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && S.permissions.can_attach_invoice && /* @__PURE__ */ y(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => en(e),
												children: "Hóa đơn"
											}),
											e.is_settled && S.permissions.can_void && /* @__PURE__ */ y(r, {
												type: "button",
												size: "sm",
												variant: "destructive",
												onClick: () => nn(e),
												children: "Hủy chốt"
											})
										]
									})
								})
							]
						}, e.trip_id)) })]
					})
				}), S.pagination.total > 0 && /* @__PURE__ */ b("div", {
					className: "flex flex-wrap items-center justify-between gap-2 border-t px-3 py-2 text-xs text-muted-foreground",
					children: [/* @__PURE__ */ b("span", { children: [
						"Hiển thị ",
						S.pagination.from,
						"–",
						S.pagination.to,
						" /",
						" ",
						/* @__PURE__ */ y("b", {
							className: "font-semibold text-foreground",
							children: S.pagination.total.toLocaleString("vi-VN")
						}),
						" ",
						"chuyến"
					] }), /* @__PURE__ */ b("div", {
						className: "flex flex-wrap items-center gap-1.5",
						children: [
							/* @__PURE__ */ y("select", {
								"aria-label": "Số dòng mỗi trang",
								className: "h-8 rounded-md border border-input bg-background px-2 text-xs",
								value: S.pagination.per_page,
								onChange: (e) => Mt(Number(e.target.value)),
								children: [
									25,
									50,
									100,
									200
								].map((e) => /* @__PURE__ */ b("option", {
									value: e,
									children: [e, " / trang"]
								}, e))
							}),
							/* @__PURE__ */ y("button", {
								type: "button",
								className: "rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40",
								disabled: S.pagination.current_page <= 1,
								onClick: () => jt(S.pagination.current_page - 1),
								children: "Trước"
							}),
							le(S.pagination.current_page, S.pagination.last_page).map((e, t) => e === null ? /* @__PURE__ */ y("span", {
								className: "px-1",
								children: "…"
							}, `gap-${t}`) : /* @__PURE__ */ y("button", {
								type: "button",
								className: `min-w-7 rounded-md px-2 py-1 font-mono text-xs transition ${e === S.pagination.current_page ? "bg-primary font-semibold text-primary-foreground" : "border border-border bg-background hover:bg-accent"}`,
								onClick: () => jt(e),
								children: e
							}, e)),
							/* @__PURE__ */ y("button", {
								type: "button",
								className: "rounded-md border border-border bg-background px-2.5 py-1 text-xs hover:bg-accent disabled:opacity-40",
								disabled: S.pagination.current_page >= S.pagination.last_page,
								onClick: () => jt(S.pagination.current_page + 1),
								children: "Sau"
							})
						]
					})]
				})]
			}) }),
			/* @__PURE__ */ y(o, {
				open: Me,
				onOpenChange: M,
				children: /* @__PURE__ */ y(s, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: N && /* @__PURE__ */ b(ae, { children: [
						/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ b(d, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ b("span", { children: ["Chi tiết cước chuyến ", N.row.order_code ?? N.row.trip_code] }), ue(N.row.settlement_status)]
						}), /* @__PURE__ */ b(c, { children: [
							N.row.customer_name,
							" • Biển số ",
							N.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							T(N.row.total)
						] })] }),
						/* @__PURE__ */ b("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ b("div", { children: [
								/* @__PURE__ */ b("span", { children: ["Cước điều chỉnh: ", T(N.charge?.adjusted_price)] }),
								/* @__PURE__ */ y("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ b("span", { children: ["Phí chờ: ", T(N.charge?.waiting_fee)] }),
								/* @__PURE__ */ y("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ b("span", { children: ["Phí khác: ", T(N.charge?.other_fees_total)] }),
								/* @__PURE__ */ y("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ b("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", T(N.charge?.total)]
								})
							] }), /* @__PURE__ */ b("div", {
								className: "flex flex-wrap items-center justify-end gap-2",
								children: [
									/* @__PURE__ */ y(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: A || $,
										onClick: Rt,
										children: "Sửa giờ mốc"
									}),
									/* @__PURE__ */ y(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: A || $ || !N.customer,
										onClick: Bt,
										children: "Sửa khách hàng"
									}),
									/* @__PURE__ */ y(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: A || $ || !N.order,
										onClick: Ht,
										children: "Sửa đơn hàng"
									}),
									N.row.missing_freight_rate && /* @__PURE__ */ y(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: A || $,
										onClick: () => void It(N.row.trip_id),
										children: "Thêm bảng giá"
									}),
									/* @__PURE__ */ y(r, {
										type: "button",
										size: "sm",
										variant: "outline",
										disabled: A || $,
										onClick: () => void Qt(N.row.trip_id),
										children: "Tính lại cước"
									})
								]
							})]
						}),
						/* @__PURE__ */ b(ee, {
							value: Pe,
							onValueChange: (e) => e && Fe(e),
							children: [
								/* @__PURE__ */ b(te, { children: [
									/* @__PURE__ */ b(g, {
										value: "waits",
										children: [
											"Giờ chờ (",
											N.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ b(g, {
										value: "fees",
										children: [
											"Phí khác (",
											N.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ b(g, {
										value: "notes",
										children: [
											"Phiếu giao (",
											N.notes.length,
											")"
										]
									}),
									/* @__PURE__ */ y(g, {
										value: "override",
										children: "Sửa tay giá"
									}),
									/* @__PURE__ */ b(g, {
										value: "settlements",
										children: [
											"Lịch sử chốt (",
											N.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ y(h, {
									value: "waits",
									className: "space-y-3 pt-3",
									children: N.waits.length === 0 ? /* @__PURE__ */ y("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có dữ liệu giờ chờ."
									}) : N.waits.map((e) => /* @__PURE__ */ b("div", {
										className: "flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-sm",
										children: [/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y("div", {
											className: "font-medium",
											children: e.stop_label
										}), /* @__PURE__ */ b("div", {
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
												e.unit_price ? T(e.unit_price) : "-"
											]
										})] }), /* @__PURE__ */ b("div", {
											className: "w-48",
											children: [/* @__PURE__ */ b(p, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ b("select", {
												id: `wait-mode-${e.id}`,
												className: x,
												disabled: A || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void qt(e.id, t.target.value),
												children: [
													/* @__PURE__ */ y("option", {
														value: "",
														children: "-- Chọn kiểu chờ --"
													}),
													/* @__PURE__ */ y("option", {
														value: "normal",
														children: "Thông thường"
													}),
													/* @__PURE__ */ y("option", {
														value: "engine_on",
														children: "Nổ máy"
													}),
													/* @__PURE__ */ y("option", {
														value: "engine_off",
														children: "Không nổ máy"
													})
												]
											})]
										})]
									}, e.id))
								}),
								/* @__PURE__ */ b(h, {
									value: "fees",
									className: "space-y-4 pt-3",
									children: [/* @__PURE__ */ y("div", {
										className: "space-y-2",
										children: N.fees.map((e) => /* @__PURE__ */ b("div", {
											className: "flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm",
											children: [/* @__PURE__ */ b("div", { children: [
												/* @__PURE__ */ y("span", {
													className: "font-medium",
													children: e.fee_type_name
												}),
												" ",
												/* @__PURE__ */ y(m, {
													color: e.is_auto ? "info" : "gray",
													children: e.is_auto ? "Tự động" : "Nhập tay"
												}),
												e.stop_label && /* @__PURE__ */ b("span", {
													className: "ml-2 text-xs text-muted-foreground",
													children: [
														"(",
														e.stop_label,
														")"
													]
												}),
												e.note && /* @__PURE__ */ y("div", {
													className: "text-xs text-muted-foreground",
													children: e.note
												})
											] }), /* @__PURE__ */ b("div", {
												className: "flex items-center gap-2",
												children: [/* @__PURE__ */ y("span", {
													className: "font-medium",
													children: T(e.amount)
												}), !e.is_auto && /* @__PURE__ */ y(r, {
													type: "button",
													size: "sm",
													variant: "destructive",
													disabled: A || $,
													onClick: () => void Yt(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ b("form", {
										onSubmit: Jt,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ y("select", {
												id: "manual-fee-type",
												className: x,
												disabled: A || $,
												value: Ie,
												onChange: (e) => Le(e.target.value),
												children: S.options.fee_types.map((e) => /* @__PURE__ */ y("option", {
													value: String(e.id),
													children: e.name
												}, e.id))
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-stop",
												children: "Điểm dừng"
											}), /* @__PURE__ */ b("select", {
												id: "manual-fee-stop",
												className: x,
												disabled: A || $,
												value: Re,
												onChange: (e) => ze(e.target.value),
												children: [/* @__PURE__ */ y("option", {
													value: "",
													children: "Toàn chuyến"
												}), N.stops.map((e) => /* @__PURE__ */ y("option", {
													value: String(e.id),
													children: e.label
												}, e.id))]
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-qty",
												children: "Số lượng"
											}), /* @__PURE__ */ y(f, {
												id: "manual-fee-qty",
												type: "number",
												step: "0.01",
												disabled: A || $,
												value: P,
												onChange: (e) => Be(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ y(f, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: A || $,
												value: F,
												onChange: (e) => Ve(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ y(f, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: A || $,
												value: He,
												onChange: (e) => Ue(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ y(f, {
												id: "manual-fee-note",
												disabled: A || $,
												value: We,
												onChange: (e) => Ge(e.target.value)
											})] }),
											/* @__PURE__ */ y("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ y(r, {
													type: "submit",
													disabled: A || $ || !Ie,
													children: "Thêm phí tay"
												})
											})
										]
									})]
								}),
								/* @__PURE__ */ y(h, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ b("form", {
										onSubmit: Xt,
										className: "space-y-3",
										children: [Ke.map((e, t) => /* @__PURE__ */ b("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ b(p, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ y(f, {
													id: `note-num-${t}`,
													disabled: A || $,
													value: e.number,
													onChange: (e) => I((n) => n.map((n, r) => r === t ? {
														...n,
														number: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
													htmlFor: `note-actual-${t}`,
													children: "Kg thực tế"
												}), /* @__PURE__ */ y(f, {
													id: `note-actual-${t}`,
													type: "number",
													step: "0.01",
													disabled: A || $,
													value: e.actual_kg,
													onChange: (e) => I((n) => n.map((n, r) => r === t ? {
														...n,
														actual_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
													htmlFor: `note-charge-${t}`,
													children: "Kg tính cước"
												}), /* @__PURE__ */ y(f, {
													id: `note-charge-${t}`,
													type: "number",
													step: "0.01",
													disabled: A || $,
													value: e.chargeable_kg,
													onChange: (e) => I((n) => n.map((n, r) => r === t ? {
														...n,
														chargeable_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ y("div", {
													className: "flex items-end",
													children: /* @__PURE__ */ y(r, {
														type: "button",
														variant: "destructive",
														size: "sm",
														disabled: A || $,
														onClick: () => I((e) => e.filter((e, n) => n !== t)),
														children: "Bỏ dòng"
													})
												})
											]
										}, t)), /* @__PURE__ */ b("div", {
											className: "flex gap-2",
											children: [/* @__PURE__ */ y(r, {
												type: "button",
												variant: "outline",
												disabled: A || $,
												onClick: () => I((e) => [...e, {
													number: "",
													actual_kg: "",
													chargeable_kg: ""
												}]),
												children: "Thêm dòng phiếu"
											}), /* @__PURE__ */ y(r, {
												type: "submit",
												disabled: A || $,
												children: "Lưu phiếu giao"
											})]
										})]
									})
								}),
								/* @__PURE__ */ y(h, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ b("form", {
										onSubmit: Zt,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ y(f, {
												id: "override-base",
												type: "number",
												disabled: A || $,
												value: qe,
												onChange: (e) => Je(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ y(f, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: A || $,
												value: Ye,
												onChange: (e) => Xe(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ y(f, {
												id: "override-adjusted",
												type: "number",
												disabled: A || $,
												value: Ze,
												onChange: (e) => Qe(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ y(f, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: A || $,
												value: $e,
												onChange: (e) => et(e.target.value)
											})] }),
											/* @__PURE__ */ b("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ y(p, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ y(f, {
													id: "override-note",
													disabled: A || $,
													value: tt,
													onChange: (e) => nt(e.target.value)
												})]
											}),
											/* @__PURE__ */ y("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ y(r, {
													type: "submit",
													disabled: A || $,
													children: "Lưu điều chỉnh tay"
												})
											})
										]
									})
								}),
								/* @__PURE__ */ y(h, {
									value: "settlements",
									className: "space-y-3 pt-3",
									children: N.settlements.length === 0 ? /* @__PURE__ */ y("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có bản chốt nào."
									}) : N.settlements.map((e) => /* @__PURE__ */ b("div", {
										className: "space-y-2 rounded-md border p-3 text-sm",
										children: [
											/* @__PURE__ */ b("div", {
												className: "flex flex-wrap items-center justify-between gap-2",
												children: [/* @__PURE__ */ b("div", {
													className: "font-medium",
													children: [
														"Bản chốt #",
														e.id,
														" • ",
														T(e.total)
													]
												}), /* @__PURE__ */ y(m, {
													color: e.voided_at ? "warning" : "success",
													children: e.voided_at ? "Đã hủy" : "Hiệu lực"
												})]
											}),
											/* @__PURE__ */ b("div", {
												className: "text-xs text-muted-foreground",
												children: [
													"Chốt lúc: ",
													e.settled_at,
													e.settled_by_name ? ` bởi ${e.settled_by_name}` : "",
													e.invoice_number ? ` • Hóa đơn: ${e.invoice_symbol ?? ""}/${e.invoice_number} (${e.invoice_date ?? ""})` : "",
													e.void_reason ? ` • Lý do hủy: ${e.void_reason}` : ""
												]
											}),
											/* @__PURE__ */ y("ul", {
												className: "list-disc pl-5 text-xs",
												children: e.items.map((e) => /* @__PURE__ */ b("li", { children: [
													e.description,
													e.waiting_mode ? ` (${de(e.waiting_mode)})` : "",
													": ",
													T(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ b(l, { children: [!N.row.is_settled && S.permissions.can_settle && /* @__PURE__ */ y(r, {
							type: "button",
							disabled: A,
							onClick: () => void $t([N.row.trip_id]),
							children: "Chốt cước chuyến này"
						}), /* @__PURE__ */ y(r, {
							type: "button",
							variant: "outline",
							onClick: () => M(!1),
							children: "Đóng"
						})] })
					] })
				})
			}),
			/* @__PURE__ */ y(o, {
				open: rt !== null,
				onOpenChange: (e) => !e && L(null),
				children: /* @__PURE__ */ b(s, { children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ y(d, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ y(c, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ b("form", {
					onSubmit: tn,
					className: "space-y-3",
					children: [
						/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
							htmlFor: "invoice-symbol",
							children: "Ký hiệu hóa đơn"
						}), /* @__PURE__ */ y(f, {
							id: "invoice-symbol",
							value: it,
							onChange: (e) => at(e.target.value)
						})] }),
						/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
							htmlFor: "invoice-number",
							children: "Số hóa đơn"
						}), /* @__PURE__ */ y(f, {
							id: "invoice-number",
							required: !0,
							value: ot,
							onChange: (e) => st(e.target.value)
						})] }),
						/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
							htmlFor: "invoice-date",
							children: "Ngày hóa đơn"
						}), /* @__PURE__ */ y(f, {
							id: "invoice-date",
							type: "date",
							required: !0,
							value: ct,
							onChange: (e) => lt(e.target.value)
						})] }),
						/* @__PURE__ */ b(l, { children: [/* @__PURE__ */ y(r, {
							type: "button",
							variant: "outline",
							onClick: () => L(null),
							children: "Hủy"
						}), /* @__PURE__ */ y(r, {
							type: "submit",
							disabled: A,
							children: "Lưu hóa đơn"
						})] })
					]
				})] })
			}),
			/* @__PURE__ */ y(o, {
				open: ut !== null,
				onOpenChange: (e) => !e && R(null),
				children: /* @__PURE__ */ b(s, { children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ y(d, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ y(c, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ b("form", {
					onSubmit: rn,
					className: "space-y-3",
					children: [/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
						htmlFor: "void-reason",
						children: "Lý do hủy bản chốt"
					}), /* @__PURE__ */ y(f, {
						id: "void-reason",
						required: !0,
						value: dt,
						onChange: (e) => ft(e.target.value)
					})] }), /* @__PURE__ */ b(l, { children: [/* @__PURE__ */ y(r, {
						type: "button",
						variant: "outline",
						onClick: () => R(null),
						children: "Đóng"
					}), /* @__PURE__ */ y(r, {
						type: "submit",
						variant: "destructive",
						disabled: A,
						children: "Xác nhận hủy chốt"
					})] })]
				})] })
			}),
			/* @__PURE__ */ y(o, {
				open: pt,
				onOpenChange: z,
				children: /* @__PURE__ */ b(s, {
					className: "max-w-xl",
					children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ y(d, { children: "Thêm nhanh bảng giá cước" }), /* @__PURE__ */ y(c, { children: "Lưu bảng giá cho tuyến của chuyến và tính lại cước tạm tính ngay." })] }), /* @__PURE__ */ b("form", {
						onSubmit: Lt,
						className: "space-y-3",
						children: [
							B && /* @__PURE__ */ b("div", {
								className: "grid gap-1 rounded-md border bg-muted/30 p-3 text-sm",
								children: [
									/* @__PURE__ */ b("div", { children: ["Khách hàng #", B.customer_id] }),
									/* @__PURE__ */ b("div", { children: [
										"Tuyến: vùng ",
										B.origin_zone_id ?? "—",
										" → vùng",
										" ",
										B.destination_zone_id ?? "—"
									] }),
									/* @__PURE__ */ b("div", { children: [
										"Loại xe: ",
										B.vehicle_type,
										" • Tải trọng: ",
										B.tonnage ?? "—",
										" ",
										"tấn • Loại hàng: ",
										B.cargo_type
									] })
								]
							}),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "add-rate-price",
								children: "Đơn giá"
							}), /* @__PURE__ */ y(f, {
								id: "add-rate-price",
								type: "number",
								min: 0,
								required: !0,
								value: _t,
								onChange: (e) => vt(e.target.value)
							})] }),
							/* @__PURE__ */ b(l, { children: [/* @__PURE__ */ y(r, {
								type: "button",
								variant: "outline",
								onClick: () => z(!1),
								children: "Đóng"
							}), /* @__PURE__ */ y(r, {
								type: "submit",
								disabled: A || !_t.trim(),
								children: "Lưu đơn giá"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ y(o, {
				open: yt,
				onOpenChange: V,
				children: /* @__PURE__ */ b(s, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ y(d, { children: "Chỉnh giờ mốc hành trình" }), /* @__PURE__ */ y(c, { children: "Nhập giờ điều chỉnh cho từng mốc cần sửa." })] }), /* @__PURE__ */ b("form", {
						onSubmit: zt,
						className: "space-y-3",
						children: [
							bt.map((e, t) => /* @__PURE__ */ b("div", {
								className: "grid gap-2 rounded-md border p-3 sm:grid-cols-2",
								children: [
									/* @__PURE__ */ y("div", {
										className: "text-sm font-medium sm:col-span-2",
										children: e.label
									}),
									/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
										htmlFor: `checkpoint-adjusted-${e.checkpoint_id}`,
										children: "Giờ điều chỉnh"
									}), /* @__PURE__ */ y(f, {
										id: `checkpoint-adjusted-${e.checkpoint_id}`,
										placeholder: "2026-12-10T08:00:00+07:00",
										value: e.adjusted_at,
										onChange: (e) => xt((n) => n.map((n, r) => r === t ? {
											...n,
											adjusted_at: e.target.value
										} : n))
									})] }),
									/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
										htmlFor: `checkpoint-km-${e.checkpoint_id}`,
										children: "Số km"
									}), /* @__PURE__ */ y(f, {
										id: `checkpoint-km-${e.checkpoint_id}`,
										value: e.km_reading,
										onChange: (e) => xt((n) => n.map((n, r) => r === t ? {
											...n,
											km_reading: e.target.value
										} : n))
									})] })
								]
							}, e.checkpoint_id)),
							bt.length === 0 && /* @__PURE__ */ y("div", {
								className: "text-sm text-muted-foreground",
								children: "Chuyến chưa có mốc hành trình."
							}),
							/* @__PURE__ */ b(l, { children: [/* @__PURE__ */ y(r, {
								type: "button",
								variant: "outline",
								onClick: () => V(!1),
								children: "Đóng"
							}), /* @__PURE__ */ y(r, {
								type: "submit",
								disabled: A,
								children: "Lưu giờ mốc"
							})] })
						]
					})]
				})
			}),
			/* @__PURE__ */ y(o, {
				open: St,
				onOpenChange: H,
				children: /* @__PURE__ */ b(s, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ b(d, { children: ["Sửa khách hàng ", N?.customer?.name ?? ""] }), /* @__PURE__ */ y(c, { children: "Cập nhật nhanh thông tin khách hàng của chuyến." })] }), /* @__PURE__ */ b("form", {
						onSubmit: Vt,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-name",
								children: "Tên khách hàng"
							}), /* @__PURE__ */ y(f, {
								id: "customer-name",
								required: !0,
								value: U.name,
								onChange: (e) => W((t) => ({
									...t,
									name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-code",
								children: "Mã khách hàng"
							}), /* @__PURE__ */ y(f, {
								id: "customer-code",
								required: !0,
								value: U.code,
								onChange: (e) => W((t) => ({
									...t,
									code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-phone",
								children: "Điện thoại"
							}), /* @__PURE__ */ y(f, {
								id: "customer-phone",
								value: U.phone,
								onChange: (e) => W((t) => ({
									...t,
									phone: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-email",
								children: "Email"
							}), /* @__PURE__ */ y(f, {
								id: "customer-email",
								value: U.email,
								onChange: (e) => W((t) => ({
									...t,
									email: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ y(p, {
									htmlFor: "customer-address",
									children: "Địa chỉ"
								}), /* @__PURE__ */ y(f, {
									id: "customer-address",
									value: U.address,
									onChange: (e) => W((t) => ({
										...t,
										address: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-contact",
								children: "Người liên hệ"
							}), /* @__PURE__ */ y(f, {
								id: "customer-contact",
								value: U.contact_person,
								onChange: (e) => W((t) => ({
									...t,
									contact_person: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-tax",
								children: "Mã số thuế"
							}), /* @__PURE__ */ y(f, {
								id: "customer-tax",
								value: U.tax_code,
								onChange: (e) => W((t) => ({
									...t,
									tax_code: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-fuel",
								children: "Phụ phí nhiên liệu (%)"
							}), /* @__PURE__ */ y(f, {
								id: "customer-fuel",
								type: "number",
								step: "0.01",
								value: U.fuel_adjustment_percent,
								onChange: (e) => W((t) => ({
									...t,
									fuel_adjustment_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "customer-cancel",
								children: "Hủy chuyến (%)"
							}), /* @__PURE__ */ y(f, {
								id: "customer-cancel",
								type: "number",
								step: "0.01",
								value: U.cancel_trip_percent,
								onChange: (e) => W((t) => ({
									...t,
									cancel_trip_percent: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b(l, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ y(r, {
									type: "button",
									variant: "outline",
									onClick: () => H(!1),
									children: "Đóng"
								}), /* @__PURE__ */ y(r, {
									type: "submit",
									disabled: A,
									children: "Lưu khách hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ y(o, {
				open: Ct,
				onOpenChange: G,
				children: /* @__PURE__ */ b(s, {
					className: "max-h-[90vh] max-w-2xl overflow-y-auto",
					children: [/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ b(d, { children: ["Sửa đơn hàng ", N?.order?.order_code ?? ""] }), /* @__PURE__ */ y(c, { children: "Cập nhật nhanh thông tin đơn hàng của chuyến." })] }), /* @__PURE__ */ b("form", {
						onSubmit: Ut,
						className: "grid gap-3 sm:grid-cols-2",
						children: [
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-cargo-name",
								children: "Tên hàng"
							}), /* @__PURE__ */ y(f, {
								id: "order-cargo-name",
								value: K.cargo_name,
								onChange: (e) => q((t) => ({
									...t,
									cargo_name: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-cargo-type",
								children: "Loại hàng"
							}), /* @__PURE__ */ b("select", {
								id: "order-cargo-type",
								className: x,
								value: K.cargo_type,
								onChange: (e) => q((t) => ({
									...t,
									cargo_type: e.target.value
								})),
								children: [/* @__PURE__ */ y("option", {
									value: "GCR",
									children: "GCR"
								}), /* @__PURE__ */ y("option", {
									value: "DGR",
									children: "DGR"
								})]
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-packages",
								children: "Số kiện"
							}), /* @__PURE__ */ y(f, {
								id: "order-packages",
								type: "number",
								min: 0,
								value: K.total_packages,
								onChange: (e) => q((t) => ({
									...t,
									total_packages: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-weight",
								children: "Tổng trọng lượng"
							}), /* @__PURE__ */ y(f, {
								id: "order-weight",
								type: "number",
								step: "0.01",
								value: K.total_weight,
								onChange: (e) => q((t) => ({
									...t,
									total_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-chargeable",
								children: "Trọng tải tính cước"
							}), /* @__PURE__ */ y(f, {
								id: "order-chargeable",
								type: "number",
								step: "0.01",
								value: K.chargeable_weight,
								onChange: (e) => q((t) => ({
									...t,
									chargeable_weight: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", { children: [/* @__PURE__ */ y(p, {
								htmlFor: "order-planned",
								children: "Giờ đóng hàng"
							}), /* @__PURE__ */ y(f, {
								id: "order-planned",
								value: K.planned_loading_at,
								onChange: (e) => q((t) => ({
									...t,
									planned_loading_at: e.target.value
								}))
							})] }),
							/* @__PURE__ */ b("div", {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ y(p, {
									htmlFor: "order-notes",
									children: "Ghi chú"
								}), /* @__PURE__ */ y(f, {
									id: "order-notes",
									value: K.notes,
									onChange: (e) => q((t) => ({
										...t,
										notes: e.target.value
									}))
								})]
							}),
							/* @__PURE__ */ b(l, {
								className: "sm:col-span-2",
								children: [/* @__PURE__ */ y(r, {
									type: "button",
									variant: "outline",
									onClick: () => G(!1),
									children: "Đóng"
								}), /* @__PURE__ */ y(r, {
									type: "submit",
									disabled: A,
									children: "Lưu đơn hàng"
								})]
							})
						]
					})]
				})
			}),
			/* @__PURE__ */ y(o, {
				open: J !== null,
				onOpenChange: (e) => !e && Y(null),
				children: /* @__PURE__ */ b(s, {
					className: "max-h-[90vh] max-w-3xl overflow-y-auto",
					children: [
						/* @__PURE__ */ b(u, { children: [/* @__PURE__ */ y(d, { children: "Xem trước nhập chuyến hoàn thành" }), /* @__PURE__ */ y(c, { children: "Kiểm tra dòng hợp lệ và dòng lỗi trước khi xác nhận ghi dữ liệu." })] }),
						J && /* @__PURE__ */ b("div", {
							className: "space-y-3",
							children: [/* @__PURE__ */ b("div", {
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
							}), /* @__PURE__ */ y("div", {
								className: "overflow-x-auto rounded-md border",
								children: /* @__PURE__ */ b("table", {
									className: "w-full text-left text-sm",
									children: [/* @__PURE__ */ y("thead", { children: /* @__PURE__ */ b("tr", {
										className: "border-b bg-muted/40",
										children: [
											/* @__PURE__ */ y("th", {
												className: "p-2",
												children: "Dòng"
											}),
											/* @__PURE__ */ y("th", {
												className: "p-2",
												children: "Biển số"
											}),
											/* @__PURE__ */ y("th", {
												className: "p-2",
												children: "Khách hàng"
											}),
											/* @__PURE__ */ y("th", {
												className: "p-2",
												children: "Kết quả"
											})
										]
									}) }), /* @__PURE__ */ y("tbody", { children: J.preview.rows.map((e) => /* @__PURE__ */ b("tr", {
										className: "border-b",
										children: [
											/* @__PURE__ */ y("td", {
												className: "p-2",
												children: e.row_number
											}),
											/* @__PURE__ */ y("td", {
												className: "p-2",
												children: e.plate_number
											}),
											/* @__PURE__ */ y("td", {
												className: "p-2",
												children: e.customer_code
											}),
											/* @__PURE__ */ y("td", {
												className: "p-2",
												children: e.valid ? "Hợp lệ" : `Lỗi: ${e.error ?? "Không hợp lệ"}`
											})
										]
									}, e.row_number)) })]
								})
							})]
						}),
						/* @__PURE__ */ b(l, { children: [/* @__PURE__ */ y(r, {
							type: "button",
							variant: "outline",
							onClick: () => Y(null),
							children: "Đóng"
						}), /* @__PURE__ */ b(r, {
							type: "button",
							disabled: A || !J || J.preview.valid_count === 0,
							onClick: () => void Kt(),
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
export { D as default };
