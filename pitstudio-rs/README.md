# Pit Studio — versi native (Rust + egui + wgpu)

Prototipe langkah 1: satu `PitStudio.exe` portable (±14 MB, hanya memakai DLL bawaan Windows), tanpa instalasi.

**Unduh:** setiap build `main` di CI (`.github/workflows/build-windows.yml`, langkah *Pit Studio native*) menjalankan seluruh
uji paritas lalu menaruh `Pit-Studio-Native-Portabel-<versi>.zip` di GitHub Release yang sama dengan installer GC-Ex
(versi = `ps-app/Cargo.toml`). Ekstrak, jalankan `PitStudio.exe`; isi zip lihat `BACA_SAYA_PORTABEL.txt`.
Bila uji gagal, zip tidak terbit (CI menulis `::warning::`), Release aplikasi lain tetap jalan.

## Struktur
- `ps-core/` — mesin inti tanpa UI: model blok, pembentuk mesh 3D (permukaan mulus, dipotong di kontur bench), raycast. Diuji `cargo test -p ps-core`.
- `ps-app/` — aplikasi egui + renderer wgpu (DirectX 12 / Vulkan / OpenGL).
- `ps-core/src/jadwal.rs` — **jadwal otomatis** (port `apRun` v24: kejar ore / titik muat dinamis / pusat / tepi, kerucut lereng, akses, arah loading, kuncian SR / grade / oksida-sulfida, ore maks, peran fleet, jarak aman).
  Diuji IDENTIK terhadap 18 variasi hasil HTML 0.1.39 (sejak native 0.3.1: perbaikan kuncian Grade 0.1.38 ikut diport) (`cargo test -p ps-core --test jadwal_v24`); kunci jawaban di `data/jadwal/`, dibuat ulang dengan `data/ekspor_jadwal.js`.
- `ps-core/src/berkas.rs` — pembaca **.str** (teks & biner) / **.dxf**: `baca_str` (= `strRead`), `baca_str_rinci` (= `strReadRinci` 0.1.39,
  nomor string + deskripsi; string 8 = batas desain), `baca_garis` (= `readFileL`).
- `ps-core/src/mdl.rs` — pembaca block model Surpac **.mdl v4** (octree, kategori + kamus, atribut kalkulasi `IIF`, nilai Float32
  seperti HTML). Blok induk disimpan apa adanya; pemecahan ke sub-blok minimum untuk laporan/cadangan di tahap 5.
  Keduanya diuji IDENTIK terhadap HTML 0.1.39 (`cargo test -p ps-core --test berkas_paritas`): fikstur rekaan + kunci jawaban
  `data/berkas/harap_html.json.gz` (ter-gzip), dibuat ulang dengan `data/berkas/buat_fikstur.py` lalu `data/berkas/ekspor_berkas.js`.
- Menu **File → Impor topografi / desain / block model** (native 0.4.0): dibaca di thread latar, tampil sebagai garis 3D
  (topografi hijau, desain per nomor string — string 8 merah, kotak batas block model oranye), Project Tree + Properti.
  Kait uji tanpa dialog: `PITSTUDIO_IMPOR="topo:a.str;desain:b.str;bm:c.mdl"`.
- `ps-core/src/tin.rs` — TIN presisi (native 0.5.0): Delaunator v5 (orient = `robust::orient2d`), `tinz` (dedup 1 mm, saring
  segitiga 8× median dengan banjir dari hull), interpolasi barisentrik, `rapat` (string dirapatkan tiap 2 m). Diuji IDENTIK
  bit-per-bit terhadap HTML (`--test tin_paritas`, data `data/tin/`, dibuat ulang dengan `data/tin/ekspor_tin.js`).
- `ps-core/src/cadangan.rs` — port `mbCalc`: volume per sel grid & bench, tonase block model cara **pusat** (blok induk octree
  dipecah ke sub-blok minimum) atau **proporsional**, permukaan TIN topografi + desain (atau grid z0/fl), ruang galian tanpa
  blok = waste, kelas kadar. `siapkan(&Proyek)` memakai bagian `hitung` dari JSON proyek.
  Diuji IDENTIK terhadap HTML (`--test cadangan_paritas`: varian pusat_tin / pusat_raster / prop_tin + model octree rekaan
  5–40 m; `--test cadangan_demo`: `data/demo_k.mdl` dibaca penuh ujung-ke-ujung = hasil HTML & `data/jadwal/input.json`).
  Data dibuat ulang dengan `data/cadangan/ekspor_cadangan.js` dan `data/cadangan/buat_oktree.py`.
- Properti block model → **Cadangan per blok tambang** → **▶ Hitung cadangan**: blok tambang & input jadwal diganti hasil
  hitungan (periode lama dipertahankan per kunci), lalu jadwal otomatis dijalankan ulang.
- `ps-core/src/laporan_bm.rs` — laporan block model (native 0.6.0), port `gtDesign`/`gtTopo`/`gtAgg`/`gtCsvX`: blok di antara
  topografi & desain (atau tanpa desain = semua blok di bawah topografi), raster `gridOf`/`gridZ`, jendela baca block model
  (`jendela`, sama dengan filter pembaca HTML), poligon batas di dalam/di luar, agregasi per bench × kelas, CSV (BOM, CRLF).
  `per_periode` = grade × tonase per periode memakai fraksi galian jadwal (`PeriodeHasil.frac`).
  Diuji IDENTIK terhadap HTML (`--test laporan_bm_paritas`: 8 varian × model demo & octree, termasuk CSV;
  `--test laporan_periode`: per periode = kartu timeline jadwal). Data dibuat ulang dengan `data/laporan_bm/ekspor_laporan.js`.
  `hitung.hb` (tinggi bench) ikut diekspor dari HTML.
