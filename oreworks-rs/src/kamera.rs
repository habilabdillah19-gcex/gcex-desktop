//! Kamera orbit: azimut (bearing arah pandang, ° dari utara searah jarum jam) dan plunge (° ke bawah).
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Kamera {
    pub target: Vec3,
    pub jarak: f32,
    pub azimut: f32,
    pub plunge: f32,
    pub fov_deg: f32,
    /// eksagerasi vertikal (VE)
    pub ve: f32,
}

impl Default for Kamera {
    fn default() -> Self {
        Kamera { target: Vec3::ZERO, jarak: 500.0, azimut: 60.6, plunge: 6.9, fov_deg: 40.0, ve: 1.0 }
    }
}

impl Kamera {
    pub fn arah(&self) -> Vec3 {
        let (a, p) = (self.azimut.to_radians(), self.plunge.to_radians());
        Vec3::new(a.sin() * p.cos(), a.cos() * p.cos(), -p.sin())
    }
    pub fn kanan(&self) -> Vec3 {
        let a = self.azimut.to_radians();
        Vec3::new(a.cos(), -a.sin(), 0.0)
    }
    pub fn atas(&self) -> Vec3 {
        self.kanan().cross(self.arah()).normalize()
    }
    fn skala(&self) -> Vec3 {
        Vec3::new(1.0, 1.0, self.ve)
    }
    /// posisi mata dalam ruang dunia (Z sudah dikali VE)
    pub fn mata(&self) -> Vec3 {
        self.target * self.skala() - self.arah() * self.jarak
    }
    /// posisi mata dalam koordinat data (Z dibagi VE) — untuk pencahayaan / urutan transparan
    pub fn mata_data(&self) -> Vec3 {
        self.mata() / self.skala()
    }
    /// Preset pandangan versi HTML: "wsw", "ene", "sse" (oblik), "plan", "nnw".
    pub fn preset(&mut self, k: &str) {
        let (az, pl) = match k {
            "wsw" => (60.6, 6.9),
            "ene" => (240.6, 6.9),
            "sse" => (327.3, 33.5),
            "plan" => (0.0, 89.0),
            "nnw" => (152.9, 8.6),
            _ => return,
        };
        self.azimut = az;
        self.plunge = pl;
    }
    /// meter per piksel di jarak target
    pub fn m_per_px(&self, tinggi: f32) -> f32 {
        2.0 * self.jarak * (self.fov_deg.to_radians() * 0.5).tan() / tinggi.max(1.0)
    }
    pub fn view_proj(&self, aspek: f32, jangkau: f32) -> Mat4 {
        let near = (self.jarak * 0.002).max(0.05);
        let far = self.jarak * 4.0 + jangkau * 4.0 + 100.0;
        // directx: kedalaman 0..1 seperti wgpu
        let proj = glam::camera::rh::proj::directx::perspective(self.fov_deg.to_radians(), aspek.max(1e-3), near, far);
        proj * glam::camera::rh::view::look_at_mat4(self.mata(), self.target * self.skala(), self.atas()) * Mat4::from_scale(self.skala())
    }
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.azimut = (self.azimut + dx * 0.3).rem_euclid(360.0);
        self.plunge = (self.plunge + dy * 0.3).clamp(-89.5, 89.5);
    }
    /// geser sejajar layar; dx, dy dalam piksel, tinggi = tinggi viewport (piksel)
    pub fn geser(&mut self, dx: f32, dy: f32, tinggi: f32) {
        let m_per_px = self.m_per_px(tinggi);
        self.target += (-self.kanan() * dx + self.atas() * dy) * m_per_px / self.skala();
    }
    pub fn zoom(&mut self, langkah: f32) {
        self.jarak = (self.jarak * (-langkah * 0.0015).exp()).clamp(0.5, 1e6);
    }
    /// pas ke kotak batas
    pub fn pas(&mut self, min: Vec3, max: Vec3) {
        if !(min.x <= max.x) {
            return;
        }
        self.target = (min + max) * 0.5;
        let r = (((max - min) * self.skala()).length() * 0.5).max(5.0);
        self.jarak = r / (self.fov_deg.to_radians() * 0.5).sin() * 1.05;
    }
}
