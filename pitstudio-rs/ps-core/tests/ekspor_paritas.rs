//! Paritas tombol Ekspor Pit Studio HTML 0.1.39 (kunci jawaban `data/ekspor/keluaran_k.json`, dibuat
//! `data/ekspor/ekspor_keluaran.js`): garis potong topografi (dayOf, tanpa penghalusan), string tertutup (xcStrings),
//! teks .str / .dxf untuk tiga kombinasi opsi, dan .csv volume. Tapak & permukaan pit dari `data/desain/permukaan_k.json`
//! (S identik — diperiksa).
mod umum;
use ps_core::desain::Str;
use ps_core::ekspor_pit::{Lingkungan, day_of, potong_topo_oleh_pit, tulis_csv, tulis_dxf, tulis_dxf_permukaan, tulis_str, xc_strings};
use ps_core::permukaan_pit::{BarisVolume, potong_topo, surf_of, vol_of};
use ps_core::tin_pit::{grid_of, tin_from, topo_z};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn strs(v: &Value) -> Vec<Str> {
    v.as_array().unwrap().iter().map(|q| Str { t: q["t"].as_str().unwrap().into(), z: f(&q["z"]), pts: pts3(&q["pts"]) }).collect()
}
fn sama_pts(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (0..3).all(|k| p[k] == q[k] || (p[k].is_nan() && q[k].is_nan())))
}
/// baris pertama yang berbeda (untuk pesan galat)
fn beda(a: &str, b: &str) -> String {
    for (i, (x, y)) in a.split('\n').zip(b.split('\n')).enumerate() {
        if x != y {
            return format!("baris {i}: native «{x}» ≠ HTML «{y}»");
        }
    }
    format!("panjang beda {} ≠ {}", a.len(), b.len())
}