- Menu **Laporan** → *Block model per bench* / *Grade × tonase per periode*; Properti block model → bagian laporan
  (batas bawah, tinggi bench, poligon batas) → **▶ Hitung laporan**; tabel bisa disimpan ke CSV (**⇩ CSV**).
  Klik blok di tampilan solid kini juga menampilkan Waste (BCM) dan SR blok tambang.
- `ps-core/src/proyek_pit.rs` — berkas project Pit Studio HTML **`.pit.json`** (native 0.7.0): `cek` / `parse` = `pjCek` /
  `pjParse` (pesan sama persis), project disimpan sebagai JSON utuh (`serde_json` `preserve_order` + `float_roundtrip`)
  sehingga bagian yang belum dikenal versi native (bentuk awal, staging, jadwal, catchment, ortofoto, pit shell) ikut
  tersimpan; `susun` menambahkan lapisan topografi / desain hasil impor seperti HTML (`toFixed(3)`, `O` = `setO`).
  Diuji (`--test proyek_pit_paritas`, kunci jawaban `data/proyek/`, dibuat ulang dengan `data/proyek/ekspor_proyek.js`):
  21 varian project rusak / aneh sama dengan HTML, project demo K dibuka lalu disimpan **identik byte-per-byte**,
  project buatan native terbuka di HTML 0.1.39 tanpa peringatan.
- `ps-core/src/cadangan_pit.rs` + `ps-app/src/cadangan_ui.rs` — **cadangan otomatis** (port a99): 3 cadangan terakhir di
  folder `PitStudio_cadangan` di samping exe, dibuat saat Simpan, sebelum membuka project lain, tiap 3 menit bila
  berubah, atau manual; File → Cadangan otomatis (Pulihkan / simpan sebagai).
- Menu **File → Project baru / Buka project (.pit.json) / Simpan project (.pit.json)**: topografi tampil sebagai permukaan
  TIN berwarna elevasi + string; pit final / pit diedit sebagai lapisan desain. Kait uji tanpa dialog:
  `PITSTUDIO_PIT=a.pit.json` (buka saat mulai), `PITSTUDIO_SIMPAN=b.pit.json` (simpan setelah antrean impor selesai),
  `PITSTUDIO_CADANGAN_DIR` (folder cadangan lain).
- **Desain pit & ekspor (native 0.8.0, tahap 8 sebagian + 11)**: `clipper.rs` (port Clipper 6.4.2 JS, termasuk kebiasaan
  JSBN/V8; `--test clipper_paritas` 1000+ kasus), `desain/` (generator *Desain baru* mode dari dasar tanpa jalan: baseApply →
  benchStep → benchStrings + penghalusan a16/a27; `--test desain_paritas` 10 skenario bit-per-bit), `tin_pit.rs` /
  `permukaan_pit.rs` (tinFrom + garis patah, gridOf/gridZ, surfOf, splitTris, volOf; `--test permukaan_paritas`),
  `ekspor_pit.rs` (dayOf, xcStrings + hookTrim, .str / .dxf / .dxf permukaan / .csv; `--test ekspor_paritas`),
  `js.rs` (`toFixed` persis JS), `pit_final.rs` (rangkaian *Buat pit*; `--test pit_final_paritas` = project demo K →
  berkas ekspor identik dengan tombol Ekspor HTML). App: Desain → Pit final / ▶ Buat pit (thread latar), KPI, volume per
  bench, Ekspor (kait uji `PITSTUDIO_BUAT=1`, `PITSTUDIO_EKSPOR=folder`). Kunci jawaban: `data/clipper|desain|ekspor/`.
- `data/demo_k.json` — data demo yang diekspor dari Pit Studio HTML 0.1.39 (identik dengan v24 kecuali cap versi; sejak 0.5.0 ditambah bagian `hitung`) dengan `data/ekspor_dari_html.js` (Playwright).

## Fikstur uji
Kunci jawaban besar disimpan ter-gzip (`*.json.gz`, `demo_k.mdl.gz`); `ps-core/tests/umum` membaca `x` atau `x.gz`.
Data latihan `.mdl`/`.str` untuk `berkas_paritas` dibaca langsung dari `docs/tutorial-ps/data/PS_*` (tidak disalin).
Skrip ekspor menulis JSON biasa: kompres dengan `gzip -9 -n` sebelum di-commit (berkas `.mdl` di-`gunzip -k` dulu untuk diekspor).

## Build
```bash
cargo test -p ps-core --release
cargo build -p ps-app --release                                   # Linux
cargo build -p ps-app --release --target x86_64-pc-windows-gnu    # Windows .exe (perlu mingw-w64)
python lisensi_pihak_ketiga.py LISENSI_PIHAK_KETIGA.txt              # daftar crate + lisensi (ikut zip portabel)
```

## Kontrol 3D
Kiri-seret = putar · kanan/tengah-seret = geser · roda = zoom · klik = pilih blok.

## Bila gagal dibuka
Aplikasi menampilkan kotak pesan dan menulis `PitStudio_galat.txt` di samping .exe.
Untuk memaksa renderer tertentu: set variabel lingkungan `WGPU_BACKEND=dx12` / `vulkan` / `gl`.
