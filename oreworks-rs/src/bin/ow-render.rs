//! Render project ke PNG tanpa jendela.
//! ow-render <project.owproj> <keluar.png> [--semua] [--plan] [--lebar N --tinggi N]
use oreworks::medan::{Drape, Medan};
use oreworks::model::JenisPermukaan;
use oreworks::{kamera::Kamera, model::Project, render3d::Renderer, scene, scene_lapangan as sl, tin::tin};
use std::sync::Arc;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        anyhow::bail!("pakai: ow-render <project.owproj> <keluar.png> [--semua] [--plan]");
    }
    let ada = |f: &str| a.iter().any(|x| x == f);
    let angka = |f: &str, d: u32| a.iter().position(|x| x == f).and_then(|i| a.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d);
    let t0 = Instant::now();
    let pr = Project::buka(a[1].as_ref())?;
    eprintln!("buka: {:?}", t0.elapsed());
    let (dev, q, nama) = oreworks::gpu_tanpa_jendela()?;
    eprintln!("GPU: {nama}");
    let mut r = Renderer::new(&dev);
    let semua = ada("--semua");
    let mut cpu = Vec::new();
    let mut tins = Vec::new();
    let mut drape = Drape::default();
    for s in pr.permukaan.iter() {
        let t = Arc::new(tin(s, pr.origin)?);
        if s.on || semua {
            cpu.push(scene::mesh_permukaan(s, &t, pr.origin));
            let m = Arc::new(Medan::baru(t.clone()));
            if s.jenis == JenisPermukaan::Topo { drape.topo.push(m) } else { drape.pit.push(m) }
        }
        tins.push(t);
    }
    let mut tex = Vec::new();
    let mut label = 0;
    for o in pr.lap.orto.iter().filter(|o| o.on || semua) {
        let tg = pr.permukaan.iter().position(|s| s.nm == o.target).map(|i| (pr.permukaan[i].nm.as_str(), &*tins[i]));
        let t1 = Instant::now();
        let g = sl::dekode_orto(o, r.maks_tekstur)?;
        let (m, info) = sl::mesh_orto(o, tg, pr.origin)?;
        eprintln!("orto {}: {info} · dekode+mesh {:?}", o.nm, t1.elapsed());
        tex.push((m, r.unggah_tekstur(&dev, &q, &g)));
    }
    let mut hl = Vec::new();
    for s in pr.lap.struktur.iter().filter(|s| s.on || semua) { hl.push(sl::mesh_struktur(s, pr.origin, true)); }
    for f in pr.lap.pemetaan.fitur.iter().filter(|f| f.on || semua) { hl.push(sl::mesh_fitur(&pr.lap.pemetaan, f, &drape, pr.origin, &Default::default())); }
    let kode = pr.lap.pemetaan.kode_titik();
    for b in pr.lap.pemetaan.titik.iter().filter(|b| b.on || semua) { hl.push(sl::mesh_titik(b, &kode, pr.origin)); }
    for t in pr.lap.gis.iter().filter(|t| t.on || ada("--gis")) {
        let t1 = Instant::now();
        let h = sl::mesh_gis(t, &drape, pr.origin, true);
        eprintln!("gis {}: {} · {:?}", t.nm, h.info, t1.elapsed());
        hl.push(h);
    }
    for h in hl { label += h.label.len(); cpu.extend(h.mesh); }
    eprintln!("label: {label}");
    for w in pr.wireframe.iter().filter(|w| w.on || ada("--semua")) {
        cpu.push(scene::mesh_wireframe(w, pr.origin));
    }
    for d in pr.dataset.iter().filter(|d| (d.on || ada("--semua")) && !d.pemetaan) {
        let on: Vec<bool> = pr.lap.kampanye.list.iter().map(|c| c.on).collect();
        cpu.push(scene::mesh_dataset(d, Default::default(), &pr.lap.kampanye, &on, &|_| true, &scene::SaringSegmen { ue: None, di_atas: None, kadar: None, kadar_nilai: None, pos: None }).tabung);
    }
    let (mut mn, mut mx) = (glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));
    for m in cpu.iter().filter(|m| !m.kosong()) {
        mn = mn.min(m.min.into());
        mx = mx.max(m.max.into());
    }
    let mut gpu: Vec<_> = cpu.iter().map(|m| r.unggah(&dev, m, None)).collect();
    gpu.extend(tex.iter().map(|(m, b)| r.unggah(&dev, m, Some(b))));
    let mut k = Kamera::default();
    if ada("--plan") {
        k.plunge = 89.5;
        k.azimut = 0.0;
    }
    k.pas(mn, mx);
    r.atur_ukuran(&dev, angka("--lebar", 1400), angka("--tinggi", 850));
    let t1 = Instant::now();
    r.gambar(&dev, &q, &k, (mx - mn).length(), &gpu.iter().collect::<Vec<_>>());
    let (w, h, px) = r.baca(&dev, &q).ok_or_else(|| anyhow::anyhow!("gagal membaca tekstur"))?;
    eprintln!("render + baca: {:?}, segitiga: {}", t1.elapsed(), cpu.iter().map(|m| m.segitiga()).sum::<usize>());
    image::save_buffer(&a[2], &px, w, h, image::ExtendedColorType::Rgba8)?;
    eprintln!("tersimpan {}", a[2]);
    Ok(())
}
