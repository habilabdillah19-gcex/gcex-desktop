//! Pemetaan kolom impor & validasi tabel bor (port `vgNum` / `vgGuess` / `vgErr` / `vgMapped` / `vgGcat` / `vgCheck`
//! Ore Works HTML 0.10.0+).

use crate::bor::{js_angka, Csv, RX};
use crate::komposit::to_fixed_s;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub const KS: [&str; 4] = ["collar", "survey", "assay", "geo"];

/// Kategori kolom per jenis tabel: (kode, nama)
pub fn peran(k: &str) -> &'static [(&'static str, &'static str)] {
    match k {
        "collar" => &[
            ("id", "Hole_ID"),
            ("x", "Easting / X"),
            ("y", "Northing / Y"),
            ("z", "RL / Z"),
            ("dep", "Kedalaman total"),
            ("dip", "Dip"),
            ("az", "Azimuth"),
            ("pu", "Jenis / tujuan lubang"),
            ("oth", "Lainnya (atribut collar / Campaign)"),
            ("ign", "Abaikan"),
        ],
        "survey" => &[("id", "Hole_ID"), ("sd", "Kedalaman survey"), ("dip", "Dip"), ("az", "Azimuth"), ("oth", "Lainnya (tidak dipakai)"), ("ign", "Abaikan")],
        "assay" => &[
            ("id", "Hole_ID"),
            ("fr", "From"),
            ("to", "To"),
            ("au", "Au (unsur utama)"),
            ("el", "Unsur / angka"),
            ("sid", "Sample_ID"),
            ("oth", "Teks lain (tidak dipakai)"),
            ("ign", "Abaikan"),
        ],
        _ => &[
            ("id", "Hole_ID"),
            ("fr", "From"),
            ("to", "To"),
            ("lith", "Litologi"),
            ("alt", "Alterasi"),
            ("ox", "Oksidasi / pelapukan"),
            ("min", "Mineralisasi"),
            ("vein", "Vein / domain"),
            ("str", "Struktur"),
            ("desc", "Deskripsi"),
            ("code", "Kode lain"),
            ("ign", "Abaikan"),
        ],
    }
}

/// nama kategori (`RN`: jenis tabel terakhir yang memuatnya menang, seperti objek HTML)
pub fn nama_peran(r: &str) -> &'static str {
    for k in KS.iter().rev() {
        if let Some(x) = peran(k).iter().find(|x| x.0 == r) {
            return x.1;
        }
    }
    ""
}

pub fn wajib(k: &str) -> &'static [&'static str] {
    match k {
        "collar" => &["id", "x", "y", "z"],
        "survey" => &["id", "dip", "az"],
        "assay" => &["id", "fr", "to", "au"],
        _ => &["id", "fr", "to"],
    }
}

/// kategori yang hanya boleh dipakai satu kolom (`UNIQ`, urutan Set HTML)
pub const UNIK: [&str; 13] = ["id", "x", "y", "z", "dep", "dip", "az", "pu", "sd", "fr", "to", "au", "sid"];

/// nama kolom kanonik (`CAN`)
fn kanonik(r: &str) -> Option<&'static str> {
    Some(match r {
        "id" => "Hole_ID",
        "x" => "X",
        "y" => "Y",
        "z" => "Z",
        "dep" => "Total_Depth",
        "dip" => "Dip",
        "az" => "Azimuth",
        "pu" => "Hole_Purpose",
        "sd" => "Depth",
        "fr" => "From",
        "to" => "To",
        "sid" => "Sample_ID",
        _ => return None,
    })
}

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}

