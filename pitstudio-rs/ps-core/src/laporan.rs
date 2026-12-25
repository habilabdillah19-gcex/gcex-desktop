//! Laporan CSV hasil rencana tambang (Pit Schedule): tabel per periode, produktivitas fleet, sisa cadangan.
//! Format mengikuti CSV Pit Studio HTML (gtCsvX): pemisah koma, teks dikutip, angka titik desimal.

use crate::jadwal::{Fleet, HasilJadwal, InputJadwal};
use std::fmt::Write;

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn f(v: f64, d: usize) -> String {
    if v.is_finite() { format!("{v:.d$}") } else { String::new() }
}

/// Bagian "SISA CADANGAN" per bench dan "BLOK TERJADWAL" laporan HTML (a54 `plCsv`), teksnya sama per byte.
pub fn csv_blok(h: &HasilJadwal, inp: &InputJadwal, nama_fleet: &[String]) -> String {
    use crate::js::to_fixed;
    use crate::sayatan::uk_fmt;
    use std::collections::BTreeMap;
    let b = &inp.blok;
    let mut l = vec![q("SISA CADANGAN (belum terjadwal)"), ["Bench RL", "Blok", "BCM", "Ore t", "Kadar g/t", "Waste BCM", "SR"].map(q).join(",")];
    // per bench: jumlah blok, BCM, ore, logam, waste
    let mut per: BTreeMap<i32, (usize, [f64; 4])> = BTreeMap::new();
    for &i in &h.sisa {
        let a = per.entry(b[i].k).or_default();
        a.0 += 1;
        for (s, v) in a.1.iter_mut().zip([b[i].vol, b[i].ore, b[i].met, b[i].wv.unwrap_or(b[i].vol)]) {
            *s += v;
        }
    }
    for (&k, &(n, [vol, ore, met, wv])) in per.iter().rev() {
        let rl = |k: i32| uk_fmt(k as f64 * inp.bh, 1);
        let r = |v: f64| if ore > 0.0 { to_fixed(v / ore, 3) } else { String::new() };
        l.push(format!("{},{n},{},{},{},{},{}", q(&format!("{}–{}", rl(k), rl(k + 1))), to_fixed(vol, 1), to_fixed(ore, 1), r(met), to_fixed(wv, 1), r(wv)));
    }
    l.push(String::new());
    l.push(q("BLOK TERJADWAL"));
    l.push(["Blok", "Periode", "Label", "Fleet", "Bagian %", "BCM", "Ore t", "Kadar g/t", "Waste BCM"].map(q).join(","));
    // urut pertama kali digali; tiap potongan satu baris
    let mut bagian: indexmap::IndexMap<usize, Vec<(usize, f64, usize)>> = Default::default();
    for (n, p) in h.periode.iter().enumerate() {
        for (&(i, f), &fi) in p.frac.iter().zip(&p.frac_fleet) {
            bagian.entry(i).or_default().push((n, f, fi));
        }
    }
    let des = if inp.bh % 1.0 != 0.0 { 1 } else { 0 };
    for (i, pp) in bagian {
        let o = &b[i];
        let nm = format!("B{}-S{}-{:02}", uk_fmt((o.k + 1) as f64 * inp.bh, des).replace('.', ""), o.s, o.b);
        for (n, f, fi) in pp {
            let p = &h.periode[n];
            let g = if o.ore > 0.0 { to_fixed(o.g.unwrap_or(0.0), 3) } else { String::new() };
            l.push(format!(
                "{},{},{},{},{},{},{},{g},{}",
                q(&nm),
                p.p + 1,
                q(&p.lab),
                q(nama_fleet.get(fi).map_or("", |s| s)),
                to_fixed(f * 100.0, 0),
                to_fixed(o.vol * f, 1),
                to_fixed(o.ore * f, 1),
                to_fixed(o.wv.unwrap_or(o.vol) * f, 1)
            ));
        }
    }
    l.join("\r\n")
}

