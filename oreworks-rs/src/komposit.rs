//! Komposit sampel (`KM` HTML 0.36.0): economic composite ore / waste aturan dilusi Basic (seperti Leapfrog).
//! Interval berdampingan di sisi cut-off yang sama digabung; kandidat ore diperpanjang dengan pasangan waste + ore
//! selama waste total ≤ maks, waste berurutan ≤ maks, dan rata-rata tertimbang ≥ cut-off; kandidat disimpan bila
//! panjang ≥ minimum atau (opsi) kadar × panjang > GT minimum.
//! Baris hasil = [dari, sampai, ore 1/0, kadar, panjang berbobot, dilusi m, dilusi GT, % assay hilang].
use serde_json::{json, Map, Value as J};

/// `num`: parseFloat(String(v).replace(',', '.')) → None bila bukan angka hingga
pub fn num(v: Option<&J>) -> Option<f64> {
    let s = match v {
        None | Some(J::Null) => return None,
        Some(J::Number(n)) => return n.as_f64().filter(|x| x.is_finite()),
        Some(J::Bool(b)) => b.to_string(),
        Some(J::String(s)) => s.clone(),
        Some(x) => x.to_string(),
    };
    parse_float(&s.replacen(',', ".", 1)).filter(|x| x.is_finite())
}

/// `parseFloat`: awalan angka terpanjang (spasi depan dibuang)
pub fn parse_float(s: &str) -> Option<f64> {
    let t = s.trim_start();
    if t.starts_with("Infinity") || t.starts_with("+Infinity") {
        return Some(f64::INFINITY);
    }
    if t.starts_with("-Infinity") {
        return Some(f64::NEG_INFINITY);
    }
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let (mut dig, mut akhir) = (false, 0);
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        dig = true;
        akhir = i;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            dig = true;
            akhir = i;
        }
    }
    if !dig {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let k0 = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > k0 {
            akhir = j;
        }
    }
    let s = &t[..akhir];
    let s = if s.ends_with('.') { &s[..s.len() - 1] } else { s };
    s.parse().ok()
}

/// `Number.prototype.toFixed` lalu `+` (angka): seri dibulatkan menjauhi nol seperti JavaScript.
pub fn to_fixed(x: f64, n: usize) -> f64 {
    to_fixed_s(x, n).parse().unwrap_or(x)
}

/// `toFixed` sebagai teks
pub fn to_fixed_s(x: f64, n: usize) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return crate::bor::js_angka(x);
    }
    let neg = x < 0.0;
    let a = x.abs();
    let s = format!("{:.*}", n + 30, a);
    let (ip, fp) = s.split_once('.').unwrap();
    let (keep, rest) = fp.split_at(n);
    let mut digits: Vec<u8> = ip.bytes().chain(keep.bytes()).collect();
    // seri persis (5 lalu nol) dibulatkan naik seperti JS (memilih n yang lebih besar)
    let naik = rest.as_bytes()[0] >= b'5';
    if naik {
        let mut k = digits.len();
        loop {
            if k == 0 {
                digits.insert(0, b'1');
                break;
            }
            k -= 1;
            if digits[k] == b'9' {
                digits[k] = b'0';
            } else {
                digits[k] += 1;
                break;
            }
        }
    }
    let il = digits.len() - n;
    let mut out = String::from_utf8(digits[..il].to_vec()).unwrap();
    if n > 0 {
        out.push('.');
        out.push_str(std::str::from_utf8(&digits[il..]).unwrap());
    }
    if neg {
        out.insert(0, '-');
    }
    out
}

fn bl(v: f64) -> f64 {
    to_fixed(v, 4)
}

/// Parameter (`PAR0`); nilai disimpan seperti HTML (teks isian atau angka).
pub fn par0() -> Map<String, J> {
    match json!({"el":"","kp":"","miss":"fix","fix":0,"cap":"","cut":0.5,"dir":"down","minOre":1,"maxInc":"","maxCons":3,"keepS":false,"minLG":0.5,"dua":false,"tt":false,"dip":70,"dd":270}) {
        J::Object(m) => m,
        _ => unreachable!(),
    }
}

/// `Object.assign(PAR0(), p)`
pub fn par_lengkap(p: &Map<String, J>) -> Map<String, J> {
    let mut m = par0();
    for (k, v) in p {
        m.insert(k.clone(), v.clone());
    }
    m
}

