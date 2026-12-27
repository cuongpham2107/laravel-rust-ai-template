import { Form as e, Head as t, Link as n } from "@inertiajs/react";
import { useMemo as r, useState as i } from "react";
import { Fragment as a, jsx as o, jsxs as s } from "react/jsx-runtime";
// resources/js/components/ReportFilters.tsx
function c({ action: t, year: n, month: r, station: i, plate: a }) {
	return /* @__PURE__ */ s(e, {
		method: "get",
		action: t,
		className: "flex flex-wrap items-end gap-3 rounded-lg border border-border bg-card p-4 shadow-xs",
		children: [
			/* @__PURE__ */ s("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Năm", /* @__PURE__ */ o("input", {
					type: "number",
					name: "year",
					defaultValue: n,
					className: "h-9 w-24 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			/* @__PURE__ */ s("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Tháng", /* @__PURE__ */ o("input", {
					type: "number",
					name: "month",
					min: 1,
					max: 12,
					defaultValue: r,
					className: "h-9 w-20 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			i !== void 0 && /* @__PURE__ */ s("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Ga", /* @__PURE__ */ o("input", {
					type: "text",
					name: "station",
					defaultValue: i ?? "",
					className: "h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			a !== void 0 && /* @__PURE__ */ s("label", {
				className: "flex flex-col gap-1 text-xs font-medium text-muted-foreground",
				children: ["Biển số", /* @__PURE__ */ o("input", {
					type: "text",
					name: "plate",
					defaultValue: a ?? "",
					placeholder: "VD: 29H-12345",
					className: "h-9 w-40 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
				})]
			}),
			/* @__PURE__ */ o("button", {
				type: "submit",
				className: "inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground shadow-xs transition hover:opacity-90",
				children: "Xem báo cáo"
			})
		]
	});
}
// resources/js/pages/Admin/DriverTimesheetReport.tsx
var l = [
	{
		key: "full",
		label: "Tổng X"
	},
	{
		key: "morning_half",
		label: "Tổng X/2"
	},
	{
		key: "night_half",
		label: "Tổng Y/2"
	},
	{
		key: "day_total",
		label: "Tổng làm ca ngày (X + X/2)"
	},
	{
		key: "night_total",
		label: "Tổng làm ca đêm (X + Y/2)"
	}
];
function u(e) {
	switch (e) {
		case "full": return "X";
		case "morning_half": return "X/2";
		case "night_half": return "Y/2";
		default: return "—";
	}
}
function d(e) {
	return e <= 0 ? "–" : `${Number(e.toFixed(2))}h`;
}
function f({ year: e, month: f, station: p, daysInMonth: m, rows: h, daily_totals: g, raw_shifts: _, exportUrl: v }) {
	let y = Array.from({ length: m }, (e, t) => t + 1), [b, x] = i(null), [S, C] = i(""), w = r(() => new Map(g.map((e) => [e.day, e])), [g]), T = b ? h.find((e) => e.driver_id === b.driverId) : null, E = r(() => {
		let e = S.trim().toLowerCase();
		return _.filter((t) => b && (t.driver_id !== b.driverId || t.day !== b.day) ? !1 : e === "" || [
			t.employee_code ?? "",
			t.driver_name,
			t.plate ?? ""
		].join(" ").toLowerCase().includes(e));
	}, [
		_,
		b,
		S
	]);
	return /* @__PURE__ */ s(a, { children: [/* @__PURE__ */ o(t, { title: "Bảng công lái xe" }), /* @__PURE__ */ s("main", {
		className: "w-full space-y-4",
		children: [
			/* @__PURE__ */ s("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ s("div", { children: [/* @__PURE__ */ o("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Bảng công lái xe"
				}), /* @__PURE__ */ s("p", {
					className: "text-sm text-slate-500",
					children: [
						"Tháng ",
						f,
						"/",
						e
					]
				})] }), /* @__PURE__ */ s("div", {
					className: "flex items-center gap-3",
					children: [/* @__PURE__ */ o("a", {
						href: v,
						className: "rounded bg-emerald-600 px-3 py-1.5 text-sm font-medium text-white hover:bg-emerald-500",
						children: "Xuất Excel"
					}), /* @__PURE__ */ o(n, {
						href: "/admin",
						className: "text-sm text-blue-600 hover:underline",
						children: "Về bảng điều khiển"
					})]
				})]
			}),
			/* @__PURE__ */ o(c, {
				action: "/admin/driver-timesheet-reports",
				year: e,
				month: f,
				station: p
			}),
			/* @__PURE__ */ o("div", {
				className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
				children: /* @__PURE__ */ s("table", {
					className: "min-w-full text-sm",
					children: [
						/* @__PURE__ */ o("thead", {
							className: "bg-slate-50 text-center text-slate-600",
							children: /* @__PURE__ */ s("tr", { children: [
								/* @__PURE__ */ o("th", {
									className: "px-2 py-2 text-left",
									children: "Mã NV"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-2 py-2 text-left",
									children: "Lái xe"
								}),
								y.map((e) => /* @__PURE__ */ o("th", {
									className: "px-2 py-2",
									children: e
								}, e)),
								/* @__PURE__ */ o("th", {
									className: "px-2 py-2",
									children: "Tổng công"
								})
							] })
						}),
						/* @__PURE__ */ s("tbody", { children: [h.map((e) => /* @__PURE__ */ s("tr", {
							"data-testid": `timesheet-row-${e.driver_id}`,
							className: "border-t border-slate-100 text-center",
							children: [
								/* @__PURE__ */ o("td", {
									className: "px-2 py-2 text-left",
									children: e.employee_code ?? ""
								}),
								/* @__PURE__ */ o("td", {
									className: "px-2 py-2 text-left",
									children: e.driver_name
								}),
								e.days.map((t) => {
									let n = t.symbol !== "" || t.is_short, r = b?.driverId === e.driver_id && b.day === t.day;
									return /* @__PURE__ */ o("td", {
										"data-testid": `timesheet-cell-${e.driver_id}-${t.day}`,
										onClick: n ? () => x({
											driverId: e.driver_id,
											day: t.day
										}) : void 0,
										className: [
											"px-2 py-2",
											n ? "cursor-pointer hover:brightness-95" : "",
											t.is_short ? "bg-amber-50 text-amber-700" : "",
											t.is_mismatch ? "font-semibold text-red-600" : "",
											r ? "ring-2 ring-inset ring-sky-500" : ""
										].join(" "),
										children: t.symbol
									}, t.day);
								}),
								/* @__PURE__ */ o("td", {
									className: "px-2 py-2 font-medium",
									children: e.total_credit
								})
							]
						}, e.driver_id)), h.length === 0 && /* @__PURE__ */ o("tr", { children: /* @__PURE__ */ o("td", {
							className: "px-3 py-6 text-center text-slate-500",
							colSpan: m + 3,
							children: "Chưa có ca trực trong tháng."
						}) })] }),
						/* @__PURE__ */ o("tfoot", {
							className: "border-t-2 border-slate-200 bg-slate-50 text-center font-semibold",
							children: l.map(({ key: e, label: t }) => {
								let n = g.reduce((t, n) => t + n[e], 0);
								return /* @__PURE__ */ s("tr", { children: [
									/* @__PURE__ */ o("td", {
										colSpan: 2,
										className: "px-3 py-2 text-left",
										children: t
									}),
									y.map((t) => /* @__PURE__ */ o("td", {
										className: "px-2 py-2",
										children: w.get(t)?.[e] ?? 0
									}, t)),
									/* @__PURE__ */ o("td", {
										className: "px-2 py-2",
										children: n
									})
								] }, e);
							})
						})
					]
				})
			}),
			/* @__PURE__ */ o("p", {
				className: "text-xs text-slate-500",
				children: "Ký hiệu: X = đủ ngày, X/2 = nửa ngày, Y/2 = nửa đêm, ! = thiếu giờ. Chữ đỏ = khác ca chọn trên app. Bấm một ô để lọc dữ liệu chấm vào-ra."
			}),
			/* @__PURE__ */ s("section", {
				"aria-labelledby": "timesheet-logs-heading",
				className: "space-y-2",
				children: [/* @__PURE__ */ s("div", {
					className: "flex flex-wrap items-center gap-3",
					children: [
						/* @__PURE__ */ o("h2", {
							id: "timesheet-logs-heading",
							className: "text-base font-semibold text-slate-900",
							children: "Dữ liệu chấm vào-ra"
						}),
						/* @__PURE__ */ s("span", {
							className: "text-xs text-slate-500",
							children: [
								E.length,
								" ca",
								b ? ` · đang lọc: ${T?.driver_name ?? `Lái xe #${b.driverId}`} ngày ${b.day}` : ""
							]
						}),
						/* @__PURE__ */ s("div", {
							className: "ml-auto flex items-center gap-2",
							children: [/* @__PURE__ */ o("input", {
								type: "search",
								value: S,
								onChange: (e) => C(e.target.value),
								placeholder: "Tìm mã NV, tên hoặc biển số…",
								"aria-label": "Tìm mã nhân viên, tên hoặc biển số",
								className: "h-9 w-64 rounded-md border border-input bg-background px-2.5 text-sm text-foreground"
							}), (b || S !== "") && /* @__PURE__ */ o("button", {
								type: "button",
								onClick: () => {
									x(null), C("");
								},
								className: "h-9 rounded border border-slate-300 px-3 text-sm font-medium text-slate-700 hover:bg-slate-50",
								children: "Bỏ lọc"
							})]
						})
					]
				}), /* @__PURE__ */ o("div", {
					className: "overflow-x-auto rounded-lg border border-border bg-card shadow-xs",
					children: /* @__PURE__ */ s("table", {
						className: "min-w-full text-sm",
						"data-testid": "raw-shift-table",
						children: [/* @__PURE__ */ o("thead", {
							className: "bg-slate-50 text-left text-slate-600",
							children: /* @__PURE__ */ s("tr", { children: [
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Mã NV"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Họ và tên"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Ngày công"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Giờ vào"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Giờ ra"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Giờ ca ngày"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Giờ ca đêm"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Ca chọn trên app"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Công tính ra"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Ghi chú"
								}),
								/* @__PURE__ */ o("th", {
									className: "px-3 py-2",
									children: "Xe"
								})
							] })
						}), /* @__PURE__ */ s("tbody", { children: [E.map((e) => /* @__PURE__ */ s("tr", {
							"data-testid": `raw-shift-row-${e.shift_id}`,
							className: ["border-t border-slate-100", e.is_mismatch ? "bg-rose-50" : ""].join(" "),
							children: [
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2",
									children: e.employee_code ?? "—"
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 font-medium",
									children: e.driver_name
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2",
									children: e.date
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 tabular-nums",
									children: e.check_in
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 tabular-nums",
									children: e.check_out ?? "Đang trong ca"
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 tabular-nums",
									children: d(e.day_hours)
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2 tabular-nums",
									children: d(e.night_hours)
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2",
									children: u(e.picked)
								}),
								/* @__PURE__ */ s("td", {
									className: ["px-3 py-2 font-semibold", e.is_mismatch ? "text-red-600" : ""].join(" "),
									children: [e.is_short ? "Thiếu giờ" : u(e.computed), e.is_mismatch && !e.is_short && /* @__PURE__ */ o("span", {
										className: "font-normal",
										children: " (lệch ca chọn)"
									})]
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2",
									children: e.mismatch_note ?? ""
								}),
								/* @__PURE__ */ o("td", {
									className: "px-3 py-2",
									children: e.plate ?? "—"
								})
							]
						}, e.shift_id)), E.length === 0 && /* @__PURE__ */ o("tr", { children: /* @__PURE__ */ o("td", {
							colSpan: 11,
							className: "px-3 py-6 text-center text-slate-500",
							children: "Không có ca nào."
						}) })] })]
					})
				})]
			})
		]
	})] });
}
export { f as default };
