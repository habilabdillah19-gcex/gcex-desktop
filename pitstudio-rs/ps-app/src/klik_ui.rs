//! Menu klik kanan (a90), Ukur di 3D, sayat tampilan di RL, dan daftar pintasan (a91) — Pit Studio HTML 0.1.45.
//! Klik kanan TANPA seret membuka menu sesuai yang diklik dan mode yang aktif; seret kanan tetap menggeser pandangan.
use super::*;
use ps_core::desain::manual::Op;

type P3 = [f64; 3];

/// string di bawah kursor
#[derive(Clone)]
pub struct Kena {
    pub nm: String,
    pub p: Vec<P3>,
}

#[derive(Default)]
pub struct KkUi {
    titik: Option<P3>,
    kena: Option<Kena>,
    /// sayat TAMPILAN di RL: semua di atas RL + 0,5 m disembunyikan sampai dilepas
    pub clip: Option<f64>,
    /// Ukur di 3D: titik yang sudah diklik (≤ 2)
    pub ukur: Option<Vec<P3>>,
    pub tanda: Option<P3>,
    pub pintasan: bool,
}

/// `kkStrInfo`: (panjang, RL min, RL maks, luas); string tertutup = titik akhir sama dengan titik awal
pub(crate) fn info(p: &[P3]) -> (f64, f64, f64, f64) {
    let (mut len, mut z0, mut z1, mut a) = (0.0, f64::MAX, f64::MIN, 0.0);
    for (i, q) in p.iter().enumerate() {
        let r = p[(i + 1) % p.len()];
        if i + 1 < p.len() {
            len += (r[0] - q[0]).hypot(r[1] - q[1]);
        }
        a += q[0] * r[1] - r[0] * q[1];
        if q[2].is_finite() {
            z0 = z0.min(q[2]);
            z1 = z1.max(q[2]);
        }
    }
    (len, z0, z1, (a / 2.0).abs())
}

/// titik penutup ditambahkan bila string belum tertutup (`kkStrTxt` / `kkDxfTxt` selalu menulis poligon tertutup)
fn buka(p: &[P3]) -> &[P3] {
    if p.len() > 3 && p[0] == p[p.len() - 1] { &p[..p.len() - 1] } else { p }
}

/// `kkStrTxt`: satu string Surpac
pub(crate) fn teks_str(p: &[P3], tutup: bool, nm: &str, tgl: &str) -> String {
    let f = |v: f64| ps_core::js::to_fixed(v, 3);
    let q = if tutup { buka(p) } else { p };
    let mut s = format!("{nm}, {tgl}, , ekspor Pit Studio\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n");
    for v in q.iter().chain(q.first().filter(|_| tutup)) {
        s += &format!("1, {}, {}, {}, \r\n", f(v[1]), f(v[0]), f(if v[2].is_finite() { v[2] } else { 0.0 }));
    }
    s + "0, 0.000, 0.000, 0.000,\r\n0, 0.000, 0.000, 0.000, END\r\n"
}

/// `kkDxfTxt`: satu POLYLINE 3D
pub(crate) fn teks_dxf(p: &[P3], tutup: bool) -> String {
    let f = |v: f64| ps_core::js::to_fixed(v, 3);
    let q = if tutup { buka(p) } else { p };
    let mut l: Vec<String> = ["0", "SECTION", "2", "ENTITIES", "0", "POLYLINE", "8", "PIT_STUDIO", "66", "1", "70", if tutup { "9" } else { "8" }].map(String::from).to_vec();
    for v in q {
        l.extend(["0", "VERTEX", "8", "PIT_STUDIO", "10"].map(String::from));
        l.extend([f(v[0]), "20".into(), f(v[1]), "30".into(), f(if v[2].is_finite() { v[2] } else { 0.0 }), "70".into(), "32".into()]);
    }
    l.extend(["0", "SEQEND", "0", "ENDSEC", "0", "EOF"].map(String::from));
    l.join("\r\n") + "\r\n"
}

