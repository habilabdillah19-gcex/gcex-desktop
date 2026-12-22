//! **Perekam video demo** (`OW_REKAM=<berkas.mp4>` bersama `OW_DEMO=<kunci>`): tiap bingkai jam demo maju tepat
//! 1/30 s, layar ditangkap (`ViewportCommand::Screenshot`) dan dialirkan ke `ffmpeg` (H.264). Jam demo menunggu
//! tangkapan sebelumnya tiba (langkah-kunci), jadi video tetap mulus walau perenderan lambat. Aplikasi menutup diri
//! setelah demo selesai.

use eframe::egui;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

pub const FPS: f64 = 30.0;

#[derive(Default)]
pub struct StateRekam {
    pub berkas: Option<String>,
    ff: Option<Child>,
    ukuran: Option<[usize; 2]>,
    /// menunggu tangkapan bingkai yang diminta
    pub tunggu: bool,
    pub bingkai: u64,
    pub selesai: bool,
    slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
}

impl StateRekam {
    pub fn dari_env() -> StateRekam {
        StateRekam { berkas: std::env::var("OW_REKAM").ok().filter(|s| !s.is_empty()), ..Default::default() }
    }
    pub fn aktif(&self) -> bool {
        self.berkas.is_some() && !self.selesai
    }

    fn tulis(&mut self, img: &egui::ColorImage) {
        let [w, h] = img.resolution();
        if self.ff.is_none() {
            let f = self.berkas.clone().unwrap_or_default();
            let c = Command::new("ffmpeg")
                .args(["-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", &format!("{FPS}"), "-i", "-"])
                .args(["-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", &f])
                .stdin(Stdio::piped())
                .spawn();
            match c {
                Ok(c) => {
                    self.ff = Some(c);
                    self.ukuran = Some([w, h]);
                }
                Err(e) => {
                    eprintln!("ffmpeg tidak dapat dijalankan: {e}");
                    self.selesai = true;
                    return;
                }
            }
        }
        if self.ukuran != Some([w, h]) {
            eprintln!("ukuran bingkai berubah {:?} → {w}x{h}; bingkai dilewati", self.ukuran);
            return;
        }
        if let Some(inp) = self.ff.as_mut().and_then(|c| c.stdin.as_mut()) {
            if inp.write_all(img.as_raw()).is_err() {
                eprintln!("ffmpeg berhenti menerima bingkai");
                self.selesai = true;
            }
        }
        self.bingkai += 1;
    }

    /// awal bingkai: tangkapan yang tiba ditulis; waktu egui dibuat tetap (animasi menu ikut 30 fps)
    pub fn masukan(&mut self, raw: &mut egui::RawInput) {
        if !self.aktif() {
            return;
        }
        let tiba = self.slot.lock().ok().and_then(|mut g| g.take());
        if let Some(img) = tiba {
            self.tulis(&img);
            self.tunggu = false;
        }
        raw.time = Some(self.bingkai as f64 / FPS);
        raw.predicted_dt = (1.0 / FPS) as f32;
    }

    /// ms jam demo untuk bingkai ini (0 = sedang menunggu tangkapan) dan minta tangkapan bingkai ini
    pub fn dt(&mut self, ctx: &egui::Context) -> f64 {
        if self.tunggu {
            return 0.0;
        }
        self.tunggu = true;
        let slot = self.slot.clone();
        ctx.request_screenshot(move |img| {
            if let Ok(mut g) = slot.lock() {
                *g = Some(img);
            }
        });
        1000.0 / FPS
    }

    pub fn tutup(&mut self, ctx: &egui::Context) {
        if let Some(mut c) = self.ff.take() {
            drop(c.stdin.take());
            let _ = c.wait();
            eprintln!("video selesai: {} bingkai → {}", self.bingkai, self.berkas.clone().unwrap_or_default());
        }
        self.selesai = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}