struct Rv {
    notv: Regex,
    spasi: Regex,
    angka: Regex,
    pu: Regex,
    cx: Regex,
    cy: Regex,
    cz: Regex,
    cdep: Regex,
    cdip: Regex,
    caz: Regex,
    ssd: Regex,
    sdip: Regex,
    saz: Regex,
    fr: Regex,
    to: Regex,
    au: Regex,
    sid: Regex,
    lt_gt: Regex,
    lt_gt_angka: Regex,
    geo: Vec<(&'static str, Regex)>,
}

static R: LazyLock<Rv> = LazyLock::new(|| Rv {
    notv: re(r"(?i)^\s*(-|–|na|n/a|nd|ns|is|lnr|nr|x|null)?\s*$"),
    spasi: re(r"[\s.]+"),
    angka: re(r"^[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$"),
    pu: re(r"purpose|tujuan|^jenis|^(hole_?)?(type|tipe)$"),
    cx: re(r"(^|_)(timur|easting|east|x|e)(_?m)?$"),
    cy: re(r"(^|_)(utara|northing|north|y|n)(_?m)?$"),
    cz: re(r"(^|_)(elev(asi)?|rl|z|tinggi)(_?m)?$"),
    cdep: re(r"^(kedalaman|panjang|kedalaman_?akhir|eoh)(_?m)?$"),
    cdip: re(r"^(kemiringan|inklinasi)$"),
    caz: re(r"^(arah|azimut)$"),
    ssd: re(r"^(jarak|kedalaman|depth_?m|at_?m)$"),
    sdip: re(r"^(kemiringan|inklinasi|dip_?deg)$"),
    saz: re(r"^(arah|azimut|azi_?deg)$"),
    fr: re(r"^(dari|mulai)(_?m)?$"),
    to: re(r"^(sampai|hingga|ke)(_?m)?$"),
    au: re(r"au|gold|emas"),
    sid: re(r"^(sample_?id|sample|sampel|sid|no_?sampel|kode_?sampel|sample_?no)$"),
    lt_gt: re(r"^[<>]\s*"),
    lt_gt_angka: re(r"^[<>]\s*[\d.,]+$"),
    geo: vec![
        ("lith", re(r"^(lith|litho|litologi|lithology|rock|batuan)")),
        ("alt", re(r"^alt|alter|ubahan")),
        ("ox", re(r"oks|^ox|weather|lapuk")),
        ("min", re(r"miner|sulf|sulph")),
        ("vein", re(r"vein|urat|^qv|domain|orebody|ore_?zone")),
        ("str", re(r"struct|struk|fault|sesar|joint|kekar")),
        ("desc", re(r"desc|desk|^ket|remark|catatan|comment|note")),
    ],
});

/// `hn`: nama kolom dinormalkan (huruf kecil, spasi / titik → `_`)
pub fn hn(h: &str) -> String {
    R.spasi.replace_all(&h.trim().to_lowercase(), "_").into_owned()
}

/// `vgNum`: angka ketat (desimal koma diterima bila pemisah kolom bukan koma); selain itu NaN
pub fn vg_num(s: Option<&str>, sep: char) -> f64 {
    let Some(s) = s else { return f64::NAN };
    let mut s = s.trim().to_string();
    if s.is_empty() {
        return f64::NAN;
    }
    if sep != ',' {
        s = s.replacen(',', ".", 1);
    }
    if R.angka.is_match(&s) {
        s.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

fn sel(r: &[String], i: usize) -> Option<&str> {
    r.get(i).map(String::as_str)
}

/// `vgGuess(k, tb, noTpl)`: kategori tiap kolom. `tpl` = templat (nama kolom ternormal → kategori), kosong = tanpa templat.
pub fn vg_guess(k: &str, tb: &Csv, tpl: &HashMap<String, String>) -> Vec<String> {
    let hd: Vec<String> = tb.hd0.iter().map(|h| hn(h)).collect();
    let ok: HashSet<&str> = peran(k).iter().map(|r| r.0).collect();
    let mut m: Vec<String> = vec![String::new(); hd.len()];
    for (i, h) in hd.iter().enumerate() {
        if h.is_empty() {
            m[i] = "ign".into();
            continue;
        }
        if let Some(r) = tpl.get(h) {
            if ok.contains(r.as_str()) && !(UNIK.contains(&r.as_str()) && m.contains(r)) {
                m[i] = r.clone();
            }
        }
    }
    let set = |m: &mut Vec<String>, re: &Regex, role: &str, pre: Option<&dyn Fn(usize) -> bool>| {
        if UNIK.contains(&role) && m.iter().any(|x| x == role) {
            return;
        }
        if let Some(i) = hd.iter().enumerate().position(|(i, h)| m[i].is_empty() && re.is_match(h) && pre.is_none_or(|p| p(i))) {
            m[i] = role.into();
        }
    };
    let rx = &*RX;
    set(&mut m, &rx.id, "id", None);
    match k {
        "collar" => {
            set(&mut m, &rx.x, "x", None);
            set(&mut m, &rx.y, "y", None);
            set(&mut m, &rx.z, "z", None);
            set(&mut m, &rx.dep, "dep", None);
            set(&mut m, &rx.dip, "dip", None);
            set(&mut m, &rx.az, "az", None);
            set(&mut m, &R.pu, "pu", None);
            set(&mut m, &R.cx, "x", None);
            set(&mut m, &R.cy, "y", None);
            set(&mut m, &R.cz, "z", None);
            set(&mut m, &R.cdep, "dep", None);
            set(&mut m, &R.cdip, "dip", None);
            set(&mut m, &R.caz, "az", None);
        }
        "survey" => {
            set(&mut m, &rx.sd, "sd", None);
            set(&mut m, &rx.dip, "dip", None);
            set(&mut m, &rx.az, "az", None);
            set(&mut m, &R.ssd, "sd", None);
            set(&mut m, &R.sdip, "dip", None);
            set(&mut m, &R.saz, "az", None);
        }
        _ => {
            set(&mut m, &rx.fr, "fr", None);
            set(&mut m, &rx.to, "to", None);
            set(&mut m, &R.fr, "fr", None);
            set(&mut m, &R.to, "to", None);
        }
    }
    let smp = &tb.rows[..tb.rows.len().min(200)];
    let nv = |i: usize| -> Vec<f64> { smp.iter().map(|r| vg_num(sel(r, i), tb.sep)).collect() };
    let ada = |m: &Vec<String>, r: &str| m.iter().any(|x| x == r);
    if (k == "assay" || k == "geo") && !ada(&m, "fr") && !ada(&m, "to") {
        let mut i = 0;
        while i + 1 < hd.len() {
            if !m[i].is_empty() || !m[i + 1].is_empty() {
                i += 1;
                continue;
            }
            let (a, b) = (nv(i), nv(i + 1));
            let (mut okn, mut n, mut mn) = (0usize, 0usize, f64::INFINITY);
            let mut l: Vec<f64> = Vec::new();
            for j in 0..a.len() {
                if !a[j].is_finite() || !b[j].is_finite() {
                    continue;
                }
                n += 1;
                mn = mn.min(a[j]);
                if b[j] > a[j] && a[j] >= 0.0 {
                    okn += 1;
                    l.push(b[j] - a[j]);
                }
            }
            l.sort_by(|p, q| p.partial_cmp(q).unwrap());
            let med = l.get(l.len() >> 1).copied();
            if n >= 3 && okn as f64 / n as f64 >= 0.95 && med.is_some_and(|x| x <= 50.0) && mn < 100.0 {
                m[i] = "fr".into();
                m[i + 1] = "to".into();
                break;
            }
            i += 1;
        }
    }
    if !ada(&m, "id") {
        let i = hd.iter().enumerate().position(|(i, _)| {
            m[i].is_empty() && !smp.is_empty() && smp.iter().filter(|r| sel(r, i).is_some_and(|v| !v.trim().is_empty() && !vg_num(Some(v), tb.sep).is_finite())).count() as f64 >= smp.len() as f64 * 0.9
        });
        if let Some(i) = i.filter(|&i| i <= 1) {
            m[i] = "id".into();
        }
    }
    if k == "assay" {
        set(&mut m, &rx.au, "au", None);
        set(&mut m, &R.au, "au", Some(&|i: usize| i > 2));
        // tanpa kolom emas: kolom pertama yang judulnya nama unsur (Ni, Cu_pct, ...) menjadi kadar utama
        if !ada(&m, "au") {
            if let Some(i) = tb.hd0.iter().enumerate().position(|(i, h)| m[i].is_empty() && crate::unsur::utama_dari_judul(h).is_some()) {
                m[i] = "au".into();
            }
        }
        set(&mut m, &R.sid, "sid", None);
        let numr = |i: usize| -> bool {
            let (mut n, mut c) = (0usize, 0usize);
            for r in &tb.rows {
                let Some(v) = sel(r, i) else { continue };
                if R.notv.is_match(v) {
                    continue;
                }
                c += 1;
                let s = R.lt_gt.replace(v.trim(), "").into_owned();
                if vg_num(Some(&s), tb.sep).is_finite() {
                    n += 1;
                }
                if c >= 300 {
                    break;
                }
            }
            c > 0 && n as f64 / c as f64 >= 0.6
        };
        for i in 0..hd.len() {
            if m[i].is_empty() {
                m[i] = if numr(i) { "el" } else { "oth" }.into();
            }
        }
    }
    if k == "geo" {
        for i in 0..hd.len() {
            if !m[i].is_empty() {
                continue;
            }
            m[i] = R.geo.iter().find(|x| x.1.is_match(&hd[i])).map(|x| x.0).unwrap_or("code").into();
        }
    }
    for x in m.iter_mut() {
        if x.is_empty() {
            *x = "oth".into();
        }
    }
    m
}

/// `vgErr`: pesan kolom wajib belum dipetakan / kategori unik dipakai lebih dari satu kolom
pub fn vg_err(k: &str, map: &[String]) -> String {
    let miss: Vec<&str> = wajib(k).iter().filter(|r| !map.iter().any(|x| x == *r)).map(|r| nama_peran(r)).collect();
    let dup: Vec<&str> = UNIK.iter().filter(|r| map.iter().filter(|x| x == *r).count() > 1).map(|r| nama_peran(r)).collect();
    let mut s = String::new();
    if !miss.is_empty() {
        s += &format!("Kolom belum dipetakan: {}", miss.join(", "));
    }
    if !dup.is_empty() {
        if !miss.is_empty() {
            s += "; ";
        }
        s += &format!("dipetakan ke >1 kolom: {}", dup.join(", "));
    }
    s
}

/// `vgMapped`: header diganti nama kanonik; kolom diabaikan dikosongkan; nama yang bisa tertukar dengan kolom inti diberi `_`
pub fn vg_mapped(k: &str, tb: &Csv, map: &[String]) -> Csv {
    let rx = &*RX;
    let san: [&Regex; 10] = [&rx.id, &rx.fr, &rx.to, &rx.x, &rx.y, &rx.z, &rx.dep, &rx.sd, &rx.dip, &rx.az];
    let hd0: Vec<String> = tb
        .hd0
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let r = map.get(i).map(String::as_str).unwrap_or("");
            if let Some(c) = kanonik(r) {
                return c.to_string();
            }
            if r == "ign" || (r == "oth" && k != "geo" && k != "collar") {
                return String::new();
            }
            if r == "au" {
                return h.clone();
            }
            let l = hn(h);
            let l2 = h.trim().to_lowercase();
            if san.iter().any(|re| re.is_match(&l) || re.is_match(&l2)) {
                format!("{h}_")
            } else {
                h.clone()
            }
        })
        .collect();
    let hd = hd0.iter().map(|h| h.to_lowercase()).collect();
    Csv { sep: tb.sep, hd0, hd, rows: tb.rows.clone() }
}

/// `vgGcat`: kolom geologi (nama terpetakan) → kategori
pub fn vg_gcat(tb: &Csv, map: &[String]) -> Vec<(String, String)> {
    let mh = vg_mapped("geo", tb, map).hd0;
    let mut o: Vec<(String, String)> = Vec::new();
    for (i, r) in map.iter().enumerate() {
        let Some(h) = mh.get(i).filter(|h| !h.is_empty()) else { continue };
        if ["id", "fr", "to", "ign"].contains(&r.as_str()) {
            continue;
        }
        match o.iter_mut().find(|x| &x.0 == h) {
            Some(x) => x.1 = r.clone(),
            None => o.push((h.clone(), r.clone())),
        }
    }
    o
}

/// Satu masalah sel
#[derive(Debug, Clone, PartialEq)]
pub struct Isu {
    pub r: usize,
    pub c: usize,
    /// 'E' galat / 'W' peringatan
    pub lv: char,
    pub rule: &'static str,
    pub msg: String,
}

#[derive(Debug, Default, Clone)]
pub struct HasilCek {
    pub iss: Vec<Isu>,
    /// (baris, kolom) → (tingkat, pesan)
    pub cell: HashMap<(usize, usize), (char, Vec<String>)>,
    /// baris → tingkat terburuk
    pub rows: HashMap<usize, char>,
    /// aturan (urutan pertama muncul) → (tingkat, jumlah)
    pub rule: Vec<(&'static str, char, usize)>,
}

impl HasilCek {
    fn add(&mut self, r: usize, c: usize, lv: char, rule: &'static str, msg: String) {
        self.iss.push(Isu { r, c, lv, rule, msg: msg.clone() });
        let p = self.cell.entry((r, c)).or_insert((lv, Vec::new()));
        if lv == 'E' {
            p.0 = 'E';
        }
        p.1.push(msg);
        if lv == 'E' || !self.rows.contains_key(&r) {
            let cur = self.rows.get(&r).copied();
            self.rows.insert(r, if lv == 'E' { 'E' } else { cur.unwrap_or('W') });
        }
        match self.rule.iter_mut().find(|x| x.0 == rule) {
            Some(q) => {
                q.2 += 1;
                if lv == 'E' {
                    q.1 = 'E';
                }
            }
            None => self.rule.push((rule, lv, 1)),
        }
    }
    pub fn jumlah(&self) -> (usize, usize) {
        let e = self.iss.iter().filter(|q| q.lv == 'E').count();
        (e, self.iss.len() - e)
    }
}

/// Tabel yang divalidasi: isi + kategori kolom
pub struct TabelPeta<'a> {
    pub tb: &'a Csv,
    pub map: &'a [String],
}

fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn sel_str(r: &[String], i: usize) -> String {
    r.get(i).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// `vgCheck(T)`. `prev` = Hole_ID lubang yang sudah ada di project (`activeHoles`).
pub fn vg_check(t: &HashMap<&str, TabelPeta>, prev: &HashSet<String>) -> HashMap<&'static str, HasilCek> {
    let mut res: HashMap<&'static str, HasilCek> = HashMap::new();
    for k in KS {
        if t.contains_key(k) {
            res.insert(k, HasilCek::default());
        }
    }
    let ix = |tp: &TabelPeta, r: &str| tp.map.iter().position(|x| x == r);
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut idl: HashMap<String, String> = HashMap::new();
    let mut dep: HashMap<String, f64> = HashMap::new();
    let mut have_c = false;
    if let Some(c) = t.get("collar") {
        have_c = true;
        let o = res.get_mut("collar").unwrap();
        let (tb, sp) = (c.tb, c.tb.sep);
        let iid = ix(c, "id");
        let ii = [ix(c, "x"), ix(c, "y"), ix(c, "z")];
        let (idp, idi, iaz) = (ix(c, "dep"), ix(c, "dip"), ix(c, "az"));
        let mut vv: [Vec<(f64, usize)>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for (i, r) in tb.rows.iter().enumerate() {
            let id = iid.map(|c| sel_str(r, c)).unwrap_or_default();
            if let Some(ic) = iid {
                if id.is_empty() {
                    o.add(i, ic, 'E', "Hole_ID kosong", "Hole_ID kosong".into());
                } else if let Some(&j) = ids.get(&id) {
                    o.add(i, ic, 'E', "Hole_ID ganda", format!("Hole_ID ganda (juga di baris {})", j + 2));
                } else {
                    ids.insert(id.clone(), i);
                    idl.insert(id.to_lowercase(), id.clone());
                }
            }
            for (a, nm) in ["X", "Y", "RL"].iter().enumerate() {
                let Some(c) = ii[a] else { continue };
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Koordinat bukan angka", format!("{nm} kosong / bukan angka"));
                } else {
                    vv[a].push((v, i));
                }
            }
            if let Some(c) = idp {
                let s = sel(r, c);
                if s.is_none_or(|s| s.trim().is_empty()) {
                    o.add(i, c, 'W', "Kedalaman kosong", "Kedalaman total kosong".into());
                } else {
                    let v = vg_num(s, sp);
                    if !v.is_finite() {
                        o.add(i, c, 'E', "Bukan angka", "Kedalaman bukan angka".into());
                    } else if v <= 0.0 {
                        o.add(i, c, 'E', "Kedalaman ≤ 0", "Kedalaman ≤ 0".into());
                    } else if !id.is_empty() {
                        dep.insert(id.clone(), v);
                    }
                }
            }
            if let Some(c) = idi.filter(|&c| !sel_str(r, c).is_empty()) {
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Bukan angka", "Dip bukan angka".into());
                } else if v.abs() > 90.0 {
                    o.add(i, c, 'E', "Dip di luar −90…90", "Dip di luar −90…90".into());
                }
            }
            if let Some(c) = iaz.filter(|&c| !sel_str(r, c).is_empty()) {
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Bukan angka", "Azimuth bukan angka".into());
                } else if !(0.0..=360.0).contains(&v) {
                    o.add(i, c, 'E', "Azimuth di luar 0…360", "Azimuth di luar 0…360".into());
                }
            }
        }
        for (a, nm) in ["X", "Y", "RL"].iter().enumerate() {
            let va = &vv[a];
            if va.len() < 8 {
                continue;
            }
            let mut s: Vec<f64> = va.iter().map(|q| q.0).collect();
            s.sort_by(|p, q| p.partial_cmp(q).unwrap());
            let med = s[s.len() >> 1];
            let mut dv: Vec<f64> = s.iter().map(|v| (v - med).abs()).collect();
            dv.sort_by(|p, q| p.partial_cmp(q).unwrap());
            let mad = dv[dv.len() >> 1] * 1.4826;
            let th = 8.0 * mad + if a == 2 { 40.0 } else { 150.0 };
            for &(v, i) in va {
                if (v - med).abs() > th {
                    o.add(i, ii[a].unwrap(), 'W', "Koordinat jauh dari lubang lain", format!("{nm} {} jauh dari lubang lain (median {}): salah ketik?", js_angka(v), js_angka(js_round(med))));
                }
            }
        }
    }
    let ada_collar = t.contains_key("collar");
    let chk_id = |o: &mut HasilCek, i: usize, c: usize, id: &str| {
        if id.is_empty() {
            o.add(i, c, 'E', "Hole_ID kosong", "Hole_ID kosong".into());
            return;
        }
        if have_c && !ids.is_empty() {
            if ids.contains_key(id) {
                return;
            }
            if let Some(x) = idl.get(&id.to_lowercase()) {
                o.add(i, c, 'E', "Beda huruf besar/kecil dengan Collar", format!("Beda huruf besar/kecil dengan Collar \"{x}\""));
            } else if !prev.contains(id) {
                o.add(i, c, 'W', "Hole_ID tidak ada di Collar", "Hole_ID tidak ada di Collar".into());
            }
            return;
        }
        if !prev.contains(id) && !ada_collar {
            o.add(i, c, 'W', "Hole_ID belum ada di data", "Hole_ID belum ada di Collar maupun data yang sudah dimuat".into());
        }
    };
    if let Some(s) = t.get("survey") {
        let o = res.get_mut("survey").unwrap();
        let (tb, sp) = (s.tb, s.tb.sep);
        let (iid, isd, idi, iaz) = (ix(s, "id"), ix(s, "sd"), ix(s, "dip"), ix(s, "az"));
        let mut seen: HashMap<String, usize> = HashMap::new();
        for (i, r) in tb.rows.iter().enumerate() {
            let id = iid.map(|c| sel_str(r, c)).unwrap_or_default();
            if let Some(c) = iid {
                chk_id(o, i, c, &id);
            }
            if let Some(c) = isd {
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Bukan angka", "Kedalaman survey kosong / bukan angka".into());
                } else if v < 0.0 {
                    o.add(i, c, 'E', "Kedalaman negatif", "Kedalaman negatif".into());
                } else {
                    let key = format!("{id}|{}", js_angka(v));
                    if let Some(&j) = seen.get(&key) {
                        o.add(i, c, 'E', "Kedalaman survey ganda", format!("Kedalaman survey ganda (baris {})", j + 2));
                    } else {
                        seen.insert(key, i);
                    }
                    if let Some(&d) = dep.get(&id) {
                        if v > d + 0.5 {
                            o.add(i, c, 'W', "Melebihi kedalaman Collar", format!("Melebihi kedalaman Collar ({} m)", js_angka(d)));
                        }
                    }
                }
            }
            if let Some(c) = idi {
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Bukan angka", "Dip kosong / bukan angka".into());
                } else if v.abs() > 90.0 {
                    o.add(i, c, 'E', "Dip di luar −90…90", "Dip di luar −90…90".into());
                }
            }
            if let Some(c) = iaz {
                let v = vg_num(sel(r, c), sp);
                if !v.is_finite() {
                    o.add(i, c, 'E', "Bukan angka", "Azimuth kosong / bukan angka".into());
                } else if !(0.0..=360.0).contains(&v) {
                    o.add(i, c, 'E', "Azimuth di luar 0…360", "Azimuth di luar 0…360".into());
                }
            }
        }
    }
    for k in ["assay", "geo"] {
        let Some(tp) = t.get(k) else { continue };
        let o = res.get_mut(k).unwrap();
        let (tb, sp) = (tp.tb, tp.tb.sep);
        let (iid, ifr, ito) = (ix(tp, "id"), ix(tp, "fr"), ix(tp, "to"));
        let mut h: Vec<(String, Vec<(f64, f64, usize)>)> = Vec::new();
        let mut hi: HashMap<String, usize> = HashMap::new();
        for (i, r) in tb.rows.iter().enumerate() {
            let id = iid.map(|c| sel_str(r, c)).unwrap_or_default();
            if let Some(c) = iid {
                chk_id(o, i, c, &id);
            }
            let (Some(cf), Some(ct)) = (ifr, ito) else { continue };
            let (a, b) = (vg_num(sel(r, cf), sp), vg_num(sel(r, ct), sp));
            let mut ok = true;
            if !a.is_finite() {
                o.add(i, cf, 'E', "Bukan angka", "From kosong / bukan angka".into());
                ok = false;
            } else if a < 0.0 {
                o.add(i, cf, 'E', "From negatif", "From negatif".into());
                ok = false;
            }
            if !b.is_finite() {
                o.add(i, ct, 'E', "Bukan angka", "To kosong / bukan angka".into());
                ok = false;
            }
            if ok && b <= a {
                o.add(i, ct, 'E', "To ≤ From", format!("To ({}) ≤ From ({})", js_angka(b), js_angka(a)));
                ok = false;
            }
            if ok && !id.is_empty() {
                let j = *hi.entry(id.clone()).or_insert_with(|| {
                    h.push((id.clone(), Vec::new()));
                    h.len() - 1
                });
                h[j].1.push((a, b, i));
                if let Some(&d) = dep.get(&id) {
                    if b > d + 0.05 {
                        o.add(i, ct, 'W', "Melebihi kedalaman Collar", format!("To melebihi kedalaman Collar ({} m)", js_angka(d)));
                    }
                }
            }
        }
        let cf = ifr.unwrap_or(0);
        for (_, l) in h.iter_mut() {
            l.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap().then(p.1.partial_cmp(&q.1).unwrap()));
            for j in 1..l.len() {
                let (p, q) = (l[j - 1], l[j]);
                if (q.0 - p.0).abs() < 1e-6 && (q.1 - p.1).abs() < 1e-6 {
                    o.add(q.2, cf, 'E', "Interval ganda", format!("Interval ganda dengan baris {}", p.2 + 2));
                } else if q.0 < p.1 - 1e-6 {
                    o.add(q.2, cf, 'E', "Interval tumpang tindih", format!("Tumpang tindih dengan baris {} ({}–{})", p.2 + 2, js_angka(p.0), js_angka(p.1)));
                } else if q.0 > p.1 + 1e-6 {
                    let g = to_fixed_s(q.0 - p.1, 3).parse::<f64>().unwrap_or(0.0);
                    o.add(q.2, cf, 'W', "Celah interval", format!("Celah {} m setelah baris {}", js_angka(g), p.2 + 2));
                }
            }
        }
        if k == "assay" {
            let iau = ix(tp, "au");
            let isid = ix(tp, "sid");
            let el: Vec<usize> = tp.map.iter().enumerate().filter(|(_, r)| *r == "el" || *r == "au").map(|(i, _)| i).collect();
            let mut sids: HashMap<String, usize> = HashMap::new();
            // kadar positif terkecil per kolom: negatif yang lebih besar dari itu = kode tanpa assay (lihat `bor::dl_num`)
            let mp: HashMap<usize, f64> = el
                .iter()
                .map(|&c| (c, tb.rows.iter().map(|r| vg_num(sel(r, c), sp)).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min)))
                .collect();
            for (i, r) in tb.rows.iter().enumerate() {
                for &c in &el {
                    let Some(s) = sel(r, c) else { continue };
                    if R.notv.is_match(s) {
                        continue;
                    }
                    let x = s.trim();
                    if R.lt_gt_angka.is_match(x) {
                        continue;
                    }
                    let v = vg_num(Some(x), sp);
                    if !v.is_finite() {
                        o.add(i, c, 'W', "Nilai bukan angka", format!("\"{x}\" bukan angka"));
                    } else if Some(c) == iau && v > 500.0 {
                        o.add(i, c, 'W', "Au sangat tinggi", format!("Au {} sangat tinggi: cek satuan / salah ketik", js_angka(v)));
                    } else if v < 0.0 {
                        let m = if v <= -90.0 || -v > mp[&c] { "Nilai negatif: dibaca tanpa assay" } else { "Nilai negatif: dibaca batas deteksi" };
                        o.add(i, c, 'W', m, m.into());
                    }
                }
                if let Some(c) = isid {
                    let s = sel_str(r, c);
                    if s.is_empty() {
                        o.add(i, c, 'W', "Sample_ID kosong", "Sample_ID kosong".into());
                    } else if let Some(&j) = sids.get(&s) {
                        o.add(i, c, 'E', "Sample_ID ganda", format!("Sample_ID ganda (baris {})", j + 2));
                    } else {
                        sids.insert(s, i);
                    }
                }
            }
        }
        if k == "geo" {
            if let Some(il) = ix(tp, "lith") {
                for (i, r) in tb.rows.iter().enumerate() {
                    if sel_str(r, il).is_empty() {
                        o.add(i, il, 'W', "Litologi kosong", "Litologi kosong".into());
                    }
                }
            }
        }
    }
    for o in res.values_mut() {
        o.iss.sort_by(|p, q| p.r.cmp(&q.r).then(p.c.cmp(&q.c)));
    }
    res
}