/// a91 `PK`: pintasan yang benar-benar ada di aplikasi ini
const PINTASAN: [(&str, &[(&str, &str)]); 6] = [
    (
        "Tetikus di 3D",
        &[
            ("Seret kiri", "Putar pandangan"),
            ("Gulir", "Perbesar / perkecil"),
            ("Seret kanan / tengah", "Geser pandangan"),
            ("Klik kanan (tanpa seret)", "Menu cepat sesuai yang diklik: string, titik, mode yang aktif"),
            ("Klik ganda", "Selesai mendigit (poligon / garis)"),
        ],
    ),
    ("Mendigit (bentuk awal, batas laporan, jadwal, trim)", &[("Enter", "Selesai"), ("Backspace", "Hapus titik terakhir"), ("Esc", "Batal"), ("Shift", "Kunci sudut dibalik sementara")]),
    ("Bench demi bench", &[("Enter", "Terima bench ini & lanjut"), ("Backspace", "Batalkan bench terakhir"), ("R", "Balik arah jalan"), ("S", "Klik titik switchback")]),
    (
        "Edit pit",
        &[
            ("Ctrl + Z", "Urungkan"),
            ("Ctrl + Y", "Ulangi"),
            ("Shift / Ctrl + klik", "Tambah / lepas string dari pilihan"),
            ("Delete", "Hapus titik / ruas / string terpilih"),
            ("I", "Sisip titik"),
            ("B", "Putus string di titik terpilih"),
            ("S", "Snap ke titik string terdekat"),
            ("J", "Sambung ujung A ke ujung B"),
            ("Esc", "Lepas pilihan / hentikan alat"),
        ],
    ),
    ("Sayatan 2D", &[("Klik kanan", "Salin E / N / RL · tandai di 3D · ukur · PNG · CSV"), ("Esc", "Batal memilih garis sayatan")]),
    ("Lain-lain", &[("F1", "Daftar pintasan ini"), ("Esc", "Hentikan Ukur · hentikan Demo"), ("Klik kanan di Project tree", "Tampilkan hanya ini · tampilkan semua · zoom · hapus")]),
];

impl App {
    fn kk_layar(&self, rect: egui::Rect, vp: Mat4) -> impl Fn(P3) -> Option<egui::Pos2> + use<> {
        let o = self.proyek.pusat();
        move |p: P3| {
            let c = vp * Vec4::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32, 1.0);
            (c.w > 1e-6).then(|| egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        }
    }

    /// titik dunia di bawah posisi layar `m` (permukaan yang tampil; bila tidak kena: bidang RL tengah)
    pub(super) fn kk_titik(&self, m: egui::Pos2, rect: egui::Rect, vp: Mat4) -> Option<P3> {
        let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
        let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
        let inv = vp.inverse();
        let (a, b) = (inv * Vec4::new(nx, ny, 0.0, 1.0), inv * Vec4::new(nx, ny, 1.0, 1.0));
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        let arah = (b - a).normalize();
        let o = self.proyek.pusat();
        // sayat tampilan: bagian di atas bidang tidak terlihat → titik di bidang bila permukaan kena di atasnya
        let bidang = |zl: f32| (arah.z.abs() > 1e-6).then(|| (zl - a.z) / arah.z).filter(|&v| v > 0.0);
        let jt = match (raycast(&self.mesh, a, arah), self.kk.clip) {
            (Some(h), Some(z)) if (a + arah * h.1).z as f64 + o[2] > z + 0.5 => bidang((z - o[2]) as f32),
            (Some(h), _) => Some(h.1),
            _ => bidang(0.0),
        }?;
        let q = a + arah * jt;
        Some([q.x as f64 + o[0], q.y as f64 + o[1], q.z as f64 + o[2]])
    }

    /// string pit / desain impor terdekat ≤ 7 px dari `m`
    fn kk_string(&self, m: egui::Pos2, rect: egui::Rect, vp: Mat4) -> Option<Kena> {
        let ke = self.kk_layar(rect, vp);
        let cari = |l: &[Vec<P3>]| crate::manual_ui::ruas_terdekat(l, m, 7.0, &ke, None).map(|r| l[r.0].clone());
        if self.et.aktif {
            return cari(&self.et.s).map(|p| Kena { nm: "String".into(), p });
        }
        if self.lapis_string
            && let Some(h) = &self.pf.hasil
        {
            let l: Vec<Vec<P3>> = h.hasil.s.iter().chain(&h.day).map(|s| s.pts.clone()).collect();
            if let Some(p) = cari(&l) {
                return Some(Kena { nm: "String".into(), p });
            }
        }
        self.lapisan
            .iter()
            .filter(|l| l.jenis == impor::Jenis::Desain && l.tampil)
            .find_map(|l| crate::manual_ui::ruas_terdekat(&l.garis, m, 7.0, &ke, None).map(|r| Kena { nm: format!("String {}", l.sn.get(r.0).copied().unwrap_or(0)), p: l.garis[r.0].clone() }))
    }