#[test]
fn ekspor_sama_dengan_html() {
    let h = umum::json("ekspor/keluaran_k.json");
    let pm = umum::json("desain/permukaan_k.json");
    let pj = umum::json("proyek/k.pit.json");
    let o = [f(&pm["O"][0]), f(&pm["O"][1]), f(&pm["O"][2])];
    let l: Vec<Vec<[f64; 3]>> = pj["topo"][0]["L"].as_array().unwrap().iter().map(pts3).collect();
    let tt = tin_from(&l, 0.0, false, o).unwrap();
    let gt = grid_of(&tt, None);
    let tz = |x: f64, y: f64| topo_z(&[&gt], x, y);
    let prm = |k: &str| pj["prm"][k].as_str().unwrap().parse::<f64>().unwrap();
    for nm in ["tanpa_jalan", "jalan"] {
        let k = &h[nm];
        let kp = &pm["kasus"][nm];
        assert_eq!(k["S"], kp["S"], "{nm}: S kedua kunci jawaban harus sama");
        let s = strs(&k["S"]);
        let foot: Vec<Vec<[f64; 2]>> =
            kp["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        let surf = surf_of(s.iter().map(|q| (q.t.as_str(), q.pts.as_slice())), &foot, 0.0, false, true, &tz, o).unwrap();
        let lk = Lingkungan { topo_z: Some(&tz), potong: true, tutup: true, kait: true };

        // garis potong topografi (tanpa penghalusan a16)
        let day = day_of(&foot, &surf.g, o, &lk, None);
        let dm: Vec<Vec<[f64; 3]>> = k["dayMentah"].as_array().unwrap().iter().map(pts3).collect();
        assert_eq!(day.len(), dm.len(), "{nm}: jumlah garis potong topo");
        for (a, b) in day.iter().zip(&dm) {
            assert!(sama_pts(&a.pts, b), "{nm}: titik garis potong topo ({} vs {})", a.pts.len(), b.len());
        }

        // garis potong topografi dengan penghalusan a16 (pss project) = `r.day` HTML (termasuk bug runtuh 1 titik)
        let pss = pj["pss"].as_f64().or_else(|| pj["pss"].as_str().and_then(|x| x.parse().ok())).unwrap_or(3.0);
        let hl = |p: &[[f64; 3]]| ps_core::desain::halus_day(p, pss);
        let dayn = day_of(&foot, &surf.g, o, &lk, Some(&hl));
        // pembanding = dayOf(r) dihitung ulang: `r.day` HTML basi pada skenario jalan (dihitung sebelum smVerify, bug 4)
        let du: Vec<Vec<[f64; 3]>> = k["dayUlang"].as_array().unwrap().iter().map(pts3).collect();
        assert_eq!(dayn.len(), du.len(), "{nm}: jumlah garis potong topo halus");
        for (a, b) in dayn.iter().zip(&du) {
            assert!(sama_pts(&a.pts, b), "{nm}: garis potong topo halus {:?} vs {:?}", a.pts, b);
        }
        let dayh = strs(&k["day"]);

        // string ekspor tertutup
        let xc = xc_strings(&s, &dayh, &lk);
        let hx = k["xc"].as_array().unwrap();
        assert_eq!(xc.len(), hx.len(), "{nm}: jumlah string ekspor");
        for (i, (a, b)) in xc.iter().zip(hx).enumerate() {
            assert_eq!((a.t.as_str(), a.closed), (b["t"].as_str().unwrap(), b["closed"].as_bool().unwrap()), "{nm} xc[{i}]");
            assert!(sama_pts(&a.pts, &pts3(&b["pts"])), "{nm} xc[{i}] titik ({} vs {})", a.pts.len(), b["pts"].as_array().unwrap().len());
        }

        // teks .str / .dxf
        let (pjn, tgl) = (k["pjn"].as_str().unwrap(), k["tgl"].as_str().unwrap());
        let pjn = ps_core::ekspor_pit::pj_name(pjn, false);
        for (var, potong, tutup) in [("biasa", true, true), ("tanpa_potong", false, true), ("tanpa_tutup", true, false)] {
            let lk = Lingkungan { topo_z: Some(&tz), potong, tutup, kait: true };
            let xs = xc_strings(&s, &dayh, &lk);
            let st = tulis_str(&pjn, tgl, &xs);
            let hs = k[var]["str"]["txt"].as_str().unwrap();
            assert!(st == hs, "{nm}/{var} .str: {}", beda(&st, hs));
            let dx = tulis_dxf(&xs);
            let hd = k[var]["dxf"]["txt"].as_str().unwrap();
            assert!(dx == hd, "{nm}/{var} .dxf: {}", beda(&dx, hd));
            assert!(k[var]["str"]["nm"].as_str().unwrap().starts_with(&format!("{pjn}_")), "nama berkas .str");
        }

        // .csv volume. HTML menulis r.vol = volume yang dihitung showResult SEBELUM smVerify mengembalikan string halus
        // (MIGRASI.md bug 4), jadi penulis CSV diuji dengan baris r.vol apa adanya, sedangkan volume native dicocokkan
        // dengan volOf(r) atas permukaan akhir (yang memang tampil & diekspor).
        let v = vol_of(&foot, &surf.g, f(&kp["zmin"]), prm("pH"), &tz, None);
        let vu = f(&k["volUlang"]);
        assert!((v.tot - vu).abs() <= 1e-6 * vu.abs().max(1.0), "{nm} volume native {} ≠ volOf(r) HTML {vu}", v.tot);
        let hr: Vec<BarisVolume> =
            k["volR"]["rows"].as_array().unwrap().iter().map(|q| BarisVolume { lo: f(&q["lo"]), hi: f(&q["hi"]), v: f(&q["v"]) }).collect();
        let csv = tulis_csv(&hr, f(&k["volR"]["tot"]), prm("pH"), prm("pA"), prm("pB"), prm("pN"));
        let hc = k["csv"]["txt"].as_str().unwrap();
        assert!(csv == hc, "{nm} .csv: {}", beda(&csv, hc));
        // .dxf permukaan akhir (3DFACE PIT + TOPO terpotong); teks HTML ±6–12 MB disimpan sebagai panjang, jumlah baris,
        // sidik FNV-1a 32-bit, 2000 karakter awal dan 500 karakter akhir.
        let pit = potong_topo(&surf.tin, true, &tz);
        let tc = potong_topo_oleh_pit(&tt, &foot, &surf.g);
        let srf = tulis_dxf_permukaan(&pit, &[&tc]);
        let hs = &k["srf"];
        let awal: String = srf.chars().take(2000).collect();
        assert!(awal == hs["awal"].as_str().unwrap(), "{nm} .dxf permukaan awal: {}", beda(&awal, hs["awal"].as_str().unwrap()));
        let akhir = &srf[srf.len() - 500..];
        assert!(akhir == hs["akhir"].as_str().unwrap(), "{nm} .dxf permukaan akhir: {}", beda(akhir, hs["akhir"].as_str().unwrap()));
        assert_eq!(srf.len() as u64, hs["n"].as_u64().unwrap(), "{nm} .dxf permukaan panjang");
        assert_eq!(srf.split('\n').count() as u64, hs["baris"].as_u64().unwrap(), "{nm} .dxf permukaan baris");
        let fnv = srf.encode_utf16().fold(0x811c9dc5u32, |h, c| (h ^ c as u32).wrapping_mul(0x01000193));
        assert_eq!(fnv as u64, hs["fnv"].as_u64().unwrap(), "{nm} .dxf permukaan sidik FNV");
        assert!(hs["nm"].as_str().unwrap().starts_with(&format!("{pjn}_permukaan_akhir_")), "nama berkas .dxf permukaan");
        println!(
            "{nm}: {} string ekspor · .str {} byte · .dxf {} byte · day mentah {} titik",
            xc.len(),
            k["biasa"]["str"]["txt"].as_str().unwrap().len(),
            k["biasa"]["dxf"]["txt"].as_str().unwrap().len(),
            day.iter().map(|d| d.pts.len()).sum::<usize>()
        );
    }
}

/// hookTrim (a21) pada 600 polyline sintetis berkait (`data/ekspor/kait_k.json`, dibuat `data/ekspor/ekspor_kait.js`
/// langsung dari sumber a21): demo K tidak pernah memicu pemangkasan kait, jadi cabang ini diuji terpisah.
#[test]
fn kait_sama_dengan_html() {
    let h = umum::json("ekspor/kait_k.json");
    let mut pangkas = 0;
    for (i, k) in h.as_array().unwrap().iter().enumerate() {
        let (p, q) = (pts3(&k["p"]), pts3(&k["q"]));
        let r = ps_core::ekspor_pit::hook_trim(p.clone());
        assert!(sama_pts(&r, &q), "kasus {i}: native {} titik ≠ HTML {} titik", r.len(), q.len());
        pangkas += (q.len() != p.len()) as usize;
    }
    println!("kait: {pangkas} kasus terpangkas");
    assert!(pangkas > 100);
}
