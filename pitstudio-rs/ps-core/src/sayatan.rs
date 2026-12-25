//! Sayatan (penampang) Pit Studio HTML 0.1.39 `a30_sayatan.js`: `sayGeo`, `sayX`, `sayProfiles`, `sayCsv`.
//! Permukaan diberikan pemanggil (urutan = `saySurf`: topografi lalu desain); string desain / pit final impor juga.
use crate::js::to_fixed;
use crate::jsmath;
use crate::tin::js_hypot;

/// `sayGeo()`: garis A→B digeser `off` ke kanan (normal (uy, −ux)).
#[derive(Clone, Debug)]
pub struct Geo {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub l: f64,
    pub ux: f64,
    pub uy: f64,
    pub az: f64,
}

pub fn say_geo(a: [f64; 2], b: [f64; 2], off: f64) -> Option<Geo> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = js_hypot(dx, dy);
    if !(l >= 1.0) {
        return None;
    }
    let (ux, uy) = (dx / l, dy / l);
    let (nx, ny) = (uy, -ux);
    Some(Geo {
        a: [a[0] + nx * off, a[1] + ny * off],
        b: [b[0] + nx * off, b[1] + ny * off],
        l,
        ux,
        uy,
        az: (jsmath::atan2(ux, uy) * 180.0 / std::f64::consts::PI + 360.0) % 360.0,
    })
}

/// `sayX(L, a, b)`: perpotongan segmen string a–b dengan garis sayatan → (jarak dari A, parameter u pada a–b).
pub fn say_x(g: &Geo, a: &[f64], b: &[f64]) -> Option<(f64, f64)> {
    let (ex, ey) = (g.b[0] - g.a[0], g.b[1] - g.a[1]);
    let (fx, fy) = (b[0] - a[0], b[1] - a[1]);
    let den = ex * fy - ey * fx;
    if den.abs() < 1e-9 {
        return None;
    }
    let (gx, gy) = (a[0] - g.a[0], a[1] - g.a[1]);
    let t = (gx * fy - gy * fx) / den;
    let u = (gx * ey - gy * ex) / den;
    if t < 0.0 || t > 1.0 || u < 0.0 || u > 1.0 {
        return None;
    }
    Some((t * g.l, u))
}

/// Satu permukaan yang disayat (`saySurf`).
pub struct Permukaan<'a> {
    pub id: String,
    pub nm: String,
    /// RL permukaan di (E, N) (NaN = tidak ada), mis. `gridZ` / `Raster::z`
    pub z: &'a dyn Fn(f64, f64) -> f64,
    pub topo: bool,
}

/// String yang dipotong garis sayatan: (tipe, titik). Tipe hasil = `t` string (desain aktif) atau "crest" (pit final impor).
pub struct StringSayat<'a> {
    pub t: &'a str,
    pub pts: &'a [[f64; 3]],
}

#[derive(Clone, Debug)]
pub struct TitikX {
    pub d: f64,
    pub z: f64,
    pub t: String,
}

pub struct Profil {
    pub id: String,
    pub nm: String,
    pub topo: bool,
    /// RL per titik (NaN = tidak ada / udara); jarak = L·i/n
    pub z: Vec<f64>,
}

pub struct Sayatan {
    pub geo: Geo,
    pub d: Vec<f64>,
    pub out: Vec<Profil>,
    pub x: Vec<TitikX>,
}

/// `sayProfiles()`. `topo_z` = topoZ aktif; `aktif` = string desain aktif (curR().S, disaring crest/toe/road/floor);
/// `fin` = string pit final impor (hanya bila permukaan "fin" ikut dan bukan desain aktif — keputusan pemanggil).
pub fn say_profiles(geo: &Geo, surf: &[Permukaan], topo_z: &dyn Fn(f64, f64) -> f64, aktif: &[StringSayat], fin: &[StringSayat]) -> Sayatan {
    let n = ((geo.l / 1.0).ceil().max(60.0)).min(1600.0) as usize;
    let d: Vec<f64> = (0..=n).map(|i| geo.l * i as f64 / n as f64).collect();
    let mut out = Vec::new();
    for s in surf {
        let z = d
            .iter()
            .map(|&dd| {
                let (e, nn) = (geo.a[0] + geo.ux * dd, geo.a[1] + geo.uy * dd);
                let mut z = (s.z)(e, nn);
                if !s.topo && z.is_finite() {
                    let t = topo_z(e, nn);
                    if t.is_finite() && z > t + 0.05 {
                        z = f64::NAN;
                    }
                }
                z
            })
            .collect();
        out.push(Profil { id: s.id.clone(), nm: s.nm.clone(), topo: s.topo, z });
    }
    let mut x = Vec::new();
    let mut potong = |ss: &[StringSayat], saring: bool, tipe: Option<&str>| {
        for s in ss {
            if saring && !matches!(s.t, "crest" | "toe" | "road" | "floor") {
                continue;
            }
            let p = s.pts;
            for i in 1..p.len() {
                let (a, b) = (&p[i - 1], &p[i]);
                if let Some((dd, u)) = say_x(geo, a, b) {
                    let z = a[2] + (b[2] - a[2]) * u;
                    let tz = topo_z(geo.a[0] + geo.ux * dd, geo.a[1] + geo.uy * dd);
                    if !(tz.is_finite() && z > tz + 0.5) {
                        x.push(TitikX { d: dd, z, t: tipe.unwrap_or(s.t).to_string() });
                    }
                }
            }
        }
    };
    potong(aktif, true, None);
    potong(fin, false, Some("crest"));
    Sayatan { geo: geo.clone(), d, out, x }
}

