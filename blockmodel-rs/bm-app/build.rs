// Ikon & info versi GCEx-BlockModel.exe (hanya saat target Windows; butuh rc.exe dari Windows SDK, tersedia di runner GitHub Actions),
// dan data latihan Demo: berkas yang sama dengan data tutorial, dimampatkan ke dalam exe.
use std::io::Write;

const LATIHAN: [&str; 5] = ["SIM_BM_GC_kadar.csv", "SIM_pit_fase1.dxf", "SIM_pit_fase2.dxf", "SIM_topo_akhir_juni.dxf", "SIM_topo_akhir_juli.dxf"];

fn main() {
    println!("cargo:rerun-if-changed=../../build/icon.ico");
    let keluar = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for n in LATIHAN {
        let f = format!("../../docs/tutorial-gcex/data/{n}");
        println!("cargo:rerun-if-changed={f}");
        let isi = std::fs::read(&f).unwrap_or_else(|e| panic!("data latihan {f}: {e}"));
        let mut z = flate2::write::GzEncoder::new(std::fs::File::create(keluar.join(format!("{n}.gz"))).unwrap(), flate2::Compression::best());
        z.write_all(&isi).and_then(|_| z.finish().map(drop)).unwrap();
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../build/icon.ico")
            .set("ProductName", "GC-Ex Block Model Native")
            .set("FileDescription", "GC-Ex Block Model (native)")
            .set("CompanyName", "Habil Abdillah")
            .set("LegalCopyright", "Copyright (c) 2026 Habil Abdillah");
        if let Err(e) = r.compile() { panic!("ikon/resource Windows gagal dikompilasi: {e}"); }
    }
}
