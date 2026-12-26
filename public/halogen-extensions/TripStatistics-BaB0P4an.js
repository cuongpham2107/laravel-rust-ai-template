import { router as e } from "@inertiajs/react";
import { useEffect as t, useRef as n, useState as r } from "react";
import { Fragment as i, jsx as a, jsxs as o } from "react/jsx-runtime";
import { Alert as s, AlertDescription as c, AlertTitle as ee, Button as l, Card as u, CardContent as d, CardHeader as f, CardTitle as p, Dialog as m, DialogContent as h, DialogDescription as g, DialogFooter as _, DialogHeader as v, DialogTitle as te, Input as y, Label as b, StatusBadge as x, Tabs as ne, TabsContent as S, TabsList as re, TabsTrigger as C, toast as w } from "@halogenhq/react";
// resources/js/pages/Admin/TripStatistics.tsx
var T = "h-9 w-full rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50";
function E() {
	let e = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie);
	return e?.[1] ? decodeURIComponent(e[1]) : void 0;
}
async function D(e, t) {
	let n = await e.text(), r = `${t} (${e.status})`;
	try {
		let e = JSON.parse(n);
		e.message ? r = e.message : e.error && (r = e.error);
	} catch {
		n.trim() && (r = n);
	}
	return r;
}
async function O(e, t) {
	let n = E(), r = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/json",
			"Content-Type": "application/json",
			...n ? { "X-XSRF-TOKEN": n } : {}
		},
		body: JSON.stringify(t)
	});
	if (!r.ok) throw Error(await D(r, "Yêu cầu thất bại"));
	return await r.json();
}
async function ie(e, t, n, r) {
	let i = E(), a = await fetch(e, {
		method: "POST",
		credentials: "same-origin",
		headers: {
			Accept: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet, application/json",
			"Content-Type": "application/json",
			...i ? { "X-XSRF-TOKEN": i } : {}
		},
		body: JSON.stringify(t)
	});
	if (!a.ok) throw Error(await D(a, r));
	let o = await a.blob(), s = URL.createObjectURL(o), c = document.createElement("a");
	c.href = s, c.download = n, document.body.appendChild(c), c.click(), c.remove(), URL.revokeObjectURL(s);
}
function k(e) {
	if (e == null || e === "") return "0 đ";
	let t = Number(e);
	return Number.isFinite(t) ? `${new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 0 }).format(t)} đ` : String(e);
}
function ae(e) {
	return e === "settled" ? /* @__PURE__ */ a(x, {
		color: "success",
		children: "Đã chốt"
	}) : e === "voided" ? /* @__PURE__ */ a(x, {
		color: "warning",
		children: "Đã hủy chốt"
	}) : /* @__PURE__ */ a(x, {
		color: "gray",
		children: "Chưa chốt"
	});
}
function oe(e) {
	return e === "engine_on" ? "Nổ máy" : e === "engine_off" ? "Không nổ máy" : e === "normal" ? "Thông thường" : "Chưa chọn";
}
function A({ props: A }) {
	let [j, se] = r(A.filters.preset), [M, ce] = r(A.filters.date_from ?? ""), [le, ue] = r(A.filters.date_to ?? ""), [de, fe] = r(A.filters.customer_id ? String(A.filters.customer_id) : ""), [pe, me] = r(A.filters.area_id ? String(A.filters.area_id) : ""), [N, he] = r(A.filters.order_type ?? ""), [ge, _e] = r(A.filters.settlement_status), [P, ve] = r(A.filters.search), [F, ye] = r([]), [I, be] = r(A.filters.customer_id ? String(A.filters.customer_id) : A.options.customers[0] ? String(A.options.customers[0].id) : ""), [L, xe] = r(A.options.templates[0]?.key ?? "ASGL"), [Se, R] = r(null), [z, B] = r(!1), Ce = n(null), [we, V] = r(!1), [H, Te] = r(null), [Ee, De] = r("waits"), [U, Oe] = r(A.options.fee_types[0] ? String(A.options.fee_types[0].id) : ""), [W, ke] = r(""), [G, Ae] = r("1"), [K, je] = r(""), [Me, Ne] = r(""), [Pe, Fe] = r(""), [Ie, q] = r([]), [Le, Re] = r(""), [ze, Be] = r(""), [Ve, He] = r(""), [Ue, We] = r(""), [Ge, Ke] = r(""), [J, Y] = r(null), [qe, Je] = r(""), [Ye, Xe] = r(""), [Ze, Qe] = r(""), [$e, X] = r(null), [et, tt] = r("");
	t(() => {
		se(A.filters.preset), ce(A.filters.date_from ?? ""), ue(A.filters.date_to ?? ""), fe(A.filters.customer_id ? String(A.filters.customer_id) : ""), me(A.filters.area_id ? String(A.filters.area_id) : ""), he(A.filters.order_type ?? ""), _e(A.filters.settlement_status), ve(A.filters.search);
	}, [A.filters]);
	function Z(e) {
		Te(e), q(e.notes.map((e) => ({
			number: e.number ?? "",
			actual_kg: e.actual_kg ?? "",
			chargeable_kg: e.chargeable_kg ?? ""
		}))), Re(e.charge?.base_price ?? ""), Be(e.charge?.fuel_adjustment_percent ?? "0"), He(e.charge?.adjusted_price ?? ""), We(e.charge?.vat_percent ?? "0"), Ke(e.charge?.note ?? ""), ke(""), Ne(""), je(""), Fe("");
	}
	function Q() {
		e.reload({ only: ["props"] });
	}
	function nt(t) {
		t.preventDefault();
		let n = {
			preset: j,
			settlement_status: ge
		};
		j === "custom" && (M && (n.date_from = M), le && (n.date_to = le)), de && (n.customer_id = de), pe && (n.area_id = pe), N && (n.order_type = N), P.trim() && (n.search = P.trim()), e.get("/admin/trip-statistics", n, {
			preserveState: !0,
			replace: !0
		});
	}
	function rt(e) {
		ye(e ? A.rows.map((e) => e.trip_id) : []);
	}
	function it(e, t) {
		ye((n) => t ? n.includes(e) ? n : [...n, e] : n.filter((t) => t !== e));
	}
	async function at(e) {
		B(!0), R(null);
		try {
			let t = await O(A.urls.trip_detail, { trip_id: e });
			Z(t), De(t.waits.length > 0 ? "waits" : "fees"), V(!0);
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không tải được chi tiết cước.";
			R(t), w({
				title: t,
				status: "danger"
			});
		} finally {
			B(!1);
		}
	}
	async function ot(e, t) {
		if (t) {
			B(!0), R(null);
			try {
				Z(await O(A.urls.set_waiting_mode, {
					trip_charge_wait_id: e,
					waiting_mode: t
				})), Q(), w({
					title: "Đã cập nhật kiểu chờ và tính lại phí chờ.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể cập nhật kiểu chờ.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function st(e) {
		if (e.preventDefault(), H) {
			B(!0), R(null);
			try {
				Z(await O(A.urls.save_manual_fee, {
					trip_id: H.row.trip_id,
					fee_id: null,
					fee_type_id: Number(U),
					stop_id: W ? Number(W) : null,
					quantity: G.trim() ? G.trim() : null,
					unit_price: K.trim() ? K.trim() : null,
					amount: Me.trim() || "0",
					note: Pe.trim() || null
				})), Q(), w({
					title: "Đã thêm phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phí nhập tay.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function ct(e) {
		if (H) {
			B(!0), R(null);
			try {
				Z(await O(A.urls.delete_manual_fee, {
					trip_id: H.row.trip_id,
					fee_id: e
				})), Q(), w({
					title: "Đã xóa phí nhập tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xóa phí nhập tay.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function lt(e) {
		if (e.preventDefault(), H) {
			B(!0), R(null);
			try {
				Z(await O(A.urls.save_notes, {
					trip_id: H.row.trip_id,
					notes: Ie.map((e) => ({
						number: e.number.trim() || null,
						actual_kg: e.actual_kg.trim() || null,
						chargeable_kg: e.chargeable_kg.trim() || null
					}))
				})), Q(), w({
					title: "Đã lưu phiếu giao hàng.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể lưu phiếu giao hàng.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function ut(e) {
		if (e.preventDefault(), H) {
			B(!0), R(null);
			try {
				Z(await O(A.urls.override_amounts, {
					trip_id: H.row.trip_id,
					base_price: Le.trim() || null,
					fuel_adjustment_percent: ze.trim() || null,
					adjusted_price: Ve.trim() || null,
					vat_percent: Ue.trim() || null,
					note: Ge.trim() || null
				})), Q(), w({
					title: "Đã lưu điều chỉnh cước tay.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể sửa tay giá cước.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function dt(e) {
		B(!0), R(null);
		try {
			Z(await O(A.urls.recalculate, { trip_id: e })), Q(), w({
				title: "Đã tính lại cước tạm tính.",
				status: "success"
			});
		} catch (e) {
			let t = e instanceof Error ? e.message : "Không thể tính lại cước.";
			R(t), w({
				title: t,
				status: "danger"
			});
		} finally {
			B(!1);
		}
	}
	async function ft(e) {
		if (e.length !== 0) {
			B(!0), R(null);
			try {
				let t = await O(A.urls.settle_batch, { trip_ids: e });
				if (Q(), H && e.includes(H.row.trip_id) && Z(await O(A.urls.trip_detail, { trip_id: H.row.trip_id })), t.failures.length > 0) {
					let e = t.failures.map(([e, t]) => `#${e}: ${t}`).join("; ");
					R(`Chốt thành công ${t.settled_ids.length} chuyến. Chuyến lỗi: ${e}`), w({
						title: `Có ${t.failures.length} chuyến chưa đủ điều kiện chốt.`,
						status: "warning"
					});
				} else w({
					title: `Đã chốt cước ${t.settled_ids.length} chuyến.`,
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể chốt cước.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	function pt(e) {
		e.active_settlement_id && (Y(e.active_settlement_id), Je(e.invoice_symbol ?? ""), Xe(e.invoice_number ?? ""), Qe(e.invoice_date ?? A.filters.date_to ?? "2026-12-25"));
	}
	async function mt(e) {
		if (e.preventDefault(), J) {
			B(!0), R(null);
			try {
				await O(A.urls.attach_invoice, {
					settlement_id: J,
					invoice_symbol: qe.trim() || null,
					invoice_number: Ye.trim(),
					invoice_date: Ze
				}), Y(null), Q(), w({
					title: "Đã gắn thông tin hóa đơn.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể gắn hóa đơn.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	function ht(e) {
		e.active_settlement_id && (X(e.active_settlement_id), tt(""));
	}
	async function gt(e) {
		if (e.preventDefault(), $e) {
			B(!0), R(null);
			try {
				await O(A.urls.void_settlement, {
					settlement_id: $e,
					reason: et
				}), X(null), Q(), w({
					title: "Đã hủy bản chốt cước.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể hủy bản chốt.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function _t() {
		let e = I ? Number(I) : A.rows.find((e) => F.includes(e.trip_id))?.customer_id;
		if (!e) R("Vui lòng chọn khách hàng để xuất bảng kê.");
		else if (F.length === 0) R("Vui lòng chọn ít nhất một chuyến để xuất bảng kê.");
		else {
			B(!0), R(null);
			try {
				await ie(A.urls.export_statement, {
					customer_id: e,
					template: L,
					trip_ids: F
				}, `bang-ke-${L.toLowerCase()}.xlsx`, "Xuất bảng kê thất bại"), w({
					title: "Đã tải xuống file bảng kê .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất bảng kê.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function vt() {
		if (F.length === 0) R("Vui lòng chọn ít nhất một chuyến để xuất tổng hợp.");
		else {
			B(!0), R(null);
			try {
				await ie(A.urls.export_trips, { trip_ids: F }, "tong-hop-chuyen.xlsx", "Xuất tổng hợp chuyến thất bại"), w({
					title: "Đã tải xuống file tổng hợp chuyến .xlsx.",
					status: "success"
				});
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể xuất tổng hợp chuyến.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	async function yt(e) {
		let t = e.target.files?.[0];
		if (e.target.value = "", t) {
			B(!0), R(null);
			try {
				let e = E(), n = new FormData();
				n.append("file", t);
				let r = await fetch(A.urls.import_completed_trips, {
					method: "POST",
					credentials: "same-origin",
					headers: {
						Accept: "application/json",
						...e ? { "X-XSRF-TOKEN": e } : {}
					},
					body: n
				});
				if (!r.ok) throw Error(await D(r, "Nhập chuyến hoàn thành thất bại"));
				let i = await r.json();
				if (i.errors.length > 0) {
					let e = i.errors.slice(0, 10).map((e) => `Dòng ${e.row_number}: ${e.message}`).join("\n");
					R(e), w({
						title: `Đã nhập ${i.succeeded} chuyến, ${i.errors.length} dòng lỗi.`,
						status: "warning"
					});
				} else w({
					title: `Đã nhập ${i.succeeded} chuyến hoàn thành.`,
					status: "success"
				});
				Q();
			} catch (e) {
				let t = e instanceof Error ? e.message : "Không thể nhập chuyến hoàn thành.";
				R(t), w({
					title: t,
					status: "danger"
				});
			} finally {
				B(!1);
			}
		}
	}
	let $ = !H || H.row.is_settled || !A.permissions.can_edit, bt = A.rows.length > 0 && F.length === A.rows.length;
	return /* @__PURE__ */ o("div", {
		className: "space-y-6",
		children: [
			Se && /* @__PURE__ */ o(s, {
				variant: "destructive",
				children: [/* @__PURE__ */ a(ee, { children: "Thông báo nghiệp vụ" }), /* @__PURE__ */ a(c, { children: Se })]
			}),
			/* @__PURE__ */ o("div", {
				className: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
				children: [
					/* @__PURE__ */ o(u, { children: [/* @__PURE__ */ a(f, {
						className: "pb-2",
						children: /* @__PURE__ */ a(p, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng số chuyến"
						})
					}), /* @__PURE__ */ a(d, { children: /* @__PURE__ */ a("div", {
						className: "text-2xl font-bold",
						children: A.summary.total_trips
					}) })] }),
					/* @__PURE__ */ o(u, { children: [/* @__PURE__ */ a(f, {
						className: "pb-2",
						children: /* @__PURE__ */ a(p, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Chưa chốt"
						})
					}), /* @__PURE__ */ a(d, { children: /* @__PURE__ */ a("div", {
						className: "text-2xl font-bold",
						children: A.summary.unsettled_count
					}) })] }),
					/* @__PURE__ */ o(u, { children: [/* @__PURE__ */ a(f, {
						className: "pb-2",
						children: /* @__PURE__ */ a(p, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Đã chốt"
						})
					}), /* @__PURE__ */ a(d, { children: /* @__PURE__ */ a("div", {
						className: "text-2xl font-bold",
						children: A.summary.settled_count
					}) })] }),
					/* @__PURE__ */ o(u, { children: [/* @__PURE__ */ a(f, {
						className: "pb-2",
						children: /* @__PURE__ */ a(p, {
							className: "text-sm font-medium text-muted-foreground",
							children: "Tổng tiền"
						})
					}), /* @__PURE__ */ a(d, { children: /* @__PURE__ */ a("div", {
						className: "text-2xl font-bold",
						children: k(A.summary.total_amount)
					}) })] })
				]
			}),
			/* @__PURE__ */ o(u, { children: [/* @__PURE__ */ a(f, { children: /* @__PURE__ */ a(p, {
				className: "text-base",
				children: "Bộ lọc & Thao tác kế toán"
			}) }), /* @__PURE__ */ o(d, {
				className: "space-y-4",
				children: [/* @__PURE__ */ o("form", {
					onSubmit: nt,
					className: "grid gap-3 md:grid-cols-4 lg:grid-cols-7",
					children: [
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-preset",
							children: "Khoảng thời gian"
						}), /* @__PURE__ */ o("select", {
							id: "filter-preset",
							className: T,
							value: j,
							onChange: (e) => se(e.target.value),
							children: [
								/* @__PURE__ */ a("option", {
									value: "this_month",
									children: "Tháng này"
								}),
								/* @__PURE__ */ a("option", {
									value: "today",
									children: "Hôm nay"
								}),
								/* @__PURE__ */ a("option", {
									value: "last_month",
									children: "Tháng trước"
								}),
								/* @__PURE__ */ a("option", {
									value: "all",
									children: "Tất cả"
								}),
								/* @__PURE__ */ a("option", {
									value: "custom",
									children: "Tùy chọn"
								})
							]
						})] }),
						j === "custom" && /* @__PURE__ */ o(i, { children: [/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-date-from",
							children: "Từ ngày"
						}), /* @__PURE__ */ a(y, {
							id: "filter-date-from",
							type: "date",
							value: M,
							onChange: (e) => ce(e.target.value)
						})] }), /* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-date-to",
							children: "Đến ngày"
						}), /* @__PURE__ */ a(y, {
							id: "filter-date-to",
							type: "date",
							value: le,
							onChange: (e) => ue(e.target.value)
						})] })] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-customer",
							children: "Khách hàng"
						}), /* @__PURE__ */ o("select", {
							id: "filter-customer",
							className: T,
							value: de,
							onChange: (e) => fe(e.target.value),
							children: [/* @__PURE__ */ a("option", {
								value: "",
								children: "Tất cả khách hàng"
							}), A.options.customers.map((e) => /* @__PURE__ */ o("option", {
								value: String(e.id),
								children: [
									e.code,
									" - ",
									e.name
								]
							}, e.id))]
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-area",
							children: "Khu vực"
						}), /* @__PURE__ */ o("select", {
							id: "filter-area",
							className: T,
							value: pe,
							onChange: (e) => me(e.target.value),
							children: [/* @__PURE__ */ a("option", {
								value: "",
								children: "Tất cả khu vực"
							}), A.options.areas.map((e) => /* @__PURE__ */ a("option", {
								value: String(e.id),
								children: e.name
							}, e.id))]
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-order-type",
							children: "Loại đơn"
						}), /* @__PURE__ */ o("select", {
							id: "filter-order-type",
							className: T,
							value: N,
							onChange: (e) => he(e.target.value),
							children: [
								/* @__PURE__ */ a("option", {
									value: "",
									children: "Tất cả loại đơn"
								}),
								/* @__PURE__ */ a("option", {
									value: "HHHK",
									children: "HHHK"
								}),
								/* @__PURE__ */ a("option", {
									value: "external",
									children: "Hàng ngoài"
								})
							]
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-settlement-status",
							children: "Trạng thái chốt"
						}), /* @__PURE__ */ o("select", {
							id: "filter-settlement-status",
							className: T,
							value: ge,
							onChange: (e) => _e(e.target.value),
							children: [
								/* @__PURE__ */ a("option", {
									value: "all",
									children: "Tất cả"
								}),
								/* @__PURE__ */ a("option", {
									value: "unsettled",
									children: "Chưa chốt"
								}),
								/* @__PURE__ */ a("option", {
									value: "settled",
									children: "Đã chốt"
								}),
								/* @__PURE__ */ a("option", {
									value: "voided",
									children: "Đã hủy chốt"
								})
							]
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "filter-search",
							children: "Tìm kiếm"
						}), /* @__PURE__ */ a(y, {
							id: "filter-search",
							placeholder: "Mã đơn, biển số, khách hàng...",
							value: P,
							onChange: (e) => ve(e.target.value)
						})] }),
						/* @__PURE__ */ a("div", {
							className: "flex items-end",
							children: /* @__PURE__ */ a(l, {
								type: "submit",
								disabled: z,
								children: "Lọc"
							})
						})
					]
				}), /* @__PURE__ */ o("div", {
					className: "flex flex-wrap items-end gap-3 border-t pt-4",
					children: [
						A.permissions.can_settle && /* @__PURE__ */ o(l, {
							type: "button",
							disabled: z || F.length === 0,
							onClick: () => void ft(F),
							children: [
								"Chốt cước đã chọn (",
								F.length,
								")"
							]
						}),
						/* @__PURE__ */ o("div", {
							className: "w-56",
							children: [/* @__PURE__ */ a(b, {
								htmlFor: "export-customer",
								children: "Khách hàng xuất bảng kê"
							}), /* @__PURE__ */ o("select", {
								id: "export-customer",
								className: T,
								value: I,
								onChange: (e) => be(e.target.value),
								children: [/* @__PURE__ */ a("option", {
									value: "",
									children: "Chọn khách hàng"
								}), A.options.customers.map((e) => /* @__PURE__ */ o("option", {
									value: String(e.id),
									children: [
										e.code,
										" - ",
										e.name
									]
								}, e.id))]
							})]
						}),
						/* @__PURE__ */ o("div", {
							className: "w-48",
							children: [/* @__PURE__ */ a(b, {
								htmlFor: "export-template",
								children: "Mẫu bảng kê"
							}), /* @__PURE__ */ a("select", {
								id: "export-template",
								className: T,
								value: L,
								onChange: (e) => xe(e.target.value),
								children: A.options.templates.map((e) => /* @__PURE__ */ a("option", {
									value: e.key,
									children: e.label
								}, e.key))
							})]
						}),
						/* @__PURE__ */ a(l, {
							type: "button",
							variant: "outline",
							disabled: z || F.length === 0,
							onClick: () => void _t(),
							children: "Xuất bảng kê (.xlsx)"
						}),
						/* @__PURE__ */ a(l, {
							type: "button",
							variant: "outline",
							disabled: z || F.length === 0,
							onClick: () => void vt(),
							children: "Xuất tổng hợp chuyến (.xlsx)"
						}),
						A.permissions.can_edit && /* @__PURE__ */ o(i, { children: [/* @__PURE__ */ a("input", {
							ref: Ce,
							type: "file",
							accept: ".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
							className: "hidden",
							"aria-label": "Tệp Excel chuyến hoàn thành",
							onChange: (e) => void yt(e)
						}), /* @__PURE__ */ a(l, {
							type: "button",
							variant: "outline",
							disabled: z,
							onClick: () => Ce.current?.click(),
							children: "Nhập chuyến hoàn thành"
						})] })
					]
				})]
			})] }),
			/* @__PURE__ */ a(u, { children: /* @__PURE__ */ a(d, {
				className: "p-0",
				children: /* @__PURE__ */ a("div", {
					className: "overflow-x-auto",
					children: /* @__PURE__ */ o("table", {
						className: "w-full border-collapse text-sm",
						children: [/* @__PURE__ */ a("thead", { children: /* @__PURE__ */ o("tr", {
							className: "border-b bg-muted/40 text-left",
							children: [
								/* @__PURE__ */ a("th", {
									className: "sticky left-0 z-20 bg-muted/40 px-3 py-2.5",
									children: /* @__PURE__ */ a("input", {
										type: "checkbox",
										"aria-label": "Chọn tất cả chuyến",
										checked: bt,
										onChange: (e) => rt(e.target.checked)
									})
								}),
								/* @__PURE__ */ a("th", {
									className: "sticky left-9 z-20 bg-muted/40 px-3 py-2.5 font-medium",
									children: "Mã đơn / Chuyến"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Ngày chạy"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Biển số"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Khách hàng"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Khu vực"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Cước gốc"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Sau NL"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Phí chờ"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Phí khác"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "VAT"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Tổng cộng"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Trạng thái chốt"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 font-medium",
									children: "Hóa đơn"
								}),
								/* @__PURE__ */ a("th", {
									className: "px-3 py-2.5 text-right font-medium",
									children: "Thao tác"
								})
							]
						}) }), /* @__PURE__ */ a("tbody", { children: A.rows.length === 0 ? /* @__PURE__ */ a("tr", { children: /* @__PURE__ */ a("td", {
							colSpan: 15,
							className: "px-4 py-8 text-center text-muted-foreground",
							children: "Không có chuyến nào khớp bộ lọc hiện tại."
						}) }) : A.rows.map((e) => /* @__PURE__ */ o("tr", {
							className: "border-b hover:bg-muted/20",
							children: [
								/* @__PURE__ */ a("td", {
									className: "sticky left-0 z-10 bg-card px-3 py-2",
									children: /* @__PURE__ */ a("input", {
										type: "checkbox",
										"aria-label": `Chọn chuyến ${e.order_code ?? e.trip_code}`,
										checked: F.includes(e.trip_id),
										onChange: (t) => it(e.trip_id, t.target.checked)
									})
								}),
								/* @__PURE__ */ o("td", {
									className: "sticky left-9 z-10 bg-card px-3 py-2 font-medium",
									children: [/* @__PURE__ */ a("div", { children: e.order_code ?? e.trip_code }), /* @__PURE__ */ a("div", {
										className: "text-xs text-muted-foreground",
										children: e.trip_code
									})]
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: e.run_date ?? "-"
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: e.plate_number ?? "-"
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.customer_name
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2",
									children: e.area_name ?? "-"
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: e.base_price ? k(e.base_price) : "-"
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: e.adjusted_price ? k(e.adjusted_price) : "-"
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: [/* @__PURE__ */ a("div", { children: k(e.waiting_fee) }), e.missing_waiting_mode_count > 0 && !e.is_settled && /* @__PURE__ */ a("span", {
										className: "text-xs text-amber-600",
										children: "Thiếu kiểu chờ"
									})]
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: k(e.other_fees_total)
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: k(e.vat_amount)
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right font-semibold whitespace-nowrap",
									children: k(e.total)
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 whitespace-nowrap",
									children: ae(e.settlement_status)
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-xs whitespace-nowrap",
									children: e.invoice_number ? `${e.invoice_symbol ? `${e.invoice_symbol}/` : ""}${e.invoice_number}` : "-"
								}),
								/* @__PURE__ */ a("td", {
									className: "px-3 py-2 text-right whitespace-nowrap",
									children: /* @__PURE__ */ o("div", {
										className: "flex justify-end gap-1.5",
										children: [
											/* @__PURE__ */ a(l, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => void at(e.trip_id),
												children: "Chi tiết"
											}),
											!e.is_settled && A.permissions.can_settle && /* @__PURE__ */ a(l, {
												type: "button",
												size: "sm",
												disabled: z,
												onClick: () => void ft([e.trip_id]),
												children: "Chốt cước"
											}),
											e.is_settled && A.permissions.can_attach_invoice && /* @__PURE__ */ a(l, {
												type: "button",
												size: "sm",
												variant: "outline",
												onClick: () => pt(e),
												children: "Hóa đơn"
											}),
											e.is_settled && A.permissions.can_void && /* @__PURE__ */ a(l, {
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
			/* @__PURE__ */ a(m, {
				open: we,
				onOpenChange: V,
				children: /* @__PURE__ */ a(h, {
					className: "max-h-[90vh] max-w-4xl overflow-y-auto",
					children: H && /* @__PURE__ */ o(i, { children: [
						/* @__PURE__ */ o(v, { children: [/* @__PURE__ */ o(te, {
							className: "flex items-center gap-3",
							children: [/* @__PURE__ */ o("span", { children: ["Chi tiết cước chuyến ", H.row.order_code ?? H.row.trip_code] }), ae(H.row.settlement_status)]
						}), /* @__PURE__ */ o(g, { children: [
							H.row.customer_name,
							" • Biển số ",
							H.row.plate_number ?? "-",
							" • Tổng:",
							" ",
							k(H.row.total)
						] })] }),
						/* @__PURE__ */ o("div", {
							className: "flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 p-3 text-sm",
							children: [/* @__PURE__ */ o("div", { children: [
								/* @__PURE__ */ o("span", { children: ["Cước điều chỉnh: ", k(H.charge?.adjusted_price)] }),
								/* @__PURE__ */ a("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ o("span", { children: ["Phí chờ: ", k(H.charge?.waiting_fee)] }),
								/* @__PURE__ */ a("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ o("span", { children: ["Phí khác: ", k(H.charge?.other_fees_total)] }),
								/* @__PURE__ */ a("span", {
									className: "mx-2",
									children: "•"
								}),
								/* @__PURE__ */ o("span", {
									className: "font-semibold",
									children: ["Tổng cộng: ", k(H.charge?.total)]
								})
							] }), /* @__PURE__ */ a(l, {
								type: "button",
								size: "sm",
								variant: "outline",
								disabled: z || $,
								onClick: () => void dt(H.row.trip_id),
								children: "Tính lại cước"
							})]
						}),
						/* @__PURE__ */ o(ne, {
							value: Ee,
							onValueChange: (e) => e && De(e),
							children: [
								/* @__PURE__ */ o(re, { children: [
									/* @__PURE__ */ o(C, {
										value: "waits",
										children: [
											"Giờ chờ (",
											H.waits.length,
											")"
										]
									}),
									/* @__PURE__ */ o(C, {
										value: "fees",
										children: [
											"Phí khác (",
											H.fees.length,
											")"
										]
									}),
									/* @__PURE__ */ o(C, {
										value: "notes",
										children: [
											"Phiếu giao (",
											H.notes.length,
											")"
										]
									}),
									/* @__PURE__ */ a(C, {
										value: "override",
										children: "Sửa tay giá"
									}),
									/* @__PURE__ */ o(C, {
										value: "settlements",
										children: [
											"Lịch sử chốt (",
											H.settlements.length,
											")"
										]
									})
								] }),
								/* @__PURE__ */ a(S, {
									value: "waits",
									className: "space-y-3 pt-3",
									children: H.waits.length === 0 ? /* @__PURE__ */ a("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có dữ liệu giờ chờ."
									}) : H.waits.map((e) => /* @__PURE__ */ o("div", {
										className: "flex flex-wrap items-center justify-between gap-3 rounded-md border p-3 text-sm",
										children: [/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a("div", {
											className: "font-medium",
											children: e.stop_label
										}), /* @__PURE__ */ o("div", {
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
												e.unit_price ? k(e.unit_price) : "-"
											]
										})] }), /* @__PURE__ */ o("div", {
											className: "w-48",
											children: [/* @__PURE__ */ o(b, {
												htmlFor: `wait-mode-${e.id}`,
												children: ["Kiểu chờ ", e.stop_label]
											}), /* @__PURE__ */ o("select", {
												id: `wait-mode-${e.id}`,
												className: T,
												disabled: z || $,
												value: e.waiting_mode ?? "",
												onChange: (t) => void ot(e.id, t.target.value),
												children: [
													/* @__PURE__ */ a("option", {
														value: "",
														children: "-- Chọn kiểu chờ --"
													}),
													/* @__PURE__ */ a("option", {
														value: "normal",
														children: "Thông thường"
													}),
													/* @__PURE__ */ a("option", {
														value: "engine_on",
														children: "Nổ máy"
													}),
													/* @__PURE__ */ a("option", {
														value: "engine_off",
														children: "Không nổ máy"
													})
												]
											})]
										})]
									}, e.id))
								}),
								/* @__PURE__ */ o(S, {
									value: "fees",
									className: "space-y-4 pt-3",
									children: [/* @__PURE__ */ a("div", {
										className: "space-y-2",
										children: H.fees.map((e) => /* @__PURE__ */ o("div", {
											className: "flex items-center justify-between gap-3 rounded-md border p-2.5 text-sm",
											children: [/* @__PURE__ */ o("div", { children: [
												/* @__PURE__ */ a("span", {
													className: "font-medium",
													children: e.fee_type_name
												}),
												" ",
												/* @__PURE__ */ a(x, {
													color: e.is_auto ? "info" : "gray",
													children: e.is_auto ? "Tự động" : "Nhập tay"
												}),
												e.stop_label && /* @__PURE__ */ o("span", {
													className: "ml-2 text-xs text-muted-foreground",
													children: [
														"(",
														e.stop_label,
														")"
													]
												}),
												e.note && /* @__PURE__ */ a("div", {
													className: "text-xs text-muted-foreground",
													children: e.note
												})
											] }), /* @__PURE__ */ o("div", {
												className: "flex items-center gap-2",
												children: [/* @__PURE__ */ a("span", {
													className: "font-medium",
													children: k(e.amount)
												}), !e.is_auto && /* @__PURE__ */ a(l, {
													type: "button",
													size: "sm",
													variant: "destructive",
													disabled: z || $,
													onClick: () => void ct(e.id),
													children: "Xóa phí"
												})]
											})]
										}, e.id))
									}), /* @__PURE__ */ o("form", {
										onSubmit: st,
										className: "grid gap-3 rounded-md border p-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-type",
												children: "Loại phí"
											}), /* @__PURE__ */ a("select", {
												id: "manual-fee-type",
												className: T,
												disabled: z || $,
												value: U,
												onChange: (e) => Oe(e.target.value),
												children: A.options.fee_types.map((e) => /* @__PURE__ */ a("option", {
													value: String(e.id),
													children: e.name
												}, e.id))
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-stop",
												children: "Điểm dừng"
											}), /* @__PURE__ */ o("select", {
												id: "manual-fee-stop",
												className: T,
												disabled: z || $,
												value: W,
												onChange: (e) => ke(e.target.value),
												children: [/* @__PURE__ */ a("option", {
													value: "",
													children: "Toàn chuyến"
												}), H.stops.map((e) => /* @__PURE__ */ a("option", {
													value: String(e.id),
													children: e.label
												}, e.id))]
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-qty",
												children: "Số lượng"
											}), /* @__PURE__ */ a(y, {
												id: "manual-fee-qty",
												type: "number",
												step: "0.01",
												disabled: z || $,
												value: G,
												onChange: (e) => Ae(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-unit-price",
												children: "Đơn giá"
											}), /* @__PURE__ */ a(y, {
												id: "manual-fee-unit-price",
												type: "number",
												step: "1",
												disabled: z || $,
												value: K,
												onChange: (e) => je(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-amount",
												children: "Thành tiền phí tay"
											}), /* @__PURE__ */ a(y, {
												id: "manual-fee-amount",
												type: "number",
												step: "1",
												required: !0,
												disabled: z || $,
												value: Me,
												onChange: (e) => Ne(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "manual-fee-note",
												children: "Ghi chú phí"
											}), /* @__PURE__ */ a(y, {
												id: "manual-fee-note",
												disabled: z || $,
												value: Pe,
												onChange: (e) => Fe(e.target.value)
											})] }),
											/* @__PURE__ */ a("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ a(l, {
													type: "submit",
													disabled: z || $ || !U,
													children: "Thêm phí tay"
												})
											})
										]
									})]
								}),
								/* @__PURE__ */ a(S, {
									value: "notes",
									className: "space-y-3 pt-3",
									children: /* @__PURE__ */ o("form", {
										onSubmit: lt,
										className: "space-y-3",
										children: [Ie.map((e, t) => /* @__PURE__ */ o("div", {
											className: "grid gap-2 rounded-md border p-2.5 sm:grid-cols-4",
											children: [
												/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ o(b, {
													htmlFor: `note-num-${t}`,
													children: ["Số phiếu #", t + 1]
												}), /* @__PURE__ */ a(y, {
													id: `note-num-${t}`,
													disabled: z || $,
													value: e.number,
													onChange: (e) => q((n) => n.map((n, r) => r === t ? {
														...n,
														number: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
													htmlFor: `note-actual-${t}`,
													children: "Kg thực tế"
												}), /* @__PURE__ */ a(y, {
													id: `note-actual-${t}`,
													type: "number",
													step: "0.01",
													disabled: z || $,
													value: e.actual_kg,
													onChange: (e) => q((n) => n.map((n, r) => r === t ? {
														...n,
														actual_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
													htmlFor: `note-charge-${t}`,
													children: "Kg tính cước"
												}), /* @__PURE__ */ a(y, {
													id: `note-charge-${t}`,
													type: "number",
													step: "0.01",
													disabled: z || $,
													value: e.chargeable_kg,
													onChange: (e) => q((n) => n.map((n, r) => r === t ? {
														...n,
														chargeable_kg: e.target.value
													} : n))
												})] }),
												/* @__PURE__ */ a("div", {
													className: "flex items-end",
													children: /* @__PURE__ */ a(l, {
														type: "button",
														variant: "destructive",
														size: "sm",
														disabled: z || $,
														onClick: () => q((e) => e.filter((e, n) => n !== t)),
														children: "Bỏ dòng"
													})
												})
											]
										}, t)), /* @__PURE__ */ o("div", {
											className: "flex gap-2",
											children: [/* @__PURE__ */ a(l, {
												type: "button",
												variant: "outline",
												disabled: z || $,
												onClick: () => q((e) => [...e, {
													number: "",
													actual_kg: "",
													chargeable_kg: ""
												}]),
												children: "Thêm dòng phiếu"
											}), /* @__PURE__ */ a(l, {
												type: "submit",
												disabled: z || $,
												children: "Lưu phiếu giao"
											})]
										})]
									})
								}),
								/* @__PURE__ */ a(S, {
									value: "override",
									className: "pt-3",
									children: /* @__PURE__ */ o("form", {
										onSubmit: ut,
										className: "grid gap-3 sm:grid-cols-2",
										children: [
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "override-base",
												children: "Giá gốc"
											}), /* @__PURE__ */ a(y, {
												id: "override-base",
												type: "number",
												disabled: z || $,
												value: Le,
												onChange: (e) => Re(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "override-fuel",
												children: "Phụ phí nhiên liệu (%)"
											}), /* @__PURE__ */ a(y, {
												id: "override-fuel",
												type: "number",
												step: "0.01",
												disabled: z || $,
												value: ze,
												onChange: (e) => Be(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "override-adjusted",
												children: "Giá sau điều chỉnh"
											}), /* @__PURE__ */ a(y, {
												id: "override-adjusted",
												type: "number",
												disabled: z || $,
												value: Ve,
												onChange: (e) => He(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
												htmlFor: "override-vat",
												children: "VAT (%)"
											}), /* @__PURE__ */ a(y, {
												id: "override-vat",
												type: "number",
												step: "0.01",
												disabled: z || $,
												value: Ue,
												onChange: (e) => We(e.target.value)
											})] }),
											/* @__PURE__ */ o("div", {
												className: "sm:col-span-2",
												children: [/* @__PURE__ */ a(b, {
													htmlFor: "override-note",
													children: "Ghi chú cước"
												}), /* @__PURE__ */ a(y, {
													id: "override-note",
													disabled: z || $,
													value: Ge,
													onChange: (e) => Ke(e.target.value)
												})]
											}),
											/* @__PURE__ */ a("div", {
												className: "sm:col-span-2",
												children: /* @__PURE__ */ a(l, {
													type: "submit",
													disabled: z || $,
													children: "Lưu điều chỉnh tay"
												})
											})
										]
									})
								}),
								/* @__PURE__ */ a(S, {
									value: "settlements",
									className: "space-y-3 pt-3",
									children: H.settlements.length === 0 ? /* @__PURE__ */ a("p", {
										className: "text-sm text-muted-foreground",
										children: "Chưa có bản chốt nào."
									}) : H.settlements.map((e) => /* @__PURE__ */ o("div", {
										className: "space-y-2 rounded-md border p-3 text-sm",
										children: [
											/* @__PURE__ */ o("div", {
												className: "flex flex-wrap items-center justify-between gap-2",
												children: [/* @__PURE__ */ o("div", {
													className: "font-medium",
													children: [
														"Bản chốt #",
														e.id,
														" • ",
														k(e.total)
													]
												}), /* @__PURE__ */ a(x, {
													color: e.voided_at ? "warning" : "success",
													children: e.voided_at ? "Đã hủy" : "Hiệu lực"
												})]
											}),
											/* @__PURE__ */ o("div", {
												className: "text-xs text-muted-foreground",
												children: [
													"Chốt lúc: ",
													e.settled_at,
													e.settled_by_name ? ` bởi ${e.settled_by_name}` : "",
													e.invoice_number ? ` • Hóa đơn: ${e.invoice_symbol ?? ""}/${e.invoice_number} (${e.invoice_date ?? ""})` : "",
													e.void_reason ? ` • Lý do hủy: ${e.void_reason}` : ""
												]
											}),
											/* @__PURE__ */ a("ul", {
												className: "list-disc pl-5 text-xs",
												children: e.items.map((e) => /* @__PURE__ */ o("li", { children: [
													e.description,
													e.waiting_mode ? ` (${oe(e.waiting_mode)})` : "",
													": ",
													k(e.amount)
												] }, e.id))
											})
										]
									}, e.id))
								})
							]
						}),
						/* @__PURE__ */ o(_, { children: [!H.row.is_settled && A.permissions.can_settle && /* @__PURE__ */ a(l, {
							type: "button",
							disabled: z,
							onClick: () => void ft([H.row.trip_id]),
							children: "Chốt cước chuyến này"
						}), /* @__PURE__ */ a(l, {
							type: "button",
							variant: "outline",
							onClick: () => V(!1),
							children: "Đóng"
						})] })
					] })
				})
			}),
			/* @__PURE__ */ a(m, {
				open: J !== null,
				onOpenChange: (e) => !e && Y(null),
				children: /* @__PURE__ */ o(h, { children: [/* @__PURE__ */ o(v, { children: [/* @__PURE__ */ a(te, { children: "Gắn thông tin hóa đơn" }), /* @__PURE__ */ a(g, { children: "Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực." })] }), /* @__PURE__ */ o("form", {
					onSubmit: mt,
					className: "space-y-3",
					children: [
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "invoice-symbol",
							children: "Ký hiệu hóa đơn"
						}), /* @__PURE__ */ a(y, {
							id: "invoice-symbol",
							value: qe,
							onChange: (e) => Je(e.target.value)
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "invoice-number",
							children: "Số hóa đơn"
						}), /* @__PURE__ */ a(y, {
							id: "invoice-number",
							required: !0,
							value: Ye,
							onChange: (e) => Xe(e.target.value)
						})] }),
						/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
							htmlFor: "invoice-date",
							children: "Ngày hóa đơn"
						}), /* @__PURE__ */ a(y, {
							id: "invoice-date",
							type: "date",
							required: !0,
							value: Ze,
							onChange: (e) => Qe(e.target.value)
						})] }),
						/* @__PURE__ */ o(_, { children: [/* @__PURE__ */ a(l, {
							type: "button",
							variant: "outline",
							onClick: () => Y(null),
							children: "Hủy"
						}), /* @__PURE__ */ a(l, {
							type: "submit",
							disabled: z,
							children: "Lưu hóa đơn"
						})] })
					]
				})] })
			}),
			/* @__PURE__ */ a(m, {
				open: $e !== null,
				onOpenChange: (e) => !e && X(null),
				children: /* @__PURE__ */ o(h, { children: [/* @__PURE__ */ o(v, { children: [/* @__PURE__ */ a(te, { children: "Hủy bản chốt cước" }), /* @__PURE__ */ a(g, { children: "Nhập lý do hủy bản chốt để mở khóa cước tạm tính cho chuyến này." })] }), /* @__PURE__ */ o("form", {
					onSubmit: gt,
					className: "space-y-3",
					children: [/* @__PURE__ */ o("div", { children: [/* @__PURE__ */ a(b, {
						htmlFor: "void-reason",
						children: "Lý do hủy bản chốt"
					}), /* @__PURE__ */ a(y, {
						id: "void-reason",
						required: !0,
						value: et,
						onChange: (e) => tt(e.target.value)
					})] }), /* @__PURE__ */ o(_, { children: [/* @__PURE__ */ a(l, {
						type: "button",
						variant: "outline",
						onClick: () => X(null),
						children: "Đóng"
					}), /* @__PURE__ */ a(l, {
						type: "submit",
						variant: "destructive",
						disabled: z,
						children: "Xác nhận hủy chốt"
					})] })]
				})] })
			})
		]
	});
}
export { A as default };
