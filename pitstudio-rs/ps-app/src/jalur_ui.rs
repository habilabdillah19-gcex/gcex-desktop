//! Cara gali "Tarik jalur alat" (a31): garis gerak alat digambar di 3D, simulasi kotak per jam (`ps_core::jalur`), permukaan
//! galian tiap periode, tabel armada, ekspor .csv / .str, dan "jadikan topografi baru".

use super::*;
use glam::{Mat4, Vec3};
use ps_core::jalur_alat::Letak;
use ps_core::jalur::{self, Baris, Desain, Rentang, Setelan, Simulasi, Tugas};

const SATUAN: [(&str, &str); 7] = [("h", "jam"), ("s", "shift"), ("d", "hari"), ("w", "minggu"), ("m", "bulan"), ("f", "flitch"), ("b", "bench")];
const LANTAI: [(&str, &str); 4] = [("des", "ikut desain pit"), ("rl", "RL tetap"), ("depth", "kedalaman dari topo"), ("none", "tanpa batas")];

/// hasil simulasi & susunan periodenya
pub struct Hasil {
    pub sim: Simulasi,
    pub r: Vec<Rentang>,
    pub baris: Vec<Baris>,
    ms: f64,
    /// grade × tonnage per jam (a36) dan kunci sumbernya; None = belum dihitung
    pub gt: Option<(String, Result<ps_core::gt_jalur::Laporan, String>)>,
    /// tugas saat dijalankan (nama & alat laporan)
    tugas: Vec<Tugas>,
}

pub struct JalurUi {
    pub aktif: bool,
    pub tugas: Vec<Tugas>,
    pub hasil: Option<Hasil>,
    /// lereng antar-kotak (°, 0 = mati)
    pub lereng: f64,
    satuan: String,
    pub pilih: Option<usize>,
    salin: usize,
    /// semua fase; isi fase aktif (`ph`) sedang dipegang `tugas`, `hasil`, dan batas fase
    pub fase: Vec<fase_ui::Fase>,
    pub ph: usize,
    /// Buka kunci sudah diperingatkan
    pub yakin: bool,
    pub muka: fase_ui::MukaUi,
    pub muka_pakai: bool,
    /// tugas yang jalur angkutnya sedang digambar
    angkut: usize,
    /// warna permukaan = kelas material blok terakhir yang tergali (bawaan: periode)
    pub warna_kelas: bool,
    /// lapisan "alat & DT" dan "jalur & batas"
    pub alat: bool,
    pub garis: bool,
    /// lapisan "permukaan" (false = topografi / pit seperti sebelum dijadwal) dan "kontur teras"
    pub tampil: bool,
    pub kontur: bool,
    /// titik label RL kontur teras yang sedang tampil
    rl: Vec<[f64; 3]>,
    /// letak alat periode terpilih: (periode, generasi jadwal), jam, letak
    letak: Option<((u32, u64), usize, Vec<Letak>)>,
    /// nomor tugas yang sudah dijalankan (a58): jalur baru boleh menimpanya
    pub sudah: Vec<f64>,
}

impl Default for JalurUi {
    fn default() -> Self {
        JalurUi { aktif: false, tugas: Vec::new(), hasil: None, lereng: 60.0, satuan: String::new(), pilih: None, salin: 3, fase: Vec::new(), ph: 0, yakin: false, muka: Default::default(), muka_pakai: false, angkut: 0, warna_kelas: false, alat: true, garis: true, tampil: true, kontur: true, rl: Vec::new(), letak: None, sudah: Vec::new() }
    }
}

impl App {
    /// jalur dari project (`sched.phs[ph].tasks`, format sama dengan HTML)
    pub(super) fn jl_buka(&mut self) {
        self.jl = Default::default();
        let Some(pj) = &self.pit else { return };
        let s = &pj["sched"];
        self.jl.aktif = pj["jadwal_native"]["jalur"].as_bool().unwrap_or(false);
        if let Some(v) = s["set"]["schlr"].as_str().and_then(|v| v.parse().ok()) {
            self.jl.lereng = v;
        }
        self.fs_buka();
        // tugas dari project dianggap sudah dijalankan
        self.jl.sudah = self.jl.fase.iter().flat_map(|f| &f.tugas).chain(&self.jl.tugas).filter(|q| q.on).map(|q| q.id).collect();
    }

    /// ditulis ke project (dipanggil `bt_simpan` sesudah `sched` ada)
    pub(super) fn jl_simpan(&self, pj: &mut serde_json::Value) {
        pj["jadwal_native"]["jalur"] = self.jl.aktif.into();
        self.fs_simpan(pj);
        pj["sched"]["set"]["schlr"] = self.jl.lereng.to_string().into();
        let id = self.jl.fase.iter().flat_map(|f| &f.tugas).chain(&self.jl.tugas).map(|t| t.id).fold(0.0, f64::max) + 1.0;
        if pj["sched"]["nid"].as_f64().is_none_or(|n| n < id) {
            pj["sched"]["nid"] = json!(id);
        }
    }

    /// armada jalur ("A1") = fleet jadwal ("Fleet A1")
    fn jl_grup(nm: &str) -> String {
        nm.trim_start_matches("Fleet ").trim().to_string()
    }

    fn jl_baru(&mut self, pts: &[[f64; 3]]) {
        let id = self.jl.tugas.iter().map(|t| t.id).fold(0.0, f64::max) + 1.0;
        let u = &self.bt.a.uk;
        let nm = format!("{} {id}", t("Jalur"));
        // jalur berikutnya mewarisi pengaturan jalur terakhir (schAdd)
        let mut b = self.jl.tugas.iter().rev().find(|t| t.jenis == "line").cloned().unwrap_or_else(|| Tugas {
            grp: Self::jl_grup(self.bt.a.fleet.first().map_or("A1", |f| &f.nm)),
            nb: (u.strip / u.kotak.max(0.1)).round().max(1.0),
            fl: (u.bench / u.lapis.max(0.1)).round().max(1.0),
            fm: "des".into(),
            ..Default::default()
        });
        (b.id, b.nm, b.pts, b.mbz, b.on) = (id, nm, pts.to_vec(), None, true);
        b.lain.remove("mbk");
        self.jl.tugas.push(b);
        self.jl.pilih = Some(self.jl.tugas.len() - 1);
    }

