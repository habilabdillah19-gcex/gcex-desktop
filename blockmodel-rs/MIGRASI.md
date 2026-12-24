# Peta migrasi GC-Ex Block Model HTML → native (Rust)

- **Acuan:** `app/index.html` 0.24.125. **Desain:** `docs/superpowers/specs/2026-12-24-blockmodel-native-design.md`.
- **Aturan pemilik (24 Des 2026, pilihan B):** tidak ada berkas native Block Model di Release dan tidak ada merge ke `main`
  sampai semua tahap selesai. Branch kerja boleh di-push di setiap akhir tahap.
- **Ukuran selesai:** `INVENTARIS.md` (dibuat `alat/inventaris.py`), bukan tabel di bawah.
  Batasnya: tombol yang dipasang lewat `addEventListener` / atribut data (mis. menu Slicer dan Ukur) tidak punya butir sendiri,
  hanya tercakup butir modulnya. Karena itu butir modul baru boleh "selesai" setelah **isi berkasnya dibaca**.
- **Acuan dikunci pada commit** (`COMMIT` di `alat/bm_html.py`), jadi pembaruan HTML di `main` tidak mengubah kunci jawaban.
- **Metode:** rekam kunci jawaban dari HTML (`alat/rekam_*.py`) → uji paritas → port → uji mutasi → UI.

| Tahap | Isi | Status |
|---|---|---|
| 0 | Kerangka, perekam kunci jawaban, inventaris, jendela | **selesai** |
| 1 | Project, folder, kunci, SQLite, lisensi | belum |
| 2 | Impor CSV / .mdl, 3D, 2D, sayatan, atribut, legenda, ukur | belum |
| 3 | Data spasial, referensi, wireframe, ortofoto | belum |
| 4 | Flitch, dig block, flagging, tujuan, multi-elemen, SG | satuan elemen saja (`satuan.rs`) |
| 5 | Laporan grade × tonase, ekspor, layout PDF | belum |
| 6 | As-Mined, register, Excel, laporan periode | belum |
| 7 | Reporting BM, ringkasan per RL, pit & progres, Topo × Pit | belum |
| 8 | Solid vein aktual | belum |
| 9 | Kerapian UI, bahasa, demo, panduan | belum |
| 10 | Kejar selisih HTML, uji Windows, CI, rilis | belum |

## Di luar cakupan
Panel lama yang tombolnya disembunyikan (`hidden`) di HTML 0.24.125 sehingga pengguna tidak bisa membukanya: Geostatistik
sayatan (variogram, estimasi OK, KNA), Plan bor, Warna, Geologi, dan Data (kartu impor database bor). Diperiksa di DOM aplikasi, 24 Des 2026. Pustaka Plotly juga
bertanda `luar` karena grafiknya diganti egui / wgpu, bukan karena fiturnya hilang.

## Asal salinan
| Berkas di sini | Asal | Commit asal | Perubahan |
|---|---|---|---|
| `bm-core/src/js.rs`, `jsmath.rs` | `pitstudio-rs/ps-core/src/` | 8843bad | komentar kepala |
| `bm-core/tests/jsmath_paritas.rs`, `data/jsmath/trig_k.json.gz` | `pitstudio-rs/` | 8843bad | nama crate |
| `bm-app/src/tema.rs`, `bm-app/fonts/` | `pitstudio-rs/ps-app/` | 8843bad | nama berkas preferensi; palet periode dibuang |

## Jebakan yang sudah ditemukan
- **Playwright Python mengirim `0.0` sebagai `-0`** lewat argumen `pg.evaluate(js, arg)`. Kirim masukan sebagai literal dengan
  `bm_html.js()`; tanpa itu tanda nol di kunci jawaban salah.

## Bug HTML yang ditemukan
Belum ada.

## Uji mutasi
| Modul | Kerusakan sengaja | Hasil |
|---|---|---|
| `satuan.rs` | aturan ppm dipindah ke bawah awalan unsur | tertangkap (363 dari 10.058 beda) |

## Membangun
```
cd blockmodel-rs
cargo test --release                                              # uji paritas
cargo build --release -p bm-app --target x86_64-pc-windows-gnu    # GCEx-BlockModel.exe (perlu mingw-w64)
python ../tools/uji/uji_regresi_bm_native.py                      # semua uji (perlu Playwright)
```
| Tanggal | Versi | Ukuran exe | DLL | Diuji di |
|---|---|---|---|---|
| 24 Des 2026 | 0.1.0 | 13,5 MB | hanya bawaan Windows | Linux Xvfb; **belum** di Windows |
