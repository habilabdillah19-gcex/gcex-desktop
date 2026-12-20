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
| 1c | Data proyek: `bacaTabel`, `desurvey`, `muatBor`, `komposit`, `intercept`, `muatSolid`/`readStr`/`readDtm`, `rasterPermukaan`, `modelDariCSV` (+ Lengkapi grid), `modelSintetis`, `modelProyek` | belum |
| 1d | `.mdl` Surpac: baca (`mdlKeTabel`) + tulis (`bangunMdl`); ekspor STR shell, outline crest/lantai | belum |
| 1e | Proyek `.owproj` (SQLite, `rusqlite`): `tulisProyek` / `bacaProyek` bolak-balik identik dengan HTML | belum |
| 2 | NPV & jadwal (skrip NPV), statistik/ringkasan | belum |
| 3 | UI egui: tata letak HTML (menu, toolbar, Project Tree, Properti dengan `SKEMA` grup, tab Peta / Penampang / 3D / NPV), panel dapat ditutup, tema, bahasa ID/EN | belum |
| 4 | Viewer 3D wgpu (blok, shell, topo, wireframe, bor) + peta level + penampang + digitasi wilayah | belum |
| 5 | Demo terpandu, tutorial, i18n penuh | belum |
| 6 | CI (`pso-rs.yml`, uji + exe), installer NSIS, masuk Release, pensiunkan HTML | belum |

Catatan teknis tahap 1a: Dinic memakai struktur graf/urutan busur identik dengan HTML (hasil bit-sama); trig/hypot Rust vs V8
berbeda ≤ 1 ulp, aman karena kerucut lereng memakai toleransi 1e-6 (sama dengan HTML). Data golden ≈ 0,5 MB (`data/mesin/`).