/// `sayCsv()`: teks CSV (jarak, E, N, RL per permukaan).
pub fn say_csv(s: &Sayatan) -> String {
    let nama = |nm: &str| {
        let mut r = String::new();
        let mut run = false;
        for c in nm.chars() {
            if matches!(c, ' ' | ',' | ';') {
                if !run {
                    r.push('_');
                }
                run = true;
            } else {
                r.push(c);
                run = false;
            }
        }
        r
    };
    let mut h = vec!["jarak_m".to_string(), "E".into(), "N".into()];
    h.extend(s.out.iter().map(|q| format!("RL_{}", nama(&q.nm))));
    let mut rows = vec![h.join(",")];
    let n = if s.out.is_empty() { 0 } else { s.d.len() };
    for i in 0..n {
        let d = s.d[i];
        let (e, nn) = (s.geo.a[0] + s.geo.ux * d, s.geo.a[1] + s.geo.uy * d);
        let mut r = vec![to_fixed(d, 2), to_fixed(e, 2), to_fixed(nn, 2)];
        r.extend(s.out.iter().map(|q| if q.z[i].is_finite() { to_fixed(q.z[i], 2) } else { String::new() }));
        rows.push(r.join(","));
    }
    rows.join("\n")
}

/// Blok terpotong sayatan (`sy2Blocks`, a48): [d0, d1, zBawah, zAtas, kadar, indeks blok].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlokSayat {
    pub d0: f64,
    pub d1: f64,
    pub z0: f64,
    pub z1: f64,
    pub g: f64,
    pub b: usize,
}

/// `sy2Blocks(L)`; `kadar` = larik atribut kadar (GT.attr). Blok dianggap sejajar sumbu E–N.
pub fn sy2_blocks(m: &crate::mdl::ModelBlok, kadar: &[f32], geo: &Geo) -> Vec<BlokSayat> {
    let (nx, ny) = (geo.uy, -geo.ux);
    let (ax, ay) = (nx.abs(), ny.abs());
    let mut out = Vec::new();
    for b in 0..m.n {
        let (hx, hy) = (m.sx[b] as f64 / 2.0, m.sy[b] as f64 / 2.0);
        let (dx, dy) = (m.x[b] - geo.a[0], m.y[b] - geo.a[1]);
        if (dx * nx + dy * ny).abs() > ax * hx + ay * hy {
            continue;
        }
        let (mut t0, mut t1) = (0f64, geo.l);
        if geo.ux.abs() > 1e-9 {
            let (p, q) = ((dx - hx) / geo.ux, (dx + hx) / geo.ux);
            t0 = t0.max(p.min(q));
            t1 = t1.min(p.max(q));
        } else if dx.abs() > hx {
            continue;
        }
        if geo.uy.abs() > 1e-9 {
            let (p, q) = ((dy - hy) / geo.uy, (dy + hy) / geo.uy);
            t0 = t0.max(p.min(q));
            t1 = t1.min(p.max(q));
        } else if dy.abs() > hy {
            continue;
        }
        if !(t1 - t0 > 0.02) {
            continue;
        }
        let hz = m.sz[b] as f64 / 2.0;
        out.push(BlokSayat { d0: t0, d1: t1, z0: m.z[b] - hz, z1: m.z[b] + hz, g: kadar[b] as f64, b });
    }
    out
}

/// Ringkasan ore / waste sayatan (`SY2.sum`): luas ore (m²), kadar rata-rata tertimbang luas, luas waste, "tonase" luas·SG.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RingkasSayat {
    pub oa: f64,
    pub g: f64,
    pub wa: f64,
    pub ot: f64,
}

