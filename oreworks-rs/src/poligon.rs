//! Filter posisi lubang bor (`F2` HTML): filter geologi (kolom + kode), hanya di dalam desain pit,
//! dan area poligon (impor DXF / CSV / STR, ekspor DXF + CSV). Uji posisi = `passPos`.
use crate::bor::csv_read;
use crate::model::Iv;
use crate::saring::js_angka;
use serde_json::{json, Value as J};

#[derive(Debug, Clone, PartialEq)]
pub struct Poligon {
    pub id: u64,
    pub nm: String,
    pub on: bool,
    /// warna "#rrggbb"
    pub col: String,
    /// titik (E, N) absolut
    pub pts: Vec<[f64; 2]>,
    /// RL gambar garis (`polyZ`)
    pub z: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FilterPos {
    /// kolom geologi ("" = tanpa filter)
    pub gc: String,
    /// kode yang dicentang (None = belum dibentuk = semua); "" = tanpa data
    pub codes: Option<Vec<String>>,
    pub pit: bool,
    pub pon: bool,
    pub poly: Vec<Poligon>,
}

impl Default for FilterPos {
    fn default() -> Self {
        FilterPos { gc: String::new(), codes: None, pit: false, pon: true, poly: Vec::new() }
    }
}

/// `GPAL`: warna kode geologi
pub const GPAL: [[u8; 3]; 16] = [
    [0xe6, 0x19, 0x4b], [0x3c, 0xb4, 0x4b], [0xff, 0xe1, 0x19], [0x43, 0x63, 0xd8], [0xf5, 0x82, 0x31], [0x91, 0x1e, 0xb4], [0x46, 0xf0, 0xf0], [0xf0, 0x32, 0xe6],
    [0xbc, 0xf6, 0x0c], [0xfa, 0xbe, 0xbe], [0x00, 0x80, 0x80], [0xe6, 0xbe, 0xff], [0x9a, 0x63, 0x24], [0x80, 0x00, 0x00], [0xaa, 0xff, 0xc3], [0x80, 0x80, 0x00],
];

pub const PAL_POLI: [&str; 4] = ["#ff6d00", "#00b8d4", "#aa00ff", "#64dd17"];

/// `inPoly` (ray casting)
pub fn in_poly(p: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = p.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// luas bertanda (shoelace)
pub fn luas(p: &[[f64; 2]]) -> f64 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        a += q[0] * r[1] - r[0] * q[1];
    }
    a / 2.0
}

/// `String(v||'').trim()` untuk sel geologi
fn sel(v: Option<&J>) -> String {
    match v {
        None | Some(J::Null) | Some(J::Bool(false)) => String::new(),
        Some(J::String(s)) => s.trim().to_string(),
        Some(J::Number(n)) if n.as_f64() == Some(0.0) => String::new(),
        Some(x) => crate::ekspor::js_str(x).trim().to_string(),
    }
}

/// `codesOf`: kode kolom c beserta total panjang interval, urut panjang menurun (urutan stabil seperti `sort`).
pub fn kode_kolom<'a>(geo: impl Iterator<Item = &'a Vec<Iv>>, c: &str) -> Vec<(String, f64)> {
    let mut v: Vec<(String, f64)> = Vec::new();
    for iv in geo {
        for q in iv {
            let k = sel(q.v.get(c));
            if k.is_empty() {
                continue;
            }
            match v.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += q.t - q.f,
                None => v.push((k, q.t - q.f)),
            }
        }
    }
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    v
}

impl FilterPos {
    pub fn poly_on(&self) -> impl Iterator<Item = &Poligon> {
        self.poly.iter().filter(move |p| self.pon && p.on && p.pts.len() >= 3)
    }

    /// `active()`: ada_pit = ada desain pit menyala
    pub fn aktif(&self, ada_pit: bool) -> bool {
        (!self.gc.is_empty() && self.codes.is_some()) || (self.pit && ada_pit) || self.poly_on().next().is_some()
    }

