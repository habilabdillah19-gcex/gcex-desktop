// Ekspor kasus uji paritas Clipper: menjalankan clipper.js (lib Pit Studio HTML) pada poligon acak
// deterministik (PRNG mulberry32 berseed, bukan Math.random) dan merekam semua keluarannya.
// Pakai:  node data/clipper/ekspor_clipper.js   (dari folder pitstudio-rs)
// Hasil:  data/clipper/kasus.json.gz  — dibaca ps-core/tests/clipper_paritas.rs
"use strict";
const fs = require("fs");
const path = require("path");
const zlib = require("zlib");
const CL = require(path.join(__dirname, "../../../web-src-ps/lib/clipper.js"));

const JUMLAH = +(process.argv[2] || 1000);

function mulberry32(a) {
  return function () {
    a |= 0; a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const rnd = mulberry32(20261215);
const U = (a, b) => a + (b - a) * rnd();
const I = (a, b) => Math.floor(U(a, b + 1));
const pilih = (arr) => arr[Math.floor(rnd() * arr.length)];

// ---- generator bentuk (koordinat relatif, nanti diskala + digeser) ----
function acak(n) { const p = []; for (let i = 0; i < n; i++) p.push([U(-1, 1), U(-1, 1)]); return p; }
function bintang(n, r0, r1) {
  const a = []; for (let i = 0; i < n; i++) a.push(U(0, 2 * Math.PI)); a.sort((x, y) => x - y);
  return a.map((t) => { const r = U(r0, r1); return [r * Math.cos(t), r * Math.sin(t)]; });
}
function elips(n, rx, ry, noise, cx, cy) {
  const p = []; for (let i = 0; i < n; i++) { const t = (2 * Math.PI * i) / n; p.push([cx + rx * Math.cos(t) + U(-noise, noise), cy + ry * Math.sin(t) + U(-noise, noise)]); }
  return p;
}
function kotak(x0, y0, x1, y1) { return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]; }
function grid(n, step) { // titik tersnap → kolinear, horizontal/vertikal, titik ganda
  const p = []; let x = 0, y = 0;
  for (let i = 0; i < n; i++) {
    const m = I(0, 5);
    if (m === 0) x += I(-3, 3); else if (m === 1) y += I(-3, 3); else if (m === 2) { /* ganda */ } else { x = I(-6, 6); y = I(-6, 6); }
    p.push([x * step, y * step]);
  }
  return p;
}
function duri(p) { // sisipkan duri & titik ganda
  const r = [];
  for (const q of p) { r.push(q); if (rnd() < 0.15) r.push(q); if (rnd() < 0.1) { r.push([q[0] + U(-0.3, 0.3), q[1] + U(-0.3, 0.3)]); r.push(q); } }
  return r;
}
function balik(p) { return p.slice().reverse(); }

function bentuk() {
  const k = I(0, 9);
  switch (k) {
    case 0: return { nm: "acak", ps: [acak(I(3, 14))] };
    case 1: return { nm: "bintang", ps: [bintang(I(5, 40), U(0.1, 0.6), 1)] };
    case 2: return { nm: "grid", ps: [grid(I(4, 24), 1 / 6)] };
    case 3: { const ps = []; const n = I(2, 6); for (let i = 0; i < n; i++) { const x = U(-1, 0.6), y = U(-1, 0.6); const b = kotak(x, y, x + U(0.05, 0.8), y + U(0.05, 0.8)); ps.push(rnd() < 0.3 ? balik(b) : b); } return { nm: "kotak", ps }; }
    case 4: { const o = elips(I(20, 120), U(0.5, 1), U(0.3, 1), U(0, 0.05), 0, 0); const h = balik(elips(I(6, 60), U(0.1, 0.3), U(0.1, 0.3), 0.01, U(-0.2, 0.2), U(-0.2, 0.2))); return { nm: "lubang", ps: [o, h] }; }
    case 5: return { nm: "duri", ps: [duri(bintang(I(5, 20), 0.3, 1))] };
    case 6: { const ps = []; const n = I(2, 5); for (let i = 0; i < n; i++) ps.push(elips(I(8, 50), U(0.2, 0.6), U(0.2, 0.6), U(0, 0.05), U(-0.5, 0.5), U(-0.5, 0.5))); return { nm: "tumpang", ps }; }
    case 7: { const p = bintang(I(4, 12), 0.5, 1); const q = []; for (let i = 0; i < p.length; i++) { const a = p[i], b = p[(i + 1) % p.length]; const m = I(0, 3); for (let j = 0; j <= m; j++) q.push([a[0] + ((b[0] - a[0]) * j) / (m + 1), a[1] + ((b[1] - a[1]) * j) / (m + 1)]); } return { nm: "kolinear", ps: [q] }; }
    case 8: return { nm: "kupu", ps: [[[-1, -1], [1, 1], [1, -1], [-1, 1]], acak(I(4, 8))] };
    default: return { nm: "garis2", ps: [acak(2), acak(I(1, 3))] };
  }
}

const SKALA = [
  { nm: "kecil", s: 1000, ox: 0, oy: 0, w: 3 },
  { nm: "sedang", s: 1e6, ox: 0, oy: 0, w: 4 },
  { nm: "utm", s: 2e5, ox: 5e7, oy: 9.8e8, w: 4 }, // easting/northing ×100 → jalur full range
  { nm: "besar", s: 1e9, ox: 3e9, oy: -2e9, w: 1 },
  { nm: "raksasa", s: 1e13, ox: 4e14, oy: 1e14, w: 1 },
  // satuan cm kecil: grid melangkah tepat 2 → jarak titik tepat sama dengan batas CleanPolygons aplikasi (0,02 m × 100 = 2)
  { nm: "cm", s: 12, ox: 12345, oy: -6789, w: 2 },
];
function skala() { const tot = SKALA.reduce((a, b) => a + b.w, 0); let r = rnd() * tot; for (const s of SKALA) { r -= s.w; if (r < 0) return s; } return SKALA[0]; }

const toPath = (p, sk) => p.map(([x, y]) => ({ X: Math.round(x * sk.s + sk.ox), Y: Math.round(y * sk.s + sk.oy) }));
const flat = (path) => { const r = []; for (const q of path) r.push(q.X, q.Y); return r; };
const flatP = (paths) => paths.map(flat);
function coba(f) { try { return f(); } catch (e) { return "E"; } }

const JT = { s: CL.JoinType.jtSquare, r: CL.JoinType.jtRound, m: CL.JoinType.jtMiter };
const ET = { cp: CL.EndType.etClosedPolygon, cl: CL.EndType.etClosedLine, ob: CL.EndType.etOpenButt, os: CL.EndType.etOpenSquare, or: CL.EndType.etOpenRound };
const CT = [CL.ClipType.ctIntersection, CL.ClipType.ctUnion, CL.ClipType.ctDifference, CL.ClipType.ctXor];
const PFT = [CL.PolyFillType.pftEvenOdd, CL.PolyFillType.pftNonZero, CL.PolyFillType.pftPositive, CL.PolyFillType.pftNegative];

const kasus = [];
const cacah = { b: 0, sp: 0, s1: 0, cl: 0, of: 0, a: 0, pip: 0, lt: 0, E: 0 };
for (let n = 0; n < JUMLAH; n++) {
  const sk = skala();
  const A = bentuk(), B = bentuk();
  const s = A.ps.map((p) => toPath(p, sk));
  const c = B.ps.map((p) => toPath(p, sk));
  // geser clip sedikit agar tumpang tindih sebagian
  const K = { id: n, kat: sk.nm + "/" + A.nm + "/" + B.nm, s: flatP(s), c: flatP(c), r: {} };
  // ---- boolean: 4 clip type; fill: nonzero (dipakai aplikasi) + kadang kombinasi lain
  const fills = [[1, 1]];
  if (rnd() < 0.5) fills.push([I(0, 3), I(0, 3)]);
  K.r.b = fills.map(([fs, fc]) => [fs, fc, CT.map((ct) => coba(() => {
    const cp = new CL.Clipper(); cp.AddPaths(s, CL.PolyType.ptSubject, true); cp.AddPaths(c, CL.PolyType.ptClip, true);
    const out = []; cp.Execute(ct, out, PFT[fs], PFT[fc]); return flatP(out);
  }))]);
  // ---- simplify
  K.r.sp = [1, 0].map((f) => coba(() => flatP(CL.Clipper.SimplifyPolygons(s, PFT[f]))));
  K.r.s1 = coba(() => flatP(CL.Clipper.SimplifyPolygon(s[0], CL.PolyFillType.pftNonZero)));
  // ---- clean
  const sz = sk.s;
  K.r.cl = [1.415, sz * U(0.001, 0.05), U(0, 30), 2, 20].map((d) => [d, flatP(CL.Clipper.CleanPolygons(s, d))]);
  // ---- offset: beberapa konfigurasi acak
  const nof = I(3, 6);
  K.r.of = [];
  for (let i = 0; i < nof; i++) {
    const jt = pilih(["m", "m", "r", "r", "s"]);
    const et = rnd() < 0.55 ? "cp" : pilih(["cl", "ob", "os", "or", "os", "or"]);
    const miter = pilih([2.5, 2.5, 2, 3, 1.5]);
    let d = sz * U(0.005, 0.3) * (rnd() < 0.4 ? -1 : 1);
    if (rnd() < 0.3) d = Math.round(d); else if (rnd() < 0.1) d = pilih([500, -500, 250.5, -1e-30, 0.4, -0.7]);
    // arcTolerance: 8 (= 0.08 m × 100, pemakaian aplikasi) bila delta kecil, selain itu relatif terhadap delta
    // agar jumlah titik busur wajar (langkah per lingkaran ≈ π / acos(1 − arc/|d|))
    const ad = Math.abs(d);
    let arc = pilih([8, 0.25, 0, 2, "r", "r", "r"]);
    if (arc === "r" || ad * 0.25 > 0 && ad / Math.max(arc, 0.25) > 4000) arc = ad * pilih([0.002, 0.005, 0.01, 0.03, 0.1]) + pilih([0, 0.5]);
    const out = coba(() => { const co = new CL.ClipperOffset(miter, arc); co.AddPaths(s, JT[jt], ET[et]); const o = []; co.Execute(o, d); return flatP(o); });
    K.r.of.push([jt, et, miter, arc, d, out]);
  }
  // ---- area / orientation / PIP
  K.r.a = s.map((p) => CL.Clipper.Area(p));
  K.r.o = s.map((p) => CL.Clipper.Orientation(p) ? 1 : 0);
  K.r.pip = [];
  for (let i = 0; i < 6; i++) {
    let q;
    if (i < 2 && s[0].length) q = s[0][I(0, s[0].length - 1)]; // titik sudut → −1
    else q = { X: Math.round(U(-1.1, 1.1) * sk.s + sk.ox), Y: Math.round(U(-1.1, 1.1) * sk.s + sk.oy) };
    K.r.pip.push([q.X, q.Y, CL.Clipper.PointInPolygon(q, s[0])]);
  }
  // ---- Lighten (satu path dan banyak path)
  K.r.lt = [sz * U(0.0005, 0.05), U(0, 5)].map((t) => [t, flat(CL.JS.Lighten(s[0], t)), flatP(CL.JS.Lighten(s, t))]);
  for (const x of K.r.b) for (const y of x[2]) if (y === "E") cacah.E++;
  for (const x of K.r.of) if (x[5] === "E") cacah.E++;
  cacah.b += 4 * K.r.b.length; cacah.sp += 2; cacah.s1++; cacah.cl += 5; cacah.of += nof; cacah.a += s.length; cacah.pip += 6; cacah.lt += 2;
  kasus.push(K);
}
const teks = JSON.stringify({ sumber: "web-src-ps/lib/clipper.js " + CL.version, kasus });
const gz = zlib.gzipSync(Buffer.from(teks), { level: 9 });
// gzip -n: tanpa nama/waktu (zlib Node sudah tanpa nama; mtime = 0)
gz[4] = gz[5] = gz[6] = gz[7] = 0;
fs.writeFileSync(path.join(__dirname, "kasus.json.gz"), gz);
console.log("kasus", kasus.length, "json", teks.length, "gz", gz.length, JSON.stringify(cacah));
