//! Pekerjaan latar: baca / tulis berkas tidak pernah menahan jendela.
//! Dua antrean berurutan yang terpisah: folder proyek (jaringan, bisa menggantung) dan simpanan di komputer ini, sehingga
//! jaringan yang macet tidak menahan simpanan lokal. Salinan besar berjalan di thread sendiri.
use crate::App;
use eframe::egui;
use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};

pub type Balasan = Box<dyn FnOnce(&mut App) + Send>;
type Tugas = Box<dyn FnOnce() -> Balasan + Send>;
/// (nomor pekerjaan, akhir pekerjaan?, balasan)
type Kabar = (u64, bool, Balasan);

#[derive(Clone)]
struct Pengirim(Sender<Kabar>, Arc<OnceLock<egui::Context>>);
impl Pengirim {
    fn kirim(&self, k: Kabar) {
        let _ = self.0.send(k);
        if let Some(c) = self.1.get() {
            c.request_repaint();
        }
    }
}

pub struct Kerja {
    folder: Sender<(u64, Tugas)>,
    lokal: Sender<(u64, Tugas)>,
    hasil: Receiver<Kabar>,
    kirim: Pengirim,
    nomor: u64,
    jalan: HashSet<u64>,
    /// simpanan yang belum selesai
    simpan: HashSet<u64>,
}

fn aman(t: Tugas) -> Balasan {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(t)).unwrap_or_else(|_| Box::new(|a: &mut App| a.galat_kerja()))
}
fn antrean(k: Pengirim) -> Sender<(u64, Tugas)> {
    let (tx, rx) = channel::<(u64, Tugas)>();
    std::thread::spawn(move || {
        for (n, t) in rx {
            k.kirim((n, true, aman(t)));
        }
    });
    tx
}

impl Kerja {
    pub fn baru() -> Kerja {
        let (tx, hasil) = channel();
        let kirim = Pengirim(tx, Arc::default());
        Kerja { folder: antrean(kirim.clone()), lokal: antrean(kirim.clone()), hasil, kirim, nomor: 0, jalan: HashSet::new(), simpan: HashSet::new() }
    }
    pub fn pasang_ctx(&self, c: &egui::Context) {
        let _ = self.kirim.1.set(c.clone());
    }
    fn catat(&mut self, simpan: bool) -> u64 {
        self.nomor += 1;
        self.jalan.insert(self.nomor);
        if simpan {
            self.simpan.insert(self.nomor);
        }
        self.nomor
    }
    /// Antrean folder proyek.
    pub fn antri(&mut self, f: impl FnOnce() -> Balasan + Send + 'static) {
        let n = self.catat(false);
        let _ = self.folder.send((n, Box::new(f)));
    }
    pub fn simpan_folder(&mut self, f: impl FnOnce() -> Balasan + Send + 'static) {
        let n = self.catat(true);
        let _ = self.folder.send((n, Box::new(f)));
    }
    /// Antrean komputer ini.
    pub fn simpan_lokal(&mut self, f: impl FnOnce() -> Balasan + Send + 'static) {
        let n = self.catat(true);
        let _ = self.lokal.send((n, Box::new(f)));
    }
    /// Di luar antrean. `lapor` mengirim kemajuan ke jendela.
    pub fn terpisah(&mut self, f: impl FnOnce(&dyn Fn(Balasan)) -> Balasan + Send + 'static) {
        let n = self.catat(false);
        let k = self.kirim.clone();
        std::thread::spawn(move || {
            let l = k.clone();
            let b = aman(Box::new(move || f(&move |b| l.kirim((n, false, b)))));
            k.kirim((n, true, b));
        });
    }
    /// Tinggalkan antrean folder yang macet; pekerjaan berikutnya memakai antrean baru.
    pub fn ganti_antrean_folder(&mut self) {
        self.folder = antrean(self.kirim.clone());
        self.simpan.clear();
        self.jalan.clear();
    }
    pub fn menyimpan(&self) -> bool {
        !self.simpan.is_empty()
    }
    pub fn sibuk(&self) -> bool {
        !self.jalan.is_empty()
    }
    fn terima(&mut self, (n, akhir, b): Kabar) -> Balasan {
        if akhir {
            self.jalan.remove(&n);
            self.simpan.remove(&n);
        }
        b
    }
    pub fn ambil(&mut self) -> Option<Balasan> {
        let k = self.hasil.try_recv().ok()?;
        Some(self.terima(k))
    }
    #[cfg(test)]
    pub fn tunggu(&mut self) -> Balasan {
        let k = self.hasil.recv_timeout(std::time::Duration::from_secs(20)).expect("pekerjaan latar macet");
        self.terima(k)
    }
}