fn pn(p: &Map<String, J>, k: &str) -> Option<f64> {
    num(p.get(k))
}
fn ps<'a>(p: &'a Map<String, J>, k: &str) -> &'a str {
    p.get(k).and_then(J::as_str).unwrap_or("")
}
fn pb(p: &Map<String, J>, k: &str) -> bool {
    match p.get(k) {
        Some(J::Bool(b)) => *b,
        Some(J::String(s)) => !s.is_empty(),
        Some(J::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug)]
struct Seg {
    o: bool,
    f: f64,
    t: f64,
    l: f64,
    m: f64,
    ms: f64,
    ol: f64,
    om: f64,
    wl: f64,
    wm: f64,
}

/// `segmen`: interval (dari, sampai, nilai) terurut → segmen ore / waste berselang
fn segmen(a: &[(f64, f64, Option<f64>)], p: &Map<String, J>, wt: Option<&dyn Fn(f64, f64) -> f64>) -> Vec<Seg> {
    struct B {
        f: f64,
        t: f64,
        v: Option<f64>,
        ms: bool,
    }
    let mut bb: Vec<B> = Vec::new();
    for &(f0, t0, v0) in a {
        let mut x = (f0, t0, v0);
        if let Some(q) = bb.last() {
            if x.0 < q.t - 1e-6 {
                if x.1 <= q.t + 1e-6 {
                    continue;
                }
                x = (q.t, x.1, x.2);
            }
        }
        if let Some(q) = bb.last() {
            if x.0 - q.t > 1e-6 {
                let qt = q.t;
                bb.push(B { f: qt, t: x.0, v: None, ms: false });
            }
        }
        bb.push(B { f: x.0, t: x.1, v: x.2, ms: false });
    }
    for b in bb.iter_mut() {
        b.ms = b.v.is_none();
    }
    let avg = ps(p, "miss") == "avg";
    let fix = pn(p, "fix").filter(|x| *x != 0.0).unwrap_or(0.0);
    let asli: Vec<Option<f64>> = bb.iter().map(|b| b.v).collect();
    for i in 0..bb.len() {
        if !bb[i].ms {
            continue;
        }
        bb[i].v = Some(if avg {
            let a = (0..i).rev().find(|&j| !bb[j].ms).and_then(|j| asli[j]);
            let c = (i + 1..bb.len()).find(|&j| !bb[j].ms).and_then(|j| asli[j]);
            match (a, c) {
                (Some(a), Some(c)) => (a + c) / 2.0,
                (Some(a), None) => a,
                (None, Some(c)) => c,
                _ => 0.0,
            }
        } else {
            fix
        });
    }
    let cap = pn(p, "cap");
    let cut = pn(p, "cut").filter(|x| *x != 0.0).unwrap_or(0.0);
    let mut s: Vec<Seg> = Vec::new();
    for b in &bb {
        let bv = b.v.unwrap();
        let v = match cap {
            Some(c) if c > 0.0 => bv.min(c),
            _ => bv,
        };
        let l = wt.map(|w| w(b.f, b.t)).unwrap_or(b.t - b.f);
        let o = v >= cut;
        let m = v * l;
        let msl = if b.ms { l } else { 0.0 };
        match s.last_mut() {
            Some(q) if q.o == o => {
                q.t = b.t;
                q.l += l;
                q.m += m;
                q.ms += msl;
                if o {
                    q.ol += l;
                    q.om += m;
                } else {
                    q.wl += l;
                    q.wm += m;
                }
            }
            _ => s.push(Seg { o, f: b.f, t: b.t, l, m, ms: msl, ol: if o { l } else { 0.0 }, om: if o { m } else { 0.0 }, wl: if o { 0.0 } else { l }, wm: if o { 0.0 } else { m } }),
        }
    }
    s
}

fn gab(a: Option<Seg>, b: &Seg, o: bool) -> Seg {
    match a {
        None => Seg { o, ..*b },
        Some(mut a) => {
            a.f = a.f.min(b.f);
            a.t = a.t.max(b.t);
            a.l += b.l;
            a.m += b.m;
            a.ms += b.ms;
            a.ol += b.ol;
            a.om += b.om;
            a.wl += b.wl;
            a.wm += b.wm;
            a.o = o;
            a
        }
    }
}

fn lari(s: &[Seg], p: &Map<String, J>) -> Vec<Seg> {
    let cut = pn(p, "cut").filter(|x| *x != 0.0).unwrap_or(0.0);
    let min_o = pn(p, "minOre").filter(|x| *x != 0.0).unwrap_or(0.0);
    let (mi, mc) = (pn(p, "maxInc"), pn(p, "maxCons"));
    let mlg = pn(p, "minLG").filter(|x| *x != 0.0).unwrap_or(0.0);
    let keep_s = pb(p, "keepS");
    let mut out = Vec::new();
    let mut pw: Option<Seg> = None;
    let mut i = 0;
    while i < s.len() {
        if !s[i].o {
            pw = Some(gab(pw, &s[i], false));
            i += 1;
            continue;
        }
        let mut c = gab(None, &s[i], true);
        let (mut j, mut inc) = (i, 0.0);
        while j + 2 < s.len() {
            let (w, o) = (&s[j + 1], &s[j + 2]);
            let ll = c.l + w.l + o.l;
            if mi.is_some_and(|m| inc + w.l > m + 1e-9) {
                break;
            }
            if mc.is_some_and(|m| w.l > m + 1e-9) {
                break;
            }
            if !(ll > 0.0) || (c.m + w.m + o.m) / ll < cut - 1e-12 {
                break;
            }
            c = gab(Some(gab(Some(c), w, true)), o, true);
            inc += w.l;
            j += 2;
        }
        if c.l >= min_o - 1e-9 || (keep_s && c.m > mlg) {
            if let Some(w) = pw.take() {
                out.push(w);
            }
            out.push(c);
        } else {
            pw = Some(gab(pw, &c, false));
        }
        i = j + 1;
    }
    if let Some(w) = pw {
        out.push(w);
    }
    out
}

fn hitung_seg(a: &[(f64, f64, Option<f64>)], p: &Map<String, J>, wt: Option<&dyn Fn(f64, f64) -> f64>) -> Vec<Seg> {
    let s = segmen(a, p, wt);
    if s.is_empty() {
        return vec![];
    }
    let dua = pb(p, "dua");
    let satu = |naik: bool| {
        let f = |x: &[Seg]| {
            if naik {
                let mut r: Vec<Seg> = x.to_vec();
                r.reverse();
                let mut o = lari(&r, p);
                o.reverse();
                o
            } else {
                lari(x, p)
            }
        };
        let mut r = f(&s);
        if dua {
            r = f(&r);
        }
        r
    };
    match ps(p, "dir") {
        "both" => {
            let (a, b) = (satu(false), satu(true));
            let lg = |r: &[Seg]| r.iter().map(|x| if x.o { x.m } else { 0.0 }).sum::<f64>();
            if lg(&b) > lg(&a) + 1e-9 {
                b
            } else {
                a
            }
        }
        "up" => satu(true),
        _ => satu(false),
    }
}

pub type Baris = [f64; 8];

/// `KM.hitung(A, p, wt)`: p dilengkapi `PAR0`
pub fn hitung(a: &[(f64, f64, Option<f64>)], p: &Map<String, J>, wt: Option<&dyn Fn(f64, f64) -> f64>) -> Vec<Baris> {
    let p = par_lengkap(p);
    hitung_seg(a, &p, wt)
        .iter()
        .map(|r| {
            [
                bl(r.f),
                bl(r.t),
                if r.o { 1.0 } else { 0.0 },
                if r.l > 0.0 { bl(r.m / r.l) } else { 0.0 },
                bl(r.l),
                bl(if r.o { r.wl } else { r.ol }),
                bl(if r.o { r.wm } else { r.om }),
                if r.l > 0.0 { to_fixed(100.0 * r.ms / r.l, 1) } else { 0.0 },
            ]
        })
        .collect()
}

/// `bobot`: panjang tebal sebenarnya terhadap bidang (dip, arah dip); `titik` = posisi pada kedalaman d
pub fn bobot<'a>(p: &Map<String, J>, titik: &'a dyn Fn(f64) -> [f64; 3]) -> impl Fn(f64, f64) -> f64 + 'a {
    let dp = pn(p, "dip").filter(|x| *x != 0.0).unwrap_or(0.0).to_radians();
    let dd = pn(p, "dd").filter(|x| *x != 0.0).unwrap_or(0.0).to_radians();
    let n = [dp.sin() * dd.sin(), dp.sin() * dd.cos(), dp.cos()];
    move |f, t| {
        let (a, b) = (titik(f), titik(t));
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if l > 0.0 {
            (t - f) * (d[0] * n[0] + d[1] * n[1] + d[2] * n[2]).abs() / l
        } else {
            0.0
        }
    }
}