    /// jalur selesai digambar
    pub(super) fn jl_dig(&mut self, pts: &[[f64; 3]]) {
        if pts.len() < 2 {
            self.pesan = t("Jalur gali minimal 2 titik.").into();
            return;
        }
        // a58: yang belum dijalankan tidak boleh ditimpa (bench berikutnya baru ditarik sesudah Jalankan)
        let u = &self.bt.a.uk;
        let nb = self.jl.tugas.iter().rev().find(|t| t.jenis == "line").map_or((u.strip / u.kotak.max(0.1)).round().max(1.0), |t| t.nb);
        if !self.demo.aktif
            && let Some(q) = ps_core::kendali::bentrok(&self.jl.tugas, &|q| self.jl.sudah.contains(&q.id), false, pts, nb, u.kotak.max(0.1)) {
            self.pesan = tr!("⚠ Jalur ini menimpa {} yang belum dijalankan. Tekan ▶ Jalankan dulu, baru area itu bisa ditarik lagi (bench berikutnya).", q.nm);
            self.dig = Default::default();
            return;
        }
        self.jl_baru(pts);
        self.dig = Default::default();
        self.pesan = tr!("{} ditambahkan. Atur lebar dan lantainya, lalu ▶ Jalankan.", self.jl.tugas.last().unwrap().nm);
    }

    /// jalur angkut selesai digambar: berlaku untuk semua jalur gali armada itu
    pub(super) fn jl_angkut(&mut self, pts: &[[f64; 3]]) {
        let mut p: Vec<[f64; 3]> = Vec::new();
        for q in pts {
            if p.last().is_none_or(|a| (a[0] - q[0]).hypot(a[1] - q[1]) > 0.5) {
                p.push(*q);
            }
        }
        if p.len() < 2 {
            self.pesan = t("Jalur angkut minimal 2 titik.").into();
            return;
        }
        self.dig = Default::default();
        let Some(q) = self.jl.tugas.get(self.jl.angkut) else { return };
        self.pesan = tr!("Jalur angkut {}: {} m. Klik ▶ Jalankan untuk menghitung ulang DT.", q.nm, angka(jalur::panjang(&p), 0));
        self.jl_pasang_angkut(self.jl.angkut, Some(p));
    }

    fn jl_pasang_angkut(&mut self, i: usize, p: Option<Vec<[f64; 3]>>) {
        let (grp, garis) = (self.jl.tugas[i].grp.clone(), self.jl.tugas[i].jenis == "line");
        for (k, q) in self.jl.tugas.iter_mut().enumerate() {
            if k == i || (garis && q.jenis == "line" && q.grp == grp) {
                q.hr = p.clone();
            }
        }
    }

    fn jl_topo_z(&self, x: f64, y: f64) -> f64 {
        match &self.pf.hasil {
            Some(p) => p.topo_z(x, y),
            None => self.permukaan.as_ref().and_then(|t| t.z(x, y)).unwrap_or(f64::NAN),
        }
    }