    /// `passPos(E, N, Z, id, dm)`: koordinat absolut; `iv` = interval geologi aktif lubang ini;
    /// `pit_z` / `topo_z` = `surfZ` (terendah) desain pit / topografi menyala (None bila tidak ada).
    pub fn lolos(&self, e: f64, n: f64, z: f64, dm: f64, iv: Option<&Vec<Iv>>, pit_z: Option<&dyn Fn(f64, f64) -> f64>, topo_z: Option<&dyn Fn(f64, f64) -> f64>) -> bool {
        if let (false, Some(codes)) = (self.gc.is_empty(), &self.codes) {
            let mut v = String::new();
            if let Some(iv) = iv {
                if let Some(q) = iv.iter().find(|q| q.f <= dm && dm < q.t) {
                    v = sel(q.v.get(&self.gc));
                }
            }
            if !codes.contains(&v) {
                return false;
            }
        }
        if let (true, Some(pz)) = (self.pit, pit_z) {
            let p = pz(e, n);
            if p.is_nan() || z < p - 1e-6 {
                return false;
            }
            if let Some(tz) = topo_z {
                let t = tz(e, n);
                if !t.is_nan() && z > t + 1e-6 {
                    return false;
                }
            }
        }
        let mut ps = self.poly_on().peekable();
        if ps.peek().is_some() && !ps.any(|p| in_poly(&p.pts, e, n)) {
            return false;
        }
        true
    }

    /// `f2Save`
    pub fn json(&self) -> J {
        json!({
            "gc": self.gc,
            "codes": self.codes,
            "pit": self.pit,
            "pon": self.pon,
            "poly": self.poly.iter().map(|p| {
                let mut o = json!({"id": p.id, "nm": p.nm, "on": p.on, "col": p.col, "pts": p.pts.iter().map(|q| json!([angka_j(q[0]), angka_j(q[1])])).collect::<Vec<_>>()});
                if let Some(z) = p.z {
                    o["z"] = angka_j(z);
                }
                o
            }).collect::<Vec<_>>(),
        })
    }

    /// `f2Restore`
    pub fn dari(v: &J) -> FilterPos {
        let s = |k: &str| v.get(k).and_then(J::as_str).unwrap_or("").to_string();
        let poly = v
            .get("poly")
            .and_then(J::as_array)
            .map(|a| {
                a.iter()
                    .map(|p| Poligon {
                        id: p.get("id").and_then(J::as_f64).unwrap_or(0.0) as u64,
                        nm: p.get("nm").and_then(J::as_str).unwrap_or("").to_string(),
                        on: p.get("on").and_then(J::as_bool).unwrap_or(true),
                        col: p.get("col").and_then(J::as_str).unwrap_or(PAL_POLI[0]).to_string(),
                        pts: p
                            .get("pts")
                            .and_then(J::as_array)
                            .map(|q| q.iter().filter_map(|x| Some([x.get(0)?.as_f64()?, x.get(1)?.as_f64()?])).collect())
                            .unwrap_or_default(),
                        z: p.get("z").and_then(J::as_f64),
                    })
                    .collect()
            })
            .unwrap_or_default();
        FilterPos {
            gc: s("gc"),
            codes: v.get("codes").and_then(J::as_array).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()),
            pit: v.get("pit").and_then(J::as_bool).unwrap_or(false),
            pon: v.get("pon") != Some(&J::Bool(false)),
            poly,
        }
    }

    /// id berikutnya (`PID`)
    pub fn pid(&self) -> u64 {
        self.poly.iter().map(|p| p.id + 1).max().unwrap_or(1).max(1)
    }

    /// `addPoly`: buang titik penutup kembar; < 3 titik ditolak. `z` = `polyZ`.
    pub fn tambah(&mut self, nm: String, mut pts: Vec<[f64; 2]>, poly_z: &dyn Fn(&[[f64; 2]]) -> f64) -> bool {
        if pts.len() > 2 {
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            if (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6 {
                pts.pop();
            }
        }
        if pts.len() < 3 {
            return false;
        }
        let z = poly_z(&pts);
        let p = Poligon { id: self.pid(), nm, on: true, col: PAL_POLI[self.poly.len() % 4].into(), pts, z: Some(z) };
        self.poly.push(p);
        true
    }
}

