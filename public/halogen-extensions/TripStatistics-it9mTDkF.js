import { Alert as e, AlertDescription as t, AlertTitle as n, Button as r, Card as i, CardContent as a, CardHeader as o, CardTitle as s, Dialog as c, DialogContent as l, DialogDescription as u, DialogFooter as ee, DialogHeader as d, DialogTitle as f, Input as p, Label as m, StatusBadge as h, Tabs as te, TabsContent as g, TabsList as ne, TabsTrigger as _, toast as v } from "@halogenhq/react";
import { router as re } from "@inertiajs/react";
import { useEffect as ie, useRef as ae, useState as y } from "react";
import { Fragment as b, jsx as x, jsxs as S } from "react/jsx-runtime";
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
function D(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function se(e) {
	return e === "settled" ? /* @__PURE__ */ x(h, {
		color: "success",
		children: "Đã chốt"
	}) : e === "voided" ? /* @__PURE__ */ x(h, {
		color: "warning",
		children: "Đã hủy chốt"
	}) : /* @__PURE__ */ x(h, {
		color: "gray",
		children: "Chưa chốt"
	});
}
function ce(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function O({ props: O }) {
	let [k, le] = y(O.filters.preset), [ue, de] = y(O.filters.date_from ?? ""), [fe, pe] = y(O.filters.date_to ?? ""), [A, me] = y(O.filters.customer_id ? String(O.filters.customer_id) : ""), [j, he] = y(O.filters.area_id ? String(O.filters.area_id) : ""), [M, ge] = y(O.filters.order_type ?? ""), [_e, ve] = y(O.filters.settlement_status), [N, ye] = y(O.filters.search), [P, be] = y([]), [F, xe] = y(O.filters.customer_id ? String(O.filters.customer_id) : O.options.customers[0] ? String(O.options.customers[0].id) : ""), [I, Se] = y(O.options.templates[0]?.key ?? "ASGL"), [Ce, L] = y(null), [R, z] = y(!1), we = ae(null), [Te, B] = y(!1), [V, Ee] = y(null), [De, Oe] = y("waits"), [H, ke] = y(O.options.fee_types[0] ? String(O.options.fee_types[0].id) : ""), [U, Ae] = y(""), [W, je] = y("1"), [G, Me] = y(""), [Ne, Pe] = y(""), [Fe, Ie] = y(""), [Le, K] = y([]), [Re, ze] = y(""), [Be, Ve] = y(""), [He, Ue] = y(""), [We, Ge] = y(""), [Ke, qe] = y(""), [q, J] = y(null), [Je, Ye] = y(""), [Xe, Ze] = y(""), [Qe, $e] = y(""), [Y, X] = y(null), [et, tt] = y("");
	ie(() => {
		le(O.filters.preset), de(O.filters.date_from ?? ""), pe(O.filters.date_to ?? ""), me(O.filters.customer_id ? String(O.filters.customer_id) : ""), he(O.filters.area_id ? String(O.filters.area_id) : ""), ge(O.filters.order_type ?? ""), ve(O.filters.settlement_status), ye(O.filters.search);
	}, [O.filters]);
	function Z(e) {
		Ee(e), K(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), ze(e.charge?.base_price ?? ""), Ve(e.charge?.fuel_adjustment_percent ?? "0"), Ue(e.charge?.adjusted_price ?? ""), Ge(e.charge?.vat_percent ?? "0"), qe(e.charge?.note ?? ""), Ae(""), Pe(""), Me(""), Ie("");
	}
	function Q() {
		re.reload({ only: ["props"] });
	}
	function nt(e) {
		e.preventDefault();
		let t = {
			preset: k,
			settlement_status: _e
		};
		k === "custom" && (ue && (t.date_from = ue), fe && (t.date_to = fe)), A && (t.customer_id = A), j && (t.area_id = j), M && (t.order_type = M), N.trim() && (t.search = N.trim()), re.get("/admin/trip-statistics", t, {
			preserveState: !0,
			replace: !0
		});
	}
	function rt(e) {
		be(e ? O.rows.map((e) => e.trip_id) : []);
	}
	function it(e, t) {
		be((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function at(e) {
		z(!0), L(null);
		try {
			let t = await E(O.urls.trip_detail, { trip_id: e });
			Z(t), Oe(t.waits.length > 0 ? "waits" : "fees"), B(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			L(t), v({
				title: t,
				status: "danger"
			});
		} finally {
			z(!1);
		}
	}
	async function ot(e, t) {
		if (t) {
			z(!0), L(null);
			try {
				Z(await E(O.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Q(), v({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function st(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await E(O.urls.save_manual_fee, {
					trip_id: V.row.trip_id,
					fee_id: null,
					fee_type_id: Number(H),
					stop_id: U ? Number(U) : null,
					quantity: W.trim() ? W.trim() : null,
					unit_price: G.trim() ? G.trim() : null,
					amount: Ne.trim() || "0",
					note: Fe.trim() || null
				})), Q(), v({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function ct(e) {
		if (V) {
			z(!0), L(null);
			try {
				Z(await E(O.urls.delete_manual_fee, {
					trip_id: V.row.trip_id,
					fee_id: e
				})), Q(), v({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function lt(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await E(O.urls.save_notes, {
					trip_id: V.row.trip_id,
					notes: Le.map((e) => ({
						number: e.number.trim() || null,
						actual_kg: e.actual_kg.trim() || null,
						chargeable_kg: e.chargeable_kg.trim() || null
					}))
				})), Q(), v({
					title: "Đã lưu phiếu giao hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phiếu giao hàng.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function ut(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await E(O.urls.override_amounts, {
					trip_id: V.row.trip_id,
					base_price: Re.trim() || null,
					fuel_adjustment_percent: Be.trim() || null,
					adjusted_price: He.trim() || null,
					vat_percent: We.trim() || null,
					note: Ke.trim() || null
				})), Q(), v({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function dt(e) {
		z(!0), L(null);
		try {
			Z(await E(O.urls.recalculate, { trip_id: e })), Q(), v({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			L(t), v({
				title: t,
				status: "danger"
			});
		} finally {
			z(!1);
		}
	}
	async function ft(e) {
		if (e.length !== 0) {
			z(!0), L(null);
			try {
				let t = await E(O.urls.settle_batch, { trip_ids: e });
				if (Q(), V && e.includes(V.row.trip_id) && Z(await E(O.urls.trip_detail, { trip_id: V.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					L(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), v({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else v({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	function pt(e) {
		e.active_settlement_id && (J(e.active_settlement_id), Ye(e.invoice_symbol ?? ""), Ze(e.invoice_number ?? ""), $e(e.invoice_date ?? O.filters.date_to ?? "2026-12-25"));
	}
	async function mt(e) {
		if (e.preventDefault(), q) {
			z(!0), L(null);
			try {
				await E(O.urls.attach_invoice, {
					settlement_id: q,
					invoice_symbol: Je.trim() || null,
					invoice_number: Xe.trim(),
					invoice_date: Qe
				}), J(null), Q(), v({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	function ht(e) {
		e.active_settlement_id && (X(e.active_settlement_id), tt(""));
	}
	async function gt(e) {
		if (e.preventDefault(), Y) {
			z(!0), L(null);
			try {
				await E(O.urls.void_settlement, {
					settlement_id: Y,
					reason: et
				}), X(null), Q(), v({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function _t() {
		let e = F ? Number(F) : O.rows.find((e) => P.includes(e.trip_id))?.customer_id;
		if (!e) L("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (P.length === 0) L("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			z(!0), L(null);
			try {
				await oe(O.urls.export_statement, {
					customer_id: e,
					template: I,
					trip_ids: P
				}, `bang-ke-${I.toLowerCase()}.xlsx`, "Xuất bảng kê thất bại"), v({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function vt() {
		if (P.length === 0) L("Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.");
		else {
			z(!0), L(null);
			try {
				await oe(O.urls.export_trips, { trip_ids: P }, "tong-hop-chuyen.xlsx", "Xuất tổng hợp chuyến thất bại"), v({
					title: "Đã tải xuống file tổng hợp chuyến .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất tổng hợp chuyến.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function yt(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			z(!0), L(null);
			try {
				let e = w(), n = new FormData();
				n.append("file", t);
				let r = await fetch(O.urls.import_completed_trips, {
					method: "POST",
					credentials: "same-origin",
					headers: {
						Accept: "application/json",
						...e ? { "X-XSRF-TOKEN": e } : {}
					},
					body: n
				});
				if (!r.ok) throw Error(await T(r, "Nhập chuyến hoàn thành thất bại"));
				let i = await r.json();
				if (i.errors.length > 0) {
					let e = i.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					L(e), v({
						title: `Đã nhập ${i.succeeded} chuyến, ${i.errors.length} dòng lỗi.`,
						status: "warning"
					});
				} else v({
					title: `Đã nhập ${i.succeeded} chuyến hoàn thành.`,
					status: "success"
				});
				Q();
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập chuyến hoàn thành.";
				L(t), v({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	let $ = !V || V.row.is_settled || !O.permissions.can_edit, bt = O.rows.length > 0 && P.length === O.rows.length;
	return /* @__PURE__ */ S("div", {
		className: "space-y-6",
		children: [
			Ce && /* @__PURE__ */ S(e, {
				variant: "destructive",
				children: [/* @__PURE__ */ x(n, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ x(t, { children: Ce })]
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
						children: O.summary.total_trips
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Chưa chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: O.summary.unsettled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Đã chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: O.summary.settled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng tiền"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: D(O.summary.total_amount)
					}) })] })
				]
			}),
			/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, { children: /* @__PURE__ */ x(s, {
				className: "text-base",
				children: "Bộ lọc & Thao tác kế toán"
			}) }), /* @__PURE__ */ S(a, {
				className: "space-y-4",
				children: [/* @__PURE__ */ S("form", {
					onSubmit: nt,
					className: "grid gap-3 md:grid-cols-4 lg:grid-cols-7",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-preset",
							children: "Khoảng thời gian"
						}), /* @__PURE__ */ S("select", {
							id: "filter-preset",
							className: C,
							value: k,
							onChange: (e) => le(e.target.value),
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
						k === "custom" && /* @__PURE__ */ S(b, { children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-date-from",
							children: "Từ ngày"
						}), /* @__PURE__ */ x(p, {
							id: "filter-date-from",
							type: "date",
							value: ue,
							onChange: (e) => de(e.target.value)
						})] }), /* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-date-to",
							children: "Đến ngày"
						}), /* @__PURE__ */ x(p, {
							id: "filter-date-to",
							type: "date",
							value: fe,
							onChange: (e) => pe(e.target.value)
						})] })] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-customer",
							children: "Khách hàng"
						}), /* @__PURE__ */ S("select", {
							id: "filter-customer",
							className: C,
							value: A,
							onChange: (e) => me(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khách hàng"
							}), O.options.customers.map((e) => /* @__PURE__ */ S("option", {
								value: String(e.id),
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-area",
							children: "Khu vực"
						}), /* @__PURE__ */ S("select", {
							id: "filter-area",
							className: C,
							value: j,
							onChange: (e) => he(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khu vực"
							}), O.options.areas.map((e) => /* @__PURE__ */ x("option", {
								value: String(e.id),
								children: e.name
							}, e.id))]
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-order-type",
							children: "Loại đơn"
						}), /* @__PURE__ */ S("select", {
							id: "filter-order-type",
							className: C,
							value: M,
							onChange: (e) => ge(e.target.value),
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
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-settlement-status",
							children: "Trạng thái chốt"
						}), /* @__PURE__ */ S("select", {
							id: "filter-settlement-status",
							className: C,
							value: _e,
							onChange: (e) => ve(e.target.value),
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
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "filter-search",
							children: "Tìm kiếm"
						}), /* @__PURE__ */ x(p, {
							id: "filter-search",
							placeholder: "Mã đơn, biển số, khách hàng...",
							value: N,
							onChange: (e) => ye(e.target.value)
						})] }),
						/* @__PURE__ */ x("div", {
							className: "flex items-end",
							children: /* @__PURE__ */ x(r, {
								type: "submit",
								disabled: R,
								children: "Lọc"
							})
						})
					]
				}), /* @__PURE__ */ S("div", {
					className: "flex flex-wrap items-end gap-3 border-t pt-4",
					children: [
						O.permissions.can_settle && /* @__PURE__ */ S(r, {
							type: "button",
							disabled: R || P.length === 0,
							onClick: () => void ft(P),
							children: [
								"Chốt cước đã chọn (",
								P.length,
								")"
							]
						}),
						/* @__PURE__ */ S("div", {
							className: "w-56",
							children: [/* @__PURE__ */ x(m, {
								htmlFor: "export-customer",
								children: "Khách hàng xuất bảng kê"
							}), /* @__PURE__ */ S("select", {
								id: "export-customer",
								className: C,
								value: F,
								onChange: (e) => xe(e.target.value),
								children: [/* @__PURE__ */ x("option", {
									value: "",
									children: "Chọn khách hàng"
								}), O.options.customers.map((e) => /* @__PURE__ */ S("option", {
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
							children: [/* @__PURE__ */ x(m, {
								htmlFor: "export-template",
								children: "Mẫu bảng kê"
							}), /* @__PURE__ */ x("select", {
								id: "export-template",
								className: C,
								value: I,
								onChange: (e) => Se(e.target.value),
								children: O.options.templates.map((e) => /* @__PURE__ */ x("option", {
									value: e.key,
									children: e.label
								}, e.key))
							})]
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: R || P.length === 0,
							onClick: () => void _t(),
							children: "Xuất bảng kê (.xlsx)"
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: R || P.length === 0,
							onClick: () => void vt(),
							children: "Xuất tổng hợp chuyến (.xlsx)"
						}),
						O.permissions.can_edit && /* @__PURE__ */ S(b, { children: [/* @__PURE__ */ x("input", {
							ref: we,
							type: "file",
							accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
							className: "hidden",
							"aria-label": "Tệp Excel chuyến hoàn thành",
							onChange: (e) => void yt(e)
						}), /* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: R,
							onClick: () => we.current?.click(),
							children: "Nhập chuyến hoàn thành"
						})] })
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
										checked: bt,
										onChange: (e) => rt(e.target.checked)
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
						}) }), /* @__PURE__ */ x("tbody", { children: O.rows.length === 0 ? /* @__PURE__ */ x("tr", { children: /* @__PURE__ */ x("td", {
							colSpan: 15,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : O.rows.map((e) => /* @__PURE__ */ S("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ x("td", {
									className: "sticky left-0 z-10 bg-card px-3 py-2",
									children: /* @__PURE__ */ x("input", {
										type: "checkbox",
										"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
										checked: P.includes(e.trip_id),
										onChange: (t) => it(e.trip_id, t.target.checked)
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
									children: se(e.settlement_status)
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
												onClick: () => void at(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && O.permissions.can_settle && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												disabled: R,
												onClick: () => void ft([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && O.permissions.can_attach_invoice && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => pt(e),
												children: "Hóa đơn"
											}),
											e.is_settled && O.permissions.can_void && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "destructive",
												onClick: () => ht(e),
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
				open: Te,
				onOpenChange: B,
				children: /* @__PURE__ */ x(l, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: V && /* @__PURE__ */ S(b, { children: [
						/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ S(f, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ S("span", { children: ["Chi tiết cước chuyến ", V.row.order_code ?? V.row.trip_code] }), se(V.row.settlement_status)]
						}), /* @__PURE__ */ S(u, { children: [
							V.row.customer_name,
							" • Biển số ",
							V.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							D(V.row.total)
						] })] }),
						/* @__PURE__ */ S("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ S("div", { children: [
								/* @__PURE__ */ S("span", { children: ["Cước điều chỉnh: ", D(V.charge?.adjusted_price)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí chờ: ", D(V.charge?.waiting_fee)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí khác: ", D(V.charge?.other_fees_total)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", D(V.charge?.total)]
								})
							] }), /* @__PURE__ */ x(r, {
								type: "button",
								size: "sm",
								variant: "outline",
								disabled: R || $,
								onClick: () => void dt(V.row.trip_id),
								children: "Tính lại cước"
							})]
						}),
						/* @__PURE__ */ S(te, {
							value: De,
							onValueChange: (e) => e && Oe(e),
							children: [
								/* @__PURE__ */ S(ne, { children: [
									/* @__PURE__ */ S(_, {
										value: "waits",
										children: [
											"Giờ chờ (",
											V.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ S(_, {
										value: "fees",
										children: [
											"Phí khác (",
											V.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ S(_, {
										value: "notes",
										children: [
											"Phiếu giao (",
											V.notes.length,
											")"
										]
									}),
									/* @__PURE__ */ x(_, {
										value: "override",
										children: "Sửa tay giá"
									}),
									/* @__PURE__ */ S(_, {
										value: "settlements",
										children: [
											"Lịch sử chốt (",
											V.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ x(g, {
									value: "waits",
									className: "space-y-3 pt-3",
									children: V.waits.length === 0 ? /* @__PURE__ */ x("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có dữ liệu giờ chờ."
									}) : V.waits.map((e) => /* @__PURE__ */ S("div", {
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
											children: [/* @__PURE__ */ S(m, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ S("select", {
												id: `wait-mode-${e.id}`,
												className: C,
												disabled: R || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void ot(e.id, t.target.value),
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
								/* @__PURE__ */ S(g, {
									value: "fees",
									className: "space-y-4 pt-3",
									children: [/* @__PURE__ */ x("div", {
										className: "space-y-2",
										children: V.fees.map((e) => /* @__PURE__ */ S("div", {
											className: "flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm",
											children: [/* @__PURE__ */ S("div", { children: [
												/* @__PURE__ */ x("span", {
													className: "font-medium",
													children: e.fee_type_name
												}),
												" ",
												/* @__PURE__ */ x(h, {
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
													disabled: R || $,
													onClick: () => void ct(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ S("form", {
										onSubmit: st,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ x("select", {
												id: "manual-fee-type",
												className: C,
												disabled: R || $,
												value: H,
												onChange: (e) => ke(e.target.value),
												children: O.options.fee_types.map((e) => /* @__PURE__ */ x("option", {
													value: String(e.id),
													children: e.name
												}, e.id))
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-stop",
												children: "Điểm dừng"
											}), /* @__PURE__ */ S("select", {
												id: "manual-fee-stop",
												className: C,
												disabled: R || $,
												value: U,
												onChange: (e) => Ae(e.target.value),
												children: [/* @__PURE__ */ x("option", {
													value: "",
													children: "Toàn chuyến"
												}), V.stops.map((e) => /* @__PURE__ */ x("option", {
													value: String(e.id),
													children: e.label
												}, e.id))]
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-qty",
												children: "Số lượng"
											}), /* @__PURE__ */ x(p, {
												id: "manual-fee-qty",
												type: "number",
												step: "0.01",
												disabled: R || $,
												value: W,
												onChange: (e) => je(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ x(p, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: R || $,
												value: G,
												onChange: (e) => Me(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ x(p, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: R || $,
												value: Ne,
												onChange: (e) => Pe(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ x(p, {
												id: "manual-fee-note",
												disabled: R || $,
												value: Fe,
												onChange: (e) => Ie(e.target.value)
											})] }),
											/* @__PURE__ */ x("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ x(r, {
													type: "submit",
													disabled: R || $ || !H,
													children: "Thêm phí tay"
												})
											})
										]
									})]
								}),
								/* @__PURE__ */ x(g, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: lt,
										className: "space-y-3",
										children: [Le.map((e, t) => /* @__PURE__ */ S("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ S(m, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ x(p, {
													id: `note-num-${t}`,
													disabled: R || $,
													value: e.number,
													onChange: (e) => K((n) => n.map((n, r) => r === t ? {
														...n,
														number: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
													htmlFor: `note-actual-${t}`,
													children: "Kg thực tế"
												}), /* @__PURE__ */ x(p, {
													id: `note-actual-${t}`,
													type: "number",
													step: "0.01",
													disabled: R || $,
													value: e.actual_kg,
													onChange: (e) => K((n) => n.map((n, r) => r === t ? {
														...n,
														actual_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
													htmlFor: `note-charge-${t}`,
													children: "Kg tính cước"
												}), /* @__PURE__ */ x(p, {
													id: `note-charge-${t}`,
													type: "number",
													step: "0.01",
													disabled: R || $,
													value: e.chargeable_kg,
													onChange: (e) => K((n) => n.map((n, r) => r === t ? {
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
														disabled: R || $,
														onClick: () => K((e) => e.filter((e, n) => n !== t)),
														children: "Bỏ dòng"
													})
												})
											]
										}, t)), /* @__PURE__ */ S("div", {
											className: "flex gap-2",
											children: [/* @__PURE__ */ x(r, {
												type: "button",
												variant: "outline",
												disabled: R || $,
												onClick: () => K((e) => [...e, {
													number: "",
													actual_kg: "",
													chargeable_kg: ""
												}]),
												children: "Thêm dòng phiếu"
											}), /* @__PURE__ */ x(r, {
												type: "submit",
												disabled: R || $,
												children: "Lưu phiếu giao"
											})]
										})]
									})
								}),
								/* @__PURE__ */ x(g, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: ut,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ x(p, {
												id: "override-base",
												type: "number",
												disabled: R || $,
												value: Re,
												onChange: (e) => ze(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ x(p, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: R || $,
												value: Be,
												onChange: (e) => Ve(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ x(p, {
												id: "override-adjusted",
												type: "number",
												disabled: R || $,
												value: He,
												onChange: (e) => Ue(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ x(p, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: R || $,
												value: We,
												onChange: (e) => Ge(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ x(m, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ x(p, {
													id: "override-note",
													disabled: R || $,
													value: Ke,
													onChange: (e) => qe(e.target.value)
												})]
											}),
											/* @__PURE__ */ x("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ x(r, {
													type: "submit",
													disabled: R || $,
													children: "Lưu điều chỉnh tay"
												})
											})
										]
									})
								}),
								/* @__PURE__ */ x(g, {
									value: "settlements",
									className: "space-y-3 pt-3",
									children: V.settlements.length === 0 ? /* @__PURE__ */ x("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có bản chốt nào."
									}) : V.settlements.map((e) => /* @__PURE__ */ S("div", {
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
												}), /* @__PURE__ */ x(h, {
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
													e.waiting_mode ? ` (${ce(e.waiting_mode)})` : "",
													": ",
													D(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ S(ee, { children: [!V.row.is_settled && O.permissions.can_settle && /* @__PURE__ */ x(r, {
							type: "button",
							disabled: R,
							onClick: () => void ft([V.row.trip_id]),
							children: "Chốt cước chuyến này"
						}), /* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							onClick: () => B(!1),
							children: "Đóng"
						})] })
					] })
				})
			}),
			/* @__PURE__ */ x(c, {
				open: q !== null,
				onOpenChange: (e) => !e && J(null),
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(f, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ x(u, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ S("form", {
					onSubmit: mt,
					className: "space-y-3",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "invoice-symbol",
							children: "Ký hiệu hóa đơn"
						}), /* @__PURE__ */ x(p, {
							id: "invoice-symbol",
							value: Je,
							onChange: (e) => Ye(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "invoice-number",
							children: "Số hóa đơn"
						}), /* @__PURE__ */ x(p, {
							id: "invoice-number",
							required: !0,
							value: Xe,
							onChange: (e) => Ze(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
							htmlFor: "invoice-date",
							children: "Ngày hóa đơn"
						}), /* @__PURE__ */ x(p, {
							id: "invoice-date",
							type: "date",
							required: !0,
							value: Qe,
							onChange: (e) => $e(e.target.value)
						})] }),
						/* @__PURE__ */ S(ee, { children: [/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							onClick: () => J(null),
							children: "Hủy"
						}), /* @__PURE__ */ x(r, {
							type: "submit",
							disabled: R,
							children: "Lưu hóa đơn"
						})] })
					]
				})] })
			}),
			/* @__PURE__ */ x(c, {
				open: Y !== null,
				onOpenChange: (e) => !e && X(null),
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(f, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ x(u, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ S("form", {
					onSubmit: gt,
					className: "space-y-3",
					children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(m, {
						htmlFor: "void-reason",
						children: "Lý do hủy bản chốt"
					}), /* @__PURE__ */ x(p, {
						id: "void-reason",
						required: !0,
						value: et,
						onChange: (e) => tt(e.target.value)
					})] }), /* @__PURE__ */ S(ee, { children: [/* @__PURE__ */ x(r, {
						type: "button",
						variant: "outline",
						onClick: () => X(null),
						children: "Đóng"
					}), /* @__PURE__ */ x(r, {
						type: "submit",
						variant: "destructive",
						disabled: R,
						children: "Xác nhận hủy chốt"
					})] })]
				})] })
			})
		]
	});
}
export { O as default };
