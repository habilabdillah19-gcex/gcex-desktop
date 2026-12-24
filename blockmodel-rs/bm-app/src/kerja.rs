//! Pekerjaan latar: baca / tulis berkas tidak pernah menahan jendela. Pekerjaan berurutan berjalan satu per satu
//! (simpanan lama tidak bisa menimpa yang baru); salinan besar berjalan di thread sendiri.
use crate::App;
use eframe::egui;
use std::sync::mpsc::{Receiver, Sender, channel};

pub type Balasan = Box<dyn FnOnce(&mut App) + Send>;
type Tugas = Box<dyn FnOnce() -> Balasan + Send>;

pub struct Kerja {
    antri: Sender<Tugas>,
    hasil: Receiver<Balasan>,
    kirim: Sender<Balasan>,
    pub jalan: usize,
    ctx: std::sync::Arc<std::sync::OnceLock<egui::Context>>,
}

fn aman(t: Tugas) -> Balasan {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(t)).unwrap_or_else(|_| Box::new(|a: &mut App| a.galat_kerja()))
}

impl Kerja {
    pub fn baru() -> Kerja {
        let (antri, rx) = channel::<Tugas>();
        let (kirim, hasil) = channel::<Balasan>();
        let ctx = std::sync::Arc::new(std::sync::OnceLock::<egui::Context>::new());
        let (k, c) = (kirim.clone(), ctx.clone());
        std::thread::spawn(move || {
            for t in rx {
                if k.send(aman(t)).is_err() {
                    break;
                }
                if let Some(c) = c.get() {
                    c.request_repaint();
                }
            }
        });
        Kerja { antri, hasil, kirim, jalan: 0, ctx }
    }
    pub fn pasang_ctx(&self, c: &egui::Context) {
        let _ = self.ctx.set(c.clone());
    }
    pub fn antri(&mut self, f: impl FnOnce() -> Balasan + Send + 'static) {
        self.jalan += 1;
        let _ = self.antri.send(Box::new(f));
    }
    /// Di luar antrean (salinan besar). `lapor` mengirim kemajuan ke jendela.
    pub fn terpisah(&mut self, f: impl FnOnce(&dyn Fn(Balasan)) -> Balasan + Send + 'static) {
        self.jalan += 1;
        let (k, c) = (self.kirim.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let kirim = {
                let (k, c) = (k.clone(), c.clone());
                move |b: Balasan| {
                    // kemajuan bukan akhir pekerjaan
                    let _ = k.send(Box::new(move |a: &mut App| {
                        a.kerja.jalan += 1;
                        b(a)
                    }));
                    if let Some(c) = c.get() {
                        c.request_repaint();
                    }
                }
            };
            let _ = k.send(aman(Box::new(move || f(&kirim))));
            if let Some(c) = c.get() {
                c.request_repaint();
            }
        });
    }
    pub fn ambil(&mut self) -> Option<Balasan> {
        let b = self.hasil.try_recv().ok()?;
        self.jalan -= 1;
        Some(b)
    }
    #[cfg(test)]
    pub fn tunggu(&mut self) -> Balasan {
        let b = self.hasil.recv_timeout(std::time::Duration::from_secs(20)).expect("pekerjaan latar macet");
        self.jalan -= 1;
        b
    }
}
