import { Head as e, Link as t, usePage as n } from "@inertiajs/react";
import * as r from "react";
import i, { Children as a, createContext as o, forwardRef as s, useCallback as c, useContext as l, useEffect as u, useImperativeHandle as d, useLayoutEffect as f, useMemo as p, useReducer as m, useRef as h, useState as g } from "react";
import { Fragment as _, jsx as v, jsxs as y } from "react/jsx-runtime";
import { createPortal as b } from "react-dom";
// ../../../../../../Deverlop/Laravel/laravel-rust-demo/node_modules/@vis.gl/react-google-maps/dist/chunks/use-map-3d-Bc_q95nK.mjs
function x(e, t, n) {
	let r = h(null);
	u(() => {
		e && (n !== void 0 || r.current === e) && (r.current = e, e[t] = n);
	}, [
		e,
		t,
		n
	]);
}
var S = Object.assign({}, r), C = S.useInsertionEffect, w = C && C !== S.useLayoutEffect ? C : (e) => {
	e();
};
function T() {
	throw Error("useEffectEvent: invalid call during rendering.");
}
function E(e) {
	let t = h(T);
	return w(() => {
		t.current = e;
	}, [e]), ((...e) => t.current(...e));
}
var D = E, O = () => {};
function k(e, t, n) {
	let r = D(n ?? O), i = !!n;
	u(() => {
		if (!e || !t || !i) return;
		let n = r;
		return e.addEventListener(t, n), () => e.removeEventListener(t, n);
	}, [
		e,
		t,
		i
	]);
}
function A(e, t) {
	var n = {};
	for (var r in e) Object.prototype.hasOwnProperty.call(e, r) && t.indexOf(r) < 0 && (n[r] = e[r]);
	if (e != null && typeof Object.getOwnPropertySymbols == "function") for (var i = 0, r = Object.getOwnPropertySymbols(e); i < r.length; i++) t.indexOf(r[i]) < 0 && Object.prototype.propertyIsEnumerable.call(e, r[i]) && (n[r[i]] = e[r[i]]);
	return n;
}
function j(e, t, n, r) {
	function i(e) {
		return e instanceof n ? e : new n(function(t) {
			t(e);
		});
	}
	return new (n ||= Promise)(function(n, a) {
		function o(e) {
			try {
				c(r.next(e));
			} catch (e) {
				a(e);
			}
		}
		function s(e) {
			try {
				c(r.throw(e));
			} catch (e) {
				a(e);
			}
		}
		function c(e) {
			e.done ? n(e.value) : i(e.value).then(o, s);
		}
		c((r = r.apply(e, t || [])).next());
	});
}
var ee = (e) => `The setOptions() function should only be called once. The options passed to the additional call (${JSON.stringify(e)}) will be ignored.`, te = (e) => `The google.maps.importLibrary() function is already defined, and @googlemaps/js-api-loader will use the existing function instead of overwriting it. The options passed to setOptions (${JSON.stringify(e)}) will be ignored.`, ne = "No options were set before calling importLibrary. Make sure to configure the loader using setOptions().", M = "There already is a script loading the Google Maps JavaScript API, and no google.maps.importLibrary function is defined. @googlemaps/js-api-loader will proceed to bootstrap the API with the specified options, but the existing script might cause problems using the API. Make sure to remove the script loading the API.", re = "The 'apiKey' parameter was used in setOptions(), but 'key' is the correct parameter name. Please update your configuration.", ie = (e, t) => `Failed to create Trusted Types policy "${e}": ${t instanceof Error ? t.message : String(t)}.\n\nIf your Content Security Policy uses "require-trusted-types-for 'script'", allow this policy with "trusted-types ${e} google-maps-api-loader google-maps-api#html lit-html". The "google-maps-api-loader", "lit-html", and "google-maps-api#html" policies are required for full Maps JavaScript API execution. Falling back to a string script URL.`, ae = process.env.NODE_ENV !== "production", N = ae ? (e) => {
	console.warn(`[@googlemaps/js-api-loader] ${e}`);
} : () => {}, oe = ae ? (e) => {
	console.info(`[@googlemaps/js-api-loader] ${e}`);
} : () => {}, se = "@googlemaps/js-api-loader", ce = { createScriptURL: (e) => e }, P;
function le() {
	if (P) return P;
	let e = globalThis.trustedTypes;
	if (!e) return P = ce, P;
	try {
		P = e.createPolicy(se, { createScriptURL: (e) => e });
	} catch (e) {
		N(ie(se, e)), P = ce;
	}
	return P;
}
function ue(e, t) {
	e.src = le().createScriptURL(t);
}
var de = (e) => {
	var t, n, r, i = "The Google Maps JavaScript API", a = "google", o = "importLibrary", s = document, c = window, l = c[a] || (c[a] = {}), u = l.maps ||= {}, d = /* @__PURE__ */ new Set(), f = new URLSearchParams(), p = () => t ||= new Promise(async (o, c) => {
		for (r in await (n = s.createElement("script")), f.set("libraries", [...d] + ""), e) f.set(r.replace(/[A-Z]/g, (e) => "_" + e[0].toLowerCase()), e[r]);
		f.set("callback", a + ".maps.__ib__"), ue(n, "https://maps.googleapis.com/maps/api/js?" + f), u.__ib__ = o, n.onerror = () => t = c(Error(i + " could not load.")), n.nonce = s.querySelector("script[nonce]")?.nonce || "", s.head.append(n);
	});
	u[o] ? console.warn(i + " only loads once. Ignoring:", e) : u[o] = (e, ...t) => d.add(e) && p().then(() => u[o](e, ...t));
}, fe = process.env.NODE_ENV !== "production", pe = !1;
function me(e) {
	pe ? N(ee(e)) : (e.apiKey && (N(re), e.key ||= e.apiKey), ge(e), pe = !0);
}
async function he(e) {
	if (pe || N(ne), !window?.google?.maps?.importLibrary) throw Error("google.maps.importLibrary is not installed.");
	return await google.maps.importLibrary(e);
}
function ge(e) {
	let t = !!window.google?.maps?.importLibrary;
	t ? oe(te(e)) : fe && document.querySelector("script[src*=\"maps.googleapis.com/maps/api/js\"]") && N(M), t || de(e);
}
var F = {
	NOT_LOADED: "NOT_LOADED",
	LOADING: "LOADING",
	LOADED: "LOADED",
	FAILED: "FAILED",
	AUTH_FAILURE: "AUTH_FAILURE"
}, _e = "1.10.2", ve = "GMP_visgl_rgmlibrary_v1_default", ye = [`gmp_visgl_reactgooglemaps_v${_e}`], I = i.createContext(null), L = F.NOT_LOADED, R, be = /* @__PURE__ */ new Set();
function z(e) {
	e !== L && (L = e, be.forEach((e) => e(L)));
}
function xe() {
	let [e, t] = g({});
	return {
		mapInstances: e,
		addMapInstance: (e, n = "default") => {
			t((t) => Object.assign(Object.assign({}, t), { [n]: e }));
		},
		removeMapInstance: (e = "default") => {
			t((t) => {
				var n = e;
				return t[n], A(t, [typeof n == "symbol" ? n : n + ""]);
			});
		},
		clearMapInstances: () => {
			t({});
		}
	};
}
function Se() {
	let [e, t] = g({});
	return {
		map3dInstances: e,
		addMap3DInstance: (e, n = "default") => {
			t((t) => Object.assign(Object.assign({}, t), { [n]: e }));
		},
		removeMap3DInstance: (e = "default") => {
			t((t) => {
				var n = e;
				return t[n], A(t, [typeof n == "symbol" ? n : n + ""]);
			});
		},
		clearMap3DInstances: () => {
			t({});
		}
	};
}
function Ce(e) {
	let { onLoad: t, onError: n, apiKey: r, version: i, libraries: a = [], region: o, language: s, authReferrerPolicy: l, channel: d, solutionChannel: f, fetchAppCheckToken: h } = e, [_, v] = g(L), [y, b] = m((e, t) => e[t.name] ? e : Object.assign(Object.assign({}, e), { [t.name]: t.value }), {}), x = p(() => {
		let e = {
			apiKey: r,
			version: i,
			libraries: a.join(","),
			region: o,
			language: s,
			authReferrerPolicy: l,
			channel: d,
			solutionChannel: f
		};
		return JSON.stringify(e);
	}, [
		r,
		i,
		a,
		o,
		s,
		l,
		d,
		f
	]), S = c((e) => j(this, void 0, void 0, function* () {
		if (y[e]) return y[e];
		let t = yield he(e);
		return b({
			name: e,
			value: t
		}), t;
	}), [y]);
	return u(() => (be.add(v), v(L), () => {
		be.delete(v);
	}), []), u(() => {
		j(this, void 0, void 0, function* () {
			try {
				R && R !== x && console.warn("The Google Maps JavaScript API has already been loaded with different parameters. The new parameters will be ignored. If you need to use different parameters, please refresh the page.");
				let e = [
					"core",
					"maps",
					...a
				], n = Object.fromEntries(Object.entries({
					key: r,
					v: i,
					libraries: a,
					region: o,
					language: s,
					authReferrerPolicy: l
				}).filter(([, e]) => e !== void 0));
				if (d !== void 0 && d >= 0 && d <= 999 && (n.channel = String(d)), f === void 0 ? n.solutionChannel = ve : f !== "" && (n.solutionChannel = f), window.google?.maps?.importLibrary) {
					let r = !R;
					r && (R = x, me(n)), yield Promise.all(e.map((e) => S(e))), r && z(F.LOADED), t && t();
					return;
				}
				if (L === F.LOADING || L === F.LOADED) {
					L === F.LOADED && t && t();
					return;
				}
				R = x, z(F.LOADING), me(n), yield Promise.all(e.map((e) => S(e))), z(F.LOADED), t && t();
			} catch (e) {
				z(F.FAILED), n ? n(e) : console.error("The Google Maps JavaScript API failed to load.", e);
			}
		});
	}, [
		x,
		t,
		n,
		S,
		a
	]), u(() => {
		if (_ !== F.LOADED) return;
		let e = google.maps.Settings.getInstance();
		h && (e.fetchAppCheckToken = h);
	}, [_, h]), {
		status: _,
		loadedLibraries: y,
		importLibrary: S
	};
}
function we(e) {
	return p(() => e.disableUsageAttribution ? null : ye, [e.disableUsageAttribution]);
}
var Te = (e) => {
	let { children: t } = e, n = A(e, ["children"]), { mapInstances: r, addMapInstance: a, removeMapInstance: o, clearMapInstances: s } = xe(), { map3dInstances: c, addMap3DInstance: l, removeMap3DInstance: u, clearMap3DInstances: d } = Se(), { status: f, loadedLibraries: m, importLibrary: h } = Ce(n), g = we(n), _ = p(() => ({
		mapInstances: r,
		addMapInstance: a,
		removeMapInstance: o,
		clearMapInstances: s,
		map3dInstances: c,
		addMap3DInstance: l,
		removeMap3DInstance: u,
		clearMap3DInstances: d,
		status: f,
		loadedLibraries: m,
		importLibrary: h,
		internalUsageAttributionIds: g
	}), [
		r,
		a,
		o,
		s,
		c,
		l,
		u,
		d,
		f,
		m,
		h,
		g
	]);
	return i.createElement(I.Provider, { value: _ }, t);
};
function Ee() {
	let [e, t] = g(null);
	return [e, c((e) => t(e), [t])];
}
function De() {
	return l(I)?.status || F.NOT_LOADED;
}
function Oe() {
	return De() === F.LOADED;
}
function B(e) {
	let t = Oe(), n = l(I);
	return u(() => {
		t && n && n.importLibrary(e);
	}, [
		t,
		n,
		e
	]), n?.loadedLibraries[e] ?? null;
}
function ke() {
	let [, e] = m((e) => e + 1, 0);
	return e;
}
var Ae = {
	center: {
		lat: 0,
		lng: 0,
		altitude: 0
	},
	range: 0,
	heading: 0,
	tilt: 0,
	roll: 0
}, je = [
	"center",
	"range",
	"heading",
	"tilt",
	"roll"
];
function Me(e, t, n) {
	let r = e[n];
	if (r != null) {
		if (n === "center") {
			let e = r;
			t.current.center = e.toJSON ? e.toJSON() : e;
		} else t.current[n] = r;
	}
}
function Ne(e) {
	let t = ke(), n = h(Object.assign({}, Ae));
	return u(() => {
		if (!e) return;
		let r = [];
		for (let i of je) {
			let a = `gmp-${i}change`, o = () => {
				Me(e, n, i), t();
			};
			e.addEventListener(a, o), r.push(() => e.removeEventListener(a, o));
		}
		return () => {
			for (let e of r) e();
		};
	}, [e, t]), n;
}
function Pe(e) {
	let t = B("maps3d"), [n, r] = g(!1), [, i] = Ee(), [a, o] = Ee(), s = Ne(a);
	return u(() => {
		customElements.whenDefined("gmp-map-3d").then(() => {
			r(!0);
		});
	}, []), u(() => {
		if (!a) return;
		let { center: t, heading: n, tilt: r, range: i, roll: o, defaultCenter: s, defaultHeading: c, defaultTilt: l, defaultRange: u, defaultRoll: d, id: f, style: p, className: m, children: h, onCenterChanged: g, onHeadingChanged: _, onTiltChanged: v, onRangeChanged: y, onRollChanged: b, onCameraChanged: x, onClick: S, onSteadyChange: C, onAnimationEnd: w, onError: T, mode: E, gestureHandling: D } = e, O = A(e, /* @__PURE__ */ "center.heading.tilt.range.roll.defaultCenter.defaultHeading.defaultTilt.defaultRange.defaultRoll.id.style.className.children.onCenterChanged.onHeadingChanged.onTiltChanged.onRangeChanged.onRollChanged.onCameraChanged.onClick.onSteadyChange.onAnimationEnd.onError.mode.gestureHandling".split(".")), k = t ?? s, j = n ?? c, ee = r ?? l, te = i ?? u, ne = o ?? d, M = Object.assign({}, O);
		k && (M.center = k), j !== void 0 && (M.heading = j), ee !== void 0 && (M.tilt = ee), te !== void 0 && (M.range = te), ne !== void 0 && (M.roll = ne), Object.assign(a, M);
	}, [a]), [
		a,
		i,
		o,
		s,
		!!t && n
	];
}
function Fe(e) {
	return e ? "toJSON" in e && typeof e.toJSON == "function" ? e.toJSON() : e : null;
}
function Ie(e, t, n) {
	let r = Fe(n.center), i = r?.lat ?? null, a = r?.lng ?? null, o = r?.altitude ?? null, s = n.range ?? null, c = n.heading ?? null, l = n.tilt ?? null, u = n.roll ?? null;
	f(() => {
		if (!e) return;
		let n = t.current;
		i !== null && a !== null && (n.center.lat !== i || n.center.lng !== a || o !== null && n.center.altitude !== o) && (e.center = {
			lat: i,
			lng: a,
			altitude: o ?? n.center.altitude ?? 0
		}), s !== null && n.range !== s && (e.range = s), c !== null && n.heading !== c && (e.heading = c), l !== null && n.tilt !== l && (e.tilt = l), u !== null && n.roll !== u && (e.roll = u);
	});
}
var Le = [
	"gmp-centerchange",
	"gmp-headingchange",
	"gmp-tiltchange",
	"gmp-rangechange",
	"gmp-rollchange"
];
function V(e, t) {
	let n = e.center, r;
	return r = n && "toJSON" in n && typeof n.toJSON == "function" ? n.toJSON() : n || {
		lat: 0,
		lng: 0,
		altitude: 0
	}, {
		type: t,
		map3d: e,
		detail: {
			center: r,
			range: e.range || 0,
			heading: e.heading || 0,
			tilt: e.tilt || 0,
			roll: e.roll || 0
		}
	};
}
function Re(e, t) {
	let n = t;
	return {
		type: "gmp-click",
		map3d: e,
		detail: {
			position: t.position || null,
			placeId: n.placeId
		}
	};
}
function ze(e, t) {
	return {
		type: "gmp-steadychange",
		map3d: e,
		detail: { isSteady: t.isSteady }
	};
}
function Be(e, t) {
	let { onCenterChanged: n, onHeadingChanged: r, onTiltChanged: i, onRangeChanged: a, onRollChanged: o, onCameraChanged: s, onClick: c, onSteadyChange: l, onAnimationEnd: d, onError: f } = t;
	H(e, "gmp-centerchange", n, V), H(e, "gmp-headingchange", r, V), H(e, "gmp-tiltchange", i, V), H(e, "gmp-rangechange", a, V), H(e, "gmp-rollchange", o, V), u(() => {
		if (!e || !s) return;
		let t = () => {
			s(V(e, "camerachange"));
		};
		for (let n of Le) e.addEventListener(n, t);
		return () => {
			for (let n of Le) e.removeEventListener(n, t);
		};
	}, [e, s]), u(() => {
		if (!e || !c) return;
		let t = (t) => {
			c(Re(e, t));
		};
		return e.addEventListener("gmp-click", t), () => e.removeEventListener("gmp-click", t);
	}, [e, c]), u(() => {
		if (!e || !l) return;
		let t = (t) => {
			l(ze(e, t));
		};
		return e.addEventListener("gmp-steadychange", t), () => e.removeEventListener("gmp-steadychange", t);
	}, [e, l]), H(e, "gmp-animationend", d, (e, t) => ({
		type: t,
		map3d: e
	})), H(e, "gmp-error", f, (e, t) => ({
		type: t,
		map3d: e
	}));
}
function H(e, t, n, r) {
	u(() => {
		if (!e || !n) return;
		let i = () => {
			n(r(e, t));
		};
		return e.addEventListener(t, i), () => e.removeEventListener(t, i);
	}, [
		e,
		t,
		n,
		r
	]);
}
function U(e, t) {
	let n = h(e);
	return t(e, n.current) || (n.current = e), n.current;
}
function Ve(e, t, n) {
	u(e, [U(t, n)]);
}
var { getOwnPropertyDescriptor: He, getOwnPropertyNames: Ue, getOwnPropertySymbols: We } = Object, { hasOwnProperty: Ge, toString: Ke } = Object.prototype, qe = "[object Object]";
function Je(e, t, n, r, i) {
	let a = r.length, o, s, c;
	for (; a-- > i;) if (o = r[a], !$e(e, t, o) && (!Ze(t, o) || !n.equals(e[o], t[o], o, o, e, t, n)) || (s = He(e, o), c = He(t, o), (s || c) && (!s || !c || s.configurable !== c.configurable || s.enumerable !== c.enumerable || s.writable !== c.writable))) return !1;
	return !0;
}
function Ye(e, t) {
	return function(n, r, i) {
		return e(n, r, i) && t(n, r, i);
	};
}
function W(e) {
	return function(t, n, r) {
		if (!t || !n || typeof t != "object" || typeof n != "object") return e(t, n, r);
		let { cache: i } = r, a = i.get(t), o = i.get(n);
		if (a && o) return a === n && o === t;
		i.set(t, n), i.set(n, t);
		let s = e(t, n, r);
		return i.delete(t), i.delete(n), s;
	};
}
function G(e) {
	let t = We(e);
	return t.length ? Ue(e).concat(t) : Ue(e);
}
var Xe = He(Object.getPrototypeOf(Int8Array.prototype), Symbol.toStringTag).get, Ze = Object.hasOwn || ((e, t) => Ge.call(e, t));
function Qe(e, t) {
	let n = e.constructor, r = t.constructor;
	return n == null ? r === Object || Ke.call(t) === qe : r == null ? n === Object || Ke.call(e) === qe : !1;
}
function $e(e, t, n) {
	return (n === "_owner" || n === "__o" || n === "__v") && !!(e.$$typeof || t.$$typeof);
}
function et(e) {
	return e.split("&").sort().join("&");
}
var tt = 64, { keys: K } = Object, { propertyIsEnumerable: nt } = Object.prototype, q = Object.is || function(e, t) {
	return e === t ? e !== 0 || 1 / e == 1 / t : e !== e && t !== t;
};
function rt(e, t) {
	return e === t;
}
function it(e, t) {
	return e.byteLength === t.byteLength && gt(new Uint8Array(e), new Uint8Array(t));
}
function at(e, t, n) {
	let r = e.length;
	if (t.length !== r) return !1;
	for (; r-- > 0;) if (!n.equals(e[r], t[r], r, r, e, t, n)) return !1;
	return !0;
}
function ot(e, t) {
	return e.byteLength === t.byteLength && gt(new Uint8Array(e.buffer, e.byteOffset, e.byteLength), new Uint8Array(t.buffer, t.byteOffset, t.byteLength));
}
function st(e, t) {
	return q(e.getTime(), t.getTime());
}
function ct(e, t, n) {
	if (e.name !== t.name || e.message !== t.message || e.stack !== t.stack) return !1;
	let r = e.cause, i = t.cause;
	if (r !== i && !n.equals(r, i, "cause", "cause", e, t, n)) return !1;
	let a = e.errors, o = t.errors;
	if (a !== o && !n.equals(a, o, "errors", "errors", e, t, n)) return !1;
	let s = K(e), c = K(t), l = s.length;
	if (!l && !c.length) return !0;
	let u = 0, d;
	for (; l-- > 0;) if (d = s[l], d !== "cause" && d !== "errors") {
		if (d !== c[l] && !nt.call(t, d) || !n.equals(e[d], t[d], d, d, e, t, n)) return !1;
		++u;
	}
	let f = c.length - u;
	return !f || f === +!!nt.call(t, "cause") + +!!nt.call(t, "errors");
}
function lt(e, t, n) {
	return e.name === t.name && e.message === t.message && e.stack === t.stack && J(e, t, n);
}
function ut(e, t, n) {
	let r = e.size;
	if (r !== t.size) return !1;
	if (!r) return !0;
	let i = Array(r), a = e.entries(), o, s, c = 0;
	for (; (o = a.next()) && !o.done;) {
		let r = t.entries(), a = !1, l = 0;
		for (; (s = r.next()) && !s.done;) {
			if (i[l]) {
				l++;
				continue;
			}
			let r = o.value, u = s.value;
			if (n.equals(r[0], u[0], c, l, e, t, n) && n.equals(r[1], u[1], r[0], u[0], e, t, n)) {
				a = i[l] = !0;
				break;
			}
			l++;
		}
		if (!a) return !1;
		c++;
	}
	return !0;
}
function dt(e, t, n) {
	let r = K(e), i = K(t), a = r.length;
	if (i.length !== a) return !1;
	let o = a <= tt, s;
	for (; a-- > 0;) if (s = r[a], !$e(e, t, s) && (s !== i[a] && !(o ? i.includes(s) : nt.call(t, s)) || !n.equals(e[s], t[s], s, s, e, t, n))) return !1;
	return !0;
}
function J(e, t, n) {
	let r = G(e);
	return G(t).length === r.length && Je(e, t, n, r, 0);
}
function ft(e, t) {
	return q(e.valueOf(), t.valueOf());
}
function pt(e, t) {
	return e.source === t.source && e.flags === t.flags;
}
function mt(e, t) {
	let n = e.toString(), r = t.toString();
	return n === r || et(n) === et(r);
}
function ht(e, t, n) {
	let r = e.size;
	if (r !== t.size) return !1;
	if (!r) return !0;
	let i = Array(r), a = e.values(), o, s;
	for (; (o = a.next()) && !o.done;) {
		let r = t.values(), a = !1, c = 0;
		for (; (s = r.next()) && !s.done;) {
			if (!i[c] && n.equals(o.value, s.value, o.value, s.value, e, t, n)) {
				a = i[c] = !0;
				break;
			}
			c++;
		}
		if (!a) return !1;
	}
	return !0;
}
function gt(e, t) {
	let n = e.length;
	if (t.length !== n || e.byteOffset !== t.byteOffset) return !1;
	let r = Xe.call(e);
	if (r === "Float64Array" || r === "Float32Array" || r === "Float16Array") {
		for (; n-- > 0;) if (e[n] !== t[n] && (e[n] === e[n] || t[n] === t[n])) return !1;
		return !0;
	}
	for (; n-- > 0;) if (e[n] !== t[n]) return !1;
	return !0;
}
function _t(e, t, n) {
	if (!gt(e, t)) return !1;
	let r = G(e);
	return G(t).length === r.length && Je(e, t, n, r, e.length);
}
function vt(e, t) {
	return e.href === t.href || e.protocol === t.protocol && e.username === t.username && e.password === t.password && e.host === t.host && e.pathname === t.pathname && e.hash === t.hash && mt(e.searchParams, t.searchParams);
}
var { toString: yt } = Object.prototype;
function bt(e) {
	let t = wt(e), { areArraysEqual: n, areDatesEqual: r, areFunctionsEqual: i, areMapsEqual: a, areNumbersEqual: o, areObjectsEqual: s, areRegExpsEqual: c, areSetsEqual: l, getUnsupportedCustomComparator: u, strictNullPrototypeComparison: d } = e, f = u ? function(e, n, r) {
		let i = yt.call(e), a = t[i];
		if (a) return a(e, n, r);
		let o = u(e, n, r, i);
		return o ? o(e, n, r) : !1;
	} : function(e, n, r) {
		let i = t[yt.call(e)];
		return i ? i(e, n, r) : !1;
	};
	return function(e, t, u) {
		if (e === t) return !0;
		if (e == null || t == null) return !1;
		let p = typeof e;
		if (p !== typeof t) return !1;
		if (p !== "object") return p === "number" || p === "bigint" ? o(e, t, u) : p === "function" && i(e, t, u);
		let m = e.constructor;
		return m === t.constructor ? m === Object ? s(e, t, u) : m === Array ? n(e, t, u) : m === Date ? r(e, t, u) : m === RegExp ? c(e, t, u) : m === Map ? a(e, t, u) : m === Set ? l(e, t, u) : m == null ? s(e, t, u) : m === Promise ? !1 : Array.isArray(e) ? n(e, t, u) : f(e, t, u) : !d && Qe(e, t) && s(e, t, u);
	};
}
function xt({ circular: e, createCustomConfig: t, strict: n, strictNullPrototypeComparison: r = !0 }) {
	let i = {
		areArrayBuffersEqual: it,
		areArraysEqual: n ? J : at,
		areDataViewsEqual: ot,
		areDatesEqual: n ? Ye(st, J) : st,
		areErrorsEqual: n ? lt : ct,
		areFunctionsEqual: rt,
		areMapsEqual: n ? Ye(ut, J) : ut,
		areNumbersEqual: q,
		areObjectsEqual: n ? J : dt,
		arePrimitiveWrappersEqual: ft,
		areRegExpsEqual: pt,
		areSetsEqual: n ? Ye(ht, J) : ht,
		areTypedArraysEqual: n ? _t : gt,
		areUrlsEqual: vt,
		getUnsupportedCustomComparator: void 0,
		strictNullPrototypeComparison: r
	};
	if (t && (i = Object.assign({}, i, t(i))), e) {
		let e = W(i.areArraysEqual), t = n ? W(i.areDatesEqual) : i.areDatesEqual, r = W(i.areErrorsEqual), a = W(i.areMapsEqual), o = W(i.areObjectsEqual), s = W(i.areSetsEqual);
		i = Object.assign({}, i, {
			areArraysEqual: e,
			areDatesEqual: t,
			areErrorsEqual: r,
			areMapsEqual: a,
			areObjectsEqual: o,
			areSetsEqual: s
		});
	}
	return i;
}
function St(e) {
	return function(t, n, r, i, a, o, s) {
		return e(t, n, s);
	};
}
function Ct({ circular: e, comparator: t, createState: n, equals: r, strict: i }) {
	if (n) return function(a, o) {
		let { cache: s = e ? /* @__PURE__ */ new WeakMap() : void 0, meta: c } = n();
		return t(a, o, {
			cache: s,
			equals: r,
			meta: c,
			strict: i
		});
	};
	if (e) return function(e, n) {
		return t(e, n, {
			cache: /* @__PURE__ */ new WeakMap(),
			equals: r,
			meta: void 0,
			strict: i
		});
	};
	let a = {
		cache: void 0,
		equals: r,
		meta: void 0,
		strict: i
	};
	return function(e, n) {
		return t(e, n, a);
	};
}
function wt({ areArrayBuffersEqual: e, areArraysEqual: t, areDataViewsEqual: n, areDatesEqual: r, areErrorsEqual: i, areFunctionsEqual: a, areMapsEqual: o, areObjectsEqual: s, arePrimitiveWrappersEqual: c, areRegExpsEqual: l, areSetsEqual: u, areTypedArraysEqual: d, areUrlsEqual: f }) {
	return {
		"[object Arguments]": s,
		"[object Array]": t,
		"[object ArrayBuffer]": e,
		"[object AsyncGeneratorFunction]": a,
		"[object BigInt]": c,
		"[object BigInt64Array]": d,
		"[object BigUint64Array]": d,
		"[object Boolean]": c,
		"[object DataView]": n,
		"[object Date]": r,
		"[object Error]": i,
		"[object Float16Array]": d,
		"[object Float32Array]": d,
		"[object Float64Array]": d,
		"[object Function]": a,
		"[object GeneratorFunction]": a,
		"[object Int8Array]": d,
		"[object Int16Array]": d,
		"[object Int32Array]": d,
		"[object Map]": o,
		"[object Number]": c,
		"[object Object]": (e, t, n) => typeof e.then != "function" && typeof t.then != "function" && s(e, t, n),
		"[object RegExp]": l,
		"[object Set]": u,
		"[object String]": c,
		"[object URL]": f,
		"[object Uint8Array]": d,
		"[object Uint8ClampedArray]": d,
		"[object Uint16Array]": d,
		"[object Uint32Array]": d
	};
}
var Y = X();
X({ strict: !0 }), X({ circular: !0 }), X({
	circular: !0,
	strict: !0
}), X({ createInternalComparator: () => q }), X({
	strict: !0,
	createInternalComparator: () => q
}), X({
	circular: !0,
	createInternalComparator: () => q
}), X({
	circular: !0,
	createInternalComparator: () => q,
	strict: !0
});
function X(e = {}) {
	let { circular: t = !1, createInternalComparator: n, createState: r, strict: i = !1 } = e, a = bt(xt(e));
	return Ct({
		circular: t,
		comparator: a,
		createState: r,
		equals: n ? n(a) : St(a),
		strict: i
	});
}
function Tt(e, t) {
	Ve(e, t, Y);
}
var Et = /* @__PURE__ */ new Set([
	"bounds",
	"defaultUIHidden",
	"gestureHandling",
	"internalUsageAttributionIds",
	"maxAltitude",
	"maxHeading",
	"maxTilt",
	"minAltitude",
	"minHeading",
	"minTilt",
	"mode"
]);
function Dt(e, t) {
	let n = p(() => {
		let e = { mode: t.mode ?? "ROADMAP" }, n = Object.keys(t);
		for (let r of n) {
			if (!Et.has(r)) continue;
			let n = t[r];
			n !== void 0 && (e[r] = n);
		}
		return e;
	}, [t]);
	Tt(() => {
		e && Object.assign(e, n);
	}, [e, n]);
}
var Ot = i.createContext(null), kt = {
	width: "100%",
	height: "100%",
	position: "relative"
}, At = s((e, t) => {
	let { children: n, id: r, className: a, style: o } = e, s = l(I);
	if (!s) throw Error("<Map3D> can only be used inside an <APIProvider> component.");
	let { addMap3DInstance: c, removeMap3DInstance: f } = s, [m, h, g, _, v] = Pe(e);
	Ie(m, _, e), Be(m, e), Dt(m, e), u(() => {
		if (!m) return;
		let e = r ?? "default";
		return c(m, e), () => {
			f(e);
		};
	}, [m, r]), d(t, () => ({
		map3d: m,
		flyCameraAround: (e) => {
			m?.flyCameraAround(e);
		},
		flyCameraTo: (e) => {
			m?.flyCameraTo(e);
		},
		stopCameraAnimation: () => {
			m?.stopCameraAnimation();
		}
	}), [m]);
	let y = p(() => Object.assign(Object.assign({}, kt), o), [o]), b = p(() => ({ map3d: m }), [m]);
	return v ? i.createElement("div", Object.assign({
		ref: h,
		"data-testid": "map-3d",
		style: a ? void 0 : y,
		className: a
	}, r ? { id: r } : {}), i.createElement("gmp-map-3d", {
		ref: g,
		style: {
			width: "100%",
			height: "100%"
		}
	}, m && i.createElement(Ot.Provider, { value: b }, n))) : i.createElement("div", Object.assign({
		ref: h,
		"data-testid": "map-3d",
		style: a ? void 0 : y,
		className: a
	}, r ? { id: r } : {}));
});
At.displayName = "Map3D";
var jt = o(null), Mt = s(function(e, t) {
	let { children: n, onClick: r, position: a, altitudeMode: o, collisionBehavior: s, drawsWhenOccluded: l, extruded: d, label: m, sizePreserved: h, zIndex: _, title: v } = e, y = !!r, [S, C] = g(null), [w, T] = g(!1), E = p(() => {
		let e = document.createElement("div");
		return e.style.display = "none", document.body.appendChild(e), e;
	}, []);
	u(() => () => E.remove(), [E]);
	let D = c((e) => {
		C(e), typeof t == "function" ? t(e) : t && (t.current = e);
	}, [t]);
	k(S, "gmp-click", r), f(() => {
		if (w || !S || !E) return;
		for (; S.firstChild;) S.removeChild(S.firstChild);
		let e = Array.from(E.childNodes);
		for (let t of e) {
			if (t.nodeType !== Node.ELEMENT_NODE) continue;
			let e = t, n = e.tagName.toLowerCase();
			if (n === "img" || n === "svg") {
				let t = document.createElement("template");
				t.content.appendChild(e.cloneNode(!0)), S.appendChild(t);
			} else S.appendChild(e.cloneNode(!0));
		}
	}, [
		S,
		E,
		n,
		w
	]);
	let O = p(() => ({
		marker: S,
		setContentHandledExternally: T
	}), [S]);
	return x(S, "position", a), x(S, "altitudeMode", o), x(S, "collisionBehavior", s), x(S, "drawsWhenOccluded", l), x(S, "extruded", d), x(S, "label", m), x(S, "sizePreserved", h), x(S, "zIndex", _), x(S, "title", v ?? ""), i.createElement(jt.Provider, { value: O }, y ? i.createElement("gmp-marker-3d-interactive", { ref: D }) : i.createElement("gmp-marker-3d", { ref: D }), b(n, E));
});
Mt.displayName = "Marker3D";
function Nt(e, t, n) {
	if (t != null && typeof t != "object") throw Error("The `style` prop expects a mapping from style properties to values, not a string. For example, style={{marginRight: spacing + 'em'}} when using JSX.");
	let r = e.style;
	if (n == null) {
		if (t == null) return;
		for (let e in t) t.hasOwnProperty(e) && Pt(r, e, t[e]);
	} else {
		for (let e in n) n.hasOwnProperty(e) && (t == null || !t.hasOwnProperty(e)) && (e.indexOf("--") === 0 ? r.setProperty(e, "") : e === "float" ? r.cssFloat = "" : r[e] = "");
		if (t != null) for (let e in t) {
			let i = t[e];
			t.hasOwnProperty(e) && n[e] !== i && Pt(r, e, i);
		}
	}
}
function Pt(e, t, n) {
	let r = t.indexOf("--") === 0;
	n == null || typeof n == "boolean" || n === "" ? r ? e.setProperty(t, "") : t === "float" ? e.cssFloat = "" : e[t] = "" : r ? e.setProperty(t, n) : typeof n == "number" && n !== 0 && !It(t) ? e[t] = n + "px" : t === "float" ? e.cssFloat = n : e[t] = ("" + n).trim();
}
var Ft = /* @__PURE__ */ new Set(/* @__PURE__ */ "animationIterationCount.aspectRatio.borderImageOutset.borderImageSlice.borderImageWidth.boxFlex.boxFlexGroup.boxOrdinalGroup.columnCount.columns.flex.flexGrow.flexPositive.flexShrink.flexNegative.flexOrder.gridArea.gridRow.gridRowEnd.gridRowSpan.gridRowStart.gridColumn.gridColumnEnd.gridColumnSpan.gridColumnStart.fontWeight.lineClamp.lineHeight.opacity.order.orphans.scale.tabSize.widows.zIndex.zoom.fillOpacity.floodOpacity.stopOpacity.strokeDasharray.strokeDashoffset.strokeMiterlimit.strokeOpacity.strokeWidth".split("."));
function It(e) {
	return Ft.has(e);
}
var Lt = s(function(e, t) {
	let { children: n, headerContent: r, style: a, className: o, open: s = !0, position: c, anchor: l, anchorId: u, altitudeMode: p, lightDismissDisabled: m, autoPanDisabled: _, onClose: v } = e, [y, b] = g(null), S = h(null);
	return d(t, () => y, [y]), Rt(y, s, v), x(y, "open", s ?? !1), x(y, "altitudeMode", p), x(y, "lightDismissDisabled", m), x(y, "autoPanDisabled", _), x(y, "positionAnchor", l ?? u ?? c), f(() => {
		y && (Nt(y, a || null, S.current), S.current = a || null);
	}, [y, a]), i.createElement("gmp-popover", {
		ref: b,
		className: o
	}, r && i.createElement("div", { slot: "header" }, r), n);
});
Lt.displayName = "Popover";
function Rt(e, t, n) {
	let r = h(void 0), i = h(t);
	u(() => {
		i.current = t;
	}, [t]), u(() => {
		if (!e || !n) return;
		let t = new MutationObserver((t) => {
			for (let a of t) if (a.type === "attributes" && a.attributeName === "open") {
				let t = e.hasAttribute("open");
				r.current === !0 && !t && i.current !== !1 && n(), r.current = t;
			}
		});
		return t.observe(e, {
			attributes: !0,
			attributeFilter: ["open"]
		}), r.current = e.hasAttribute("open"), () => {
			t.disconnect();
		};
	}, [e, n]);
}
var zt = /* @__PURE__ */ new Set();
function Bt(...e) {
	let t = JSON.stringify(e);
	zt.has(t) || (zt.add(t), console.error(...e));
}
// ../../../../../../Deverlop/Laravel/laravel-rust-demo/node_modules/@vis.gl/react-google-maps/dist/index.modern.mjs
function Vt(e, t) {
	for (let n of Kt) {
		let r = t[n], i = Ut[n];
		u(() => {
			if (!e || !r) return;
			let t = google.maps.event.addListener(e, i, (t) => {
				let n = Ht(i, e, t);
				n && r(n);
			});
			return () => t.remove();
		}, [
			e,
			i,
			r
		]);
	}
}
function Ht(e, t, n) {
	let r = {
		type: e,
		map: t,
		detail: {},
		stoppable: !1,
		stop: () => {}
	};
	if (Wt.includes(e)) {
		let e = r, n = t.getCenter(), i = t.getZoom(), a = t.getHeading() || 0, o = t.getTilt() || 0, s = t.getBounds();
		return !n || !s || !Number.isFinite(i) ? (console.warn("[createEvent] at least one of the values from the map returned undefined. This is not expected to happen. Please report an issue at https://github.com/visgl/react-google-maps/issues/new"), null) : (e.detail = {
			center: n.toJSON(),
			zoom: i,
			heading: a,
			tilt: o,
			bounds: s.toJSON()
		}, e);
	}
	if (Gt.includes(e)) {
		if (!n) throw Error("[createEvent] mouse events must provide a srcEvent");
		let e = r;
		return e.domEvent = n.domEvent, e.stoppable = !0, e.stop = () => n.stop(), e.detail = {
			latLng: n.latLng?.toJSON() || null,
			placeId: n.placeId
		}, e;
	}
	return r;
}
var Ut = {
	onBoundsChanged: "bounds_changed",
	onCenterChanged: "center_changed",
	onClick: "click",
	onContextmenu: "contextmenu",
	onDblclick: "dblclick",
	onDrag: "drag",
	onDragend: "dragend",
	onDragstart: "dragstart",
	onHeadingChanged: "heading_changed",
	onIdle: "idle",
	onIsFractionalZoomEnabledChanged: "isfractionalzoomenabled_changed",
	onMapCapabilitiesChanged: "mapcapabilities_changed",
	onMapTypeIdChanged: "maptypeid_changed",
	onMousemove: "mousemove",
	onMouseout: "mouseout",
	onMouseover: "mouseover",
	onProjectionChanged: "projection_changed",
	onRenderingTypeChanged: "renderingtype_changed",
	onTilesLoaded: "tilesloaded",
	onTiltChanged: "tilt_changed",
	onZoomChanged: "zoom_changed",
	onCameraChanged: "bounds_changed"
}, Wt = [
	"bounds_changed",
	"center_changed",
	"heading_changed",
	"tilt_changed",
	"zoom_changed"
], Gt = [
	"click",
	"contextmenu",
	"dblclick",
	"mousemove",
	"mouseout",
	"mouseover"
], Kt = Object.keys(Ut), qt = /* @__PURE__ */ new Set(/* @__PURE__ */ "backgroundColor.clickableIcons.controlSize.disableDefaultUI.disableDoubleClickZoom.draggable.draggableCursor.draggingCursor.fullscreenControl.fullscreenControlOptions.gestureHandling.headingInteractionEnabled.isFractionalZoomEnabled.keyboardShortcuts.mapTypeControl.mapTypeControlOptions.mapTypeId.maxZoom.minZoom.noClear.panControl.panControlOptions.restriction.rotateControl.rotateControlOptions.scaleControl.scaleControlOptions.scrollwheel.streetView.streetViewControl.streetViewControlOptions.styles.tiltInteractionEnabled.zoomControl.zoomControlOptions".split("."));
function Jt(e, t) {
	let n = {}, r = Object.keys(t);
	for (let e of r) qt.has(e) && (n[e] = t[e]);
	Tt(() => {
		e && e.setOptions(n);
	}, [n]);
}
function Yt(e, t) {
	let { viewport: n, viewState: r } = t, i = !!n;
	return f(() => {
		if (!e || !r) return;
		let { latitude: t, longitude: n, bearing: i, pitch: a, zoom: o } = r;
		e.moveCamera({
			center: {
				lat: t,
				lng: n
			},
			heading: i,
			tilt: a,
			zoom: o + 1
		});
	}, [e, r]), i;
}
function Xt(e) {
	return !e || typeof e != "object" || !("lat" in e && "lng" in e) ? !1 : Number.isFinite(e.lat) && Number.isFinite(e.lng);
}
function Zt(e, t) {
	if (!e || !t) return !1;
	let n = Qt(e), r = Qt(t);
	return n.lat === r.lat && n.lng === r.lng;
}
function Qt(e) {
	return Xt(e) ? e : e.toJSON();
}
function $t(e) {
	if ("north" in e && "south" in e && "east" in e && "west" in e) return e;
	let t = e.getNorthEast().toJSON(), n = e.getSouthWest().toJSON();
	return {
		north: t.lat,
		east: t.lng,
		south: n.lat,
		west: n.lng
	};
}
function en(e, t) {
	if (!e || !t) return !1;
	let n = $t(e), r = $t(t);
	return n.north === r.north && n.south === r.south && n.east === r.east && n.west === r.west;
}
function tn(e, t) {
	if (!e || !t) return e === t;
	let n = "getArray" in t ? t.getArray() : t;
	if (e.length !== n.length) return !1;
	for (let t = 0; t < e.length; t++) if (!Zt(e[t], n[t])) return !1;
	return !0;
}
function nn(e, t) {
	if (!e || !t) return e === t;
	let n = "getArray" in t ? t.getArray().map((e) => e.getArray()) : t;
	if (e.length !== n.length) return !1;
	for (let t = 0; t < e.length; t++) if (!tn(e[t], n[t])) return !1;
	return !0;
}
function rn(e, t, n) {
	let r = n.center ? Qt(n.center) : null, i = null, a = null;
	r && Number.isFinite(r.lat) && Number.isFinite(r.lng) && (i = r.lat, a = r.lng);
	let o = Number.isFinite(n.zoom) ? n.zoom : null, s = Number.isFinite(n.heading) ? n.heading : null, c = Number.isFinite(n.tilt) ? n.tilt : null;
	f(() => {
		if (!e) return;
		let n = {}, r = !1;
		i !== null && a !== null && (t.current.center.lat !== i || t.current.center.lng !== a) && (n.center = {
			lat: i,
			lng: a
		}, r = !0), o !== null && t.current.zoom !== o && (n.zoom = o, r = !0), s !== null && t.current.heading !== s && (n.heading = s, r = !0), c !== null && t.current.tilt !== c && (n.tilt = c, r = !0), r && (e.moveCamera(n), Object.assign(t.current, n));
	});
}
var an = () => i.createElement("div", { style: {
	position: "absolute",
	top: 0,
	left: 0,
	bottom: 0,
	right: 0,
	zIndex: 999,
	display: "flex",
	flexFlow: "column nowrap",
	textAlign: "center",
	justifyContent: "center",
	fontSize: ".8rem",
	color: "rgba(0,0,0,0.6)",
	background: "#dddddd",
	padding: "1rem 1.5rem"
} }, i.createElement("h2", null, "Error: AuthFailure"), i.createElement("p", null, "A problem with your API key prevents the map from rendering correctly. Please make sure the value of the ", i.createElement("code", null, "APIProvider.apiKey"), " prop is correct. Check the error-message in the console for further details."));
function on(e, t) {
	let n = e.getCenter(), r = e.getZoom(), i = e.getHeading() || 0, a = e.getTilt() || 0;
	!n || !Number.isFinite(r) ? console.warn("[useTrackedCameraState] at least one of the values from the map returned undefined. This is not expected to happen. Please report an issue at https://github.com/visgl/react-google-maps/issues/new") : Object.assign(t.current, {
		center: n.toJSON(),
		zoom: r,
		heading: i,
		tilt: a
	});
}
function sn(e) {
	let t = ke(), n = h({
		center: {
			lat: 0,
			lng: 0
		},
		heading: 0,
		tilt: 0,
		zoom: 0
	});
	return u(() => {
		if (!e) return;
		let r = google.maps.event.addListener(e, "bounds_changed", () => {
			on(e, n), t();
		});
		return () => r.remove();
	}, [e, t]), n;
}
var cn = class {
	static has(e) {
		return this.entries[e] && this.entries[e].length > 0;
	}
	static pop(e) {
		return this.entries[e] && this.entries[e].pop() || null;
	}
	static push(e, t) {
		this.entries[e] || (this.entries[e] = []), this.entries[e].push(t);
	}
};
cn.entries = {};
function ln(e, t) {
	let n = Oe(), [r, i] = g(null), [a, o] = Ee(), s = sn(r), { id: c, defaultBounds: l, defaultCenter: d, defaultZoom: f, defaultHeading: p, defaultTilt: m, reuseMaps: _, renderingType: v, colorScheme: y } = e, b = A(e, [
		"id",
		"defaultBounds",
		"defaultCenter",
		"defaultZoom",
		"defaultHeading",
		"defaultTilt",
		"reuseMaps",
		"renderingType",
		"colorScheme"
	]), x = e.zoom !== void 0 || e.defaultZoom !== void 0, S = e.center !== void 0 || e.defaultCenter !== void 0;
	l || x && S || console.warn("<Map> component is missing configuration. You have to provide zoom and center (via the `zoom`/`defaultZoom` and `center`/`defaultCenter` props) or specify the region to show using `defaultBounds`. See https://visgl.github.io/react-google-maps/docs/api-reference/components/map#required"), !b.center && d && (b.center = d), !b.zoom && Number.isFinite(f) && (b.zoom = f), !b.heading && Number.isFinite(p) && (b.heading = p), !b.tilt && Number.isFinite(m) && (b.tilt = m);
	let C = b.internalUsageAttributionIds;
	b.internalUsageAttributionIds = C == null ? t.internalUsageAttributionIds : [...t.internalUsageAttributionIds || [], ...C];
	for (let e of Object.keys(b)) b[e] === void 0 && delete b[e];
	let w = h(void 0), T = h(_);
	return u(() => {
		T.current = _;
	}, [_]), u(() => {
		if (!a || !n) return;
		let { addMapInstance: r, removeMapInstance: o } = t, { mapId: u } = e, d = `${u || "default"}:${v || "default"}:${y || "LIGHT"}`, f, p, m = T.current && cn.has(d) ? cn.pop(d) : null, h = m?.getDiv(), g = m && h instanceof Node ? m : null;
		if (g ? (p = g, f = h, a.appendChild(f), p.setOptions(b), setTimeout(() => p.moveCamera({}), 0)) : (m && google.maps.event.clearInstanceListeners(m), f = document.createElement("div"), f.style.height = "100%", a.appendChild(f), p = new google.maps.Map(f, Object.assign(Object.assign(Object.assign({}, b), v ? { renderingType: v } : {}), y ? { colorScheme: y } : {}))), i(p), r(p, c), l) {
			let { padding: e } = l, t = A(l, ["padding"]);
			p.fitBounds(t, e);
		} else x && S || p.fitBounds({
			east: 180,
			west: -180,
			south: -90,
			north: 90
		});
		if (w.current) {
			let { mapId: e, cameraState: t } = w.current;
			e !== u && p.moveCamera(t);
		}
		return () => {
			w.current = {
				mapId: u,
				cameraState: s.current
			}, f.remove(), T.current ? cn.push(d, p) : google.maps.event.clearInstanceListeners(p), i(null), o(c);
		};
	}, [
		a,
		n,
		c,
		e.mapId,
		e.renderingType,
		e.colorScheme
	]), [
		r,
		o,
		s
	];
}
var un = i.createContext(null), dn = (e) => {
	let { children: t, id: n, className: r, style: a } = e, o = l(I), s = De();
	if (!o) throw Error("<Map> can only be used inside an <ApiProvider> component.");
	let [c, d, m] = ln(e, o);
	rn(c, m, e), Vt(c, e), Jt(c, e);
	let h = Yt(c, e), g = !!e.controlled;
	u(() => {
		if (c) return h && c.setOptions({ disableDefaultUI: !0 }), (h || g) && c.setOptions({
			gestureHandling: "none",
			keyboardShortcuts: !1
		}), () => {
			c.setOptions({
				gestureHandling: e.gestureHandling,
				keyboardShortcuts: e.keyboardShortcuts
			});
		};
	}, [
		c,
		h,
		g,
		e.gestureHandling,
		e.keyboardShortcuts
	]);
	let _ = e.center ? Qt(e.center) : null, v = null, y = null;
	_ && Number.isFinite(_.lat) && Number.isFinite(_.lng) && (v = _.lat, y = _.lng);
	let b = p(() => ({
		center: {
			lat: v ?? 0,
			lng: y ?? 0
		},
		zoom: e.zoom ?? 0,
		heading: e.heading ?? 0,
		tilt: e.tilt ?? 0
	}), [
		v,
		y,
		e.zoom,
		e.heading,
		e.tilt
	]);
	f(() => {
		if (!c || !g) return;
		c.moveCamera(b);
		let e = c.addListener("bounds_changed", () => {
			c.moveCamera(b);
		});
		return () => e.remove();
	}, [
		c,
		g,
		b
	]);
	let x = p(() => Object.assign({
		width: "100%",
		height: "100%",
		position: "relative",
		zIndex: h ? -1 : 0
	}, a), [a, h]), S = p(() => ({ map: c }), [c]);
	return s === F.AUTH_FAILURE ? i.createElement("div", {
		style: Object.assign({ position: "relative" }, r ? {} : x),
		className: r
	}, i.createElement(an, null)) : i.createElement("div", Object.assign({
		ref: d,
		"data-testid": "map",
		style: r ? void 0 : x,
		className: r
	}, n ? { id: n } : {}), c ? i.createElement(un.Provider, { value: S }, t) : null);
};
dn.deckGLViewProps = !0;
var Z = (e = null) => {
	let t = l(I), { map: n } = l(un) || {};
	if (t === null) return Bt("useMap(): failed to retrieve APIProviderContext. Make sure that the <APIProvider> component exists and that the component you are calling `useMap()` from is a sibling of the <APIProvider>."), null;
	let { mapInstances: r } = t;
	return e === null ? n || r.default || null : r[e] || null;
}, fn = () => {};
function Q(e, t, n) {
	let r = D(n ?? fn), i = !!n;
	u(() => {
		if (!e || !t || !i) return;
		let n = google.maps.event.addListener(e, t, r);
		return () => n.remove();
	}, [
		e,
		t,
		i
	]);
}
var pn = new class {
	constructor() {
		this.renderedStyles = /* @__PURE__ */ new Set(), this.styleElement = null;
	}
	getStyleElement() {
		return this.styleElement || (this.styleElement = document.createElement("style"), this.styleElement.setAttribute("data-rgm-anchor-styles", ""), document.head.appendChild(this.styleElement)), this.styleElement;
	}
	addAdvancedMarkerPointerEventsOverwrite() {
		if (this.renderedStyles.has("marker-pointer-events")) return;
		let e = this.getStyleElement();
		e.textContent += "\n      gmp-advanced-marker[data-origin='rgm'] {\n        pointer-events: none !important;\n      }\n    ", this.renderedStyles.add("marker-pointer-events");
	}
	cleanup() {
		this.styleElement && (this.styleElement.remove(), this.styleElement = null, this.renderedStyles.clear());
	}
}();
function mn(e, t) {
	if (!(google == null ? void 0 : google.maps)?.version) return;
	let n = google.maps.version.split("."), r = parseInt(n[0], 10), i = parseInt(n[1], 10);
	return r > e || r === e && i >= t;
}
var hn = i.createContext(null), gn = {
	TOP_LEFT: ["0%", "0%"],
	TOP_CENTER: ["50%", "0%"],
	TOP: ["50%", "0%"],
	TOP_RIGHT: ["100%", "0%"],
	LEFT_CENTER: ["0%", "50%"],
	LEFT_TOP: ["0%", "0%"],
	LEFT: ["0%", "50%"],
	LEFT_BOTTOM: ["0%", "100%"],
	RIGHT_TOP: ["100%", "0%"],
	RIGHT: ["100%", "50%"],
	RIGHT_CENTER: ["100%", "50%"],
	RIGHT_BOTTOM: ["100%", "100%"],
	BOTTOM_LEFT: ["0%", "100%"],
	BOTTOM_CENTER: ["50%", "100%"],
	BOTTOM: ["50%", "100%"],
	BOTTOM_RIGHT: ["100%", "100%"],
	CENTER: ["50%", "50%"]
}, _n = s((e, t) => {
	let { children: n, style: r, className: a, anchorPoint: o } = e, [s, c] = bn(e), l = p(() => s ? { marker: s } : null, [s]);
	return d(t, () => s, [s]), c ? i.createElement(hn.Provider, { value: l }, b(i.createElement(yn, {
		anchorPoint: o,
		styles: r,
		className: a
	}, n), c)) : null;
});
_n.displayName = "AdvancedMarker";
function vn(e) {
	return e.nodeType === Node.ELEMENT_NODE;
}
var yn = ({ children: e, styles: t, className: n }) => i.createElement("div", {
	className: n,
	style: t
}, e);
function bn(e) {
	let [t, n] = g(null), [r, i] = g(null), o = Z(), s = B("marker"), { children: c, onClick: l, onKeyDown: d, onKeyUp: f, className: p, onMouseEnter: m, onMouseLeave: h, onDrag: _, onDragStart: v, onDragEnd: y, collisionBehavior: b, clickable: S, draggable: C, position: w, title: T, zIndex: E, anchorPoint: D, anchorLeft: O, anchorTop: A } = e, j = a.count(c);
	return u(() => {
		if (!o || !s) return;
		let e = new s.AdvancedMarkerElement();
		e.map = o, n(e);
		let t = null;
		return j > 0 && (t = document.createElement("div"), e.content = t, i(t)), () => {
			e.map = null, t?.remove(), n(null), i(null);
		};
	}, [
		o,
		s,
		j
	]), u(() => {
		!t?.content || !vn(t.content) || j > 0 || (t.content.className = p ?? "");
	}, [
		t,
		p,
		j
	]), xn(t, D, O, A, j > 0), x(t, "position", w), x(t, "title", T ?? ""), x(t, "zIndex", E), x(t, "collisionBehavior", b), u(() => {
		t && (C === void 0 ? _ || v || y ? t.gmpDraggable = !0 : t.gmpDraggable = !1 : t.gmpDraggable = C);
	}, [
		t,
		C,
		_,
		y,
		v
	]), u(() => {
		if (!t) return;
		let e = S === void 0 ? !!l || !!d || !!f || !!m || !!h : S;
		t.gmpClickable = e, t?.content && vn(t.content) && (t.content.style.pointerEvents = e ? "all" : "none", t.content.style.cursor = e && l ? "pointer" : "");
	}, [
		t,
		S,
		l,
		d,
		f,
		m,
		h
	]), Q(t, "drag", _), Q(t, "dragstart", v), Q(t, "dragend", y), k(t, "gmp-click", l), k(t, "keydown", d), k(t, "keyup", f), k(t, "mouseenter", m), k(t, "mouseleave", h), [t, r];
}
function xn(e, t, n, r, i) {
	u(() => {
		if (!e || !i) return;
		let a = mn(3, 62), o = e.content;
		if (o && vn(o)) {
			if (n !== void 0 || r !== void 0) a || console.warn(`AdvancedMarker: The anchorLeft and anchorTop props are only supported in Google Maps API version 3.62 and above. The current version is ${google.maps.version}.`), e.anchorLeft = n, e.anchorTop = r, t !== void 0 && console.warn("AdvancedMarker: the anchorPoint prop is ignored when anchorLeft and/or anchorTop are set.");
			else if (t !== void 0) {
				let [n, r] = t ?? gn.BOTTOM, i = `calc(-1 * ${n})`, s = `calc(-1 * ${r})`;
				a ? (e.anchorLeft = i, e.anchorTop = s, o.style.transform = "") : (o.style.transform = `translate(50%, 100%) translate(${i}, ${s})`, e.dataset.origin = "rgm", pn.addAdvancedMarkerPointerEventsOverwrite());
			}
		}
	}, [
		e,
		t,
		n,
		r,
		i
	]);
}
var Sn = (e, t) => Object.prototype.hasOwnProperty.call(e, t), Cn = null;
function wn(e, t) {
	let n = null, r = /* @__PURE__ */ new Set([...Object.keys(t), ...Object.keys(e)]);
	for (let i of r) Sn(e, i) ? Sn(t, i) && Y(t[i], e[i]) || (n ??= Object.create(null), n[i] = e[i]) : (n ??= Object.create(null), n[i] = Cn);
	return n;
}
function Tn(e) {
	if (Array.isArray(e)) return e.map((e) => Tn(e));
	if (typeof e != "object" || !e || Object.getPrototypeOf(e) !== Object.prototype) return e;
	let t = {};
	for (let n of Object.keys(e)) t[n] = Tn(e[n]);
	return t;
}
var En = /* @__PURE__ */ new WeakMap();
function $(e, t, { alreadyApplied: n = !1 } = {}) {
	if (n) {
		En.set(e, Tn(t));
		return;
	}
	let r = wn(t, En.get(e) ?? {});
	r && (e.setOptions(r), En.set(e, Tn(t)));
}
function Dn(e) {
	let { onClick: t, onDrag: n, onDragStart: r, onDragEnd: i, onMouseOver: a, onMouseOut: o, onRadiusChanged: s, onCenterChanged: c, center: l, defaultCenter: d, radius: f, defaultRadius: p } = e, m = A(e, [
		"onClick",
		"onDrag",
		"onDragStart",
		"onDragEnd",
		"onMouseOver",
		"onMouseOut",
		"onRadiusChanged",
		"onCenterChanged",
		"center",
		"defaultCenter",
		"radius",
		"defaultRadius"
	]), [h, _] = g(null), v = Z(), y = U(Object.assign(Object.assign({}, m), {
		clickable: m.clickable ?? !!t,
		draggable: m.draggable ?? !!(n || r || i || c),
		editable: m.editable ?? !!s
	}), Y);
	return u(() => {
		if (!v) {
			v === void 0 && console.error("<Circle> has to be inside a Map component.");
			return;
		}
		let e = new google.maps.Circle(Object.assign(Object.assign({}, y), {
			center: l ?? d,
			radius: f ?? p
		}));
		return $(e, y, { alreadyApplied: !0 }), e.setMap(v), _(e), () => {
			e.setMap(null), _(null);
		};
	}, [v]), Q(h, "click", t), Q(h, "drag", n), Q(h, "dragstart", r), Q(h, "dragend", i), Q(h, "mouseover", a), Q(h, "mouseout", o), Q(h, "radius_changed", s ? () => {
		let e = h?.getRadius();
		e !== void 0 && s(e);
	} : null), Q(h, "center_changed", c ? () => {
		c(h?.getCenter());
	} : null), u(() => {
		h && $(h, y);
	}, [h, y]), u(() => {
		h && l && (Zt(l, h.getCenter()) || h.setCenter(l));
	}, [h, l]), u(() => {
		h && f !== void 0 && f !== h.getRadius() && h.setRadius(f);
	}, [h, f]), h;
}
var On = s((e, t) => {
	let n = Dn(e);
	return d(t, () => n, [n]), i.createElement(i.Fragment, null);
});
On.displayName = "Circle";
function kn(e) {
	let t = e.getPaths(), n = [];
	for (let e = 0; e < t.getLength(); e++) n.push(t.getAt(e).getArray());
	return n;
}
function An(e) {
	let { onClick: t, onDrag: n, onDragStart: r, onDragEnd: i, onMouseOver: a, onMouseOut: o, onPathsChanged: s, polygon: c, encodedPaths: l, paths: d, defaultPaths: f } = e, p = A(e, [
		"onClick",
		"onDrag",
		"onDragStart",
		"onDragEnd",
		"onMouseOver",
		"onMouseOut",
		"onPathsChanged",
		"polygon",
		"encodedPaths",
		"paths",
		"defaultPaths"
	]), [m, _] = g(null), v = Z(), y = B("geometry"), b = h(!1), x = U(Object.assign(Object.assign({}, p), {
		clickable: p.clickable ?? !!t,
		draggable: p.draggable ?? !!(n || r || i || s),
		editable: p.editable ?? !!s
	}), Y);
	return u(() => {
		if (!v) {
			v === void 0 && console.error("<Polygon> has to be inside a Map component.");
			return;
		}
		let e;
		if (c) {
			e = c;
			let t = d ?? f;
			t && Array.isArray(t) && e.setPaths(t), e.setOptions(x);
		} else {
			let t = d ?? f, n = Object.assign({}, x);
			t && Array.isArray(t) && (n.paths = t), e = new google.maps.Polygon(n);
		}
		return $(e, x, { alreadyApplied: !0 }), e.setMap(v), _(e), () => {
			e.setMap(null), _(null);
		};
	}, [v, c]), Q(m, "click", t), Q(m, "drag", n), Q(m, "dragstart", r), Q(m, "mouseover", a), Q(m, "mouseout", o), Q(m, "dragend", (e) => {
		i?.(e), s && m && !b.current && s(kn(m));
	}), u(() => {
		if (!m || !s) return;
		let e = [], t = m.getPaths();
		if (typeof t.getLength != "function" || typeof t.getAt != "function") return;
		let n = () => {
			b.current || s(kn(m));
		}, r = (t) => {
			e.push(google.maps.event.addListener(t, "insert_at", n)), e.push(google.maps.event.addListener(t, "remove_at", n)), e.push(google.maps.event.addListener(t, "set_at", n));
		};
		for (let e = 0; e < t.getLength(); e++) r(t.getAt(e));
		return e.push(google.maps.event.addListener(t, "insert_at", (e) => {
			r(t.getAt(e)), n();
		})), e.push(google.maps.event.addListener(t, "set_at", (e) => {
			r(t.getAt(e)), n();
		})), e.push(google.maps.event.addListener(t, "remove_at", n)), () => {
			e.forEach((e) => e.remove());
		};
	}, [
		m,
		s,
		d,
		l,
		x.editable,
		x.draggable
	]), u(() => {
		m && $(m, x);
	}, [m, x]), u(() => {
		if (!m || !d || !Array.isArray(d)) return;
		let e = d[0];
		nn(Array.isArray(e) ? d : [d], m.getPaths()) || (b.current = !0, m.setPaths(d), b.current = !1);
	}, [m, d]), u(() => {
		if (!m || !l || !y) return;
		b.current = !0;
		let e = l.map((e) => y.encoding.decodePath(e));
		m.setPaths(e), b.current = !1;
	}, [
		m,
		l,
		y
	]), m;
}
var jn = s((e, t) => {
	let n = An(e);
	return d(t, () => n, [n]), i.createElement(i.Fragment, null);
});
jn.displayName = "Polygon";
function Mn(e) {
	let { onClick: t, onDrag: n, onDragStart: r, onDragEnd: i, onMouseOver: a, onMouseOut: o, onPathChanged: s, polyline: c, encodedPath: l, path: d, defaultPath: f } = e, p = A(e, [
		"onClick",
		"onDrag",
		"onDragStart",
		"onDragEnd",
		"onMouseOver",
		"onMouseOut",
		"onPathChanged",
		"polyline",
		"encodedPath",
		"path",
		"defaultPath"
	]), [m, _] = g(null), v = Z(), y = B("geometry"), b = h(!1), x = U(Object.assign(Object.assign({}, p), {
		clickable: p.clickable ?? !!t,
		draggable: p.draggable ?? !!(n || r || i || s),
		editable: p.editable ?? !!s
	}), Y);
	return u(() => {
		if (!v) {
			v === void 0 && console.error("<Polyline> has to be inside a Map component.");
			return;
		}
		let e;
		if (c) {
			e = c;
			let t = d ?? f;
			t && Array.isArray(t) && e.setPath(t), e.setOptions(x);
		} else {
			let t = d ?? f, n = Object.assign({}, x);
			t && Array.isArray(t) && (n.path = t), e = new google.maps.Polyline(n);
		}
		return $(e, x, { alreadyApplied: !0 }), e.setMap(v), _(e), () => {
			e.setMap(null), _(null);
		};
	}, [v, c]), Q(m, "click", t), Q(m, "drag", n), Q(m, "dragstart", r), Q(m, "mouseover", a), Q(m, "mouseout", o), Q(m, "dragend", (e) => {
		i?.(e), s && m && !b.current && s(m.getPath().getArray());
	}), u(() => {
		if (!m || !s) return;
		let e = m.getPath();
		if (!e) return;
		let t = () => {
			b.current || s(e.getArray());
		}, n = [
			google.maps.event.addListener(e, "insert_at", t),
			google.maps.event.addListener(e, "remove_at", t),
			google.maps.event.addListener(e, "set_at", t)
		];
		return () => {
			n.forEach((e) => e.remove());
		};
	}, [
		m,
		s,
		d,
		l,
		x.editable,
		x.draggable
	]), u(() => {
		m && $(m, x);
	}, [m, x]), u(() => {
		if (!m || !d) return;
		let e = m.getPath();
		tn(d, e) || (b.current = !0, m.setPath(d), b.current = !1);
	}, [m, d]), u(() => {
		if (!m || !l || !y) return;
		b.current = !0;
		let e = y.encoding.decodePath(l);
		m.setPath(e), b.current = !1;
	}, [
		m,
		l,
		y
	]), m;
}
var Nn = s((e, t) => {
	let n = Mn(e);
	return d(t, () => n, [n]), i.createElement(i.Fragment, null);
});
Nn.displayName = "Polyline";
function Pn(e) {
	let [t, n] = g(null), r = Z(), { onClick: i, onDrag: a, onDragStart: o, onDragEnd: s, onMouseOver: c, onMouseOut: l } = e, d = A(e, [
		"onClick",
		"onDrag",
		"onDragStart",
		"onDragEnd",
		"onMouseOver",
		"onMouseOut"
	]), { position: f, draggable: p } = d;
	return u(() => {
		if (!r) {
			r === void 0 && console.error("<Marker> has to be inside a Map component.");
			return;
		}
		let e = new google.maps.Marker(d);
		return e.setMap(r), n(e), () => {
			e.setMap(null), n(null);
		};
	}, [r]), u(() => {
		if (!t) return;
		let e = t, n = google.maps.event;
		return i && n.addListener(e, "click", i), a && n.addListener(e, "drag", a), o && n.addListener(e, "dragstart", o), s && n.addListener(e, "dragend", s), c && n.addListener(e, "mouseover", c), l && n.addListener(e, "mouseout", l), t.setDraggable(!!p), () => {
			n.clearInstanceListeners(e);
		};
	}, [
		t,
		p,
		i,
		a,
		o,
		s,
		c,
		l
	]), u(() => {
		t && d && t.setOptions(d);
	}, [t, d]), u(() => {
		!p && f && t && t.setPosition(f);
	}, [
		p,
		f,
		t
	]), t;
}
var Fn = s((e, t) => {
	let n = Pn(e);
	return d(t, () => n, [n]), i.createElement(i.Fragment, null);
});
Fn.displayName = "Marker";
function In(e) {
	let { onClick: t, onDrag: n, onDragStart: r, onDragEnd: i, onMouseOver: a, onMouseOut: o, onBoundsChanged: s, bounds: c, defaultBounds: l } = e, d = A(e, [
		"onClick",
		"onDrag",
		"onDragStart",
		"onDragEnd",
		"onMouseOver",
		"onMouseOut",
		"onBoundsChanged",
		"bounds",
		"defaultBounds"
	]), [f, p] = g(null), m = Z(), h = U(Object.assign(Object.assign({}, d), {
		clickable: d.clickable ?? !!t,
		draggable: d.draggable ?? !!(n || r || i || s),
		editable: d.editable ?? !!s
	}), Y);
	return u(() => {
		if (!m) {
			m === void 0 && console.error("<Rectangle> has to be inside a Map component.");
			return;
		}
		let e = new google.maps.Rectangle(Object.assign(Object.assign({}, h), { bounds: c ?? l }));
		return $(e, h, { alreadyApplied: !0 }), e.setMap(m), p(e), () => {
			e.setMap(null), p(null);
		};
	}, [m]), Q(f, "click", t), Q(f, "drag", n), Q(f, "dragstart", r), Q(f, "dragend", i), Q(f, "mouseover", a), Q(f, "mouseout", o), Q(f, "bounds_changed", s ? () => {
		s(f?.getBounds());
	} : null), u(() => {
		f && $(f, h);
	}, [f, h]), u(() => {
		f && c && (en(c, f.getBounds()) || f.setBounds(c));
	}, [f, c]), f;
}
var Ln = s((e, t) => {
	let n = In(e);
	return d(t, () => n, [n]), i.createElement(i.Fragment, null);
});
Ln.displayName = "Rectangle";
// resources/js/components/MapCanvas.tsx
function Rn({ apiKey: e, center: t, markers: n, polyline: r = [], height: i = 420 }) {
	return e ? /* @__PURE__ */ v("div", {
		className: "overflow-hidden rounded-lg border border-slate-200",
		style: { height: i },
		children: /* @__PURE__ */ v(Te, {
			apiKey: e,
			children: /* @__PURE__ */ y(dn, {
				defaultCenter: {
					lat: t[0],
					lng: t[1]
				},
				defaultZoom: 13,
				style: {
					width: "100%",
					height: "100%"
				},
				gestureHandling: "greedy",
				children: [n.map((e, t) => /* @__PURE__ */ v(Fn, {
					position: {
						lat: e.lat,
						lng: e.lng
					},
					title: e.label,
					opacity: e.stale ? .5 : 1
				}, `${e.label}-${t}`)), r.length > 1 && /* @__PURE__ */ v(Nn, {
					path: r.map(([e, t]) => ({
						lat: e,
						lng: t
					})),
					strokeColor: "#2563eb",
					strokeWeight: 4
				})]
			})
		})
	}) : /* @__PURE__ */ y("div", {
		"data-testid": "map-fallback",
		className: "relative overflow-hidden rounded-lg border border-slate-200 bg-slate-50 p-4 text-sm text-slate-700",
		style: { minHeight: i },
		children: [
			/* @__PURE__ */ y("p", {
				className: "mb-2 font-medium text-slate-900",
				children: [
					"Bản đồ Google Maps (chưa cấu hình khóa)\xA0· Tâm ",
					t[0].toFixed(4),
					", ",
					t[1].toFixed(4)
				]
			}),
			/* @__PURE__ */ v("ul", {
				className: "space-y-1",
				children: n.map((e, t) => /* @__PURE__ */ y("li", {
					"data-testid": "map-marker",
					"data-stale": e.stale ? "true" : "false",
					children: [
						e.stale ? "⚠ " : "📍 ",
						e.label,
						" (",
						e.lat.toFixed(4),
						", ",
						e.lng.toFixed(4),
						")"
					]
				}, `${e.label}-${t}`))
			}),
			r.length > 1 && /* @__PURE__ */ y("p", {
				"data-testid": "map-polyline",
				className: "mt-2 text-xs text-slate-500",
				children: [
					"Tuyến OSRM: ",
					r.length,
					" điểm"
				]
			})
		]
	});
}
// resources/js/pages/Admin/GoogleMapTracking.tsx
function zn(e) {
	switch (e) {
		case "started": return "Đã xuất phát";
		case "delivering": return "Đang giao";
		case "delivered": return "Đã giao";
		case "handover": return "Chờ bàn giao";
		default: return "Chưa có chuyến";
	}
}
function Bn({ stats: e }) {
	return /* @__PURE__ */ y("section", {
		"data-testid": "google-map-stats-overview",
		className: "space-y-3",
		children: [/* @__PURE__ */ v("h2", {
			className: "text-base font-semibold text-slate-900",
			children: "Thống kê giám sát phương tiện"
		}), /* @__PURE__ */ y("div", {
			className: "grid gap-3 sm:grid-cols-2 lg:grid-cols-4",
			children: [
				/* @__PURE__ */ y("div", {
					className: "rounded-lg border border-slate-200 p-4",
					children: [/* @__PURE__ */ v("p", {
						className: "text-sm text-slate-500",
						children: "Xe đang chạy"
					}), /* @__PURE__ */ v("p", {
						"data-testid": "stat-moving-vehicles",
						className: "text-2xl font-semibold text-blue-600",
						children: e.moving_vehicles
					})]
				}),
				/* @__PURE__ */ y("div", {
					className: "rounded-lg border border-slate-200 p-4",
					children: [/* @__PURE__ */ v("p", {
						className: "text-sm text-slate-500",
						children: "Xe dừng"
					}), /* @__PURE__ */ v("p", {
						"data-testid": "stat-stopped-vehicles",
						className: "text-2xl font-semibold text-slate-700",
						children: e.stopped_vehicles
					})]
				}),
				/* @__PURE__ */ y("div", {
					className: "rounded-lg border border-slate-200 p-4",
					children: [/* @__PURE__ */ v("p", {
						className: "text-sm text-slate-500",
						children: "Mất tín hiệu GPS (>15 phút)"
					}), /* @__PURE__ */ v("p", {
						"data-testid": "stat-stale-gps",
						className: "text-2xl font-semibold text-amber-600",
						children: e.stale_gps_vehicles
					})]
				}),
				/* @__PURE__ */ y("div", {
					className: "rounded-lg border border-slate-200 p-4",
					children: [/* @__PURE__ */ v("p", {
						className: "text-sm text-slate-500",
						children: "Chuyến đang chạy"
					}), /* @__PURE__ */ v("p", {
						"data-testid": "stat-active-trips",
						className: "text-2xl font-semibold text-emerald-600",
						children: e.active_trips
					})]
				})
			]
		})]
	});
}
function Vn({ vehicles: r, stats: i, positionsUrl: a, routeUrlBase: o }) {
	let { googleMapsKey: s } = n().props, [c, l] = g(r), [d, f] = g(i), [m, h] = g(null), [b, x] = g([]), [S, C] = g(""), [w, T] = g("all");
	u(() => {
		let e = window.setInterval(() => {
			fetch(a, { headers: { Accept: "application/json" } }).then((e) => e.ok ? e.json() : null).then((e) => {
				e?.vehicles && l(e.vehicles), e?.stats && f(e.stats);
			});
		}, 15e3);
		return () => window.clearInterval(e);
	}, [a]);
	let E = p(() => c.flatMap((e) => e.position ? [{
		lat: e.position.lat,
		lng: e.position.lng,
		label: `${e.plate_number} · ${zn(e.current_trip_status)} · ${e.driver_name ?? "Chưa có lái xe"}`,
		stale: e.is_stale
	}] : []), [c]), D = p(() => {
		let e = S.trim().toLowerCase();
		return c.filter((t) => {
			let n = e.length === 0 || t.plate_number.toLowerCase().includes(e) || (t.driver_name ?? "").toLowerCase().includes(e), r = w === "all" || w === "running" && t.current_trip_status != null || w === "stale" && t.is_stale || w === "online" && t.position != null && !t.is_stale || w === "no_gps" && t.position == null;
			return n && r;
		});
	}, [
		c,
		S,
		w
	]), O = c.find((e) => e.vehicle_id === m) ?? null, k = E[0] ? [E[0].lat, E[0].lng] : [21.0285, 105.8542];
	async function A(e) {
		h(e), x([]);
		let t = await fetch(`${o}/${e}`, { headers: { Accept: "application/json" } });
		if (!t.ok) return;
		let n = await t.json();
		x(n.coordinates ?? []);
	}
	return /* @__PURE__ */ y(_, { children: [/* @__PURE__ */ v(e, { title: "Bản đồ theo dõi đội xe" }), /* @__PURE__ */ y("main", {
		className: "mx-auto max-w-7xl space-y-4 p-6",
		children: [
			/* @__PURE__ */ y("div", {
				className: "flex flex-wrap items-center justify-between gap-3",
				children: [/* @__PURE__ */ y("div", { children: [/* @__PURE__ */ v("h1", {
					className: "text-xl font-semibold text-slate-900",
					children: "Theo dõi đội xe trực tiếp"
				}), /* @__PURE__ */ v("p", {
					className: "text-sm text-slate-500",
					children: "Vị trí GPS mới nhất, cảnh báo khi quá 15 phút."
				})] }), /* @__PURE__ */ v(t, {
					href: "/admin",
					className: "text-sm text-blue-600 hover:underline",
					children: "Về bảng điều khiển"
				})]
			}),
			/* @__PURE__ */ v(Bn, { stats: d }),
			/* @__PURE__ */ y("div", {
				className: "grid gap-4 lg:grid-cols-[320px_minmax(0,1fr)]",
				children: [/* @__PURE__ */ y("aside", {
					"data-testid": "vehicle-sidebar",
					className: "space-y-3 rounded-lg border border-slate-200 p-4",
					children: [
						/* @__PURE__ */ y("label", {
							className: "flex flex-col text-sm text-slate-700",
							children: ["Tìm xe", /* @__PURE__ */ v("input", {
								type: "search",
								value: S,
								onChange: (e) => C(e.target.value),
								placeholder: "Biển số hoặc lái xe",
								className: "mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900"
							})]
						}),
						/* @__PURE__ */ y("label", {
							className: "flex flex-col text-sm text-slate-700",
							children: ["Lọc trạng thái", /* @__PURE__ */ y("select", {
								value: w,
								onChange: (e) => T(e.target.value),
								className: "mt-1 rounded border border-slate-300 px-2 py-1 text-slate-900",
								children: [
									/* @__PURE__ */ v("option", {
										value: "all",
										children: "Tất cả"
									}),
									/* @__PURE__ */ v("option", {
										value: "running",
										children: "Đang chạy"
									}),
									/* @__PURE__ */ v("option", {
										value: "stale",
										children: "Mất tín hiệu GPS"
									}),
									/* @__PURE__ */ v("option", {
										value: "online",
										children: "GPS trực tuyến"
									}),
									/* @__PURE__ */ v("option", {
										value: "no_gps",
										children: "Chưa có GPS"
									})
								]
							})]
						}),
						/* @__PURE__ */ y("ul", {
							className: "max-h-96 space-y-1 overflow-y-auto",
							children: [D.map((e) => /* @__PURE__ */ v("li", { children: /* @__PURE__ */ y("button", {
								type: "button",
								onClick: () => void A(e.vehicle_id),
								className: `w-full rounded border px-2 py-1.5 text-left text-sm ${m === e.vehicle_id ? "border-blue-400 bg-blue-50" : "border-slate-200 hover:bg-slate-50"}`,
								children: [/* @__PURE__ */ v("span", {
									className: "block font-medium text-slate-900",
									children: e.plate_number
								}), /* @__PURE__ */ y("span", {
									className: "block text-xs text-slate-500",
									children: [
										e.driver_name ?? "Chưa có lái xe",
										" ·",
										" ",
										zn(e.current_trip_status),
										e.is_stale ? " · GPS cũ" : ""
									]
								})]
							}) }, e.vehicle_id)), D.length === 0 && /* @__PURE__ */ v("li", {
								className: "py-3 text-center text-sm text-slate-500",
								children: "Không có xe phù hợp."
							})]
						})
					]
				}), /* @__PURE__ */ y("div", {
					className: "space-y-3",
					children: [/* @__PURE__ */ v(Rn, {
						apiKey: s,
						center: k,
						markers: E,
						polyline: b
					}), O && /* @__PURE__ */ y("section", {
						role: "dialog",
						"aria-label": "Chi tiết xe",
						className: "rounded-lg border border-slate-200 p-4",
						children: [/* @__PURE__ */ y("div", {
							className: "flex items-start justify-between gap-3",
							children: [/* @__PURE__ */ y("h2", {
								className: "text-base font-semibold text-slate-900",
								children: ["Chi tiết xe ", O.plate_number]
							}), /* @__PURE__ */ v("button", {
								type: "button",
								onClick: () => h(null),
								className: "rounded border border-slate-300 px-2 py-1 text-xs text-slate-700 hover:bg-slate-50",
								children: "Đóng chi tiết"
							})]
						}), /* @__PURE__ */ y("dl", {
							className: "mt-2 grid gap-2 text-sm sm:grid-cols-2",
							children: [
								/* @__PURE__ */ y("div", { children: [/* @__PURE__ */ v("dt", {
									className: "text-slate-500",
									children: "Lái xe"
								}), /* @__PURE__ */ v("dd", { children: O.driver_name ?? "Chưa có lái xe" })] }),
								/* @__PURE__ */ y("div", { children: [/* @__PURE__ */ v("dt", {
									className: "text-slate-500",
									children: "Trạng thái chuyến"
								}), /* @__PURE__ */ v("dd", { children: zn(O.current_trip_status) })] }),
								/* @__PURE__ */ y("div", { children: [/* @__PURE__ */ v("dt", {
									className: "text-slate-500",
									children: "Trạng thái xe"
								}), /* @__PURE__ */ v("dd", { children: O.availability })] }),
								/* @__PURE__ */ y("div", { children: [/* @__PURE__ */ v("dt", {
									className: "text-slate-500",
									children: "GPS"
								}), /* @__PURE__ */ v("dd", { children: O.position ? `${O.position.lat.toFixed(5)}, ${O.position.lng.toFixed(5)} · ${O.is_stale ? "Cũ" : "Trực tuyến"} · ${O.position.recorded_at}` : "Chưa có GPS" })] })
							]
						})]
					})]
				})]
			})
		]
	})] });
}
export { Vn as default };
