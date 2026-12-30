//! Dig block: pembentukan otomatis dari kadar komposit flitch, garis ganda ber-flag, dan warna / nomor string.
use crate::flitch::{bulat, periksa, tengah};
use crate::poligon::{Label, P2, Topeng, geser, topologi};
use crate::model::Model;
use crate::pilih::{Atur, IndeksZ};
use crate::setelan::{Sempit, Setelan};
use crate::strdb::{Garis, samakan_elevasi};
use crate::tonase::{Butir, Cincin, Hitung, Tonase, butir, fmt};
use crate::js;
use serde_json::Value;

/// Hasil `dbInner`: garis ganda dibuat, dan poligon yang terlalu sempit.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ganda {
    pub n: usize,
    pub sempit: usize,
}
/// `afNo` + `afWarna`: nomor & warna garis ganda mengikuti aturan flag-nya
fn warnai_flag(s: &Setelan, g: &mut Garis, induk: Option<&Garis>) {
    let q = s.flag.iter().find(|q| q.nama == g.flag && !g.flag.is_empty());
    match q.and_then(|q| q.no) {
        Some(n) => {
            g.flag_no = Some(n);
            g.no = n;
        }
        None => {
            if g.flag_no.take().is_some()
                && let Some(p) = induk
            {
                g.no = p.no;
            }
        }
    }
    if s.ganda_kadar || g.flag.is_empty() {
        if g.flag_warna.take().is_some()
            && let Some(p) = induk
        {
            g.warna = p.warna.clone();
        }
    } else {
        g.warna = q.map(|q| q.warna.clone()).filter(|w| !w.is_empty()).unwrap_or("#000000".into());
        g.flag_warna = Some(g.warna.clone());
    }
}
/// `afWarnaSemua`
pub fn warnai_semua(s: &Setelan, l: &mut [Garis]) {
    for i in (0..l.len()).filter(|&i| l[i].induk.is_some()).collect::<Vec<_>>() {
        let p = l.iter().find(|q| l[i].induk.as_ref() == Some(&q.id)).cloned();
        warnai_flag(s, &mut l[i], p.as_ref());
    }
}
/// Warna / nomor / material sebuah string; garis gandanya ikut kecuali bila punya nomor / warna flag sendiri.
pub fn setel_kelas(l: &mut [Garis], i: usize, no: Option<i64>, warna: Option<String>, ket: Option<String>) {
    let id = l[i].id.clone();
    for (j, q) in l.iter_mut().enumerate() {
        let anak = !id.is_empty() && q.induk.as_ref() == Some(&id);
        if j != i && !anak {
            continue;
        }
        if let Some(n) = no.filter(|_| j == i || q.flag_no.is_none()) {
            q.no = n.max(1);
        }
        if let Some(w) = warna.as_ref().filter(|_| j == i || q.flag_warna.is_none()) {
            q.warna = w.clone();
        }
        if let Some(k) = ket.as_ref().filter(|k| j == i && !k.trim().is_empty()) {
            q.ket = k.trim().into();
        }
    }
}
/// `dbInner`: garis ganda flitch ini dibuat ulang untuk poligon ber-flag
pub fn garis_ganda(h: &Hitung, l: &mut Vec<Garis>, off: P2, zona: &str, id: &mut dyn FnMut() -> String) -> Ganda {
    l.retain(|s| !(s.induk.is_some() && s.milik(h.b)));
    let mut r = Ganda::default();
    if h.s.ganda {
        for b in butir(h, l, off, zona) {
            let Some(t) = b.ton.filter(|t| t.ganda) else { continue };
            if l[b.i].id.is_empty() {
                l[b.i].id = id();
            }
            let g = l[b.i].clone();
            let Some(q) = geser(&g.cincin(off), h.s.geser) else {
                r.sempit += 1;
                continue;
            };
            let titik = q.iter().map(|p| [p[0] - off[0], p[1] - off[1], h.b[1]]).collect();
            let mut d = Garis::baru(g.no, g.ket.clone(), true, titik, g.warna.clone(), id(), g.bidang.clone());
            d.induk = Some(g.id.clone());
            d.otomatis = g.otomatis;
            d.tandai(h.b);
            d.flag = t.flag.first().cloned().unwrap_or_default();
            warnai_flag(h.s, &mut d, Some(&g));
            l.push(d);
            r.n += 1;
        }
    }
    samakan_elevasi(l);
    r
}

