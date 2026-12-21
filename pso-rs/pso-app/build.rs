// Ikon & info versi pso.exe (hanya saat target Windows; butuh rc.exe dari Windows SDK, tersedia di runner GitHub Actions).
fn main() {
    println!("cargo:rerun-if-changed=../../build/pso-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../build/pso-icon.ico")
            .set("ProductName", "Pit Shell Optimization Native")
            .set("FileDescription", "Pit Shell Optimization (native)")
            .set("CompanyName", "Habil Abdillah")
            .set("LegalCopyright", "Copyright (c) 2026 Habil Abdillah");
        if let Err(e) = r.compile() { panic!("ikon/resource Windows gagal dikompilasi: {e}"); }
    }
}
