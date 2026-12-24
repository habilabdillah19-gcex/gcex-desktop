//! Filter lubang bor (panel **Data bor → Filter** HTML): `holePass` (Hole_ID, bench, RL collar), cakupan kampanye
//! (`FL.kp`), intercept ore (`FL.ore`), filter kadar per interval (`gfPrep` / `gfVal`) dan kampanye turunan.
use crate::lapangan::{stat_lubang, FilterKp, Kampanye, SetKampanye};
use crate::model::Lubang;
use std::sync::OnceLock;

/// Isian panel filter (string seperti di HTML: kosong = tidak dipakai).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FilterBor {
    /// `flkp`: hanya mengenai lubang kampanye ini ("" = semua)
    pub kp: String,
    /// `flid`: Hole_ID berisi (dipisah ; atau ,)
    pub id: String,
    /// `flbe`: bench (mis. "295 ; 300-310")
    pub bench: String,
    pub rl0: String,
    pub rl1: String,
    /// `flore`: "" | "ada" | "tak"
    pub ore: String,
    /// `fltp`: hanya bagian di bawah topografi
    pub topo: bool,
    /// `gfe` = Au: rentang kadar (string min / maks) dan mode di luar rentang (`true` = abu-abu, `false` = sembunyi)
    pub kadar: bool,
    /// unsur filter kadar (`gfe`): "" = Au, selain itu kolom assay (`a:<kolom>`)
    pub el: String,
    pub g0: String,
    pub g1: String,
    pub abu: bool,
}

/// `+s` JavaScript untuk isian angka (sudah di-trim; kosong ditangani pemanggil).
pub fn js_angka(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ if t.chars().any(|c| c.is_ascii_alphabetic() && c != 'e' && c != 'E') => f64::NAN,
        _ => t.parse().unwrap_or(f64::NAN),
    }
}

/// `rngs`: "295; 300-310" → [(295,295), (300,310)]
pub fn rngs(s: &str) -> Vec<(f64, f64)> {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^(-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)$").unwrap());
    s.split([';', ',', ' ', '\t', '\n', '\r'])
        .filter(|t| !t.is_empty())
        .map(|t| match re.captures(t) {
            Some(m) => (m[1].parse().unwrap_or(f64::NAN), m[2].parse().unwrap_or(f64::NAN)),
            None => {
                let x = js_angka(t);
                (x, x)
            }
        })
        .filter(|r| r.0.is_finite() && r.1.is_finite())
        .collect()
}

/// `hBench`: angka `_ddd_` di Hole_ID, bila tidak ada: RL collar dibulatkan 5 m.
pub fn h_bench(h: &Lubang) -> f64 {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"_(\d{3,4})_").unwrap());
    match re.captures(&h.id) {
        Some(m) => m[1].parse().unwrap_or(f64::NAN),
        None => (h.collar_rl / 5.0 + 0.5).floor() * 5.0,
    }
}

/// Daftar bench yang tersedia dari pola `_ddd_` di Hole_ID (`flbl`).
pub fn bench_tersedia<'a>(hs: impl Iterator<Item = &'a Lubang>) -> Vec<u32> {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"_(\d{3,4})_").unwrap());
    let mut b: Vec<u32> = hs.filter_map(|h| re.captures(&h.id).and_then(|m| m[1].parse().ok())).collect();
    b.sort_unstable();
    b.dedup();
    b
}