    /// excavator & DT pada periode terpilih; false = tidak ada yang digambar
    pub(super) fn jl_animasi(&mut self, ctx: &egui::Context) -> bool {
        let sp = self.tampil.sampai_periode;
        if !(self.jl_tampil() && self.jl.alat) {
            return false;
        }
        let Some(h) = &self.jl.hasil else { return false };
        let kunci = (sp, self.gen_jadwal);
        if self.jl.letak.as_ref().is_none_or(|l| l.0 != kunci) {
            let Some(jam) = h.r.get(sp as usize - 1).map(|r| r.b) else { return false };
            let l = h.sim.letak(jam, &h.sim.permukaan(Some(jam)), &h.tugas);
            self.jl.letak = Some((kunci, jam, l));
        }
        let Some((_, jam, letak)) = &self.jl.letak else { return false };
        let o = self.proyek.pusat();
        let dtk = ctx.input(|i| i.time);
        let m = |p: [f64; 3], a: f64| Mat4::from_translation(Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32)) * Mat4::from_rotation_z(a as f32);
        let mut v = Vec::with_capacity(40_000);
        let ayun = if self.putar { (dtk / 0.35).sin() as f32 * 0.5 } else { 0.25 };
        for a in letak {
            for e in &a.ex {
                alat::excavator(&mut v, m([e[0], e[1], e[2]], e[3]), a.l as f32, ayun, 0.0, plc_rgb(a.armada));
            }
            let l = ps_core::jalur_alat::panjang_dt(&h.tugas[a.tugas]) as f32;
            for e in &a.dt {
                alat::truk(&mut v, m([e[0], e[1], e[2]], e[3]), l, true, 0.0);
            }
        }
        let dt = h.sim.dt_angkut(*jam, letak, &h.tugas, dtk * self.alat_spd as f64, &|x, y| self.jl_topo_z(x, y));
        for d in &dt {
            alat::truk(&mut v, m(d.p, d.sudut), d.l as f32, d.isi, d.jungkit as f32);
        }
        self.din = Arc::new(v);
        if !dt.is_empty() || self.putar {
            ctx.request_repaint();
        }
        true
    }

    pub(super) fn jl_jalankan(&mut self) {
        if self.pf.jalan.is_some() {
            self.pesan = t("Tunggu pit selesai dibuat dulu.").into();
            return;
        }
        let dasar = self.topo_aktif();
        if let Some(f) = self.jl.fase.get_mut(self.jl.ph) {
            f.dasar = Some(dasar);
        }
        self.jl.muka = Default::default();
        match self.jl_hitung() {
            Err(e) => self.pesan = format!("⚠ {e}"),
            Ok(h) => {
                self.pesan = tr!("Jalur alat: {} BCM · {} jam kerja{}.", angka(h.sim.vtot, 0), h.sim.np, if h.sim.warn.is_empty() { String::new() } else { format!(" · ⚠ {}", h.sim.warn.join(" · ")) });
                self.jl.hasil = Some(h);
                let on: Vec<f64> = self.jl.tugas.iter().filter(|q| q.on).map(|q| q.id).collect();
                self.jl.sudah.extend(on);
                self.jl_gt();
                self.jl_periode();
                self.lini = true;
            }
        }
    }

    /// grade × tonnage jadwal jalur dihitung ulang bila block model, aturan kadar, atau topografi berganti
    pub(super) fn jl_gt(&mut self) {
        self.lapbm_permukaan();
        let Some(m) = self.lapisan.iter().find(|l| l.bm.is_some()) else {
            if let Some(h) = &mut self.jl.hasil {
                h.gt = None;
            }
            return;
        };
        let a = self.b3_aturan(m.bm.as_ref().expect("bm"));
        let Some(h) = &mut self.jl.hasil else { return };
        let kunci = format!("{}|{}|{a:?}", m.nama, self.lap_bm.kunci_pub());
        if h.gt.as_ref().is_some_and(|g| g.0 == kunci) {
            return;
        }
        let r = match self.lap_bm.topo.as_ref() {
            Some(t) => ps_core::gt_jalur::hitung(m.bm.as_ref().expect("bm"), &h.sim, &t.raster, &a),
            None => Err(t("Muat topografi dulu.").into()),
        };
        h.gt = Some((kunci, r));
        self.kotor |= self.jl.warna_kelas;
    }

    /// `schElev` (a39): seluruh batas fase digali lapis demi lapis, laporan per bench
    pub(super) fn jl_turun(&mut self) {
        if self.bt.bnd.len() < 3 {
            self.pesan = t("Gambar Batas fase dulu (poligon area yang dijadwalkan), lalu tekan Hitung.").into();
            return;
        }
        self.jl_pilih_cara(true);
        let u = &self.bt.a.uk;
        let dz = u.bench.max(u.lapis);
        let milik = |q: &Tugas| q.lain.contains_key("_elev");
        let ada_jalur = self.jl.tugas.iter().any(|q| q.on && !milik(q));
        let i = self.jl.tugas.iter().position(milik);
        if ada_jalur {
            // jalur gali yang ada diikuti; hanya laporannya per bench
            if let Some(i) = i {
                self.jl.tugas[i].on = false;
            }
        } else {
            let id = i.map_or_else(|| self.jl.tugas.iter().map(|t| t.id).fold(0.0, f64::max) + 1.0, |i| self.jl.tugas[i].id);
            let des = self.pf.hasil.as_ref().map(|p| if p.staging { "stg" } else { "res" });
            let b: Vec<[f64; 3]> = self.bt.bnd.iter().map(|q| [q[0], q[1], 0.0]).collect();
            let mut q = ps_core::gt_jalur::tugas_area(id, &b, des, dz);
            q.lain.insert("_elev".into(), json!(1));
            match i {
                Some(i) => self.jl.tugas[i] = q,
                None => self.jl.tugas.push(q),
            }
        }
        self.jl.satuan = "b".into();
        self.jl.hasil = None;
        self.jl_jalankan();
        let Some(h) = &self.jl.hasil else { return };
        self.pesan = tr!("Turun per {} m: {} selang elevasi.", angka(dz, 1), h.r.len());
        if h.gt.is_some() {
            (self.lap_bm.per_periode, self.lap_bm.buka) = (true, true);
        } else {
            self.pesan.push(' ');
            self.pesan.push_str(t("Muat block model .mdl untuk kadar, tonase ore & SR."));
        }
        self.langkah = 4;
    }

    fn jl_hitung(&mut self) -> Result<Hasil, String> {
        let t0 = std::time::Instant::now();
        let bt = &mut self.bt;
        if !bt.bnd.is_empty() {
            bt.a.uk.sesuaikan(&bt.bnd);
        }
        for q in &mut self.jl.tugas {
            if let Some(f) = bt.a.fleet.iter().find(|f| Self::jl_grup(&f.nm) == q.grp)
                && let Some(u) = bt.a.unit.iter().find(|u| u.id == f.u)
            {
                q.pakai_unit(u);
                q.nu = f64::from(f.n);
            }
        }
        let u = &bt.a.uk;
        let a = Setelan {
            bx: u.kotak,
            by: u.kotak,
            h: u.lapis,
            az: u.az,
            tepi: u.tepi,
            sg: 2.5,
            shift: bt.a.kal.sh as f64,
            lereng: self.jl.lereng,
            off: self.jl.fase.get(self.jl.ph).map_or(0, |f| f.off),
            mulai: bt.a.kal.mulai(),
        };
        let p = self.pf.hasil.as_ref();
        let des: Vec<Desain> = p.into_iter().map(|p| Desain::dari_pit(p)).collect();
        let topo = |x: f64, y: f64| match p {
            Some(p) => p.topo_z(x, y),
            None => self.permukaan.as_ref().and_then(|t| t.z(x, y)).unwrap_or(f64::NAN),
        };
        let sim = jalur::jalankan(&self.jl.tugas, (bt.bnd.len() > 2).then_some(&bt.bnd[..]), &a, &topo, &des)?;
        if sim.np == 0 {
            return Err(sim.warn.first().cloned().unwrap_or_else(|| t("Tidak ada yang tergali: jalur sudah di bawah batas lantainya.").into()));
        }
        Ok(Hasil { sim, r: Vec::new(), baris: Vec::new(), gt: None, ms: t0.elapsed().as_secs_f64() * 1e3, tugas: self.jl.tugas.clone() })
    }

    /// susun periode tampilan menurut satuan waktu / flitch / bench
    pub(super) fn jl_periode(&mut self) {
        if self.jl.satuan.is_empty() {
            self.jl.satuan = match self.bt.a.kal.t.as_str() {
                "shift" => "s",
                "hari" => "d",
                "minggu" => "w",
                _ => "m",
            }
            .into();
        }
        let hb = self.bt.a.uk.bench;
        let Some(h) = &mut self.jl.hasil else { return };
        h.r = h.sim.rentang(&self.jl.satuan, hb);
        h.baris = h.sim.tabel(&h.r);
        let np = h.r.len() as u32;
        self.proyek.periode = h.r.iter().map(|r| Periode { lab: r.lab.clone(), ore: 0.0, n: 0, g: None, sr: None, meleset: false, pakai: None }).collect();
        self.tampil.sampai_periode = np;
        self.gen_jadwal += 1;
        self.ada_hasil = true;
        self.alat = false;
        self.kotor = true;
    }

    /// ganti cara gali: hasil cara lain dilepas (kedua hasil memakai lini waktu yang sama)
    fn jl_pilih_cara(&mut self, jalur: bool) {
        if jalur == self.jl.aktif {
            return;
        }
        self.jl.aktif = jalur;
        self.jl_lepas();
    }

    /// `rsSchAll` (a69): semua jalur, fase, urutan klik, kunci periode, cabang & hasil dibuang; batas area fase pertama tetap
    pub(super) fn jadwal_kosongkan(&mut self) {
        if self.jl.fase.iter().any(|f| f.kunci) && !front_ui::tanya(t("Ada fase yang sudah dikunci. Kosongkan semuanya?")) {
            return;
        }
        let bnd = match self.jl.fase.first() {
            Some(f) if self.jl.ph > 0 => f.bnd.clone(),
            _ => std::mem::take(&mut self.bt.bnd),
        };
        self.jl = JalurUi { aktif: self.jl.aktif, lereng: self.jl.lereng, satuan: std::mem::take(&mut self.jl.satuan), warna_kelas: self.jl.warna_kelas, fase: vec![fase_ui::Fase { nm: format!("{} 1", t("Fase")), ..Default::default() }], ..Default::default() };
        self.bt.bnd = bnd;
        self.bt.klik = Default::default();
        self.bt.cabang.clear();
        self.jl_lepas();
        self.pesan = t("Jadwal dikosongkan. Batas area tetap: mulai lagi dari langkah 3.").into();
    }

    /// ada jalur, urutan, atau hasil yang bisa dikosongkan
    pub(super) fn jadwal_ada(&self) -> bool {
        self.ada_hasil || !self.jl.tugas.is_empty() || self.jl.fase.len() > 1 || !self.bt.klik.antrean.is_empty() || !self.bt.klik.kunci.is_empty()
    }

    /// lepas hasil simulasi, jalur tetap
    pub(super) fn jl_lepas(&mut self) {
        self.jl.hasil = None;
        self.proyek.periode.clear();
        self.proyek.blok.iter_mut().for_each(|o| o.periode = 0);
        if let Some(j) = &mut self.jadwal {
            j.hasil = None;
        }
        self.tampil.sampai_periode = 0;
        (self.ada_hasil, self.lini, self.putar) = (false, false, false);
        self.kotor = true;
    }

    /// hasil jadwal jalur alat sedang tampil di 3D
    pub(super) fn jl_tampil(&self) -> bool {
        self.jl.aktif && self.jl.tampil && self.jl.hasil.is_some() && self.tampil.sampai_periode > 0
    }

    /// `schContour`: garis flitch (samar), garis bench (tegas), dan titik label RL permukaan periode terpilih
    pub(super) fn jl_kontur(&mut self, v: &mut Vec<f32>, o: [f64; 3]) {
        self.jl.rl.clear();
        if !(self.jl.kontur && self.jl_tampil()) {
            return;
        }
        let Some(h) = &self.jl.hasil else { return };
        let Some(r) = (self.tampil.sampai_periode as usize).checked_sub(1).and_then(|i| h.r.get(i)) else { return };
        let k = h.sim.kontur(&h.sim.permukaan(Some(r.b)), self.bt.a.uk.bench);
        for (l, c) in [(&k.flitch, 0x7d7a70), (&k.bench, 0x1a0f02)] {
            let c = ps_core::hex(c);
            for q in l.iter().flatten() {
                v.extend_from_slice(&[(q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2] + 0.35) as f32]);
                v.extend_from_slice(&c);
            }
        }
        self.jl.rl = k.label;
    }

    /// permukaan galian di 3D (true = topografi sudah digambar)
    pub(super) fn jl_mesh(&self, m: &mut Mesh, o: &[f64; 3]) -> bool {
        let (true, Some(h)) = (self.jl_tampil(), &self.jl.hasil) else { return false };
        let sp = self.tampil.sampai_periode as usize;
        let jam = sp.checked_sub(1).and_then(|i| h.r.get(i)).map(|r| r.b);
        // periode terakhir yang menyentuh kotak itu
        let mut per = vec![0usize; h.sim.first.len()];
        for (i, r) in h.r.iter().take(sp).enumerate() {
            h.sim.dc[r.a..=r.b].iter().flatten().for_each(|q| per[q.0 as usize] = i);
        }
        if sp == 0 {
            // topo awal: pit desain (bila ada) tampil seperti biasa
            return false;
        }
        let kls = h.gt.as_ref().and_then(|g| g.1.as_ref().ok()).filter(|_| self.jl.warna_kelas).zip(jam).map(|(g, j)| g.kelas_kotak(j, per.len()));
        let n = (h.r.len().max(2) - 1) as f32;
        let topo = |x: f64, y: f64| match &self.pf.hasil {
            Some(p) => p.topo_z(x, y),
            None => self.permukaan.as_ref().and_then(|t| t.z(x, y)).unwrap_or(f64::NAN),
        };
        h.sim.mesh(m, jam, self.permukaan.as_ref(), o, &topo, &|c| {
            match kls.as_ref().and_then(|k| k[c]) {
                Some(k) => ps_core::hex(if k < 0 { 0x9a8f80 } else { ps_core::bm3d::warna_utama(k as usize) }),
                None => ps_core::palet_periode(per[c] as f32 / n),
            }
        });
        self.permukaan.is_some()
    }

    /// buang segmen garis (2 titik × 6 angka) yang titik tengahnya di kotak yang sudah tergali
    pub(super) fn jl_potong_garis(&self, v: &mut Vec<f32>, o: [f64; 3]) {
        let Some(h) = &self.jl.hasil else { return };
        let Some(r) = (self.tampil.sampai_periode as usize).checked_sub(1).and_then(|i| h.r.get(i)) else { return };
        *v = v
            .chunks_exact(12)
            .filter(|q| {
                let c = h.sim.g.kotak((q[0] + q[6]) as f64 / 2.0 + o[0], (q[1] + q[7]) as f64 / 2.0 + o[1]);
                !c.and_then(|c| h.sim.first[c]).is_some_and(|f| f <= r.b)
            })
            .flatten()
            .copied()
            .collect();
    }

    fn jl_label(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        let mut ada: Vec<egui::Rect> = Vec::new();
        for q in &self.jl.rl {
            let Some(c) = ke(q[0], q[1], q[2] + 2.0) else { continue };
            let g = p.layout_no_wrap(format!("RL {}", ps_core::js::to_fixed(q[2], 1)), egui::FontId::proportional(11.0), Color32::from_rgb(0x3d, 0x26, 0x08));
            let r = egui::Rect::from_center_size(c, g.size() + Vec2::new(6.0, 2.0));
            if ada.iter().any(|a| a.intersects(r)) {
                continue;
            }
            p.rect_filled(r, 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 215));
            p.galley(r.min + Vec2::new(3.0, 1.0), g, tx());
            ada.push(r);
        }
    }

    /// garis jalur bernomor di atas 3D
    pub(super) fn jl_overlay(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        if !(self.jl.aktif && self.jl.garis && !self.lx.solo) {
            return;
        }
        self.jl_label(p, ke);
        // jalur angkut mengikuti permukaan topografi
        for h in self.jl.tugas.iter().filter(|q| q.on && q.hl).filter_map(|q| q.hr.as_ref()) {
            let l: Vec<egui::Pos2> = h
                .iter()
                .filter_map(|v| {
                    let z = self.jl_topo_z(v[0], v[1]);
                    ke(v[0], v[1], if z.is_finite() { z } else { v[2] } + 0.5)
                })
                .collect();
            p.add(egui::Shape::line(l, Stroke::new(2.5, Color32::from_rgb(0x2b, 0x8a, 0x3e))));
        }
        if !(self.ps_buka && self.langkah == 3) {
            return;
        }
        let mut grup: Vec<&str> = Vec::new();
        for (i, q) in self.jl.tugas.iter().enumerate().filter(|q| q.1.on) {
            let g = grup.iter().position(|g| *g == q.grp).unwrap_or_else(|| {
                grup.push(&q.grp);
                grup.len() - 1
            });
            let l: Vec<egui::Pos2> = q.pts.windows(2).flat_map(|w| (0..=8).map(move |k| [0, 1, 2].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k as f64 / 8.0))).filter_map(|v| ke(v[0], v[1], v[2] + 1.0)).collect();
            let c = plc(g);
            p.add(egui::Shape::line(l.clone(), Stroke::new(if self.jl.pilih == Some(i) { 4.0 } else { 2.0 }, c)));
            // arah gerak alat
            if let [.., a, b] = l[..] {
                p.arrow(a, (b - a).normalized() * 14.0, Stroke::new(2.0, c));
            }
            if let Some(a) = l.first() {
                let g = p.layout_no_wrap(format!("{} · {}", i + 1, q.grp), egui::FontId::proportional(12.0), Color32::WHITE);
                let r = egui::Rect::from_center_size(*a, g.size() + Vec2::new(8.0, 4.0));
                p.rect_filled(r, 3.0, c);
                p.galley(r.min + Vec2::new(4.0, 2.0), g, Color32::WHITE);
            }
        }
    }

    /// pilihan cara gali (langkah 3)
    pub(super) fn jl_cara(&mut self, ui: &mut egui::Ui) {
        let (mut jl, mut man) = (self.jl.aktif, self.bt.a.manual);
        ui.horizontal_wrapped(|ui| {
            ui.label(tebal(t("Cara gali")));
            for (k, m, n) in [(false, true, "Klik blok"), (false, false, "Otomatis"), (true, man, "Tarik jalur alat")] {
                if ui.selectable_label(jl == k && (k || man == m), t(n)).clicked() {
                    (jl, man) = (k, m);
                }
            }
        });
        self.bt.a.manual = man;
        self.jl_pilih_cara(jl);
    }

    /// langkah 3 bagian jalur: daftar jalur & Jalankan
    pub(super) fn jl_panel(&mut self, ui: &mut egui::Ui) {
        self.fs_panel(ui);
        if self.fs_terkunci() {
            return;
        }
        let gambar = self.dig.aktif == Some("jlr");
        let gbr_angkut = self.dig.aktif == Some("hrl");
        let (mut angkut, mut lepas) = (None, None);
        let fleet: Vec<String> = self.bt.a.fleet.iter().map(|f| Self::jl_grup(&f.nm)).collect();
        let kotak_m = self.bt.a.uk.kotak;
        let (mut mulai, mut jalan, mut hapus, mut naik, mut salin) = (false, false, None, None, None);
        let mut turun = false;
        let jl = &mut self.jl;
        Self::kartu(ui, |ui| {
            turun = ui
                .button(t("↓ Turun per bench"))
                .on_hover_text(t("Seluruh area di dalam Batas fase diturunkan lapis demi lapis sampai lantai desain; laporan grade × tonnage × SR tiap bench (tinggi bench = isian Blok tambang)"))
                .clicked();
            ui.label(tebal(t("Jalur gali")));
            ui.label(RichText::new(t("Tarik garis arah maju alat di 3D. Tiap fleet menggali jalurnya sesuai urutan daftar; beberapa fleet bekerja bersamaan.")).small().color(redup()));
            for (i, q) in jl.tugas.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut q.on, "");
                    if ui.selectable_label(jl.pilih == Some(i), format!("{}. {} · {}", i + 1, q.nm, q.grp)).clicked() {
                        jl.pilih = if jl.pilih == Some(i) { None } else { Some(i) };
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text(t("Hapus jalur")).clicked() {
                            hapus = Some(i);
                        }
                        if ui.add_enabled(i > 0, egui::Button::new("▲").small()).on_hover_text(t("Gali lebih dulu")).clicked() {
                            naik = Some(i);
                        }
                    });
                });
            }
            ui.horizontal(|ui| {
                if ui.selectable_label(gambar, if gambar { t("✓ Selesai menggambar") } else { t("+ Jalur gali") }).clicked() {
                    mulai = true;
                }
            });
        });
        if let Some((i, q)) = jl.pilih.and_then(|i| jl.tugas.get_mut(i).map(|q| (i, q))) {
            Self::kartu(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut q.nm).desired_width(110.0));
                    ui.label("Fleet");
                    egui::ComboBox::from_id_salt("jlgrp").width(60.0).selected_text(&q.grp).show_ui(ui, |ui| {
                        for f in &fleet {
                            ui.selectable_value(&mut q.grp, f.clone(), f);
                        }
                    });
                });
                if q.jenis == "line" {
                    ui.horizontal(|ui| {
                        ui.label(t("Lebar"));
                        ui.add(egui::DragValue::new(&mut q.nb).range(1.0..=100.0).speed(0.1).max_decimals(0));
                        ui.label(RichText::new(tr!("kotak = {} m", angka(q.nb * kotak_m, 1))).small().color(redup()));
                    });
                    ui.horizontal(|ui| {
                        ui.label(t("Lapis per lintasan"));
                        ui.add(egui::DragValue::new(&mut q.fl).range(1.0..=50.0).speed(0.1).max_decimals(0));
                        ui.label(t("jumlah lintasan"));
                        ui.add(egui::DragValue::new(&mut q.rep).range(1.0..=200.0).speed(0.1).max_decimals(0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(t("Urutan"));
                        ui.selectable_value(&mut q.ord, "lapis".into(), t("turun bersama")).on_hover_text(t("Semua jalur fleet digali satu lintasan dulu, baru turun ke lintasan berikutnya."));
                        ui.selectable_value(&mut q.ord, "jalur".into(), t("jalur demi jalur")).on_hover_text(t("Satu jalur dihabiskan dulu, baru pindah ke jalur berikutnya."));
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(t("Lantai"));
                    let nm = LANTAI.iter().find(|a| a.0 == q.fm).map_or("?", |a| t(a.1));
                    egui::ComboBox::from_id_salt("jlfm").width(140.0).selected_text(nm).show_ui(ui, |ui| {
                        for (v, n) in LANTAI {
                            ui.selectable_value(&mut q.fm, v.into(), t(n));
                        }
                    });
                    match q.fm.as_str() {
                        "rl" => {
                            ui.add(egui::DragValue::new(&mut q.fv).prefix("RL ").speed(0.5));
                        }
                        "depth" => {
                            ui.add(egui::DragValue::new(&mut q.fv).range(0.0..=1000.0).suffix(" m").speed(0.5));
                        }
                        _ => {}
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t("Mulai shift ke"));
                    ui.add(egui::DragValue::new(&mut q.start).range(1.0..=100000.0).speed(0.2).max_decimals(0));
                });
                ui.checkbox(&mut q.hl, t("Hitung alat angkut (DT)"));
                if q.hl {
                    let nm = jalur::DT.iter().find(|d| d.0 == q.hk).map_or("DT", |d| d.1);
                    egui::ComboBox::from_id_salt("jlhk").width(190.0).selected_text(nm).show_ui(ui, |ui| {
                        for (k, n, [hp, hv, vl, ve]) in jalur::DT {
                            if ui.selectable_label(q.hk == k, n).clicked() {
                                (q.hk, q.hp, q.hv, q.vl, q.ve) = (k.into(), hp, hv, vl, ve);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if let Some(h) = &q.hr {
                            ui.label(tr!("Jalur angkut {} m", angka(jalur::panjang(h), 0)));
                            if ui.small_button("×").on_hover_text(t("Hapus jalur angkut")).clicked() {
                                lepas = Some(i);
                            }
                        } else if ui.selectable_label(gbr_angkut, if gbr_angkut { t("✓ Selesai menggambar") } else { t("+ Gambar jalur angkut") }).on_hover_text(t("Mulai dari mulut pit atau ramp, berakhir di titik dump. Tanpa jalur, dipakai Jarak di bawah.")).clicked() {
                            angkut = Some(i);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(t("Jarak"));
                        ui.add_enabled(q.hr.is_none(), egui::DragValue::new(&mut q.hd).range(0.0..=50000.0).suffix(" m").speed(5.0));
                        ui.label(t("muatan"));
                        ui.add(egui::DragValue::new(&mut q.hp).range(1.0..=400.0).suffix(" t").speed(0.5));
                        ui.label(t("bak"));
                        ui.add(egui::DragValue::new(&mut q.hv).range(1.0..=300.0).suffix(" m³").speed(0.5));
                    });
                    ui.horizontal(|ui| {
                        ui.label(t("km/jam isi"));
                        ui.add(egui::DragValue::new(&mut q.vl).range(1.0..=80.0));
                        ui.label(t("kosong"));
                        ui.add(egui::DragValue::new(&mut q.ve).range(1.0..=80.0));
                        ui.label(t("jumlah DT"));
                        ui.add(egui::DragValue::new(&mut q.hn).range(0.0..=200.0).max_decimals(0).speed(0.1)).on_hover_text(t("0 = hitung kebutuhan saja; kurang dari kebutuhan = produksi gali ikut turun."));
                    });
                }
                if q.jenis == "line" {
                    ui.horizontal(|ui| {
                        ui.label(t("Salin sejajar"));
                        ui.add(egui::DragValue::new(&mut jl.salin).range(1..=50));
                        for (s, n) in [(-1.0, "◀ kiri"), (1.0, "kanan ▶")] {
                            if ui.button(t(n)).clicked() {
                                salin = Some((i, s));
                            }
                        }
                    });
                }
            });
        }
        Self::kartu(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(t("Lereng antar-kotak maks"));
                ui.add(egui::DragValue::new(&mut jl.lereng).range(0.0..=89.0).suffix("°")).on_hover_text(t("Kotak tetangga ikut digali bila beda tingginya melebihi sudut ini. 0 = mati."));
            });
            ui.horizontal(|ui| {
                let b = egui::Button::new(tebal(t("▶ Jalankan")).color(Color32::WHITE)).fill(pri()).min_size(Vec2::new(110.0, 26.0));
                jalan = ui.add_enabled(!jl.tugas.is_empty(), b).on_disabled_hover_text(t("Belum ada jalur gali: tarik garis jalur alat di 3D dulu.")).clicked();
                if let Some(h) = &jl.hasil {
                    ui.label(RichText::new(tr!("dihitung dalam {} ms", angka(h.ms, 0))).small().color(redup()));
                }
            });
        });
        if let Some(i) = lepas {
            self.jl_pasang_angkut(i, None);
        }
        if let Some(i) = angkut {
            if gbr_angkut {
                self.dig_selesai();
            } else {
                self.jl.angkut = i;
                self.dig_mulai("hrl");
            }
        }
        let jl = &mut self.jl;
        if let Some(i) = hapus {
            jl.tugas.remove(i);
            jl.pilih = None;
        }
        if let Some(i) = naik {
            jl.tugas.swap(i, i - 1);
            jl.pilih = Some(i - 1);
        }
        if let Some((i, s)) = salin {
            let id = jl.tugas.iter().map(|t| t.id).fold(0.0, f64::max);
            let mut c = jalur::sejajar(&jl.tugas[i], jl.salin, s, kotak_m);
            c.iter_mut().enumerate().for_each(|(k, c)| c.id = id + 1.0 + k as f64);
            jl.tugas.splice(i + 1..i + 1, c);
        }
        if mulai {
            if gambar { self.dig_selesai() } else { self.dig_mulai("jlr") }
        }
        if turun {
            self.jl_turun();
            return;
        }
        if jalan {
            self.jl_jalankan();
        }
    }

    /// langkah 4: armada, tabel periode dan ekspor
    pub(super) fn jl_hasil(&mut self, ui: &mut egui::Ui) {
        self.fs_panel(ui);
        self.jl_gt();
        let mut st = self.jl.satuan.clone();
        let Some(h) = &self.jl.hasil else { return };
        let sp = self.tampil.sampai_periode as usize;
        let (mut aksi, mut warna) = (0, self.jl.warna_kelas);
        let mut ke = None;
        Self::kartu(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tebal(t("Periode per")));
                egui::ComboBox::from_id_salt("jlun").width(80.0).selected_text(SATUAN.iter().find(|a| a.0 == st).map_or("?", |a| t(a.1))).show_ui(ui, |ui| {
                    for (v, n) in SATUAN {
                        ui.selectable_value(&mut st, v.into(), t(n));
                    }
                });
                if ui.selectable_label(self.lini, t("lini waktu")).clicked() {
                    aksi = 5;
                }
            });
            for (k, s) in h.sim.ts.iter().enumerate() {
                let sel = s.done.map_or("–".into(), |p| jalur::label(&h.sim.a, p, false));
                ui.horizontal_wrapped(|ui| {
                    ui.label(tebal(&s.nm).color(plc(k)));
                    ui.label(tr!("{} BCM · selesai {}", angka(s.vol, 0), sel));
                    let dt = h.sim.hd.iter().zip(&h.sim.vv).filter(|q| q.1[k] > 0.0).filter_map(|q| q.0[k]);
                    let (n, f) = dt.fold((0.0f64, 1.0f64), |(n, f), d| (n.max(d.need), f.min(d.f)));
                    if n > 0.0 {
                        ui.label(tr!("· perlu {} DT", n));
                        if f < 1.0 {
                            ui.colored_label(BURUK, tr!("DT kurang: gali {}%", angka(f * 100.0, 0)));
                        }
                    }
                });
                if s.garis && s.tugas.len() > 1 {
                    for (r, &ti) in s.rinci.iter().zip(&s.tugas) {
                        ui.label(RichText::new(format!("    {}: {} BCM", h.tugas[ti].nm, angka(r.0, 0))).small().color(redup()));
                    }
                }
            }
            h.sim.warn.iter().for_each(|w| {
                ui.colored_label(BURUK, format!("⚠ {w}"));
            });
        });
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Grade × tonnage")));
            match &h.gt {
                None => drop(ui.small(RichText::new(t("Muat block model .mdl untuk kadar, tonase ore & SR.")).color(redup()))),
                Some((_, Err(e))) => drop(ui.colored_label(BURUK, super::fase_ui::t_teks(e))),
                Some((_, Ok(_))) => {
                    ui.horizontal(|ui| {
                        if ui.button(t("Laporan & grafik")).on_hover_text(t("Jendela besar: ringkasan, grafik ton & kadar per periode, tabel lengkap")).clicked() {
                            aksi = 6;
                        }
                        if ui.checkbox(&mut warna, t("warna kelas material")).on_hover_text(t("Permukaan diwarnai menurut kelas blok terakhir yang tergali")).changed() {
                            aksi = 7;
                        }
                    });
                }
            }
        });
        Self::kartu(ui, |ui| {
            egui::ScrollArea::both().auto_shrink([false, true]).max_height(260.0).show(ui, |ui| {
                egui::Grid::new("jltab").striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
                    ui.label(tebal(t("Periode")).size(11.0));
                    h.sim.ts.iter().for_each(|s| {
                        ui.label(tebal(&s.nm).size(11.0));
                    });
                    ui.label(tebal(t("Total BCM")).size(11.0));
                    ui.label(tebal(t("Kumulatif")).size(11.0));
                    ui.end_row();
                    for (i, b) in h.baris.iter().enumerate() {
                        if ui.selectable_label(sp == i + 1, &b.r.lab).clicked() {
                            ke = Some(i as u32 + 1);
                        }
                        b.v.iter().for_each(|v| {
                            ui.label(if *v > 0.0 { angka(*v, 0) } else { String::new() });
                        });
                        ui.label(tebal(angka(b.tot, 0)));
                        ui.label(angka(b.cum, 0));
                        ui.end_row();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for (n, nm, tip) in [
                    (1, "⇩ CSV", "Volume per periode dan per fleet (.csv)"),
                    (2, "⇩ .str periode ini", "Permukaan sesudah periode terpilih, titik per kotak (.str Surpac)"),
                    (3, "⇩ .str semua", "Permukaan tiap periode, satu nomor string per periode (.str Surpac)"),
                    (4, "Jadikan topografi baru", "Permukaan sesudah periode terpilih menjadi lapisan topografi baru; topografi lama dimatikan"),
                ] {
                    if ui.add_enabled(sp > 0 || n == 1 || n == 3, egui::Button::new(t(nm))).on_hover_text(t(tip)).clicked() {
                        aksi = n;
                    }
                }
            });
        });
        self.mk_panel(ui);
        if st != self.jl.satuan {
            self.jl.satuan = st;
            self.jl_periode();
        } else if let Some(p) = ke {
            self.tampil.sampai_periode = p;
            self.kotor = true;
        }
        match aksi {
            4 => self.jl_topo(),
            5 => self.lini = !self.lini,
            6 => (self.lap_bm.per_periode, self.lap_bm.buka) = (true, true),
            7 => (self.jl.warna_kelas, self.kotor) = (warna, true),
            1..=3 => self.jl_ekspor(aksi, None),
            _ => {}
        }
    }

    pub(super) fn jl_ekspor(&mut self, n: u8, ke: Option<std::path::PathBuf>) {
        let Some(h) = &self.jl.hasil else { return };
        let sp = self.tampil.sampai_periode as usize;
        let kini = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64 / 86400);
        let (y, m, d) = ps_core::bentuk_blok::tanggal(kini);
        let tgl = format!("{d:02}/{m:02}/{y}");
        let (nama, isi) = match n {
            1 => ("pit_schedule_volume.csv".to_string(), format!("\u{feff}{}", h.sim.csv(&h.r, &h.tugas))),
            2 => {
                let Some(r) = sp.checked_sub(1).and_then(|i| h.r.get(i)) else { return };
                (format!("pit_schedule_P{}.str", r.b + 1), h.sim.str(r.b, None, &tgl))
            }
            _ => ("pit_schedule_semua_periode.str".to_string(), h.sim.str(0, Some(&h.r), &tgl)),
        };
        let ext = if n == 1 { "csv" } else { "str" };
        let Some(path) = ke.or_else(|| rfd::FileDialog::new().add_filter(ext, &[ext]).set_file_name(&nama).save_file()) else { return };
        self.pesan = match std::fs::write(&path, isi) {
            Ok(()) => tr!("Disimpan: {}", path.display()),
            Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
        };
    }

    /// `schToTopo`: permukaan periode terpilih = lapisan topografi baru
    fn jl_topo(&mut self) {
        let Some(h) = &self.jl.hasil else { return };
        let Some(r) = (self.tampil.sampai_periode as usize).checked_sub(1).and_then(|i| h.r.get(i)) else { return };
        let (p, nama) = (r.b, format!("Schedule {}", r.lab.replace('·', "-")));
        if self.jl_topo_baru(p, &nama) {
            self.jl_lepas();
            self.pesan = tr!("Lapisan topografi baru ditambahkan: {}. Topografi lama dimatikan.", nama);
        }
    }

    /// lapisan topografi baru dari permukaan sesudah jam `p`; hanya lapisan itu yang menyala
    pub(super) fn jl_topo_baru(&mut self, p: usize, nama: &str) -> bool {
        if self.pf.jalan.is_some() {
            self.pesan = t("Tunggu pit selesai dibuat dulu.").into();
            return false;
        }
        let Some(h) = &self.jl.hasil else { return false };
        let lama: Vec<Vec<[f64; 3]>> = self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo && l.tampil).flat_map(|l| l.garis.iter().cloned()).collect();
        let s = ps_core::proyek_pit::SetString { nama: nama.to_string(), l: h.sim.topografi(p, &lama), tampil: false, ..Default::default() };
        self.lapisan.push(impor::Lapisan::dari_string(impor::Jenis::Topo, &s, None));
        // pit yang ada dipotong ulang oleh topografi baru
        self.topo_pakai(&[nama.to_string()]);
        true
    }

    /// kait uji `jalur=x,y/x,y+x,y/x,y` pada `PITSTUDIO_BLOK`
    pub(super) fn jl_kait(&mut self, v: &str) {
        self.jl_pilih_cara(true);
        self.langkah = 3;
        for g in v.split('+') {
            let pts: Vec<[f64; 3]> = g
                .split('/')
                .filter_map(|q| {
                    let (x, y) = q.split_once(',')?;
                    let (x, y) = (x.parse().ok()?, y.parse().ok()?);
                    Some([x, y, self.pf.hasil.as_ref().map_or(0.0, |p| p.topo_z(x, y))])
                })
                .collect();
            self.jl_baru(&pts);
        }
        self.jl_jalankan();
    }

    /// kait uji `angkut=x,y/x,y`: jalur angkut armada jalur pertama
    pub(super) fn jl_kait_angkut(&mut self, v: &str) {
        let p: Vec<[f64; 3]> = v
            .split('/')
            .filter_map(|q| q.split_once(','))
            .filter_map(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
            .map(|(x, y)| [x, y, self.jl_topo_z(x, y)])
            .collect();
        if self.jl.tugas.is_empty() {
            return;
        }
        (self.jl.tugas[0].hl, self.jl.pilih, self.jl.angkut) = (true, Some(0), 0);
        self.jl_angkut(&p);
        self.jl_jalankan();
        self.langkah = 3;
    }
}
