//! Ukur jarak (`ukur.js`) dan skala layar (`skala.js`).
use crate::js::to_fixed;
use crate::jsmath::atan2;
use crate::tin::js_hypot as hypot;
use std::f64::consts::PI;

/// Angka gaya Indonesia dengan jumlah desimal tetap: 1.234,50
pub fn id(v: f64, d: usize) -> String {
    let t = to_fixed(v, d);
    let (tanda, t) = t.strip_prefix('-').map_or(("", t.as_str()), |t| ("-", t));
    let (b, p) = t.split_once('.').unwrap_or((t, ""));
    let bulat = b.parse().map_or(b.to_string(), crate::js::ribuan);
    if p.is_empty() { format!("{tanda}{bulat}") } else { format!("{tanda}{bulat},{p}") }
}

/// Titik yang diukur: 3D = lokal (x, y, z), 2D = sumbu plot (z diabaikan).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ukur {
    pub d3: bool,
    pub p: Vec<[f64; 3]>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Ruas {
    pub d: f64,
    pub h: f64,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub az: f64,
    pub plunge: f64,
}

impl Ukur {
    pub fn ruas(&self) -> Vec<Ruas> {
        self.p
            .windows(2)
            .map(|w| {
                let [dx, dy, dz] = std::array::from_fn(|k| if k == 2 && !self.d3 { 0.0 } else { w[1][k] - w[0][k] });
                let h = hypot(dx, dy);
                Ruas { d: hypot(h, dz), h, dx, dy, dz, az: (atan2(dx, dy) * 180.0 / PI + 360.0) % 360.0, plunge: atan2(dz, h) * 180.0 / PI }
            })
            .collect()
    }
    /// Baris panel hasil. `sumbu` = judul sumbu 2D.
    pub fn teks(&self, off: [f64; 2], sumbu: &[String; 2]) -> Vec<String> {
        let r = self.ruas();
        let Some(a) = self.p.last() else {
            return vec![if self.d3 { "Klik permukaan blok di 3D untuk titik pertama." } else { "Klik titik pertama di penampang." }.into()];
        };
        let mut l = vec![];
        if self.d3 {
            l.push(format!("Titik {}: E {} · N {} · Z {}", self.p.len(), id(a[0] + off[0], 2), id(a[1] + off[1], 2), id(a[2], 2)));
        }
        for (i, s) in r.iter().enumerate() {
            let k = if r.len() > 1 { format!("Ruas {}: ", i + 1) } else { String::new() };
            l.push(if self.d3 {
                format!("{k}{} m miring · horizontal {} m · ΔZ {}{} m · azimuth {}° · plunge {}°", id(s.d, 2), id(s.h, 2), if s.dz >= 0.0 { "+" } else { "" }, id(s.dz, 2), id(s.az, 1), id(s.plunge, 1))
            } else {
                let j = sumbu.each_ref().map(|t| if t.chars().count() > 18 { t.chars().take(18).chain(['…']).collect() } else { t.clone() });
                format!("{k}{} m · Δ{} {} · Δ{} {}", id(s.d, 2), j[0], id(s.dx, 2), j[1], id(s.dy, 2))
            });
        }
        if r.is_empty() && !self.d3 {
            l.push("Klik titik berikutnya.".into());
        }
        if r.len() > 1 {
            let t = format!("Total {} m", id(r.iter().map(|s| s.d).sum(), 2));
            l.push(if self.d3 { format!("{t} (horizontal {} m)", id(r.iter().map(|s| s.h).sum(), 2)) } else { t });
        }
        l
    }
    /// Teks untuk papan klip (tab, titik desimal) supaya bisa ditempel di Excel.
    pub fn salin(&self, off: [f64; 2]) -> String {
        let f = |v: f64| to_fixed(v, 3);
        let mut l = vec![];
        for (i, p) in self.p.iter().enumerate() {
            let k = if self.d3 { vec![f(p[0] + off[0]), f(p[1] + off[1]), f(p[2])] } else { vec![f(p[0]), f(p[1])] };
            l.push(format!("P{}\t{}", i + 1, k.join("\t")));
        }
        let r = self.ruas();
        for (i, s) in r.iter().enumerate() {
            let k = if self.d3 { format!("h {}\tdZ {}\taz {}\tplunge {}", f(s.h), f(s.dz), to_fixed(s.az, 1), to_fixed(s.plunge, 1)) } else { format!("dx {}\tdy {}", f(s.dx), f(s.dy)) };
            l.push(format!("Ruas {}\t{} m\t{k}", i + 1, f(s.d)));
        }
        if r.len() > 1 {
            l.push(format!("Total\t{} m", f(r.iter().map(|s| s.d).sum())));
        }
        l.join("\n")
    }
}

const BATANG: [f64; 22] = [0.1, 0.2, 0.5, 1.0, 2.0, 2.5, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0, 2500.0, 5000.0, 10000.0, 20000.0, 50000.0];
/// (panjang skala batang dalam meter, penyebut rasio 1:N pada layar 96 dpi) untuk `mpp` meter per piksel, lebar plot `w` piksel
pub fn skala(mpp: f64, w: f64) -> (f64, f64) {
    let t = (w * 0.18).clamp(40.0, 160.0) * mpp;
    let m = BATANG.iter().rev().find(|b| **b <= t).unwrap_or(&BATANG[0]);
    let r = mpp * 1000.0 / (25.4 / 96.0);
    let p = 10f64.powf(r.log10().floor() - 1.0);
    (*m, (((r / p + 0.5).floor() * p + 0.5).floor()).max(1.0))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn hasil_ukur() {
        let mut u = Ukur { d3: true, p: vec![[0.0, 0.0, 10.0], [30.0, 40.0, 10.0], [30.0, 40.0, -1190.5]] };
        let r = u.ruas();
        assert_eq!((r[0].d, r[0].h, r[0].plunge), (50.0, 50.0, 0.0));
        assert!((r[0].az - 36.8699).abs() < 1e-4 && r[1].plunge == -90.0);
        let s = [String::from("Easting (m)"), "Jarak sepanjang strike 45° (m)".into()];
        let t = u.teks([500_000.0, 9_000_000.0], &s);
        assert_eq!(t[0], "Titik 3: E 500.030,00 · N 9.000.040,00 · Z -1.190,50");
        assert_eq!(t[1], "Ruas 1: 50,00 m miring · horizontal 50,00 m · ΔZ +0,00 m · azimuth 36,9° · plunge 0,0°");
        assert_eq!(t[3], "Total 1.250,50 m (horizontal 50,00 m)");
        assert_eq!(u.salin([1.0, 2.0]).lines().nth(3).unwrap(), "Ruas 1\t50.000 m\th 50.000\tdZ 0.000\taz 36.9\tplunge 0.0");
        u.d3 = false;
        u.p.truncate(2);
        assert_eq!(u.teks([0.0; 2], &s), ["50,00 m · ΔEasting (m) 30,00 · ΔJarak sepanjang st… 40,00"]);
    }

    #[test]
    fn skala_layar() {
        // 0,5 m per piksel: 18% dari 1.000 px dibatasi 160 px = 80 m → batang 50 m; rasio 1:1.890 dibulatkan dua angka
        assert_eq!(skala(0.5, 1000.0), (50.0, 1900.0));
        assert_eq!(skala(1e-4, 300.0).0, 0.1);
    }
}