/// `titik` HTML (lintasan lubang, kedalaman d; batas atas dengan toleransi 1e-9)
pub fn titik(p: &[[f64; 3]], cum: &[f64], d: f64) -> [f64; 3] {
    let n = cum.len() - 1;
    for i in 0..n {
        if d <= cum[i + 1] + 1e-9 {
            let f = if cum[i + 1] > cum[i] { (d - cum[i]) / (cum[i + 1] - cum[i]) } else { 0.0 };
            return [p[i][0] + (p[i + 1][0] - p[i][0]) * f, p[i][1] + (p[i + 1][1] - p[i][1]) * f, p[i][2] + (p[i + 1][2] - p[i][2]) * f];
        }
    }
    p[n]
}

/// Satu set komposit tersimpan.
#[derive(Clone, Debug, PartialEq)]
pub struct SetKomposit {
    pub id: String,
    pub nm: String,
    pub par: Map<String, J>,
    /// Hole_ID → baris (urutan seperti di berkas)
    pub rows: Vec<(String, Vec<Baris>)>,
}

/// `KM` (st.komposit)
#[derive(Clone, Debug, PartialEq)]
pub struct Komposit {
    pub sets: Vec<SetKomposit>,
    pub act: Option<String>,
    pub show: bool,
    pub lab: bool,
    pub n: u64,
    pub par: Map<String, J>,
}