/// Susun CSV lengkap hasil rencana. `nama` = judul rencana (fase / proyek).
pub fn csv_rencana(nama: &str, h: &HasilJadwal, inp: &InputJadwal, fleet: &[Fleet]) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "{}", q(&format!("Rencana tambang — {nama}")));
    // ---- 1. per periode
    let _ = writeln!(
        o,
        "{}",
        [
            "Periode",
            "Blok",
            "Volume BCM",
            "Ore t",
            "Kadar g/t",
            "Logam g",
            "Logam oz",
            "Waste BCM",
            "Waste t",
            "SR (BCM waste / t ore)",
            "Kapasitas BCM",
            "Pakai %",
            "Status"
        ]
        .map(q)
        .join(",")
    );
    let (mut tv, mut to, mut tm, mut twv, mut twt, mut tc, mut tn) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0usize);
    for p in &h.periode {
        let st = if p.miss {
            "meleset target"
        } else if p.lack {
            "kurang blok"
        } else if p.tail {
            "ekor"
        } else {
            ""
        };
        let g = p.g.unwrap_or(f64::NAN);
        let sr = if p.ore > 0.0 { p.sr } else { f64::NAN };
        let pk = if p.cap > 0.0 { 100.0 * p.vol / p.cap } else { f64::NAN };
        let _ = writeln!(
            o,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            q(&p.lab),
            p.blok.len(),
            f(p.vol, 1),
            f(p.ore, 1),
            f(g, 3),
            f(p.met, 1),
            f(p.met / 31.1035, 2),
            f(p.wv, 1),
            f(p.wt, 1),
            f(sr, 3),
            f(p.cap, 1),
            f(pk, 1),
            q(st)
        );
        tv += p.vol;
        to += p.ore;
        tm += p.met;
        twv += p.wv;
        twt += p.wt;
        tc += p.cap;
        tn += p.blok.len();
    }
    let _ = writeln!(
        o,
        "{},{},{},{},{},{},{},{},{},{},{},{},{}",
        q("Total"),
        tn,
        f(tv, 1),
        f(to, 1),
        f(if to > 0.0 { tm / to } else { f64::NAN }, 3),
        f(tm, 1),
        f(tm / 31.1035, 2),
        f(twv, 1),
        f(twt, 1),
        f(if to > 0.0 { twv / to } else { f64::NAN }, 3),
        f(tc, 1),
        f(if tc > 0.0 { 100.0 * tv / tc } else { f64::NAN }, 1),
        q("")
    );
    // ---- 2. produktivitas fleet
    o.push('\n');
    let _ = writeln!(o, "{}", q("Produktivitas fleet"));
    let _ = writeln!(o, "{}", ["Periode", "Fleet", "Peran", "Kapasitas BCM", "Terpakai BCM", "Pakai %"].map(q).join(","));
    let nf = fleet.len();
    let mut sc = vec![0.0; nf];
    let mut su = vec![0.0; nf];
    for p in &h.periode {
        for i in 0..nf.min(p.fc.len()).min(p.fu.len()) {
            sc[i] += p.fc[i];
            su[i] += p.fu[i];
            let _ = writeln!(
                o,
                "{},{},{},{},{},{}",
                q(&p.lab),
                q(&format!("Fleet {}", i + 1)),
                q(fleet[i].role.as_deref().unwrap_or("semua")),
                f(p.fc[i], 1),
                f(p.fu[i], 1),
                f(if p.fc[i] > 0.0 { 100.0 * p.fu[i] / p.fc[i] } else { f64::NAN }, 1)
            );
        }
    }
    for i in 0..nf {
        let _ = writeln!(
            o,
            "{},{},{},{},{},{}",
            q("Total"),
            q(&format!("Fleet {}", i + 1)),
            q(fleet[i].role.as_deref().unwrap_or("semua")),
            f(sc[i], 1),
            f(su[i], 1),
            f(if sc[i] > 0.0 { 100.0 * su[i] / sc[i] } else { f64::NAN }, 1)
        );
    }
    // ---- 3. sisa cadangan (seluruh blok dikurangi yang sudah digali; blok sebagian ikut dihitung sisanya)
    let (mut av, mut ao, mut am, mut aw, mut awt) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for b in &inp.blok {
        av += b.vol;
        ao += b.ore;
        am += b.met;
        aw += b.wv.unwrap_or(b.vol);
        awt += b.waste;
    }
    let (rv, ro, rm, rw, rwt) = (av - tv, ao - to, am - tm, aw - twv, awt - twt);
    let z = |v: f64| if v.abs() < 1e-6 { 0.0 } else { v };
    o.push('\n');
    let _ = writeln!(o, "{}", q("Sisa cadangan (belum digali)"));
    let _ = writeln!(
        o,
        "{}",
        ["Blok belum selesai", "Volume BCM", "Ore t", "Kadar g/t", "Logam g", "Waste BCM", "Waste t", "SR (BCM waste / t ore)"].map(q).join(",")
    );
    let _ = writeln!(
        o,
        "{},{},{},{},{},{},{},{}",
        h.sisa.len(),
        f(z(rv), 1),
        f(z(ro), 1),
        f(if ro > 1e-6 { rm / ro } else { f64::NAN }, 3),
        f(z(rm), 1),
        f(z(rw), 1),
        f(z(rwt), 1),
        f(if ro > 1e-6 { rw / ro } else { f64::NAN }, 3)
    );
    if let Some(s) = &h.stop {
        let _ = writeln!(o, "{}", q(&format!("Berhenti di {}: SR sisa {:.2} BCM/t (kuncian {})", s.lab, s.sr_left, s.lock)));
    }
    o
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::jadwal::{Pengaturan, PeriodeKal, jalankan};

    #[test]
    fn csv_seimbang() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal/");
        let inp: InputJadwal = serde_json::from_str(&std::fs::read_to_string(format!("{dir}input.json")).unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}v_bawaan.json")).unwrap()).unwrap();
        let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
        let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
        let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
        let h = jalankan(&inp, &cfg, &fleet, &kal).unwrap();
        let c = csv_rencana("uji", &h, &inp, &fleet);
        let baris: Vec<&str> = c.lines().collect();
        // judul + kepala + periode + total
        assert!(baris[2 + h.periode.len()].starts_with("\"Total\""), "{}", baris[2 + h.periode.len()]);
        assert!(c.contains("\"Produktivitas fleet\"") && c.contains("\"Sisa cadangan (belum digali)\""));
        // dug + sisa = total ore
        let dug: f64 = h.periode.iter().map(|p| p.ore).sum();
        let all: f64 = inp.blok.iter().map(|b| b.ore).sum();
        let i = baris.iter().position(|l| l.starts_with("\"Blok belum selesai\"")).unwrap();
        let sisa: f64 = baris[i + 1].split(',').nth(2).unwrap().parse().unwrap();
        assert!((dug + sisa - all).abs() < 1.0, "dug {dug} sisa {sisa} all {all}");
        assert_eq!(baris[i + 1].split(',').next().unwrap().parse::<usize>().unwrap(), h.sisa.len());
    }
}
