import { Alert as e, AlertDescription as t, AlertTitle as n, Button as r, Card as i, CardContent as a, CardHeader as o, CardTitle as s, Dialog as c, DialogContent as l, DialogDescription as u, DialogFooter as d, DialogHeader as f, DialogTitle as p, Input as m, Label as h, StatusBadge as g, Tabs as ee, TabsContent as _, TabsList as te, TabsTrigger as v, toast as y } from "@halogenhq/react";
import { router as ne } from "@inertiajs/react";
import { useEffect as re, useState as b } from "react";
import { Fragment as ie, jsx as x, jsxs as S } from "react/jsx-runtime";
// resources/js/pages/Admin/TripStatistics.tsx
var C = "h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50";
function ae() {
	let e = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
	return e?.[1] ? decodeURIComponent(e[1]) : void 0;
}
async function w(e, t) {
	let n = ae(), r = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			"Content-Type": "application/json",
			...n ? { "X-XSRF-TOKEN": n } : {}
		},
		body: JSON.stringify(t)
	});
	if (!r.ok) {
		let e = await r.text(), t = `Yêu cầu thất bại (${r.status})`;
		try {
			let n = JSON.parse(e);
			n.message ? t = n.message : n.error && (t = n.error);
		} catch {
			e.trim() && (t = e);
		}
		throw Error(t);
	}
	return await r.json();
}
function T(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function oe(e) {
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
function se(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function E({ props: E }) {
	let [D, ce] = b(E.filters.preset), [O, le] = b(E.filters.date_from ?? ""), [k, ue] = b(E.filters.date_to ?? ""), [A, de] = b(E.filters.customer_id ? String(E.filters.customer_id) : ""), [j, fe] = b(E.filters.area_id ? String(E.filters.area_id) : ""), [M, pe] = b(E.filters.order_type ?? ""), [me, he] = b(E.filters.settlement_status), [N, ge] = b(E.filters.search), [P, _e] = b([]), [F, ve] = b(E.filters.customer_id ? String(E.filters.customer_id) : E.options.customers[0] ? String(E.options.customers[0].id) : ""), [I, ye] = b(E.options.templates[0]?.key ?? "ASGL"), [be, L] = b(null), [R, z] = b(!1), [xe, B] = b(!1), [V, Se] = b(null), [Ce, we] = b("waits"), [H, Te] = b(E.options.fee_types[0] ? String(E.options.fee_types[0].id) : ""), [U, Ee] = b(""), [W, De] = b("1"), [G, Oe] = b(""), [ke, Ae] = b(""), [je, Me] = b(""), [Ne, K] = b([]), [Pe, Fe] = b(""), [Ie, Le] = b(""), [Re, ze] = b(""), [Be, Ve] = b(""), [He, Ue] = b(""), [q, J] = b(null), [We, Ge] = b(""), [Ke, qe] = b(""), [Je, Ye] = b(""), [Y, X] = b(null), [Xe, Ze] = b("");
	re(() => {
		ce(E.filters.preset), le(E.filters.date_from ?? ""), ue(E.filters.date_to ?? ""), de(E.filters.customer_id ? String(E.filters.customer_id) : ""), fe(E.filters.area_id ? String(E.filters.area_id) : ""), pe(E.filters.order_type ?? ""), he(E.filters.settlement_status), ge(E.filters.search);
	}, [E.filters]);
	function Z(e) {
		Se(e), K(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), Fe(e.charge?.base_price ?? ""), Le(e.charge?.fuel_adjustment_percent ?? "0"), ze(e.charge?.adjusted_price ?? ""), Ve(e.charge?.vat_percent ?? "0"), Ue(e.charge?.note ?? ""), Ee(""), Ae(""), Oe(""), Me("");
	}
	function Q() {
		ne.reload({ only: ["props"] });
	}
	function Qe(e) {
		e.preventDefault();
		let t = {
			preset: D,
			settlement_status: me
		};
		D === "custom" && (O && (t.date_from = O), k && (t.date_to = k)), A && (t.customer_id = A), j && (t.area_id = j), M && (t.order_type = M), N.trim() && (t.search = N.trim()), ne.get("/admin/trip-statistics", t, {
			preserveState: !0,
			replace: !0
		});
	}
	function $e(e) {
		_e(e ? E.rows.map((e) => e.trip_id) : []);
	}
	function et(e, t) {
		_e((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function tt(e) {
		z(!0), L(null);
		try {
			let t = await w(E.urls.trip_detail, { trip_id: e });
			Z(t), we(t.waits.length > 0 ? "waits" : "fees"), B(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			L(t), y({
				title: t,
				status: "danger"
			});
		} finally {
			z(!1);
		}
	}
	async function nt(e, t) {
		if (t) {
			z(!0), L(null);
			try {
				Z(await w(E.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Q(), y({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function rt(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await w(E.urls.save_manual_fee, {
					trip_id: V.row.trip_id,
					fee_id: null,
					fee_type_id: Number(H),
					stop_id: U ? Number(U) : null,
					quantity: W.trim() ? W.trim() : null,
					unit_price: G.trim() ? G.trim() : null,
					amount: ke.trim() || "0",
					note: je.trim() || null
				})), Q(), y({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function it(e) {
		if (V) {
			z(!0), L(null);
			try {
				Z(await w(E.urls.delete_manual_fee, {
					trip_id: V.row.trip_id,
					fee_id: e
				})), Q(), y({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function at(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await w(E.urls.save_notes, {
					trip_id: V.row.trip_id,
					notes: Ne.map((e) => ({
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
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function ot(e) {
		if (e.preventDefault(), V) {
			z(!0), L(null);
			try {
				Z(await w(E.urls.override_amounts, {
					trip_id: V.row.trip_id,
					base_price: Pe.trim() || null,
					fuel_adjustment_percent: Ie.trim() || null,
					adjusted_price: Re.trim() || null,
					vat_percent: Be.trim() || null,
					note: He.trim() || null
				})), Q(), y({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function st(e) {
		z(!0), L(null);
		try {
			Z(await w(E.urls.recalculate, { trip_id: e })), Q(), y({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			L(t), y({
				title: t,
				status: "danger"
			});
		} finally {
			z(!1);
		}
	}
	async function ct(e) {
		if (e.length !== 0) {
			z(!0), L(null);
			try {
				let t = await w(E.urls.settle_batch, { trip_ids: e });
				if (Q(), V && e.includes(V.row.trip_id) && Z(await w(E.urls.trip_detail, { trip_id: V.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					L(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), y({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else y({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	function lt(e) {
		e.active_settlement_id && (J(e.active_settlement_id), Ge(e.invoice_symbol ?? ""), qe(e.invoice_number ?? ""), Ye(e.invoice_date ?? E.filters.date_to ?? "2026-12-25"));
	}
	async function ut(e) {
		if (e.preventDefault(), q) {
			z(!0), L(null);
			try {
				await w(E.urls.attach_invoice, {
					settlement_id: q,
					invoice_symbol: We.trim() || null,
					invoice_number: Ke.trim(),
					invoice_date: Je
				}), J(null), Q(), y({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	function dt(e) {
		e.active_settlement_id && (X(e.active_settlement_id), Ze(""));
	}
	async function ft(e) {
		if (e.preventDefault(), Y) {
			z(!0), L(null);
			try {
				await w(E.urls.void_settlement, {
					settlement_id: Y,
					reason: Xe
				}), X(null), Q(), y({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	async function pt() {
		let e = F ? Number(F) : E.rows.find((e) => P.includes(e.trip_id))?.customer_id;
		if (!e) L("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (P.length === 0) L("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			z(!0), L(null);
			try {
				let t = ae(), n = await fetch(E.urls.export_statement, {
					method: "POST",
					credentials: "same-origin",
					headers: {
						Accept: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json",
						"Content-Type": "application/json",
						...t ? { "X-XSRF-TOKEN": t } : {}
					},
					body: JSON.stringify({
						customer_id: e,
						template: I,
						trip_ids: P
					})
				});
				if (!n.ok) {
					let e = await n.text(), t = `Xuất bảng kê thất bại (${n.status})`;
					try {
						let n = JSON.parse(e);
						n.message && (t = n.message);
					} catch {
						e.trim() && (t = e);
					}
					L(t), y({
						title: t,
						status: "danger"
					});
					return;
				}
				let r = await n.blob(), i = URL.createObjectURL(r), a = document.createElement("a");
				a.href = i, a.download = `bang-ke-${I.toLowerCase()}.xlsx`, document.body.appendChild(a), a.click(), a.remove(), URL.revokeObjectURL(i), y({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				L(t), y({
					title: t,
					status: "danger"
				});
			} finally {
				z(!1);
			}
		}
	}
	let $ = !V || V.row.is_settled || !E.permissions.can_edit, mt = E.rows.length > 0 && P.length === E.rows.length;
	return /* @__PURE__ */ S("div", {
		className: "space-y-6",
		children: [
			be && /* @__PURE__ */ S(e, {
				variant: "destructive",
				children: [/* @__PURE__ */ x(n, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ x(t, { children: be })]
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
						children: E.summary.total_trips
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Chưa chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: E.summary.unsettled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Đã chốt"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: E.summary.settled_count
					}) })] }),
					/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, {
						className: "pb-2",
						children: /* @__PURE__ */ x(s, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng tiền"
						})
					}), /* @__PURE__ */ x(a, { children: /* @__PURE__ */ x("div", {
						className: "text-2xl font-bold",
						children: T(E.summary.total_amount)
					}) })] })
				]
			}),
			/* @__PURE__ */ S(i, { children: [/* @__PURE__ */ x(o, { children: /* @__PURE__ */ x(s, {
				className: "text-base",
				children: "Bộ lọc & Thao tác kế toán"
			}) }), /* @__PURE__ */ S(a, {
				className: "space-y-4",
				children: [/* @__PURE__ */ S("form", {
					onSubmit: Qe,
					className: "grid gap-3 md:grid-cols-4 lg:grid-cols-7",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-preset",
							children: "Khoảng thời gian"
						}), /* @__PURE__ */ S("select", {
							id: "filter-preset",
							className: C,
							value: D,
							onChange: (e) => ce(e.target.value),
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
						D === "custom" && /* @__PURE__ */ S(ie, { children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-date-from",
							children: "Từ ngày"
						}), /* @__PURE__ */ x(m, {
							id: "filter-date-from",
							type: "date",
							value: O,
							onChange: (e) => le(e.target.value)
						})] }), /* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-date-to",
							children: "Đến ngày"
						}), /* @__PURE__ */ x(m, {
							id: "filter-date-to",
							type: "date",
							value: k,
							onChange: (e) => ue(e.target.value)
						})] })] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "filter-customer",
							children: "Khách hàng"
						}), /* @__PURE__ */ S("select", {
							id: "filter-customer",
							className: C,
							value: A,
							onChange: (e) => de(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khách hàng"
							}), E.options.customers.map((e) => /* @__PURE__ */ S("option", {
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
							value: j,
							onChange: (e) => fe(e.target.value),
							children: [/* @__PURE__ */ x("option", {
								value: "",
								children: "Tất cả khu vực"
							}), E.options.areas.map((e) => /* @__PURE__ */ x("option", {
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
							value: M,
							onChange: (e) => pe(e.target.value),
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
							value: me,
							onChange: (e) => he(e.target.value),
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
							value: N,
							onChange: (e) => ge(e.target.value)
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
						E.permissions.can_settle && /* @__PURE__ */ S(r, {
							type: "button",
							disabled: R || P.length === 0,
							onClick: () => void ct(P),
							children: [
								"Chốt cước đã chọn (",
								P.length,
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
								value: F,
								onChange: (e) => ve(e.target.value),
								children: [/* @__PURE__ */ x("option", {
									value: "",
									children: "Chọn khách hàng"
								}), E.options.customers.map((e) => /* @__PURE__ */ S("option", {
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
								value: I,
								onChange: (e) => ye(e.target.value),
								children: E.options.templates.map((e) => /* @__PURE__ */ x("option", {
									value: e.key,
									children: e.label
								}, e.key))
							})]
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "outline",
							disabled: R || P.length === 0,
							onClick: () => void pt(),
							children: "Xuất bảng kê (.xlsx)"
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "ghost",
							disabled: !0,
							title: "Sẽ kích hoạt sau khi nhánh tms-bao-cao-excel gộp",
							children: "Xuất tổng hợp chuyến"
						}),
						/* @__PURE__ */ x(r, {
							type: "button",
							variant: "ghost",
							disabled: !0,
							title: "Sẽ kích hoạt sau khi nhánh tms-bao-cao-excel gộp",
							children: "Nhập chuyến hoàn thành"
						})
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
										checked: mt,
										onChange: (e) => $e(e.target.checked)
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
						}) }), /* @__PURE__ */ x("tbody", { children: E.rows.length === 0 ? /* @__PURE__ */ x("tr", { children: /* @__PURE__ */ x("td", {
							colSpan: 15,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : E.rows.map((e) => /* @__PURE__ */ S("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ x("td", {
									className: "sticky left-0 z-10 bg-card px-3 py-2",
									children: /* @__PURE__ */ x("input", {
										type: "checkbox",
										"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
										checked: P.includes(e.trip_id),
										onChange: (t) => et(e.trip_id, t.target.checked)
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
									children: e.base_price ? T(e.base_price) : "-"
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: e.adjusted_price ? T(e.adjusted_price) : "-"
								}),
								/* @__PURE__ */ S("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: [/* @__PURE__ */ x("div", { children: T(e.waiting_fee) }), e.missing_waiting_mode_count > 0 && !e.is_settled && /* @__PURE__ */ x("span", {
										className: "text-xs text-amber-600",
										children: "Thiếu kiểu chờ"
									})]
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: T(e.other_fees_total)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: T(e.vat_amount)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 text-right font-semibold whitespace-nowrap",
									children: T(e.total)
								}),
								/* @__PURE__ */ x("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: oe(e.settlement_status)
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
												onClick: () => void tt(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && E.permissions.can_settle && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												disabled: R,
												onClick: () => void ct([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && E.permissions.can_attach_invoice && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => lt(e),
												children: "Hóa đơn"
											}),
											e.is_settled && E.permissions.can_void && /* @__PURE__ */ x(r, {
												type: "button",
												size: "sm",
												variant: "destructive",
												onClick: () => dt(e),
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
				open: xe,
				onOpenChange: B,
				children: /* @__PURE__ */ x(l, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: V && /* @__PURE__ */ S(ie, { children: [
						/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ S(p, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ S("span", { children: ["Chi tiết cước chuyến ", V.row.order_code ?? V.row.trip_code] }), oe(V.row.settlement_status)]
						}), /* @__PURE__ */ S(u, { children: [
							V.row.customer_name,
							" • Biển số ",
							V.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							T(V.row.total)
						] })] }),
						/* @__PURE__ */ S("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ S("div", { children: [
								/* @__PURE__ */ S("span", { children: ["Cước điều chỉnh: ", T(V.charge?.adjusted_price)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí chờ: ", T(V.charge?.waiting_fee)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", { children: ["Phí khác: ", T(V.charge?.other_fees_total)] }),
								/* @__PURE__ */ x("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ S("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", T(V.charge?.total)]
								})
							] }), /* @__PURE__ */ x(r, {
								type: "button",
								size: "sm",
								variant: "outline",
								disabled: R || $,
								onClick: () => void st(V.row.trip_id),
								children: "Tính lại cước"
							})]
						}),
						/* @__PURE__ */ S(ee, {
							value: Ce,
							onValueChange: (e) => e && we(e),
							children: [
								/* @__PURE__ */ S(te, { children: [
									/* @__PURE__ */ S(v, {
										value: "waits",
										children: [
											"Giờ chờ (",
											V.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ S(v, {
										value: "fees",
										children: [
											"Phí khác (",
											V.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ S(v, {
										value: "notes",
										children: [
											"Phiếu giao (",
											V.notes.length,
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
											V.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ x(_, {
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
												e.unit_price ? T(e.unit_price) : "-"
											]
										})] }), /* @__PURE__ */ S("div", {
											className: "w-48",
											children: [/* @__PURE__ */ S(h, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ S("select", {
												id: `wait-mode-${e.id}`,
												className: C,
												disabled: R || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void nt(e.id, t.target.value),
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
										children: V.fees.map((e) => /* @__PURE__ */ S("div", {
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
													children: T(e.amount)
												}), !e.is_auto && /* @__PURE__ */ x(r, {
													type: "button",
													size: "sm",
													variant: "destructive",
													disabled: R || $,
													onClick: () => void it(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ S("form", {
										onSubmit: rt,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ x("select", {
												id: "manual-fee-type",
												className: C,
												disabled: R || $,
												value: H,
												onChange: (e) => Te(e.target.value),
												children: E.options.fee_types.map((e) => /* @__PURE__ */ x("option", {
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
												disabled: R || $,
												value: U,
												onChange: (e) => Ee(e.target.value),
												children: [/* @__PURE__ */ x("option", {
													value: "",
													children: "Toàn chuyến"
												}), V.stops.map((e) => /* @__PURE__ */ x("option", {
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
												disabled: R || $,
												value: W,
												onChange: (e) => De(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: R || $,
												value: G,
												onChange: (e) => Oe(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: R || $,
												value: ke,
												onChange: (e) => Ae(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ x(m, {
												id: "manual-fee-note",
												disabled: R || $,
												value: je,
												onChange: (e) => Me(e.target.value)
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
								/* @__PURE__ */ x(_, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: at,
										className: "space-y-3",
										children: [Ne.map((e, t) => /* @__PURE__ */ S("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ S(h, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ x(m, {
													id: `note-num-${t}`,
													disabled: R || $,
													value: e.number,
													onChange: (e) => K((n) => n.map((n, r) => r === t ? {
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
													disabled: R || $,
													value: e.actual_kg,
													onChange: (e) => K((n) => n.map((n, r) => r === t ? {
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
								/* @__PURE__ */ x(_, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ S("form", {
										onSubmit: ot,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ x(m, {
												id: "override-base",
												type: "number",
												disabled: R || $,
												value: Pe,
												onChange: (e) => Fe(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ x(m, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: R || $,
												value: Ie,
												onChange: (e) => Le(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ x(m, {
												id: "override-adjusted",
												type: "number",
												disabled: R || $,
												value: Re,
												onChange: (e) => ze(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ x(m, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: R || $,
												value: Be,
												onChange: (e) => Ve(e.target.value)
											})] }),
											/* @__PURE__ */ S("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ x(h, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ x(m, {
													id: "override-note",
													disabled: R || $,
													value: He,
													onChange: (e) => Ue(e.target.value)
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
								/* @__PURE__ */ x(_, {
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
														T(e.total)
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
													e.waiting_mode ? ` (${se(e.waiting_mode)})` : "",
													": ",
													T(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ S(d, { children: [!V.row.is_settled && E.permissions.can_settle && /* @__PURE__ */ x(r, {
							type: "button",
							disabled: R,
							onClick: () => void ct([V.row.trip_id]),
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
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ x(u, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ S("form", {
					onSubmit: ut,
					className: "space-y-3",
					children: [
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-symbol",
							children: "Ký hiệu hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-symbol",
							value: We,
							onChange: (e) => Ge(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-number",
							children: "Số hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-number",
							required: !0,
							value: Ke,
							onChange: (e) => qe(e.target.value)
						})] }),
						/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
							htmlFor: "invoice-date",
							children: "Ngày hóa đơn"
						}), /* @__PURE__ */ x(m, {
							id: "invoice-date",
							type: "date",
							required: !0,
							value: Je,
							onChange: (e) => Ye(e.target.value)
						})] }),
						/* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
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
				children: /* @__PURE__ */ S(l, { children: [/* @__PURE__ */ S(f, { children: [/* @__PURE__ */ x(p, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ x(u, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ S("form", {
					onSubmit: ft,
					className: "space-y-3",
					children: [/* @__PURE__ */ S("div", { children: [/* @__PURE__ */ x(h, {
						htmlFor: "void-reason",
						children: "Lý do hủy bản chốt"
					}), /* @__PURE__ */ x(m, {
						id: "void-reason",
						required: !0,
						value: Xe,
						onChange: (e) => Ze(e.target.value)
					})] }), /* @__PURE__ */ S(d, { children: [/* @__PURE__ */ x(r, {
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
export { E as default };