/// Berkas templat pemetaan kolom (`localStorage['ow.colmap']` HTML): `OW_COLMAP`, atau folder konfigurasi pengguna.
pub fn berkas_templat() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("OW_COLMAP") {
        return Some(p.into());
    }
    let dasar = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| {
        std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
    })?;
    Some(dasar.join("OreWorks").join("colmap.json"))
}

fn templat_semua() -> serde_json::Map<String, serde_json::Value> {
    berkas_templat().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

/// `tplGet(k)`
pub fn templat(k: &str) -> HashMap<String, String> {
    templat_semua().get(k).and_then(|v| v.as_object()).map(|o| o.iter().filter_map(|(a, b)| b.as_str().map(|s| (a.clone(), s.to_string()))).collect()).unwrap_or_default()
}

/// `tplPut(k, hd0, map)`: kolom bernama sama di berkas berikutnya otomatis memakai kategori ini
pub fn simpan_templat(k: &str, hd0: &[String], map: &[String]) {
    let Some(p) = berkas_templat() else { return };
    let mut a = templat_semua();
    let t = a.entry(k.to_string()).or_insert_with(|| serde_json::json!({}));
    if !t.is_object() {
        *t = serde_json::json!({});
    }
    let o = t.as_object_mut().unwrap();
    for (i, h) in hd0.iter().enumerate() {
        let n = hn(h);
        if let Some(r) = map.get(i).filter(|r| !n.is_empty() && !r.is_empty()) {
            o.insert(n, serde_json::Value::String(r.clone()));
        }
    }
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, serde_json::to_vec(&serde_json::Value::Object(a)).unwrap_or_default());
}

/// `vgAttach`: tabel mentah + kategori kolom (untuk editor tabel) dan `gcat` dataset; mentah dilewati bila > 3 juta sel
pub fn lampirkan(d: &mut serde_json::Value, t: &[(&str, &str, &Csv, &[String])], kind: &str) {
    let Some(o) = d.as_object_mut() else { return };
    let n: usize = t.iter().map(|x| x.2.rows.len() * x.2.hd0.len()).sum();
    let mut raw = serde_json::Map::new();
    for (k, name, tb, map) in t {
        raw.insert(k.to_string(), serde_json::json!({"name": name, "tb": {"hd0": tb.hd0, "rows": tb.rows, "sep": tb.sep.to_string()}, "map": map}));
    }
    let gcat = t.iter().find(|x| x.0 == "geo").map(|x| vg_gcat(x.2, x.3)).unwrap_or_default();
    o.insert("gcat".into(), serde_json::Value::Object(gcat.into_iter().map(|(a, b)| (a, serde_json::Value::String(b))).collect()));
    if n <= 3_000_000 {
        o.insert("raw".into(), serde_json::json!({"kind": kind, "t": raw}));
    }
}
