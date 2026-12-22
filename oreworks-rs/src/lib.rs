//! Ore Works (Rust): format `.owproj`, model data, TIN, mesh, kamera, renderer wgpu.
pub mod kanvas;
pub mod demo;
pub mod demo_peta;
pub mod kursor;
pub mod pilih;
pub mod batal;
pub mod layout_peta;
pub mod delaunay;
pub mod format;
pub mod bor;
pub mod impor;
pub mod gabung;
pub mod kanal;
pub mod kontur;
pub mod kamera;
pub mod model;
pub mod orto;
pub mod orto_tile;
pub mod pohon;
pub mod studio_peta;
pub mod lapangan;
pub mod medan;
pub mod penampang;
pub mod scene_lapangan;
pub mod simpan;
pub mod render3d;
pub mod scene;
pub mod tin;
pub mod warna;
pub mod wireframe;
pub mod saring;
pub mod ekspor;
pub mod poligon;
pub mod komposit;
pub mod log_geo;
pub mod validasi;
pub mod tabel_bor;
pub mod gcv;
pub mod plan;
pub mod struktur;
pub mod pemetaan;
pub mod dxf_fm;
pub mod gis;

/// Buat device wgpu tanpa jendela (untuk ow-render dan uji).
pub fn gpu_tanpa_jendela() -> anyhow::Result<(eframe::wgpu::Device, eframe::wgpu::Queue, String)> {
    use eframe::wgpu;
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions::default()))
        .map_err(|e| anyhow::anyhow!("tidak ada adapter GPU: {e}"))?;
    let info = adapter.get_info();
    let (d, q) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
    Ok((d, q, format!("{} ({:?})", info.name, info.backend)))
}

/// Format ribuan gaya Indonesia: 475072 -> "475.072".
pub fn fmt_ribu(n: usize) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(c);
    }
    o
}
pub mod georef;
pub mod analisis;
pub mod geokimia;
pub mod interpretasi;
pub mod potensi;
pub mod unsur;
pub mod pemodelan;
pub mod csg;
pub mod implisit;
pub mod implisit_mesin;
pub mod strata;
pub mod peta_level;

/// `(+v).toLocaleString('id-ID', {maximumFractionDigits: d})`: ribuan ".", desimal ",", nol di belakang dibuang
pub fn fmt_id(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    let s = format!("{:.*}", d, v.abs());
    let (bulat, pecahan) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), b.trim_end_matches('0').to_string()),
        None => (s.clone(), String::new()),
    };
    let b: usize = bulat.parse().unwrap_or(0);
    let nol = b == 0 && pecahan.is_empty();
    let mut o = if v < 0.0 && !nol { "-".to_string() } else { String::new() };
    o += &fmt_ribu(b);
    if !pecahan.is_empty() {
        o.push(',');
        o += &pecahan;
    }
    o
}