/// Penguji posisi untuk satu set data: (lubang, titik relatif origin, kedalaman) → `passPos`.
pub fn penguji<'a>(
    f2: &'a FilterPos,
    geo: &'a std::collections::HashMap<&'a str, &'a Vec<Iv>>,
    pit_z: Option<&'a dyn Fn(f64, f64) -> f64>,
    topo_z: Option<&'a dyn Fn(f64, f64) -> f64>,
    o: [f64; 3],
) -> impl Fn(&crate::model::Lubang, [f64; 3], f64) -> bool + 'a {
    move |h, p, dm| f2.lolos(p[0] + o[0], p[1] + o[1], p[2] + o[2], dm, geo.get(h.id.as_str()).copied(), pit_z, topo_z)
}

fn angka_j(x: f64) -> J {
    if x.fract() == 0.0 && x.abs() < 9e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// `polyZ`: topografi tertinggi di titik-titik poligon + 2 m; tanpa topografi: `cadangan` + 2.
pub fn poly_z(p: &[[f64; 2]], topo: &dyn Fn(f64, f64) -> f64, cadangan: f64) -> f64 {
    let mut z = -1e18f64;
    for q in p {
        let t = topo(q[0], q[1]);
        if !t.is_nan() {
            z = z.max(t);
        }
    }
    if z < -1e17 {
        z = cadangan;
    }
    z + 2.0
}

/// `readDxfPolys`: LWPOLYLINE dan POLYLINE/VERTEX/SEQEND → (nama layer, titik)
pub fn baca_dxf(txt: &str, base: &str) -> Vec<(String, Vec<[f64; 2]>)> {
    let l: Vec<&str> = txt.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s).trim()).collect();
    let pairs: Vec<(&str, &str)> = l.chunks_exact(2).map(|c| (c[0], c[1])).collect();
    let mut out = Vec::new();
    let mut cur: Option<Vec<[f64; 2]>> = None;
    let mut ly = String::new();
    let mut k = 0;
    while k < pairs.len() {
        let (c, v) = pairs[k];
        if c == "0" && v == "LWPOLYLINE" {
            let (mut p, mut x, mut ly2) = (Vec::new(), None::<f64>, String::new());
            let mut j = k + 1;
            while j < pairs.len() && pairs[j].0 != "0" {
                let (cc, vv) = pairs[j];
                match cc {
                    "8" => ly2 = vv.to_string(),
                    "10" => x = Some(js_angka(vv)),
                    "20" => {
                        if let Some(xx) = x.take() {
                            p.push([xx, js_angka(vv)]);
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            out.push((if ly2.is_empty() { base.to_string() } else { ly2 }, p));
            k = j;
            continue;
        } else if c == "0" && v == "POLYLINE" {
            cur = Some(Vec::new());
            ly.clear();
            let mut j = k + 1;
            while j < pairs.len() && pairs[j].0 != "0" {
                if pairs[j].0 == "8" {
                    ly = pairs[j].1.to_string();
                }
                j += 1;
            }
            k = j;
            continue;
        } else if c == "0" && v == "VERTEX" && cur.is_some() {
            let (mut x, mut y) = (None, None);
            let mut j = k + 1;
            while j < pairs.len() && pairs[j].0 != "0" {
                match pairs[j].0 {
                    "10" => x = Some(js_angka(pairs[j].1)),
                    "20" => y = Some(js_angka(pairs[j].1)),
                    _ => {}
                }
                j += 1;
            }
            if let (Some(x), Some(y)) = (x, y) {
                cur.as_mut().unwrap().push([x, y]);
            }
            k = j;
            continue;
        } else if c == "0" && v == "SEQEND" {
            if let Some(p) = cur.take() {
                out.push((if ly.is_empty() { base.to_string() } else { ly.clone() }, p));
            }
        }
        k += 1;
    }
    out
}

/// `readCsvPolys`: kolom Easting / Northing (+ nama poligon opsional), dikelompokkan per nama.
pub fn baca_csv(txt: &str, base: &str) -> Vec<(String, Vec<[f64; 2]>)> {
    let c = csv_read(txt);
    let re_ws = regex::Regex::new(r"[\s.]+").unwrap();
    let hd: Vec<String> = c.hd.iter().map(|h| re_ws.replace_all(h, "_").into_owned()).collect();
    let cari = |re: &str| {
        let r = regex::Regex::new(re).unwrap();
        hd.iter().position(|h| r.is_match(h))
    };
    let (Some(ie), Some(inn)) = (cari(r"^(e|x|east|easting|timur)(_?m)?$"), cari(r"^(n|y|north|northing|utara)(_?m)?$")) else { return vec![] };
    let ip = cari(r"^(poligon|polygon|nama|name|id|area)$");
    let mut m: Vec<(String, Vec<[f64; 2]>)> = Vec::new();
    for r in &c.rows {
        let k = ip.map(|i| r.get(i).cloned().unwrap_or_else(|| "undefined".into())).unwrap_or_else(|| base.to_string());
        let a = |i: usize| js_angka(&r.get(i).map(|s| s.replacen(',', ".", 1)).unwrap_or_else(|| "undefined".into()));
        let (x, y) = (a(ie), a(inn));
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        match m.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1.push([x, y]),
            None => m.push((k, vec![[x, y]])),
        }
    }
    m
}

/// `readStrPolys`: Surpac STR (baris 3 dst.; `0,…` = pemisah string), y = kolom 2, x = kolom 3.
pub fn baca_str(txt: &str, base: &str) -> Vec<(String, Vec<[f64; 2]>)> {
    let mut out: Vec<(String, Vec<[f64; 2]>)> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for ln in txt.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s)).skip(2) {
        let a: Vec<&str> = ln.split(',').map(str::trim).collect();
        if a.len() < 3 {
            continue;
        }
        if a[0] == "0" {
            if !cur.is_empty() {
                out.push((format!("{base} {}", out.len() + 1), std::mem::take(&mut cur)));
            }
            continue;
        }
        let (y, x) = (js_angka(a[1]), js_angka(a[2]));
        if x.is_finite() && y.is_finite() {
            cur.push([x, y]);
        }
    }
    if !cur.is_empty() {
        out.push((base.to_string(), cur));
    }
    out
}