/// `dbWhy`: mengapa tidak ada blok
fn sebab(h: &Hitung) -> String {
    let d = periksa(h.m, h.u, h.s, h.b);
    let z = fmt(tengah(h.b));
    if d.kena > 0 {
        return String::new();
    }
    format!(
        " Block model {} tidak punya blok di RL {z}. Rentang elevasi block model: RL {} – {}{}. Pilih flitch di dalam rentang itu, atau import block model untuk area/elevasi ini.",
        h.m.nama,
        fmt(d.lo),
        fmt(d.hi),
        d.dekat.map_or(String::new(), |r| format!(" (blok terdekat di sekitar RL {})", fmt(r)))
    )
}

/// Hasil dig block otomatis: poligon baru sudah masuk daftar string.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Otomatis {
    pub n: usize,
    /// volume blok di atas batas kelas terendah yang SG-nya 0 (m³)
    pub tanpa_sg: f64,
    pub pesan: String,
}
/// `dbAuto`; model terotasi dikerjakan di kerangka model (HTML menolaknya). Galat = tidak ada yang berubah.
pub fn otomatis(h: &Hitung, l: &mut Vec<Garis>, off: P2, zona: &str, bidang: Value, id: &mut dyn FnMut() -> String) -> Result<Otomatis, String> {
    let (m, s, s0) = (h.m, h.s, h.m.s0);
    let ra_nama = Some(s.attr_kelas.as_str()).filter(|a| m.num.contains_key(*a)).unwrap_or(&h.utama);
    let ra = m.num.get(ra_nama).filter(|_| !s.kelas.is_empty()).ok_or("Atur kelas kadar (unsur & batas) dulu.")?;
    let rb = if s.attr_kelas2.is_empty() { None } else { Some(m.num.get(&s.attr_kelas2).ok_or_else(|| format!("Unsur kedua {} tidak ada di block model ini. Pilih unsur lain, atau kosongkan.", s.attr_kelas2))?) };
    let k = bulat(s.lebar / s0).max(1.0) as usize;
    let lo0 = s.kelas.iter().filter_map(|k| k.lo).fold(f64::INFINITY, f64::min);
    let lo0 = if lo0.is_finite() { lo0 } else { f64::NEG_INFINITY };
    let lolos = h.u.lolos(m);
    let isi = h.isi();
    let setengah = |i: usize| (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
    let (mut x0, mut y0, mut x1, mut y1, mut ada) = (1e18f64, 1e18f64, -1e18f64, -1e18f64, 0usize);
    for &i in &isi.idx {
        let i = i as usize;
        let v = ra[i] as f64;
        if v.is_finite() && v >= lo0 && (!s.saring || lolos(i)) {
            let ((a, b), [x, y]) = (setengah(i), m.pusat(i));
            x0 = x0.min(x - a);
            y0 = y0.min(y - b);
            x1 = x1.max(x + a);
            y1 = y1.max(y + b);
            ada += 1;
        }
    }
    if ada == 0 {
        return Err(format!("Tidak ada blok di RL {} dengan {ra_nama} ≥ {}.{}", fmt(tengah(h.b)), js::angka(lo0), sebab(h)));
    }
    let pad = (k as f64).max(bulat(s.gabung / s0)) + 3.0;
    x0 -= pad * s0;
    y0 -= pad * s0;
    let (wf, hf) = (bulat((x1 - x0) / s0) + pad, bulat((y1 - y0) / s0) + pad);
    if wf * hf > 16e6 {
        return Err("Area terlalu luas untuk resolusi blok terkecil. Persempit filter.".into());
    }
    let (w, t) = (wf as usize, hf as usize);
    // kadar komposit per kolom XY
    let (mut cg, mut cw) = (vec![0f32; w * t], vec![0f32; w * t]);
    // unsur kedua: berat sendiri, karena bloknya bisa tidak punya nilai
    let (mut cg2, mut cw2) = if rb.is_some() { (cg.clone(), cg.clone()) } else { (vec![], vec![]) };
    let (xa, ya) = (x0 + wf * s0, y0 + hf * s0);
    let sg = h.u.sg_blok(m);
    let mut tanpa_sg = 0.0;
    for (&i, &ov) in isi.idx.iter().zip(&isi.tebal) {
        let i = i as usize;
        let ((a, b), [x, y]) = (setengah(i), m.pusat(i));
        let mut v = ra[i] as f64;
        if x + a <= x0 || x - a >= xa || y + b <= y0 || y - b >= ya || !v.is_finite() {
            continue;
        }
        if s.saring && !lolos(i) {
            v = 0.0;
        }
        let v2 = rb.map(|a| if s.saring && !lolos(i) { 0.0 } else { a[i] as f64 }).filter(|v| v.is_finite());
        let bw = ov as f64 * sg(i);
        if v >= lo0 && bw <= 0.0 {
            tanpa_sg += 4.0 * a * b * ov as f64;
        }
        let rentang = |lo: f64, hi: f64, n: f64| (bulat(lo).max(0.0) as usize, bulat(hi).min(n).max(0.0) as usize);
        let (c0, c1) = rentang((x - a - x0) / s0, (x + a - x0) / s0, wf);
        let (r0, r1) = rentang((y - b - y0) / s0, (y + b - y0) / s0, hf);
        for r in r0..r1 {
            for q in r * w + c0..(r * w + c1).max(r * w + c0) {
                cg[q] = (cg[q] as f64 + v * bw) as f32;
                cw[q] = (cw[q] as f64 + bw) as f32;
                if let Some(v2) = v2 {
                    cg2[q] = (cg2[q] as f64 + v2 * bw) as f32;
                    cw2[q] = (cw2[q] as f64 + bw) as f32;
                }
            }
        }
    }
    let mut kelas = vec![usize::MAX; w * t];
    let mut urut: Vec<usize> = vec![];
    for q in 0..w * t {
        if cw[q] > 0.0
            && let Some(c) = s.kelas_untuk(cg[q] as f64 / cw[q] as f64, if cw2.get(q).is_some_and(|w| *w > 0.0) { cg2[q] as f64 / cw2[q] as f64 } else { f64::NAN })
        {
            let c = if s.satu_tubuh { 0 } else { c };
            kelas[q] = c;
            if !urut.contains(&c) {
                urut.push(c);
            }
        }
    }
    let teks_sg = pesan_sg(tanpa_sg, lo0);
    let lo0 = js::angka(lo0);
    if urut.is_empty() {
        return Err(format!("Tidak ada kolom dengan kadar komposit flitch ≥ {lo0} (ada {ada} blok ≥ {lo0} di dalam flitch, tetapi terdilusi blok lain di kolom yang sama).{teks_sg}"));
    }
    urut.sort_unstable();
    let lo = |c: usize| s.kelas[c].lo.unwrap_or(0.0);
    let lo2 = |c: usize| s.kelas[c].lo2.filter(|_| rb.is_some()).unwrap_or(f64::NEG_INFINITY);
    urut.sort_by(|&a, &b| lo(b).total_cmp(&lo(a)).then(lo2(b).total_cmp(&lo2(a))));
    let mut label = Label::baru(w, t);
    let mut terpakai = vec![false; w * t];
    let (mut diisi, mut sempit, mut kecil) = (0, 0, 0);
    let luas_sel = s0 * s0;
    let sel_min = (s.luas_min / luas_sel - 1e-9).ceil();
    // kantong yang terlalu kecil untuk kelasnya turun ke kelas berikutnya
    let mut sisa = vec![0u8; w * t];
    let terendah = urut[urut.len() - 1];
    for c in urut {
        let asal = Topeng { w, h: t, m: (0..w * t).map(|q| (kelas[q] == c || (sisa[q] != 0 && !terpakai[q])) as u8).collect() };
        let mut g = asal.clone();
        let kc = if s.satu_tubuh { k.max(bulat(s.gabung / s0) as usize) } else { k };
        if (s.tutup_celah || s.satu_tubuh) && kc > 1 {
            g = g.perluas(kc).susutkan(kc);
        }
        if s.isi_lubang {
            g = g.isi_lubang().0;
        }
        diisi += g.m.iter().zip(&asal.m).filter(|(a, b)| **a != 0 && **b == 0).count();
        let utuh = g.m.clone();
        g.buang_kecil(sel_min);
        sisa = utuh.iter().zip(&g.m).map(|(a, b)| (*a != 0 && *b == 0) as u8).collect();
        if k > 1 && s.sempit != Sempit::Biarkan {
            let (b, n) = g.lebar_min(k, s.sempit == Sempit::Perlebar);
            sempit += n;
            g = if s.isi_lubang { b.isi_lubang().0 } else { b };
        }
        for (g, p) in g.m.iter_mut().zip(&mut terpakai) {
            if *p {
                *g = 0;
            } else if *g != 0 {
                *p = true;
            }
        }
        label.tambah(&g, c, 0.0);
    }
    sisa.iter_mut().zip(&terpakai).filter(|q| *q.1).for_each(|q| *q.0 = 0);
    label.tambah(&Topeng { w, h: t, m: sisa }, terendah, 0.0);
    kecil += label.gabung_kecil(sel_min);
    let bentuk = topologi(&label, s0, s.halus, s.luas_min / luas_sel);
    let sebelum = l.len();
    l.retain(|g| !((g.otomatis || g.induk.is_some()) && g.milik(h.b)));
    let diganti = sebelum - l.len();
    let (mut n, mut buang, mut pindah, mut total) = (0, 0, 0, 0.0);
    for o in &bentuk {
        let p: Vec<P2> = o.p.iter().map(|q| m.ke_lapangan([x0 + q[0] * s0, y0 + q[1] * s0])).collect();
        let (kadar, kedua) = h.poligon(&Cincin::baru(p.clone()), &[]).map_or((f64::NAN, f64::NAN), |t: Tonase| (t.kadar, t.kadar_el(&s.attr_kelas2)));
        let Some(c) = Some(kadar).filter(|g| g.is_finite()).and_then(|g| s.kelas_untuk(g, kedua)) else {
            buang += 1;
            continue;
        };
        pindah += (c != o.kelas) as usize;
        let q = &s.kelas[c];
        let titik = p.iter().map(|q| [q[0] - off[0], q[1] - off[1], h.b[1]]).collect();
        let mut g = Garis::baru(q.no, if q.bahan.is_empty() { "ORE".into() } else { q.bahan.clone() }, true, titik, q.warna.clone(), id(), bidang.clone());
        g.otomatis = true;
        g.tandai(h.b);
        l.push(g);
        total += o.luas * s0 * s0;
        n += 1;
    }
    let g = garis_ganda(h, l, off, zona, id);
    if n == 0 {
        return Ok(Otomatis { n, tanpa_sg, pesan: "Tidak ada dig block di atas luas minimum.".into() });
    }
    let m2 = |n: usize| js::to_fixed(n as f64 * s0 * s0, 1);
    let lebar = js::angka(k as f64 * s0);
    let mut p = format!("{n} dig block dibuat");
    if buang > 0 {
        p += &format!(" ({buang} dibuang: sumproduct {ra_nama} < batas terendah)");
    }
    if pindah > 0 {
        p += &format!(" · {pindah} pindah kelas karena sumproduct");
    }
    p += &format!(", total luas {} m² · lebar min. {lebar} m", js::to_fixed(total, 1));
    if diisi > 0 {
        p += &format!(" · {} m² lubang/celah disatukan", m2(diisi));
    }
    if sempit > 0 {
        p += &format!(" · {} m² bagian < {lebar} m {}", m2(sempit), if s.sempit == Sempit::Perlebar { "diperlebar" } else { "dibuang" });
    }
    // HTML menulisnya juga saat penghalusan dimatikan (0 m)
    p += &format!(" · undakan < {} m dihaluskan pada {} polygon", js::angka(s.halus), bentuk.len());
    if g.n > 0 {
        p += &format!(" · {} garis ganda (additional flagging)", g.n);
    }
    if g.sempit > 0 {
        p += &format!(" · {} polygon terlalu sempit untuk string ganda", g.sempit);
    }
    if diganti > 0 {
        p += &format!(" · {diganti} polygon otomatis lama diganti");
    }
    p += &format!(". String Z = RL bawah {}", fmt(h.b[1]));
    if kecil > 0 {
        p += &format!(" · {} m² kantong < luas min. diabaikan", m2(kecil));
    }
    Ok(Otomatis { n, tanpa_sg, pesan: p + &teks_sg + "." })
}

/// Hasil dig block otomatis untuk serentang RL.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rentang {
    pub flitch: usize,
    /// flitch yang mendapat dig block
    pub isi: usize,
    pub n: usize,
    /// RL bawah flitch terakhir
    pub bawah: f64,
    pub pesan: String,
}
/// `otomatis` untuk setiap flitch dari RL `atas` ke bawah. `bawah` kosong = sampai tidak ada lagi blok di atas batas kelas terendah.
/// Dig block otomatis lama di rentang itu diganti; `maju(flitch selesai, semua)`.
#[allow(clippy::too_many_arguments)]
pub fn rentang(m: &Model, u: &Atur, s: &Setelan, zix: Option<&IndeksZ>, l: &mut Vec<Garis>, off: P2, zona: &str, atas: f64, bawah: Option<f64>, bidang: &dyn Fn([f64; 2]) -> Value, id: &mut dyn FnMut() -> String, maju: &mut dyn FnMut(usize, usize)) -> Result<Rentang, String> {
    let a = m.num.get(&s.attr_kelas).or_else(|| m.num.get(u.utama(m))).ok_or("Atur kelas kadar (unsur & batas) dulu.")?;
    let lo0 = s.kelas.iter().filter_map(|k| k.lo).fold(f64::INFINITY, f64::min);
    let dasar = (0..m.n).filter(|&i| a[i] as f64 >= lo0).map(|i| m.z[i] - m.sz[i] as f64 / 2.0).fold(f64::INFINITY, f64::min);
    let bawah = bawah.unwrap_or(dasar);
    if !(bawah < atas) {
        return Err(format!("Tidak ada blok ≥ {} di bawah RL {}.", js::angka(lo0), fmt(atas)));
    }
    let h = s.tinggi.max(0.01);
    let n = ((atas - bawah) / h - 1e-6).ceil() as usize;
    let mut r = Rentang { flitch: n, ..Default::default() };
    let mut tanpa_sg = 0.0;
    for j in 0..n {
        let b = [js::r_fixed(atas - h * j as f64, 3), js::r_fixed(atas - h * (j + 1) as f64, 3)];
        match otomatis(&Hitung::baru(m, u, s, zix, b), l, off, zona, bidang(b), id) {
            Ok(o) => {
                r.n += o.n;
                r.isi += (o.n > 0) as usize;
                tanpa_sg += o.tanpa_sg;
            }
            // flitch tanpa ore: yang otomatis dari hitungan lama tidak berlaku lagi
            Err(e) if e.starts_with("Tidak ada") => l.retain(|g| !((g.otomatis || g.induk.is_some()) && g.milik(b))),
            Err(e) => return Err(e),
        }
        r.bawah = b[1];
        maju(j + 1, n);
    }
    r.pesan = format!("{} dig block di {} dari {n} flitch, RL {} – {}{}.", r.n, r.isi, fmt(atas), fmt(r.bawah), pesan_sg(tanpa_sg, lo0));
    Ok(r)
}
fn pesan_sg(vol: f64, lo0: f64) -> String {
    if vol > 0.0 { format!(" · {} m³ blok ≥ {} ber-SG 0: tonasenya nol", js::to_fixed(vol, 1), js::angka(lo0)) } else { String::new() }
}

/// Baris yang ikut dicetak / diekspor (`lyItems()` tanpa `all`)
pub fn dicetak<'a>(s: &Setelan, l: &[Garis], b: &'a [Butir]) -> Vec<&'a Butir> {
    b.iter().filter(|b| l[b.i].tampil && s.cetak.get(&l[b.i].kunci()) != Some(&false)).collect()
}
