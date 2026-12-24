//! Skala warna kadar (port `colR` + palet `TUR`, skala log) versi HTML.

const TUR: [[f32; 3]; 9] = [
    [48., 18., 59.], [70., 98., 215.], [40., 188., 235.], [50., 242., 152.], [164., 252., 60.],
    [238., 207., 58.], [251., 128., 34.], [210., 49., 5.], [122., 4., 3.],
];

/// Kelas bawaan unsur Au: lo 0,1 · hi 3 g/t (UCL)
pub const AU_LO: f64 = 0.1;
pub const AU_HI: f64 = 3.0;

pub fn col_r(v: f64, lo: f64, hi: f64) -> [f32; 3] {
    let den = (hi.log10() - lo.log10()).abs().max(f64::MIN_POSITIVE);
    let mut t = (v.max(lo).log10() - lo.log10()) / den;
    t = t.clamp(0.0, 1.0) * (TUR.len() - 1) as f64;
    let i = (t.floor() as usize).min(TUR.len() - 2);
    let f = (t - i as f64) as f32;
    let (a, b) = (TUR[i], TUR[i + 1]);
    [(a[0] + (b[0] - a[0]) * f) / 255., (a[1] + (b[1] - a[1]) * f) / 255., (a[2] + (b[2] - a[2]) * f) / 255.]
}

/// `colR` dalam f64 (untuk warna heksa yang harus sama persis dengan HTML).
pub fn col_r64(v: f64, lo: f64, hi: f64) -> [f64; 3] {
    let den = (hi.log10() - lo.log10()).abs().max(f64::MIN_POSITIVE);
    let mut t = (v.max(lo).log10() - lo.log10()) / den;
    t = t.clamp(0.0, 1.0) * (TUR.len() - 1) as f64;
    let i = (t.floor() as usize).min(TUR.len() - 2);
    let f = t - i as f64;
    let (a, b) = (TUR[i], TUR[i + 1]);
    std::array::from_fn(|k| (a[k] as f64 + (b[k] as f64 - a[k] as f64) * f) / 255.)
}

/// Warna segmen lubang bor menurut Au (sama dengan `UEV`/`UCOL` versi HTML).
pub fn warna_segmen(au: f64, src: &str) -> [f32; 3] {
    if au >= AU_LO {
        col_r(au, AU_LO, AU_HI)
    } else if src == "GC" {
        [0.72, 0.72, 0.72]
    } else {
        [0.15, 0.15, 0.15]
    }
}

/// Gradasi ketinggian permukaan (C3 di `sfBuild`).
pub fn warna_elev(t: f64) -> [f32; 3] {
    const C3: [[f32; 3]; 4] = [[0.30, 0.45, 0.62], [0.55, 0.70, 0.45], [0.86, 0.78, 0.55], [0.95, 0.93, 0.88]];
    let t = t.clamp(0.0, 1.0) * 3.0;
    let a = (t.floor() as usize).min(2);
    let f = (t - a as f64) as f32;
    [0, 1, 2].map(|c| C3[a][c] + (C3[a + 1][c] - C3[a][c]) * f)
}
