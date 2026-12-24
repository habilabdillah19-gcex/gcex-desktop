//! Batal / Ulangi penghapusan objek lapangan (Edit → Urungkan / Ulangi, Ctrl+Z / Ctrl+Y, tombol status bar).

use crate::App;
use eframe::egui;
use oreworks::batal::{hapus_lagi, kembalikan, Isi, Langkah};
use serde_json::Value as J;

impl App {
    /// catat penghapusan (dipanggil SEBELUM objek dibuang, dengan indeks asalnya)
    pub(crate) fn bt_catat(&mut self, item: Vec<(usize, Isi)>) {
        let l = Langkah::baru(item);
        if l.item.is_empty() {
            return;
        }
        self.pesan = format!("{} — Batal: Ctrl+Z", l.ket("dihapus"));
        self.bt_waktu = Some(std::time::Instant::now());
        self.bt.catat(l);
    }

    pub(crate) fn bt_batal(&mut self) {
        let Some(l) = self.bt.batal.pop() else {
            self.pesan = "Tidak ada yang bisa dibatalkan.".into();
            return;
        };
        self.bt_terapkan(&l, true);
        self.pesan = l.ket("dikembalikan");
        self.bt.ulang.push(l);
        self.bt_waktu = None;
    }

    pub(crate) fn bt_ulang(&mut self) {
        let Some(l) = self.bt.ulang.pop() else {
            self.pesan = "Tidak ada yang bisa diulang.".into();
            return;
        };
        self.bt_terapkan(&l, false);
        self.pesan = format!("{} — Batal: Ctrl+Z", l.ket("dihapus lagi"));
        self.bt.batal.push(l);
    }

    /// `balik` = kembalikan (Batal); selain itu hapus lagi (Ulangi)
    fn bt_terapkan(&mut self, l: &Langkah, balik: bool) {
        let mut stp = Vec::new();
        let mut st = Vec::new();
        let mut f = Vec::new();
        let mut pf = Vec::new();
        for (i, x) in &l.item {
            match x {
                Isi::Stp(s) => stp.push((*i, s.clone())),
                Isi::Str(s) => st.push((*i, s.clone())),
                Isi::Fitur(j) => f.push((*i, j.clone())),
                Isi::Pf(j) => pf.push((*i, j.clone())),
            }
        }
        if !stp.is_empty() {
            if let Some(v) = self.stp_mut() {
                if balik { kembalikan(v, &stp) } else { hapus_lagi(v, &stp); }
            }
        }
        if !st.is_empty() {
            let mut v = self.str_list_on();
            if balik {
                kembalikan(&mut v, &st);
                // usulan yang dikembalikan tidak lagi ditolak
                for (_, s) in &st {
                    if let Some(k) = s.j.get("key").map(oreworks::plan::teks) {
                        self.st.tolak.retain(|x| *x != k);
                    }
                }
            } else {
                hapus_lagi(&mut v, &st);
                for (_, s) in &st {
                    if s.src.starts_with("usul") {
                        if let Some(k) = s.j.get("key").map(oreworks::plan::teks) {
                            self.st.tolak.push(k);
                        }
                    }
                }
            }
            self.str_ganti(v);
        }
        for (kunci, daftar) in [("F", f), ("pf", pf)] {
            if daftar.is_empty() {
                continue;
            }
            if kunci == "F" {
                self.fm.edit = None;
                self.fm.geom = None;
            }
            self.fm_ubah(|j| {
                if !j[kunci].is_array() {
                    j[kunci] = J::Array(Vec::new());
                }
                let a = j[kunci].as_array_mut().unwrap();
                if balik { kembalikan(a, &daftar) } else { hapus_lagi(a, &daftar); }
            });
        }
        self.kotor = true;
    }

    /// pintasan global (bukan saat mengetik, dan bukan saat Studio / implisit / editor tabel bor memakai Ctrl+Z sendiri)
    pub(crate) fn bt_pintasan(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.proj.is_none() || self.ted.is_some() || self.im.mode.is_some() || matches!(self.tab_vp, crate::TabVp::Studio | crate::TabVp::Peta | crate::TabVp::Tabel) {
            return;
        }
        let (z, y) = ctx.input(|i| {
            use crate::ui_implisit::tekan_cmd;
            (tekan_cmd(i, egui::Key::Z, false), tekan_cmd(i, egui::Key::Y, false) || tekan_cmd(i, egui::Key::Z, true))
        });
        if z {
            self.bt_batal();
        }
        if y {
            self.bt_ulang();
        }
    }
}