impl FilterBor {
    /// `holePass` asli (sebelum dibungkus kampanye): Hole_ID, bench, RL collar.
    pub fn lolos_dasar(&self, h: &Lubang) -> bool {
        let id = h.id.to_uppercase();
        if !self.id.trim().is_empty() {
            let t: Vec<String> = self.id.trim().to_uppercase().split([';', ',']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if !t.is_empty() && !t.iter().any(|s| id.contains(s.as_str())) {
                return false;
            }
        }
        if !self.bench.trim().is_empty() {
            let r = rngs(self.bench.trim());
            let b = h_bench(h);
            if !r.is_empty() && !r.iter().any(|q| b >= q.0.min(q.1) && b <= q.0.max(q.1)) {
                return false;
            }
        }
        let z = h.collar_rl;
        let (r0, r1) = (self.rl0.trim(), self.rl1.trim());
        if !r0.is_empty() && z < js_angka(r0) {
            return false;
        }
        if !r1.is_empty() && z > js_angka(r1) {
            return false;
        }
        true
    }

    /// `holePass` terbungkus kampanye: lubang tampil (kampanye menyala), lalu filter hanya mengenai
    /// lubang kampanye `kp` (bila dipilih), lalu Hole_ID / bench / RL + intercept ore.
    pub fn lolos(&self, h: &Lubang, kp: &SetKampanye, kp_on: &[bool]) -> bool {
        if !kp.tampil(h, kp_on) {
            return false;
        }
        if let Some(k) = (!self.kp.is_empty()).then(|| kp.get(&self.kp)).flatten() {
            if !kp.anggota(k, h, 0) {
                return true;
            }
        }
        self.lolos_dasar(h) && self.lolos_ore(h, kp)
    }

    fn lolos_ore(&self, h: &Lubang, kp: &SetKampanye) -> bool {
        match self.ore.as_str() {
            "ada" | "tak" => (self.ore == "ada") == stat_lubang(h, kp.cw_cut, kp.cw_len).ore,
            _ => true,
        }
    }

    /// unsur filter kadar selain Au (None = Au)
    pub fn el_kadar(&self) -> Option<&str> {
        (self.kadar && !self.el.is_empty() && self.el != "Au").then_some(self.el.as_str())
    }

    /// rentang filter kadar (lo, hi) bila aktif
    pub fn rentang_kadar(&self) -> Option<(f64, f64)> {
        self.kadar.then(|| {
            let lo = if self.g0.is_empty() { f64::NEG_INFINITY } else { js_angka(&self.g0) };
            let hi = if self.g1.is_empty() { f64::INFINITY } else { js_angka(&self.g1) };
            (lo, hi)
        })
    }

    pub fn kosong(&self) -> bool {
        *self == FilterBor::default()
    }

    /// Kriteria untuk "Jadikan kampanye baru" (`kpbaru`); None bila tidak ada kriteria.
    pub fn kriteria(&self) -> Option<FilterKp> {
        let (id, bench, r0, r1) = (self.id.trim(), self.bench.trim(), self.rl0.trim(), self.rl1.trim());
        if id.is_empty() && bench.is_empty() && r0.is_empty() && r1.is_empty() && self.ore.is_empty() {
            return None;
        }
        let num = |s: &str| (!s.is_empty()).then(|| js_angka(s)).filter(|x| !x.is_nan());
        Some(FilterKp { id: id.into(), rl0: num(r0), rl1: num(r1), ore: (!self.ore.is_empty()).then(|| self.ore == "ada"), cut: None, len: None, bench: bench.into() })
    }

    /// objek `filter` bagian project (`{flid, flbe, flr0, flr1, fltp}`)
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({"flid": self.id, "flbe": self.bench, "flr0": self.rl0, "flr1": self.rl1, "fltp": self.topo})
    }
}

/// Kampanye turunan dari filter (`kpbaru`): tautan ke induk + aturan filter (`f.cut/len/el` bila ada ore).
pub fn kampanye_turunan(fl: &FilterBor, kp: &SetKampanye, nm: &str, id: String, par: Vec<String>, col: [u8; 3]) -> Kampanye {
    let mut f = serde_json::json!({"id": fl.id.trim(), "bench": fl.bench.trim(), "rl0": fl.rl0.trim(), "rl1": fl.rl1.trim(), "ore": fl.ore});
    let mut fk = fl.kriteria().unwrap_or_default();
    if !fl.ore.is_empty() {
        f["cut"] = serde_json::json!(kp.cw_cut);
        f["len"] = serde_json::json!(kp.cw_len);
        f["el"] = serde_json::json!("Au");
        fk.cut = Some(kp.cw_cut);
        fk.len = Some(kp.cw_len);
    }
    let jenis = par.first().and_then(|q| kp.get(q)).map(|c| c.jenis.clone()).unwrap_or_else(|| "GC".into());
    let mentah = serde_json::json!({"id": id, "nm": nm, "jenis": jenis, "on": true, "par": par, "f": f});
    Kampanye { id, nm: nm.into(), jenis, col, on: true, par, f: Some(fk), ids: None, mentah: Some(mentah) }
}

/// Palet kampanye baru (`PAL`).
pub const PAL: [&str; 12] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00acc1", "#6d4c41", "#d81b60", "#7cb342", "#3949ab", "#f4511e", "#546e7a"];