/// `f2pf`: baca berkas sesuai ekstensi
pub fn baca_berkas(nama: &str, txt: &str) -> Vec<(String, Vec<[f64; 2]>)> {
    let base = match nama.rfind('.') {
        Some(i) => &nama[..i],
        None => nama,
    };
    let ext = nama.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "dxf" => baca_dxf(txt, base),
        "str" => baca_str(txt, base),
        _ => baca_csv(txt, base),
    }
}

/// `f2px`: (DXF R12, CSV) poligon ≥ 3 titik; None bila tidak ada.
pub fn ekspor(poly: &[Poligon]) -> Option<(String, String)> {
    let p: Vec<&Poligon> = poly.iter().filter(|p| p.pts.len() >= 3).collect();
    if p.is_empty() {
        return None;
    }
    let f3 = |v: f64| format!("{v:.3}");
    let re = regex::Regex::new(r"[^A-Za-z0-9_-]+").unwrap();
    let mut r: Vec<String> = ["0", "SECTION", "2", "HEADER", "9", "$ACADVER", "1", "AC1009", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"].map(String::from).to_vec();
    for q in &p {
        let ly = re.replace_all(&q.nm, "_").into_owned();
        let z = q.z.unwrap_or(0.0);
        r.extend(["0", "POLYLINE", "8", &ly, "66", "1", "10", "0", "20", "0", "30", &f3(z), "70", "1"].map(String::from));
        for t in &q.pts {
            r.extend(["0", "VERTEX", "8", &ly, "10", &f3(t[0]), "20", &f3(t[1]), "30", &f3(z)].map(String::from));
        }
        r.extend(["0", "SEQEND", "8", &ly].map(String::from));
    }
    r.extend(["0", "ENDSEC", "0", "EOF"].map(String::from));
    let dxf = r.join("\r\n") + "\r\n";
    let mut c = vec!["Poligon,No,Easting,Northing".to_string()];
    for q in &p {
        for (i, t) in q.pts.iter().enumerate() {
            c.push(format!("{},{},{},{}", crate::ekspor::fm_q(&q.nm), i + 1, f3(t[0]), f3(t[1])));
        }
    }
    Some((dxf, c.join("\r\n")))
}