/// RL profil pada jarak d (interpolasi `zAt` a48). `p` = RL per titik (jarak seragam 0..L).
pub fn z_at(p: Option<&[f64]>, d: f64, l: f64) -> f64 {
    let Some(p) = p else { return f64::NAN };
    let n = p.len().saturating_sub(1);
    if n == 0 {
        return f64::NAN;
    }
    let f = d / l * n as f64;
    let i = (f.floor().min((n - 1) as f64)).max(0.0) as usize;
    let (a, b) = (p[i], p[i + 1]);
    if a.is_finite() && b.is_finite() { a + (b - a) * (f - i as f64) } else if a.is_finite() { a } else { b }
}

/// Blok "di dalam galian" (antara topografi `tp` dan desain `ds`) → ringkasan. `kelas` = gtCls; `sga` = atribut SG (opsional).
pub fn sy2_ringkas(blk: &[BlokSayat], l: f64, tp: Option<&[f64]>, ds: Option<&[f64]>, kelas: &dyn Fn(f64) -> i32, sga: Option<&[f32]>, sgc: f64) -> RingkasSayat {
    let (mut oa, mut og, mut wa, mut ot) = (0f64, 0f64, 0f64, 0f64);
    for q in blk {
        let dm = (q.d0 + q.d1) / 2.0;
        let zc = (q.z0 + q.z1) / 2.0;
        let zt = z_at(tp, dm, l);
        if zt.is_finite() && zc > zt {
            continue;
        }
        let zd = if ds.is_some() { z_at(ds, dm, l) } else { f64::NAN };
        let ins = zd.is_finite() && zt.is_finite() && zd < zt - 0.05 && zc >= zd;
        if ins {
            let a = (q.d1 - q.d0) * (q.z1 - q.z0);
            if kelas(q.g) >= 0 {
                let mut sg = sga.map_or(sgc, |v| v[q.b] as f64);
                if !(sg >= 0.0) {
                    sg = if sgc != 0.0 && !sgc.is_nan() { sgc } else { 2.6 };
                }
                oa += a;
                og += a * q.g;
                ot += a * sg;
            } else {
                wa += a;
            }
        }
    }
    RingkasSayat { oa, g: if oa > 0.0 { og / oa } else { 0.0 }, wa, ot }
}

/// Hasil alat Ukur (`ukText`, a49).
#[derive(Clone, Debug)]
pub struct Ukur {
    pub h: f64,
    pub s: f64,
    pub dz: f64,
    pub an: f64,
    pub az: f64,
    /// teks panjang (HTML tanpa tag <b>)
    pub teks: String,
    pub pendek: String,
}

/// `toLocaleString('id-ID', {min/maxFractionDigits: d})`: pembulatan setengah-ke-atas (halfExpand, = toFixed), ribuan '.',
/// desimal ','; tanda minus tetap ditulis bila nilai negatif membulat ke nol ("-0,0").
pub(crate) fn uk_fmt(n: f64, d: usize) -> String {
    let s = to_fixed(n.abs(), d);
    let (ip, fp) = s.split_once('.').unwrap_or((s.as_str(), ""));
    let mut r = String::new();
    if n < 0.0 || (n == 0.0 && n.is_sign_negative()) {
        r.push('-');
    }
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    if !fp.is_empty() {
        r.push(',');
        r.push_str(fp);
    }
    r
}

/// `ukBear(az)`: bearing kuadran "N 30,0° E".
pub fn uk_bear(az: f64) -> String {
    let az = ((az % 360.0) + 360.0) % 360.0;
    if az <= 90.0 {
        format!("N {}° E", uk_fmt(az, 1))
    } else if az <= 180.0 {
        format!("S {}° E", uk_fmt(180.0 - az, 1))
    } else if az <= 270.0 {
        format!("S {}° W", uk_fmt(az - 180.0, 1))
    } else {
        format!("N {}° W", uk_fmt(360.0 - az, 1))
    }
}

/// `ukText(a, b)`.
pub fn uk_text(a: [f64; 3], b: [f64; 3]) -> Ukur {
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let h = js_hypot(dx, dy);
    let s = js_hypot(h, dz);
    let an = jsmath::atan2(dz.abs(), h) * 180.0 / std::f64::consts::PI;
    let az = (jsmath::atan2(dx, dy) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
    let pct = if h > 0.01 { format!(" ({}%)", uk_fmt(dz.abs() / h * 100.0, 1)) } else { String::new() };
    let teks = format!(
        "Jarak datar {} m · miring {} m · ΔRL {}{} m · sudut {}°{} · arah {}° ({})",
        uk_fmt(h, 1),
        uk_fmt(s, 1),
        if dz > 0.0 { "+" } else { "" },
        uk_fmt(dz, 1),
        uk_fmt(an, 1),
        pct,
        uk_fmt(az, 1),
        uk_bear(az)
    );
    let pendek = format!("{} m · {}° · az {}°", uk_fmt(s, 1), uk_fmt(an, 1), uk_fmt(az, 0));
    Ukur { h, s, dz, an, az, teks, pendek }
}
