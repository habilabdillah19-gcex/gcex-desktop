// Ikon & info versi GCEx-BlockModel.exe (hanya saat target Windows; butuh rc.exe dari Windows SDK, tersedia di runner GitHub Actions).
fn main() {
    println!("cargo:rerun-if-changed=../../build/icon.ico");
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