    /// kamera digeser sehingga `p` di tengah (arah & jarak tetap)
    pub(super) fn kk_pusat(&mut self, p: P3) {
        let o = self.proyek.pusat();
        self.kam.target = Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32);
    }

    pub(super) fn kk_salin(&mut self, ctx: &egui::Context, p: P3) {
        let f = |v: f64| ps_core::js::to_fixed(v, 3);
        let s = format!("{}, {}, {}", f(p[0]), f(p[1]), f(p[2]));
        ctx.copy_text(s.clone());
        self.pesan = tr!("Koordinat disalin (E, N, RL): {}", s);
    }

    pub(super) fn ukur_3d(&mut self, on: bool) {
        self.kk.ukur = on.then(Vec::new);
        if on {
            self.dig_batal();
            self.hr.ambil = None;
            self.ct.pilih = false;
            self.ct_edit(false);
            self.say.pilih = 0;
            self.pesan = t("Ukur: klik dua titik di 3D. Klik ketiga = mulai lagi · Esc = selesai.").into();
        }
    }

    /// klik kiri di 3D saat Ukur aktif; true = dipakai
    pub(super) fn ukur_klik(&mut self, m: egui::Pos2, rect: egui::Rect, vp: Mat4) -> bool {
        if self.kk.ukur.is_none() {
            return false;
        }
        if let (Some(p), Some(u)) = (self.kk_titik(m, rect, vp), self.kk.ukur.as_mut()) {
            if u.len() >= 2 {
                u.clear();
            }
            u.push(p);
            if let [a, b] = u[..] {
                self.pesan = ps_core::sayatan::uk_text(a, b).teks;
            }
        }
        true
    }

    /// Batas laporan block model dari 3D: `luar` None = poligon digit (sisi tetap), Some(sisi) = jadikan satu-satunya batas.
    pub(super) fn kk_batas(&mut self, nm: String, p: Vec<[f64; 2]>, luar: Option<bool>) {
        self.lap_bm.poli = None;
        if let Some(l) = luar {
            self.lap_bm.luar = l;
        }
        self.lap_bm.bebas = vec![(nm, p)];
        self.kk_laporan();
    }

    fn kk_laporan(&mut self) {
        let Some(i) = self.lapisan.iter().position(|l| l.bm.is_some()) else { return };
        self.pilih = Pilih::Lapisan(i);
        self.lap_bm.tanpa_desain = self.b3_desain().is_empty();
        self.hitung_lapbm(i);
        self.lap_bm.buka = true;
    }

    /// Menu klik kanan 3D (`kkCanvas`).
    pub(super) fn kk_menu(&mut self, resp: &egui::Response, rect: egui::Rect, vp: Mat4) {
        if resp.secondary_clicked()
            && let Some(m) = resp.interact_pointer_pos()
        {
            self.kk.titik = self.kk_titik(m, rect, vp);
            self.kk.kena = self.kk_string(m, rect, vp);
        }
        let r = resp.clone();
        r.context_menu(|ui| {
            ui.set_min_width(230.0);
            self.kk_isi(ui, rect);
        });
        self.kk_kait(resp, rect, vp);
    }

    /// Kait uji `PITSTUDIO_KK` = `fx,fy` (menu di posisi pecahan layar) · `ukur=fx,fy,fx,fy` · `clip` · `pintasan`, dipisah `;`
    fn kk_kait(&mut self, resp: &egui::Response, rect: egui::Rect, vp: Mat4) {
        let Ok(v) = std::env::var("PITSTUDIO_KK") else { return };
        if self.pf.jalan.is_some() || self.mesh.pos.is_empty() {
            return;
        }
        let di = |x: f32, y: f32| rect.min + Vec2::new(x * rect.width(), y * rect.height());
        for c in v.split(';') {
            let q: Vec<f32> = c.trim_start_matches("ukur=").split(',').filter_map(|x| x.parse().ok()).collect();
            match q[..] {
                [a, b, c2, d] => self.kk.ukur = Some([di(a, b), di(c2, d)].iter().filter_map(|m| self.kk_titik(*m, rect, vp)).collect()),
                [a, b] => {
                    let m = di(a, b);
                    (self.kk.titik, self.kk.kena) = (self.kk_titik(m, rect, vp), self.kk_string(m, rect, vp));
                    egui::Area::new(egui::Id::unique("kk_uji")).fixed_pos(m).order(egui::Order::Foreground).show(&resp.ctx, |ui| {
                        Frame::popup(ui.style()).show(ui, |ui| self.kk_isi(ui, rect));
                    });
                }
                _ if c == "clip" && self.kk.clip.is_none() => self.kk.clip = self.kk_titik(di(0.5, 0.5), rect, vp).map(|p| p[2] + 40.0),
                _ if c == "pintasan" => self.kk.pintasan = true,
                _ => {}
            }
        }
    }

    fn kk_isi(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let b = |ui: &mut egui::Ui, on: bool, nm: &str, kb: &str| {
            let k = ui.add_enabled(on, egui::Button::new(nm).shortcut_text(kb)).clicked();
            if k {
                ui.close();
            }
            k
        };
        // 1. sedang mendigit / memilih: menu khusus mode itu saja
        if self.dig.aktif.is_some() {
            let n = self.dig.pts.len();
            ui.label(tebal(tr!("Digit · {} titik", n)));
            if b(ui, n >= 1, t("Selesai"), "Enter") {
                self.dig_selesai();
            }
            if b(ui, n > 0, t("Hapus titik terakhir"), "Backspace") {
                self.dig.pts.pop();
            }
            if b(ui, true, t("Batal"), "Esc") {
                self.dig_batal();
            }
            if let Some(z) = self.dig_rl_sayat() {
                ui.separator();
                let nm = z.map_or(t("Sayat di RL (isi RL dulu)").to_string(), |z| tr!("Sayat di RL {}", angka(z, 1)));
                if ui.add_enabled(z.is_some(), egui::Button::selectable(self.dga.sayat, nm)).clicked() {
                    self.dga.sayat = !self.dga.sayat;
                    ui.close();
                }
            }
            return;
        }
        if self.say.pilih > 0 || self.hr.ambil.is_some() || self.ct.pilih {
            if b(ui, true, t("Batal memilih titik"), "Esc") {
                self.say.pilih = 0;
                self.hr.ambil = None;
                self.ct.pilih = false;
            }
            return;
        }
        if self.kk.ukur.is_some() {
            ui.label(tebal(t("Ukur")));
            if b(ui, true, t("Hapus ukuran"), "") {
                self.kk.ukur = Some(Vec::new());
            }
            if b(ui, true, t("Selesai mengukur"), "Esc") {
                self.ukur_3d(false);
            }
            return;
        }
        // 2. mode Edit pit
        if self.et.aktif {
            ui.label(tebal("Edit pit"));
            if b(ui, !self.et.undo.is_empty(), t("Urungkan"), "Ctrl+Z") {
                self.et_urung(false);
            }
            if b(ui, !self.et.redo.is_empty(), t("Ulangi"), "Ctrl+Y") {
                self.et_urung(true);
            }
            ui.menu_button(t("Edit Manual"), |ui| self.kk_manual(ui));
            if b(ui, self.et.ubah && self.pf.jalan.is_none(), t("Perbarui permukaan"), "") {
                self.et_perbarui();
            }
            ui.separator();
        }
        // 3. string di bawah kursor
        if let Some(k) = self.kk.kena.clone() {
            let (len, z0, z1, luas) = info(&k.p);
            let mut s = String::new();
            if z1 >= z0 {
                s = format!("RL {}{} · ", angka(z0, 1), if z1 - z0 > 0.05 { format!(" – {}", angka(z1, 1)) } else { String::new() });
            }
            s += &tr!("{} m · {} ha · {} titik", angka(len, 0), angka(luas / 1e4, 2), k.p.len());
            ui.label(tebal(format!("{} · {s}", k.nm)));
            let ada = self.lapisan.iter().any(|l| l.bm.is_some()) && self.lap_bm.topo.is_some() && k.p.len() > 2;
            let ring = || k.p.iter().map(|q| [q[0], q[1]]).collect::<Vec<_>>();
            if b(ui, ada, t("Jadikan batas laporan (di dalam)"), "") {
                self.kk_batas(k.nm.clone(), ring(), Some(false));
            }
            if b(ui, ada, t("Batas laporan: di LUAR string ini"), "") {
                self.kk_batas(k.nm.clone(), ring(), Some(true));
            }
            if b(ui, ada && !self.lap_bm.bebas.is_empty(), t("Tambah ke batas laporan"), "") {
                let r = ring();
                if !self.lap_bm.bebas.iter().any(|q| q.1 == r) {
                    self.lap_bm.bebas.push((k.nm.clone(), r));
                }
                self.kk_laporan();
            }
            if b(ui, true, t("Salin info string"), "") {
                ui.ctx().copy_text(format!("{} · {s}", k.nm));
                self.pesan = tr!("Disalin: {}", s);
            }
            ui.menu_button(t("Ekspor string ini"), |ui| {
                let tutup = k.p.len() > 3 && k.p[0] == k.p[k.p.len() - 1];
                for (nm, eks) in [("Surpac string (.str)", "str"), ("AutoCAD (.dxf)", "dxf")] {
                    if ui.button(nm).clicked() {
                        ui.close();
                        let isi = if eks == "str" { teks_str(&k.p, tutup, "string_pilihan", &pit_ui::tanggal_str()) } else { teks_dxf(&k.p, tutup) };
                        if let Some(f) = rfd::FileDialog::new().set_file_name(format!("string_pilihan.{eks}")).add_filter(eks, &[eks]).save_file() {
                            self.pesan = match std::fs::write(&f, isi) {
                                Ok(()) => tr!("Tersimpan: {}", f.display()),
                                Err(e) => tr!("Gagal menulis {}: {}", f.display(), e),
                            };
                        }
                    }
                }
            });
            ui.separator();
        }
        // 4. titik di bawah kursor
        if let Some(p) = self.kk.titik {
            ui.label(tebal(format!("E {}  N {}  RL {}", angka(p[0], 2), angka(p[1], 2), angka(p[2], 2))));
            if b(ui, true, t("Salin koordinat"), "") {
                self.kk_salin(ui.ctx(), p);
            }
            if b(ui, true, t("Pusatkan pandangan di sini"), "") {
                self.kk_pusat(p);
            }
            ui.menu_button(t("Sayatan lewat titik ini"), |ui| {
                let l = (2.0 * self.kam.jarak as f64 * (20f64.to_radians()).tan() / rect.height().max(1.0) as f64 * rect.width() as f64 * 0.55).max(120.0) / 2.0;
                for (nm, d) in [(t("Barat – Timur"), [l, 0.0]), (t("Selatan – Utara"), [0.0, l])] {
                    if ui.button(nm).clicked() {
                        ui.close();
                        self.say.a = [p[0] - d[0], p[1] - d[1]];
                        self.say.b = [p[0] + d[0], p[1] + d[1]];
                        self.say.off = 0.0;
                        self.say.ms.clear();
                        self.buka_sayatan();
                    }
                }
            });
            if b(ui, true, t("Ukur dari sini"), "") {
                self.ukur_3d(true);
                self.kk.ukur = Some(vec![p]);
                self.pesan = t("Ukur: klik titik kedua.").into();
            }
            if b(ui, true, &tr!("Sayat tampilan di RL {}", angka(p[2], 1)), "") {
                self.kk.clip = Some(p[2]);
                self.pesan = tr!("Tampilan disayat di RL {} — klik kanan → \"Lepas sayatan tampilan\" untuk mengembalikan.", angka(p[2], 1));
            }
        }
        if let Some(z) = self.kk.clip
            && b(ui, true, &tr!("Lepas sayatan tampilan (RL {})", angka(z, 1)), "")
        {
            self.kk.clip = None;
        }
        if self.lapisan.iter().any(|l| l.bm.is_some()) {
            ui.separator();
            ui.menu_button(t("Batas laporan"), |ui| {
                if b(ui, true, t("Digit poligon"), "") {
                    self.dig_mulai("glb");
                }
                if b(ui, !self.lap_bm.bebas.is_empty(), t("Hapus batas"), "") {
                    self.lap_bm.bebas.clear();
                }
            });
        }
    }

    /// `mwMenu`: alat Edit Manual pada pilihan sekarang (angka memakai isian panel Edit pit)
    fn kk_manual(&mut self, ui: &mut egui::Ui) {
        let (n, titik) = (self.man.pilih.len(), self.et.sel.is_some());
        let mut op = None;
        let m = &self.man;
        for (on, nm, o) in [
            (n == 2, t("Sambung A + B"), Op::Sambung),
            (n > 0, t("Tutup jadi poligon"), Op::Poligon),
            (n > 0, t("Balik arah"), Op::Balik),
            (n > 0, t("Hapus string"), Op::Hapus),
            (n > 0, t("Kurangi titik"), Op::Kurangi(m.red)),
            (n > 0, t("Perapat titik"), Op::Perapat(m.rapat)),
            (n > 0, t("Haluskan"), Op::Haluskan(m.halus)),
            (n > 0, "Offset", Op::Offset { d: m.off, dz: m.odz, salin: m.salin }),
            (true, t("Perbaiki ujung lepas"), Op::Perbaiki(m.fix)),
        ] {
            if ui.add_enabled(on, egui::Button::new(nm)).clicked() {
                op = Some(o);
                ui.close();
            }
        }
        ui.separator();
        for (i, (nm, kb)) in [(t("Hapus titik"), "Delete"), (t("Sisip titik"), "I"), (t("Putus"), "B"), (t("Snap"), "S"), (t("Sambung"), "J")].into_iter().enumerate() {
            if ui.add_enabled(titik, egui::Button::new(nm).shortcut_text(kb)).clicked() {
                match i {
                    0 => self.et_hapus(),
                    1 => self.et_sisip(),
                    2 => self.et_putus(),
                    3 => self.et_snap(),
                    _ => self.et_sambung_mulai(),
                }
                ui.close();
            }
        }
        if let Some(o) = op {
            self.man_op(o);
        }
    }

    /// Menu klik kanan baris lapisan impor di Project tree (`kkLay`); true = lapisan dihapus.
    pub(super) fn kk_lapisan(&mut self, resp: &egui::Response, i: usize) -> bool {
        let mut hapus = false;
        resp.context_menu(|ui| {
            let on = self.lapisan[i].tampil;
            let klik = |ui: &mut egui::Ui, nm: &str| {
                let k = ui.button(nm).clicked();
                if k {
                    ui.close();
                }
                k
            };
            ui.label(tebal(self.lapisan[i].nama.as_str()));
            if klik(ui, if on { t("Sembunyikan") } else { t("Tampilkan") }) {
                self.lapisan[i].tampil = !on;
                self.kotor = true;
            }
            if klik(ui, t("Tampilkan hanya ini")) {
                self.lapisan.iter_mut().enumerate().for_each(|(j, l)| l.tampil = j == i);
                self.kotor = true;
            }
            if klik(ui, t("Tampilkan semua")) {
                self.lapisan.iter_mut().for_each(|l| l.tampil = true);
                self.kotor = true;
            }
            if klik(ui, t("Zoom ke data ini"))
                && let Some(k) = self.lapisan[i].kotak()
            {
                self.kk_pusat([(k[0] + k[3]) / 2.0, (k[1] + k[4]) / 2.0, (k[2] + k[5]) / 2.0]);
                self.kam.jarak = ((k[3] - k[0]).max(k[4] - k[1]) * 1.25).clamp(20.0, 50_000.0) as f32;
            }
            ui.separator();
            hapus = klik(ui, t("Hapus dari project"));
        });
        if hapus {
            self.hapus_lapisan(i);
        }
        hapus
    }

    pub(super) fn kk_overlay(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        let ke = self.kk_layar(rect, vp);
        let p = ui.painter().with_clip_rect(rect);
        let merah = Color32::from_rgb(0xe0, 0x31, 0x31);
        if let Some(q) = self.kk.tanda {
            if let (Some(a), Some(b)) = (ke([q[0], q[1], q[2] - 25.0]), ke([q[0], q[1], q[2] + 25.0])) {
                p.line_segment([a, b], Stroke::new(2.0, merah));
            }
            if let Some(c) = ke(q) {
                p.circle_filled(c, 4.0, merah);
                p.text(c + Vec2::new(8.0, -8.0), egui::Align2::LEFT_BOTTOM, format!("RL {}", angka(q[2], 1)), egui::FontId::proportional(12.0), merah);
            }
        }
        if let Some(u) = &self.kk.ukur {
            let s: Vec<egui::Pos2> = u.iter().filter_map(|q| ke(*q)).collect();
            if let [a, b] = s[..] {
                p.line_segment([a, b], Stroke::new(2.5, Color32::from_rgb(0xe8, 0x59, 0x0c)));
                let g = p.layout_no_wrap(ps_core::sayatan::uk_text(u[0], u[1]).teks, egui::FontId::proportional(12.0), Color32::WHITE);
                let pos = a + (b - a) / 2.0 + Vec2::new(-g.size().x / 2.0, -26.0);
                p.rect_filled(egui::Rect::from_min_size(pos, g.size()).expand(4.0), 3.0, Color32::from_black_alpha(190));
                p.galley(pos, g, Color32::WHITE);
            }
            for c in s {
                p.circle(c, 4.5, Color32::from_rgb(0xff, 0xd4, 0x3b), Stroke::new(1.0, tx()));
            }
        }
    }

    pub(super) fn kk_kunci(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.kk.pintasan = !self.kk.pintasan;
        }
        if self.kk.ukur.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.ukur_3d(false);
        }
    }

    /// Bantuan → Pintasan (a91)
    pub(super) fn jendela_pintasan(&mut self, ctx: &egui::Context) {
        let mut on = self.kk.pintasan;
        egui::Window::new(t("Pintasan keyboard & tetikus")).open(&mut on).default_pos([420.0, 110.0]).default_width(520.0).resizable(false).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                for (g, l) in PINTASAN {
                    ui.add_space(4.0);
                    ui.label(tebal(t(g)));
                    egui::Grid::new(g).num_columns(2).spacing([14.0, 3.0]).min_col_width(170.0).show(ui, |ui| {
                        for (k, v) in l {
                            Frame::new().stroke(Stroke::new(1.0, garis())).corner_radius(2).inner_margin(Margin::symmetric(5, 0)).show(ui, |ui| ui.label(tebal(t(k)).size(11.5)));
                            ui.label(t(v));
                            ui.end_row();
                        }
                    });
                }
                ui.add_space(6.0);
                ui.small(RichText::new(t("Pintasan tidak aktif selama kursor berada di kotak isian.")).color(redup()));
            });
        });
        self.kk.pintasan = on;
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    const S: [P3; 5] = [[0.0, 0.0, 10.0], [100.0, 0.0, 10.0], [100.0, 50.0, 12.0], [0.0, 50.0, 10.0], [0.0, 0.0, 10.0]];

    #[test]
    fn info_string_tertutup() {
        assert_eq!(info(&S), (300.0, 10.0, 12.0, 5000.0));
    }

    #[test]
    fn teks_string_pilihan() {
        // sama dengan kkStrTxt / kkDxfTxt HTML untuk poligon 4 titik (titik penutup ditulis sekali)
        let s = teks_str(&S, true, "string_pilihan", "2026-12-24");
        assert_eq!(s.lines().count(), 2 + 5 + 2);
        assert_eq!(s.lines().nth(3), Some("1, 0.000, 100.000, 10.000, "));
        assert_eq!(teks_str(&S[..4], false, "a", "b").lines().count(), 2 + 4 + 2);
        let d = teks_dxf(&S, true);
        assert_eq!(d.matches("VERTEX").count(), 4);
        assert!(d.contains("\r\n70\r\n9\r\n") && d.ends_with("EOF\r\n"));
    }

    #[test]
    fn pintasan_punya_terjemahan() {
        for (g, l) in PINTASAN {
            for s in std::iter::once(&g).chain(l.iter().flat_map(|(a, b)| [a, b])) {
                // tombol keyboard murni tidak diterjemahkan
                if s.len() > 9 && !s.starts_with("Ctrl") {
                    assert!(i18n::ada(s), "belum ada di kamus: {s}");
                }
            }
        }
    }
}
