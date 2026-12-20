# Peta migrasi Pit Shell Optimization (PSO) HTML → native (Rust + egui + wgpu)

Pola sama dengan Pit Studio native (`pitstudio-rs/`) dan Ore Works Rust (`oreworks-rs/`): workspace `pso-core` (pustaka murni,
tanpa UI) + `pso-app` (egui/wgpu). Tiap modul dipindah, lalu diuji **paritas** terhadap HTML (kunci jawaban diekspor Playwright dari
`prototipe-pso/Pit_Shell_Optimization.html`, data SINTETIS) sebelum UI-nya dibuat. HTML tetap rilis resmi sampai migrasi selesai;
folder ini belum mengubah installer aplikasi mana pun (tanpa kenaikan versi).

Menjalankan uji: `cd pso-rs && cargo test --release`. Kunci jawaban baru: `python pso-rs/tools/ekspor_mesin.py`.

| Tahap | Modul HTML | Status |
|---|---|---|
| 1a | Mesin optimasi: `parseSektor`, `cakram`, `polaPrecedence`, `jalankan` (nilai blok, graf, Dinic max-closure, ultimate / bersarang / pushback lantai minimum, pit eksisting, wilayah) | **selesai** — `pso-core/src/{lereng,optim}.rs`; `tests/mesin_paritas.rs` 5 skenario identik (mask, statistik, bangku, kandidat) |
| 1b | Pembangun block model: `bangunBM` (subcell di dalam solid + IDW), `domainKonsep` (KBM), `domainVein`, `indeksYZ`/`silang` | **selesai** — `pso-core/src/bm.rs`; `tests/bm_paritas.rs` 4 skenario (2 domain solid, KBM, vein dengan/tanpa wireframe) **bit-sama** (frac/grade float32 tanpa selisih); kunci `tools/ekspor_bm.py` |
| 1c | Data proyek: `bacaTabel`, `desurvey`, `muatBor`, `komposit`, `intercept`, `readStr`/`readDtm` (ASCII + biner), `rasterPermukaan`, `permukaanDariTitik`, `modelDariCSV` (+ Lengkapi grid), `modelSintetis`, `modelProyek`, topografi + pit eksisting | **selesai** — `tabel.rs bor.rs permukaan.rs strdtm.rs buat.rs`; uji `data_paritas` (tabel, 6 variasi bor, raster, titik), `strdtm_paritas` (STR 3 format ASCII + 3 biner × 2 urutan, DTM ASCII/biner/ambang buang), `buat_paritas` (3 sintetis, 4 CSV termasuk Lengkapi grid, 3 proyek termasuk KBM + vein + topo DTM); kunci `tools/ekspor_{data,strdtm,buat}.py` |
| 1d | `.mdl` Surpac: baca (`mdlKeTabel`) + tulis (`bangunMdl`); ekspor STR shell, outline crest/lantai | **selesai** — ekspor byte-per-byte, pembaca `.mdl` identik (`tests/ekspor_paritas.rs`, `mdl_paritas.rs`) |
| 1e | Proyek `.owproj` (SQLite, `rusqlite`): `tulisProyek` / `bacaProyek` bolak-balik identik dengan HTML | **selesai** — berkas HTML terbaca & ditulis ulang identik; berkas Rust terbuka di HTML (`tests/proyek_paritas.rs`, `tools/uji_proyek_balik.py`) |
| 2 | NPV & jadwal (skrip NPV), statistik/ringkasan | **selesai** — `npv.rs` identik bit-per-bit (`tests/npv_paritas.rs`) |
| 3 | UI egui: tata letak HTML (menu, toolbar, Project Tree, Properti dengan `SKEMA` grup, tab Peta / Penampang / 3D / NPV), panel dapat ditutup, tema, bahasa ID/EN | belum |
| 4 | Viewer 3D wgpu (blok, shell, topo, wireframe, bor) + peta level + penampang + digitasi wilayah | belum |
| 5 | Demo terpandu, tutorial, i18n penuh | belum |
| 6 | CI (`pso-rs.yml`, uji + exe), installer NSIS, masuk Release, pensiunkan HTML | belum |

Catatan teknis tahap 1a: Dinic memakai struktur graf/urutan busur identik dengan HTML (hasil bit-sama); trig/hypot Rust vs V8
berbeda ≤ 1 ulp, aman karena kerucut lereng memakai toleransi 1e-6 (sama dengan HTML). Data golden ≈ 0,5 MB (`data/mesin/`).