impl Default for Komposit {
    fn default() -> Self {
        Komposit { sets: vec![], act: None, show: true, lab: true, n: 1, par: par0() }
    }
}

impl Komposit {
    pub fn aktif(&self) -> Option<&SetKomposit> {
        self.act.as_ref().and_then(|a| self.sets.iter().find(|s| &s.id == a))
    }

    /// `prjOpen` bagian komposit
    pub fn dari(k: &J) -> Komposit {
        let sets: Vec<SetKomposit> = k
            .get("sets")
            .and_then(J::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|s| {
                        let id = s.get("id")?.as_str().filter(|x| !x.is_empty())?.to_string();
                        let rows = s.get("rows")?.as_object()?;
                        let par = s.get("par")?.as_object()?.clone();
                        Some(SetKomposit {
                            id,
                            nm: s.get("nm").and_then(J::as_str).unwrap_or("").to_string(),
                            par,
                            rows: rows
                                .iter()
                                .map(|(h, r)| {
                                    let b = r
                                        .as_array()
                                        .map(|a| {
                                            a.iter()
                                                .filter_map(|x| {
                                                    let x = x.as_array()?;
                                                    let mut o = [0.0; 8];
                                                    for (i, v) in x.iter().take(8).enumerate() {
                                                        o[i] = v.as_f64().unwrap_or(0.0);
                                                    }
                                                    Some(o)
                                                })
                                                .collect()
                                        })
                                        .unwrap_or_default();
                                    (h.clone(), b)
                                })
                                .collect(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let act = k.get("act").and_then(J::as_str).filter(|a| sets.iter().any(|s| s.id == *a)).map(String::from);
        let n = k.get("n").and_then(J::as_u64).filter(|x| *x > 0).unwrap_or(sets.len() as u64 + 1);
        Komposit {
            act,
            show: k.get("show") != Some(&J::Bool(false)),
            lab: k.get("lab") != Some(&J::Bool(false)),
            n,
            par: par_lengkap(k.get("par").and_then(J::as_object).unwrap_or(&Map::new())),
            sets,
        }
    }

    pub fn json(&self) -> J {
        let aj = |x: f64| if x.fract() == 0.0 && x.abs() < 9e15 { json!(x as i64) } else { json!(x) };
        json!({
            "sets": self.sets.iter().map(|s| json!({
                "id": s.id, "nm": s.nm, "par": s.par,
                "rows": s.rows.iter().map(|(h, r)| (h.clone(), J::Array(r.iter().map(|b| J::Array(b.iter().map(|x| aj(*x)).collect())).collect()))).collect::<Map<String, J>>(),
            })).collect::<Vec<_>>(),
            "act": self.act,
            "show": self.show,
            "lab": self.lab,
            "n": self.n,
            "par": self.par,
        })
    }

    /// `csv()` set aktif
    pub fn csv(&self) -> Option<String> {
        let s = self.aktif()?;
        let tt = pb(&s.par, "tt");
        let el = ps(&s.par, "el");
        let mut h: Vec<String> = ["HoleID", "From", "To", "Status"].map(String::from).to_vec();
        h.push(format!("{el}_komposit"));
        h.push("Panjang_m".into());
        if tt {
            h.push("Tebal_sebenarnya_m".into());
        }
        h.extend(["GT", "Dilusi_m", "Dilusi_GT", "Assay_hilang_pct"].map(String::from));
        let mut o = vec![h.join(",")];
        let mut ids: Vec<&(String, Vec<Baris>)> = s.rows.iter().collect();
        ids.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
        let f = crate::bor::js_angka;
        for (id, rr) in ids {
            for r in rr {
                let mut c = vec![id.clone(), f(r[0]), f(r[1]), (if r[2] != 0.0 { "ORE" } else { "WASTE" }).into(), f(r[3]), f(bl(r[1] - r[0]))];
                if tt {
                    c.push(f(r[4]));
                }
                c.extend([f(bl(r[3] * r[4])), f(r[5]), f(r[6]), f(r[7])]);
                o.push(c.join(","));
            }
        }
        Some(o.join("\r\n") + "\r\n")
    }

    /// `csvXyz()` set aktif: komposit dengan koordinat titik tengah (E, N, RL) di lintasan lubang, untuk estimasi di
    /// software lain (mis. Nugget Wolf). Lubang yang tidak lagi aktif dilewati.
    pub fn csv_xyz(&self, p: &crate::model::Project, on: &dyn Fn(usize) -> bool) -> Option<String> {
        let s = self.aktif()?;
        let el = ps(&s.par, "el");
        let lb: std::collections::HashMap<&str, &crate::model::Lubang> = crate::ekspor::lubang_aktif(p, on).into_iter().map(|x| (x.0.id.as_str(), x.0)).collect();
        let mut o = vec![format!("HoleID,From,To,X,Y,Z,Status,{el}_komposit,Panjang_m")];
        let mut ids: Vec<&(String, Vec<Baris>)> = s.rows.iter().collect();
        ids.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
        let f = crate::bor::js_angka;
        for (id, rr) in ids {
            let Some(h) = lb.get(id.as_str()) else { continue };
            let cum = crate::ekspor::cum_p(&h.p);
            for r in rr {
                let t = titik(&h.p, &cum, (r[0] + r[1]) / 2.0);
                let xyz = [0, 1, 2].map(|j| f(to_fixed(t[j] + p.origin[j], 3)));
                o.push([id.clone(), f(r[0]), f(r[1]), xyz[0].clone(), xyz[1].clone(), xyz[2].clone(), (if r[2] != 0.0 { "ORE" } else { "WASTE" }).into(), f(r[3]), f(bl(r[1] - r[0]))].join(","));
            }
        }
        Some(o.join("\r\n") + "\r\n")
    }
}

/// `kolom()`: kolom assay dataset menyala (tanpa Hole / BHID / From / To / Dari / Ke)
pub fn kolom(p: &crate::model::Project, on: &dyn Fn(usize) -> bool) -> Vec<String> {
    let re = regex::Regex::new(r"(?i)^(hole|bhid|from|to|dari|ke)").unwrap();
    let mut a: Vec<String> = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if on(i) {
            for c in &d.acols {
                if !a.contains(c) && !re.is_match(c) {
                    a.push(c.clone());
                }
            }
        }
    }
    a
}

/// `lubangAssay`: Hole_ID lubang aktif ber-assay (≥ 2 titik), opsional anggota kampanye, urut seperti `sort()`.
pub fn lubang_assay<'a>(p: &'a crate::model::Project, on: &dyn Fn(usize) -> bool, par: &Map<String, J>) -> Vec<&'a crate::model::Lubang> {
    let aa: std::collections::HashSet<&str> = crate::ekspor::interval_aktif(p, on, |d| &d.ael).into_iter().map(|x| x.0).collect();
    let kp = &p.lap.kampanye;
    let c = Some(ps(par, "kp")).filter(|k| !k.is_empty()).and_then(|k| kp.get(k));
    let mut o: Vec<&crate::model::Lubang> = crate::ekspor::lubang_aktif(p, on)
        .into_iter()
        .map(|x| x.0)
        .filter(|h| h.p.len() >= 2 && aa.contains(h.id.as_str()) && c.is_none_or(|c| kp.anggota(c, h, 0)))
        .collect();
    o.sort_by(|a, b| a.id.encode_utf16().cmp(b.id.encode_utf16()));
    o
}

/// `selang`: interval assay unsur el (dari, sampai, nilai), panjang > 0, urut dari
pub fn selang(iv: &[crate::model::Iv], el: &str) -> Vec<(f64, f64, Option<f64>)> {
    let mut a: Vec<(f64, f64, Option<f64>)> = iv.iter().map(|q| (q.f, q.t, num(q.v.get(el)))).filter(|a| a.1 > a.0).collect();
    a.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    a
}

/// Komposit satu lubang (pratinjau / `semua`)
pub fn hitung_lubang(h: &crate::model::Lubang, iv: &[crate::model::Iv], par: &Map<String, J>) -> Vec<Baris> {
    let a = selang(iv, ps(par, "el"));
    if a.is_empty() {
        return vec![];
    }
    if pb(par, "tt") {
        let cum = crate::ekspor::cum_p(&h.p);
        let t = |d: f64| titik(&h.p, &cum, d);
        let w = bobot(par, &t);
        hitung(&a, par, Some(&w))
    } else {
        hitung(&a, par, None)
    }
}

/// `semua(p)`: komposit semua lubang ber-assay
pub fn semua(p: &crate::model::Project, on: &dyn Fn(usize) -> bool, par: &Map<String, J>) -> Vec<(String, Vec<Baris>)> {
    let aa: std::collections::HashMap<&str, &Vec<crate::model::Iv>> = crate::ekspor::interval_aktif(p, on, |d| &d.ael).into_iter().collect();
    let mut o = Vec::new();
    for h in lubang_assay(p, on, par) {
        let Some(iv) = aa.get(h.id.as_str()) else { continue };
        if selang(iv, ps(par, "el")).is_empty() {
            continue;
        }
        o.push((h.id.clone(), hitung_lubang(h, iv, par)));
    }
    o
}

/// `kmsave`: hitung & simpan sebagai set bernama (nama sama → ditimpa). Mengembalikan pesan.
pub fn simpan_set(k: &mut Komposit, p: &crate::model::Project, on: &dyn Fn(usize) -> bool, nm: &str) -> Result<String, String> {
    let par = k.par.clone();
    let el = ps(&par, "el").to_string();
    if el.is_empty() {
        return Err("Belum ada kolom assay.".into());
    }
    let nm = match nm.trim() {
        "" => format!("COG {} {el}", crate::ekspor::js_str(par.get("cut").unwrap_or(&J::Null)).replacen('.', ",", 1)),
        x => x.to_string(),
    };
    let rows = semua(p, on, &par);
    if rows.is_empty() {
        return Err("Tidak ada lubang ber-assay untuk dikomposit.".into());
    }
    let nh = rows.len();
    let i = match k.sets.iter().position(|s| s.nm.to_lowercase() == nm.to_lowercase()) {
        Some(i) => i,
        None => {
            k.sets.push(SetKomposit { id: format!("km{}", k.n), nm: nm.clone(), par: Map::new(), rows: vec![] });
            k.n += 1;
            k.sets.len() - 1
        }
    };
    k.sets[i].par = par;
    k.sets[i].rows = rows;
    k.act = Some(k.sets[i].id.clone());
    let (mut no, mut lo) = (0, 0.0);
    for (_, r) in &k.sets[i].rows {
        for b in r {
            if b[2] != 0.0 {
                no += 1;
                lo += b[1] - b[0];
            }
        }
    }
    Ok(format!("Set \"{nm}\": {nh} lubang, {no} interval ore ({} m).", angka_id(lo, 1)))
}

/// `toLocaleString('id-ID', {min/max fraction d})`
pub fn angka_id(v: f64, d: usize) -> String {
    let s = to_fixed_s(v, d);
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r.to_string()),
        None => (false, s),
    };
    let (ip, fp) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s, None),
    };
    let mut g = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            g.push('.');
        }
        g.push(c);
    }
    format!("{}{g}{}", if neg { "-" } else { "" }, fp.map(|f| format!(",{f}")).unwrap_or_default())
}
