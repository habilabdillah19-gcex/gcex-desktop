# Ore Works (Rust + egui + wgpu) — migrasi lengkap (0.28.1)

Migrasi Ore Works dari satu berkas HTML (three.js) ke aplikasi desktop native
Rust. Tahap 1 = fondasi (buka `.owproj`, viewer 3D). Tahap 2 = tata letak &
UI/UX mengikuti versi HTML + ortofoto, kampanye, struktur, pemetaan, arsip GIS.
Tahap 3 = Penampang, Peta level, Belah 3D | Penampang, Tabel atribut.
Tahap 4a = **Simpan project** `.owproj` tanpa merusak isi yang belum dimigrasikan.
Tahap 4b = **Project baru** & **impor permukaan** (STR / DXF).
Tahap 4c = **impor data bor** (collar / survey / assay / geologi CSV + desurvey).
Tahap 4d = **kampanye saat impor data bor** (kolom Campaign, aturan awalan Hole ID, pilihan kampanye).
Tahap 4e = **channel / trench ke Pemetaan** saat impor data bor.
Tahap 5c-10 = **pindah lubang antar-kampanye & warna collar menurut kolom**; 5c-9 = **buka / simpan `.gcv.json` (format lama)**; 5c-8 = **editor tabel bor (Validasi & edit tabel)**; 5c-7 = **pemetaan kategori kolom & validasi impor**; 5c-6 = **log geologi, label kadar & komposit di penampang**; 5c-5 = **tampilan lubang** (bentuk, label collar); 5c-4 = **komposit sampel**; 5c-3 = **filter geologi, desain pit & area poligon**; 5c-2 = **ekspor data bor terfilter** (Collar / Survey / Assay / Geologi CSV) dan ekspor kampanye sebagai dataset;
5c-1 = filter lubang bor & kampanye.
Tahap 5b = **wireframe**: impor .msh / .dtm + .str / .obj / .dxf, panel wireframe (warna, opasitas, domain, ganti, hapus).
Tahap 5a = **permukaan & ortofoto**: topografi berkas besar, kontur, gabung topografi periode, impor ortofoto / GeoTIFF.
Tahap 5j–5k = tema, bahasa, slicing, demo, **Studio Pemetaan (F8)**, **folder Project Tree**, **UI/UX 0.38**,
**Demo Pemetaan / Analisis / Implisit**. Semua modul Ore Works HTML 0.40.2 sudah dimigrasikan (`MIGRASI.md`).

## Menjalankan (Windows)

`oreworks.exe` (artefak CI *Ore Works Rust*, atau `cargo build --release`) — satu berkas, tanpa instalasi, tanpa admin. Hanya memakai
DLL bawaan Windows (DirectX 12 / Vulkan lewat wgpu).

- Buka project: menu **Berkas → Buka** (Ctrl+O), seret berkas `.owproj` ke
  jendela, atau `oreworks.exe "D:\data\Project_Z1.owproj"`.
- Kamera: seret kiri = orbit; seret kanan/tengah atau Shift+seret = geser;
  roda = zoom; klik ganda = pas ke data. Menu **Tampilan** untuk Plan/Oblik/arah.
- `ow-render.exe proyek.owproj keluaran.png [--semua] [--plan]` — render tanpa
  jendela (untuk uji/laporan).

## Yang sudah dimigrasikan (tahap 1)

| Bagian | Status |
|---|---|
| Pembaca `.owproj` (SQLite, deflate, `$p/$b/$s/$ta/$t`, kolam biner) | ✅ |
| Permukaan: TIN (Delaunay + dedup + batas sisi maxE + kupas tepi + mask topo) | ✅ identik dengan HTML |
| Wireframe (DXF/STR yang sudah tersimpan) | ✅ |
| Data bor: collar, jejak lubang, warna Au (skala log, palet sama) | ✅ |
| Project Tree, Properti, cari objek, centang tampil | ✅ |
| Viewer 3D wgpu (MSAA 4×, transparansi, garis sumber) | ✅ |
| Objek tersembunyi dibangun hanya saat ditampilkan (di thread latar) | ✅ |

Uji kesetaraan dengan project nyata Z1 (`tests/kesetaraan.rs`; project dan angka harapannya di luar repo:
`OW_PROJ=... OW_HARAP=harap.json cargo test --release`):
jumlah segitiga 4 permukaan 6.556 / 7.307 / 476.768 / 475.072 dan wireframe
107.267 — sama persis dengan versi HTML. Buka project 0,9–1,2 dtk (HTML 0.40.1.2:
6,3 dtk sebelum perbaikan, ~1,3 dtk sesudah).

## Tahap 2

Tata letak meniru HTML: bilah judul gelap (logo, chip project, menu), toolbar
(Plan/WSW/ENE/NNW/Oblik, VE, Label, Legenda, Data, Project, PNG, layar penuh),
pohon PROJECT dengan centang tiga-status & ikon, tab di atas viewport, panel
PROPERTI | DATA, legenda melayang, kompas, skala, bilah status.

| Bagian | Status |
|---|---|
| Ortofoto: tekstur + world file, ditempel ke permukaan target (atau datar), mipmap | ✅ |
| Kampanye: anggota/turunan/daftar Hole ID, warna collar (kampanye/ore/kadar) | ✅ |
| Bidang struktur (strike/dip/L/H, usulan lebih transparan) + label | ✅ |
| Pemetaan: urat/channel/kontak/lereng/poligon/titik, interval kadar channel, drape ke topo | ✅ |
| Titik pick-up (label ID/RL/kode, garis penghubung) | ✅ |
| Arsip GIS: kelas kuantil/kategori, garis, isi poligon (earcut), titik, label | ✅ |
| Status tampil & gaya dari `ui` tersimpan (lapisan, radius lubang/collar, VE) | ✅ |
| Simpan gambar PNG viewport | ✅ |

Pendekatan yang berbeda dari HTML (hasil visual hampir sama):
- isi poligon pemetaan yang di-drape memakai segitiga topo yang titik beratnya
  di dalam poligon (HTML memotong segitiga persis);
- elevasi GIS memakai TIN topo tepat (HTML memakai grid);
- filter jenjang (bench) kampanye belum dipakai; simbol strike/dip titik
  struktur dan simbol urat belum digambar; koordinat kursor di 3D belum ada (di kanvas 2D sudah).

## Tahap 3

| Bagian | Status |
|---|---|
| Tab **Penampang** (vertikal): port `scCollect/scCut/scDraw` — lubang bor (warna Au), potongan permukaan, wireframe, bidang struktur, label ID, grid RL, arah W/E, skala, legenda potongan | ✅ |
| Tab **Peta level** (irisan horizontal pada RL ± tebal) | ✅ |
| Parameter: azimut, pusat E/N, geser, panjang, RL, tebal ±, langkah, Mundur/Maju (PgUp/PgDn), Pusat dari tampilan | ✅ |
| Penampang tersimpan di project (`penampang`) dapat dipilih; Simpan ke daftar project | ✅ |
| Penampang ↔ Peta level saling terhubung: garis penampang di peta, garis RL di penampang; klik-kanan / Ctrl+klik memindahkan pusat / RL | ✅ |
| **Belah 3D \| Penampang** + bidang sayatan digambar di 3D | ✅ |
| Koordinat E/N/RL kursor di bilah status (kanvas 2D) | ✅ |
| Tab **Tabel atribut**: collar, interval assay, GIS, fitur pemetaan, interval channel, titik pick-up; cari, urut kolom (klik kepala), ekspor CSV, gulir virtual | ✅ |

Belum dari slicing HTML: sampel di atas cut-off (titik), titik struktur & plan bor
di penampang, envelope, inset lokasi, ekspor PNG kanvas 2D, seri penampang,
"Tarik garis sayatan" di 3D, potong-3D (hanya slab).

## Tahap 4a — Simpan project

**Berkas → Simpan project** (Ctrl+S, juga tombol disket di toolbar) dan **Simpan sebagai…**
(Ctrl+Shift+S). Yang tersimpan: centang tampil setiap objek (permukaan, wireframe, dataset,
ortofoto, bidang struktur, fitur pemetaan, titik pick-up, tabel GIS), kampanye aktif, dan
daftar penampang. Judul jendela bertanda `*` selama ada perubahan; membuka project lain,
memuat ulang, atau menutup jendela menanyakan **Simpan / Jangan simpan / Batal**.

Cara menyimpan (`src/simpan.rs`): berkas asal disalin ke berkas sementara di samping tujuan,
hanya JSON bagian yang berubah yang ditambal (rujukan biner tetap), `VACUUM`, lalu diganti
nama ke tujuan. Tabel bor asli, biner, dan bagian yang belum dimigrasikan (pemodelan, komposit,
filter, ...) tidak disentuh. Angka dibaca & ditulis ulang persis (serde_json `float_roundtrip`).
Diuji pada project nyata: semua bagian lain identik, ukuran berkas sama, versi HTML 0.40.2
membuka hasilnya tanpa galat dan membaca perubahan centang & penampang.

## Tahap 4b — Project baru & impor permukaan

**Berkas → Project baru** (Ctrl+N) membuat project kosong di memori dengan isi awal yang sama
seperti project kosong versi HTML 0.40.2 (`src/templat_kosong.json`). Berkasnya dibuat saat
pertama disimpan (Ctrl+S membuka *Simpan sebagai*).

**Permukaan → Impor topografi / Impor desain pit** (pilih banyak berkas `.str`, `.dxf`, `.txt`),
atau jatuhkan berkas ke jendela (= topografi), atau `oreworks.exe berkas.str`. Pembaca
(`src/impor.rs`) diport baris per baris dari `strRead` HTML: STR teks Surpac, STR biner
(BE/LE), DXF (LWPOLYLINE, POLYLINE, LINE, POINT, TEXT). Diuji sama persis dengan versi HTML
pada 9 berkas sintetis. Aturannya juga sama: project kosong mendapat titik acuan lokal dari
rata-rata titik berkas pertama (dibulatkan), peringatan bila berkas > 5 km dari data,
warna / opasitas bawaan topo `#b5c98e` 0,7 dan pit `#8fb0d9` 0,85, koordinat disimpan 3 desimal
(`toFixed(3)`), bagian ≥ 2048 bita dimampatkan. Versi HTML 0.40.2 membuka project buatan
Rust tanpa galat.

Belum: berkas ≥ 20 MB (penjarangan `topoStream` HTML), DTM, GeoTIFF, gabung permukaan.

## Tahap 4c — Impor data bor

**Data bor → Impor collar / survey / assay…** membuka panel seperti versi HTML: empat slot
CSV (Collar, Survey, Assay, Geologi), pilihan kolom Au, Nama, Mode (Upsert / Append) dan
Jenis lubang (Otomatis / GC / Eksplorasi), Kampanye (Otomatis / kampanye dasar). Inti pemrosesan (`src/bor.rs`) diport baris per
baris dari `csvRead`, `dsKind`, `desurvey`, `dlNum` dan `dsBuild`: pemisah `,` `;` tab, desimal
koma, nama kolom yang dikenali (`RX`), batas deteksi (`<x`, `≤x`, negatif, `>x`, ≤ −90 = kosong),
kolom elemen lain, desurvey per selang survey, titik acuan project kosong dari rata-rata collar,
penentuan GC / Eksplorasi / channel, urutan kunci objek JavaScript. Pada 7 kasus CSV sintetis
hasilnya sama dengan `dsBuild` HTML 0.40.2 (selisih ≤ 1e-9); angka acuannya ada di
`tests/bor.rs`. Dataset disimpan ke bagian `dataset` dengan kunci seperti `prjState` HTML, dan
HTML 0.40.2 membukanya tanpa galat.

Kampanye (tahap 4d) seperti `kpImpor`: kampanye pilihan → kolom Campaign di collar (membuat
kampanye baru `k<n>`, warna dari palet HTML) → aturan awalan Hole ID project → kampanye lama
lubang → kampanye dasar GC / Eksplorasi; lubang yang tidak dikenali disebutkan. Kampanye baru
disimpan ke `kampanye.list` / `kampanye.n`. Tiga kasus sama dengan HTML (`tests/bor.rs`).

Channel / trench (tahap 4e, `src/kanal.rs`) seperti `dsChToFm` + `fmChDs`: lubang hampir datar
atau ber-Hole_Purpose channel / trench masuk ke **Pemetaan** sebagai fitur Channel sampling
(lintasan disederhanakan, interval dari assay + Sample ID + geologi yang paling bertumpuk; tanpa
assay → interval geologi, atau satu interval sepanjang lintasan), channel dengan nama sama
diperbarui, unsur kolom assay ditambahkan ke daftar unsur pemetaan, dan dataset
**Channel sampling (pemetaan)** dibangun ulang dari semua channel ber-interval. Saat disimpan
fitur masuk ke bagian `pemetaan` dan dataset channel diletakkan sebelum dataset bor baru (seperti
HTML), lalu project dibuka ulang dari berkas. Tiga kasus (channel baru, diperbarui, geologi saja,
tanpa assay / geologi) sama dengan HTML 0.40.2; HTML membuka berkas hasil Rust tanpa galat.
Project baru di memori kini memakai templat HTML (daftar unsur bawaan Au_ppm, Ag_ppm, …).

Belum: pemetaan kolom manual & validasi tabel (`vg*`), tabel mentah `ds<N>_*`.

## Tahap 5a — permukaan & ortofoto

- **Topografi berkas besar** (`topoStream`): berkas ≥ 20 MB dibaca bertahap (STR teks / biner per 8 MB, DXF),
  titik di luar area data bor + penyangga dilewati, lalu dijarangkan sepanjang string bila melebihi batas.
  Menu **Permukaan → File besar** (Otomatis / Selalu potong ke area data bor / Seluruh isi file, penyangga, maks).
- **Aturan bawaan & kontur** (`sfBuild` / `konturTIN`): pick-up → batas sisi otomatis (tepi) + tampil kontur halus,
  berkas kontur → batas sisi otomatis; kontur indeks tiap 5 interval. Delaunay kini port langsung
  **Delaunator v5** + robust-predicates (crate lama memberi urutan segitiga berbeda dari HTML).
- **Gabung topografi (periode)** (`sfGabung`): pilih topografi + tanggal survei, penyangga di tepi data baru;
  titik periode lama yang tertimpa dibuang, ortofoto pindah ke topo gabungan, sumber disembunyikan.
- **Impor ortofoto** (`#orf` / `orTiff`): JPG / PNG / WebP / GIF / BMP + world file (pasangan menurut nama),
  tanpa world file → batas koordinat manual (`orxok`, isian awal dari batas permukaan); GeoTIFF (tag ModelTiepoint /
  ModelPixelScale / ModelTransformation atau `.tfw`, EPSG / peringatan koordinat geografis, overview, strip / tile,
  RGB(A) / abu-abu 8–16 bit / berpalet), turun-resolusi ≤ 4.096 px bilinear seperti geotiff.js; GeoTIFF > 40 juta
  piksel dibaca per potongan (memori kecil). Sumber disimpan sebagai JPEG 0,85 (`orSrc`).
- **Panel ortofoto**: drape ke topografi / desain pit / datar di RL, opasitas, relief, kualitas (Seimbang / Tajam),
  hapus. Disimpan sebagai tambalan `orto` (tambah / setel / hapus).

Uji paritas (data sintetis dibuat oleh uji; angka acuan dari HTML 0.40.2): `tests/permukaan.rs` (urutan Delaunay,
`topoStream` 3 kasus, kontur bawaan 3 periode, gabung 3 penyangga) dan `tests/orto.rs` (7 GeoTIFF — piksel identik
dengan `orTiff`, world file, batas manual, `orSrc`, simpan → buka). HTML membuka project hasil Rust (topo gabungan,
3 ortofoto) tanpa galat.

Belum di 5a: kualitas **Tajam** (tile dibaca langsung dari GeoTIFF asli saat kamera mendekat) — pilihan disimpan,
tampilan memakai tekstur dasar. Lihat `MIGRASI.md`.

## Tahap 5b — wireframe

- **Impor wireframe** (menu **Wireframe**, port `#wif`): Leapfrog `.msh` (ARANZ, little / big endian),
  Surpac `.dtm` teks / biner + `.str` pasangannya (pasangan menurut nama di header DTM, penomoran titik P / PS),
  `.obj` (indeks negatif, faset > 3 dipecah kipas), `.dxf` (3DFACE + polyface mesh). Beberapa berkas sekaligus;
  pesan per berkas seperti HTML (jumlah segitiga, RL, peringatan bila berjarak > 5 km, `.str` saja).
  Warna dari palet `WPAL`, opasitas 0,55; project kosong memakai verteks pertama sebagai titik acuan (`OSETF`).
- **Panel wireframe** (`wiList`): warna, opasitas, domain analisis (bawaan = nama berkas), centang "dipakai di
  analisis", ↻ ganti berkas (warna / opasitas / domain tetap), ✕ hapus. Disimpan sebagai tambalan `wireframe`
  (tambah / setel `col` `op` `dom` `useDom` `nm` `v` `t` / hapus).

Uji paritas `tests/wireframe.rs`: 9 berkas sintetis (msh LE / BE, dtm terpisah / polos / biner, obj, dxf, dua galat)
— jumlah verteks / segitiga, Σ koordinat, sidik indeks, dan pesan galat sama dengan `readMsh` / `readDtm` /
`readObj` / `readDxfMesh` HTML 0.40.2; simpan → buka (tambah, setel, hapus). HTML membuka project hasil Rust
(4 wireframe, opasitas / domain disunting, berkas diganti) tanpa galat.

Belum di 5b: centang global sisi segitiga wireframe (`wie`).

## Tahap 5c-1 — filter lubang bor & kampanye

- **Data bor → Filter lubang…** (panel Filter HTML): berlaku untuk kampanye tertentu, Hole_ID berisi (dipisah `;`),
  bench (`295; 300-310`, pilih dari pola `_bench_` di Hole_ID, tanpa pola = RL collar dibulatkan 5 m), RL collar
  min–maks, intercept ore (ada / tanpa), filter kadar Au per interval (di luar rentang disembunyikan / abu-abu),
  hanya bagian di bawah topografi (lubang dipotong di permukaan topografi terendah yang tampil), reset, dan
  "Tampil N dari M lubang". Isian diterapkan 300 ms sesudah ketikan terakhir seperti HTML.
- **Jadikan kampanye baru** (`kpbaru`): kampanye turunan = tautan ke induk + aturan filter.
- **Data bor → Kampanye pemboran…**: centang / warna, ✎ ganti nama (dan jenis bila belum berisi lubang),
  ❄ bekukan (daftar Hole_ID tetap), ✕ hapus (turunan tanpa induk ikut terhapus), + Kampanye, Aturan awalan…,
  Gabung (merge)…, dan **warna kepala collar** (kampanye / intercept ore / kelas kadar per lubang).
- Disimpan: bagian `kampanye` ditulis utuh (kunci HTML seperti `mrg`, `f`, `ids`, `cw` dipertahankan) dan bagian
  `filter` (`flid`, `flbe`, `flr0`, `flr1`, `fltp`; seperti HTML, cakupan kampanye / ore / kadar tidak disimpan).
- **Perbaikan**: kampanye turunan dengan aturan **bench** kini benar (dulu aturan bench diabaikan sehingga semua lubang
  induk ikut; uji `turunan_k2`: kode lama 41 lubang, HTML 5).

Uji paritas `tests/saring.rs`: 80 lubang sintetis × 14 kasus filter (Hole_ID, bench, RL, ore, cakupan kampanye,
kampanye mati, kampanye turunan bench / ore, isian huruf) sama dengan `holePass` HTML 0.40.2, `hBench` sama,
dan bagian `kampanye` bolak-balik utuh. HTML membuka project hasil Rust (kampanye turunan, dibekukan, warna collar
ore, filter) tanpa galat dengan jumlah lubang yang sama.

Belum di 5c-1: pindahkan lubang ke kampanye, warna collar menurut kolom collar,
filter kadar unsur selain Au (lihat `MIGRASI.md`).

## Tahap 5c-2 — ekspor data bor terfilter

- Tabel assay & geologi tiap dataset kini dimuat (`ael` / `acols`, `geo` / `gcols`).
- **Filter lubang → ⇩ Ekspor data bor terfilter (CSV)** (`f2exp`): pilih folder; ditulis `Collar_terfilter_<tgl>.csv`,
  `Survey_…`, `Assay_…`, `Geologi_…` (UTF-8 BOM, CRLF, kutip CSV seperti `fmQ`) dari lubang yang lolos filter dan
  interval yang lolos filter kadar Au / di bawah topografi (dinilai di titik tengah interval). Survey ditulis per
  belokan lintasan (segmen searah dilewati), dip / azimuth 2 desimal; Collar E/N/RL 3 desimal; dataset pemetaan
  (channel) tidak ikut, seperti HTML.
- **Kampanye pemboran → ⇩** (ekspor kampanye sebagai dataset): hanya anggota kampanye itu (filter Hole_ID / bench / RL
  diabaikan), nama berkas memakai nama kampanye (`Collar_GC_<tgl>.csv`). Seperti HTML 0.40.2, filter kadar / topografi
  tetap berlaku pada interval.

Uji paritas `tests/ekspor.rs`: project sintetis (5 lubang, assay + geologi dengan nilai berkutip) × 9 kasus (semua, Hole_ID,
kadar, kadar min, RL, intercept ore, kosong, 2 ekspor kampanye) — isi keempat CSV sama persis dengan keluaran `f2exp`
HTML 0.40.2. Uji GUI: berkas yang ditulis aplikasi (filter Hole_ID & ⇩ kampanye GC) sama byte-per-byte dengan HTML.

## Tahap 5c-3 — filter geologi, desain pit, area poligon

- Panel Filter lubang bertambah (`#f2` HTML): **Filter geologi** (kolom geologi dataset menyala, daftar kode dengan
  warna & total panjang, semua / kosongkan, "(tanpa data)"), **Hanya di dalam desain pit** (bagian lubang di antara
  desain pit dan topografi; nonaktif bila tidak ada desain pit menyala), dan **Area poligon**: ✎ Gambar poligon
  (klik di 3D, klik ganda / Enter = selesai, Esc = batal, Backspace = hapus titik terakhir, lalu nama), Impor…
  (DXF POLYLINE / LWPOLYLINE, CSV Easting–Northing + nama poligon, Surpac STR), Ekspor… (`Poligon_area.dxf` +
  `Poligon_area.csv`), "Pakai poligon sebagai filter", daftar poligon (centang, warna, n titik · luas, ✕).
- Uji posisi = `passPos` di titik tengah tiap segmen lubang (3D: di luar disembunyikan / abu-abu) dan di titik tengah
  interval (ekspor CSV).
- Disimpan di bagian `filter2` (`f2Save`), dibuka lagi oleh Rust maupun HTML.
- Catatan: titik poligon gambar diambil pada bidang datar setinggi pusat pandangan (HTML: permukaan yang terkena
  klik bila ada) — di tampilan Plan hasilnya sama.

Uji paritas: `tests/ekspor.rs` bertambah 8 kasus (kode geologi, tanpa data, geologi + kadar, poligon, poligon mati,
poligon tidak dipakai, poligon + geologi + ekspor kampanye) — 17 kasus sama persis dengan `f2exp` HTML;
`tests/poligon.rs`: pembaca DXF / CSV / STR (7 poligon, nama & warna) dan ekspor DXF + CSV sama dengan HTML.
Uji GUI: kolom Lith, kode dikurangi, impor poligon, gambar poligon → simpan; HTML membuka project dengan `F2` identik
tanpa galat; Rust membuka ulang dengan filter pulih.

## Tahap 5c-4 — komposit sampel

- **Data bor → Komposit sampel…** (`kmbox` HTML): economic composite ore / waste aturan dilusi Basic (seperti
  Leapfrog) — kampanye, unsur, assay hilang (nilai tetap / rata-rata pengapit), batas kadar tinggi, cut-off, arah
  (turun / naik / keduanya), panjang ore minimum, waste total & berurutan maksimum, pertahankan ore pendek berkadar
  tinggi (GT), komposit dua kali, tebal sebenarnya (dip / arah dip).
- Pratinjau per lubang (pita Assay dan Komposit + ringkasan), **Simpan set** (nama sama = ditimpa, nama kosong =
  "COG … unsur"), **Ekspor CSV** (`Komposit_<set>.csv`), **Hapus set**, **Tampilkan komposit (3D)**: interval ore
  digambar sebagai silinder jingga tebal di atas jejak lubang.
- Disimpan di bagian `komposit` (set, set aktif, parameter), dibuka lagi oleh Rust maupun HTML.
- Belum: strip komposit + label di penampang / Studio.

Uji paritas `tests/komposit.rs`: inti `KM.hitung` pada 60 set interval sintetis (celah, tumpang tindih, assay hilang)
× 7 kombinasi parameter × dengan / tanpa bobot = 840 kasus identik dengan HTML; 4 set tingkat project (termasuk tebal
sebenarnya & filter kampanye) — baris, pesan, dan CSV identik; `toFixed` / `parseFloat` seperti JavaScript.
Uji GUI: simpan set → CSV sama byte-per-byte dengan HTML; HTML membuka project hasil Rust dengan set aktif tanpa galat.

## Tahap 5c-5 — tampilan lubang

- Properti dataset bor → **Gaya lubang bor**: Trajektori (garis lubang), Collar (titik awal lubang), **Label collar
  (Hole ID)** (maks 2000 label seperti HTML; lebih dari itu diberi catatan "persempit dengan Data bor → Filter"),
  **Bentuk lubang** Silinder / Garis, **Bentuk collar** Bola / Titik (7 px), jari-jari lintasan & collar.
- Disimpan di bagian `ui` (`v.hshp` / `hrad` / `cshp` / `crad`, `c.htrj` / `hcol` / `hclb`) — hanya kunci yang
  berubah, kunci `ui` lain (lapis, VE, dst.) dipertahankan; HTML membaca nilainya saat membuka project.

Uji: `simpan::uji_baru::tambal_ui_gaya_lubang` (bagian `ui` dibuat bila belum ada, kunci lain utuh). Uji GUI: label
on, Garis, Titik → Simpan sebagai; HTML membuka project dengan `hshp=line`, `cshp=pt`, `hclb` tercentang, tanpa galat.

## Tahap 5c-6 — log geologi, label kadar & komposit di penampang

- Bilah **Log geologi** di Penampang / Peta level (muncul bila dataset tampil punya kolom geologi atau assay):
  kolom **kiri** / **kanan** (kolom geologi atau *Assay: Au*; bawaan = kategori `gcat` lith / alt, lalu nama kolom
  Lith… / Alt…), **label** adaptif / semua / mati, **lebar** pita otomatis / 3–14 px, centang **Kadar**.
- Pita warna per kode (palet `GPAL` urut total panjang, kanan digeser 5 warna), label kode berprioritas tanpa
  tabrakan dengan Hole ID (adaptif: selain batuan dominan; assay ≥ cut-off), legenda kode, label kadar tiap deret
  interval berkadar sama (≥ cut-off pada mode adaptif), info hover di kaki kanvas (lubang · kedalaman · interval
  geologi · Au).
- **Komposit** set aktif digambar di penampang: interval ore jingga tebal / waste abu tipis di samping jejak lubang,
  label "panjang m · kadar" (centang *Label* di jendela Komposit).
- `gcat` dataset kini dibaca dari project.

Uji: `log_geo::uji::format_id` (format angka `toLocaleString('id-ID')`, ringkas label). Uji GUI: sayatan az 90°
melalui EX_01 / EX_02 project sintetis — pita, label kode / kadar, legenda, strip & label komposit, dan teks hover
sama dengan HTML pada sayatan yang sama.

## Tahap 5c-7 — pemetaan kategori kolom & validasi impor

- Slot impor data bor kini memakai pemetaan kolom HTML 0.10.0+ (`vgGuess` → `vgMapped`): header tidak baku
  (Lubang, Timur, Utara, Elevasi, Kedalaman, Kemiringan, Arah, Dari, Sampai, Batuan, Ubahan, …) dan tebakan dari isi
  (From/To = dua kolom angka berurutan, Hole_ID = kolom teks pertama, unsur = kolom ≥ 60% angka) dikenali.
- Tiap slot: tautan **Kolom** (dialog *Kategori kolom*: contoh isi, kategori per kolom, kategori unik dijaga,
  *Deteksi otomatis*, *Simpan* walau ada kolom wajib kosong setelah konfirmasi) dan status validasi
  (**n galat · n peringatan** / **✓ tanpa masalah**) dari 24 aturan `vgCheck` (Hole_ID kosong / ganda / beda huruf /
  tidak ada di Collar, koordinat bukan angka / jauh dari lubang lain, dip / azimuth di luar rentang, kedalaman,
  From/To, interval ganda / tumpang tindih / celah, Sample_ID, nilai assay bukan angka, Au sangat tinggi, litologi
  kosong).
- Pilihan kategori disimpan sebagai **templat** (`colmap.json` di folder konfigurasi pengguna, padanan
  `localStorage['ow.colmap']`): kolom bernama sama di berkas berikutnya otomatis memakai kategori itu.
- Dataset hasil impor menyimpan `gcat` (kategori kolom geologi; dipakai pilihan bawaan Log geologi) dan `raw`
  (tabel mentah + kategori, ≤ 3 juta sel) seperti HTML.

Uji `tests/validasi.rs`: 200 set tabel sintetis (header & isi acak, galat sengaja) — kategori, pesan kolom, header
terpetakan, `gcat`, seluruh isu / aturan / baris identik dengan HTML; regresi header tidak baku (jalur lama 0 lubang,
jalur baru 3 lubang). Uji GUI: impor Collar/Assay/Geologi berheader Indonesia → dataset (lubang, kadar, geologi,
`gcat`, `raw`) identik dengan HTML yang mengimpor berkas sama.

## Tahap 5c-8 — editor tabel bor (Validasi & edit tabel)

- Jendela **Validasi & edit tabel** (`vgOpen`): dibuka dari tautan **Periksa** / tombol *Validasi & edit tabel* di
  jendela impor (tabel yang belum diproses), atau dari tombol **▦ Validasi & edit tabel** di properti dataset yang
  menyimpan tabel mentah (`raw`).
- Grid gaya spreadsheet bervirtualisasi: tab per tabel dengan jumlah galat / peringatan, sel galat merah / peringatan
  kuning, sel yang diedit biru, nomor baris berwarna menurut tingkat terburuk, kepala kolom = nama + kategori (klik =
  urut naik / turun / lepas; angka bila semua angka, selain itu urutan alami), kepala & nomor baris lengket.
- Edit: klik dua kali / ketik / F2 / Enter; Enter / Tab menyimpan lalu pindah, Esc batal; panah, PageUp/Down,
  Home/End; Delete mengosongkan sel (atau menghapus baris terpilih); Backspace; Ctrl+C / Ctrl+V (tempel tab dari
  Excel); klik / Shift / Ctrl+klik nomor baris = pilih baris; **+ Baris** (Hole_ID disalin, From = To baris sumber),
  **Hapus baris** (konfirmasi bila > 1), **↶ Batal** / Ctrl+Z. Validasi ulang setiap perubahan.
- Cari Hole_ID / nilai, *Hanya baris bermasalah*, panel samping: ringkasan aturan (klik = saring) dan daftar
  masalah (maks 1.500; klik = ke sel). **Kolom…** membuka *Kategori kolom* untuk tabel yang sedang dibuka.
- Ekspor: **CSV tabel ini** / **Semua tabel** (`<nama>_valid.csv`, header & pemisah asli, CRLF) dan **Laporan
  masalah** (`Laporan_validasi_<dataset|impor>.csv`).
- **Proses dataset** (sumber slot) memproses impor dengan tabel yang sudah diedit; **Bangun ulang dataset** (sumber
  dataset) membangun lubang dari tabel mentah yang diedit (nama, mode, `fm`, tampil dipertahankan; `raw` & `gcat`
  diperbarui). Dataset tersimpan yang dibangun ulang ditulis saat disimpan dengan tambalan baru
  `Tambal::GantiItem` (`dataset[i]` diganti utuh).

Uji `tests/tabel_bor.rs`: ekspor CSV / nama berkas seperti HTML, laporan masalah, susunan tampil (saring, cari,
urut angka / teks), sisip baris, bangun ulang dataset dari tabel mentah tersimpan → `GantiItem` → buka ulang
(collar Timur salah ketik `40O030` terbaca 40 → setelah diedit 400030). Uji GUI: impor → Periksa → edit dua sel
(galat & peringatan hilang), Ctrl+Z, + Baris, ekspor, Proses dataset → simpan → editor dataset → edit Au → Bangun
ulang → Ctrl+S; berkas dibuka di HTML lalu HTML membangun ulang dari `raw` yang sama: holes / hi / info / geo / ael /
gcat identik.

## Tahap 5c-9 — `.gcv.json` (format project lama)

- **Buka project…** menerima `.gcv.json` (teks JSON `prjState`): isinya diubah menjadi `.owproj` sementara (bagian =
  kunci state), dirapikan seperti `prjOpen` HTML (dataset `fm` → lubang channel, interval tanpa `v` → `v:{}`), lalu
  dibuka seperti biasa. Simpan pertama = *Simpan sebagai* `.owproj` (isi berkas lama + perubahan). Paket zona
  (`bawaan`) belum didukung dan ditolak dengan pesan.
- **Berkas → Simpan sebagai .gcv.json (format lama)…**: seluruh isi project (berkas + perubahan belum disimpan)
  sebagai satu JSON dengan urutan kunci `prjState`, nama `Project_<nama>_<yyyymmdd>_<hhmm>.gcv.json`. Berkas yang
  sedang dibuka tidak berubah.
- Perbaikan: tabel mentah dataset yang disimpan HTML sebagai tabel SQL (`{$sql:"ds1_assay"}`) kini diurai
  (sebelumnya editor tabel membuka tabel kosong); urutan kunci objek project (urutan Hole_ID di `geo` / `ael` /
  `hi`) dipertahankan seperti berkas (`V::Obj` = `IndexMap`).

Uji `tests/gcv.rs`: `.gcv.json` yang disimpan HTML dari project sintetis dibuka → semua bagian sama dengan
`.owproj` sumbernya; ekspor Rust dari `.owproj` itu sama dengan `.gcv.json` HTML (isi & urutan kunci; regresi urutan
Hole_ID GAGAL di kode lama); `prjOpen` (channel, `v` kosong, tolak bukan project / paket). `tests/tabel_bor.rs`
`raw_tabel_sql_dari_html` (regresi `$sql`: 0 baris di kode lama). Uji GUI: buka `.gcv.json` → Ctrl+S → `.owproj`;
ekspor `.gcv.json` → dibuka HTML tanpa galat, identik dengan ekspor HTML kecuali waktu `dibuat`.

## Tahap 5c-10 — sisa kampanye pemboran

- **Pindahkan ke kampanye…** (`kpPindahDlg`): dari properti dataset (semua lubangnya) dan dari panel impor
  (lubang yang tidak dikenali kampanyenya). Pilih kampanye dasar atau *+ Kampanye baru…* (nama + jenis). Lubang
  mendapat `kp` kampanye itu dan jenis GC / EKS-nya (channel tetap CH).
- **Ubah jenis kampanye berisi lubang** (✎): jenis semua lubang anggotanya ikut berubah.
- **Aturan awalan → Terapkan juga ke data yang sudah ada**: lubang yang awalannya cocok dipindah ke kampanye aturan.
- **Hapus kampanye dasar**: `kp` lubangnya dilepas (kembali ke GC / Eksplorasi menurut jenisnya), seperti HTML.
- **Warna kepala collar → Kolom collar**: kolom tambahan file collar (`h.cx`), nilai urut alami, palet & legenda
  seperti HTML; legenda kelas kadar juga sekarang tampil per kelas.
- Perubahan lubang disimpan sebagai ganti item dataset; 3D dibangun ulang (penanda versi dataset).

Uji `tests/kampanye.rs` (pindah / lepas `kp` seperti `pindah`, CH tetap; warna & legenda kolom collar; legenda kelas
kadar). Uji GUI dengan berkas sintetis: pindah dataset ke kampanye baru (EKS) → ubah jenis ke GC → aturan
`GC_ = GC` diterapkan ke data lama → hapus kampanye; tiap langkah disimpan lalu dibuka HTML: `kp` / `src` lubang,
jumlah anggota kampanye, `kpWarna` mode kolom dan `kpLegItems` sama, tanpa galat.

## Tahap 5d — Plan bor

Menu **Plan bor** (dan jendela *Plan bor*, seperti panel `pl` HTML):
- **Impor plan bor (.csv)** (`plParse`: Hole_ID / Easting / Northing / RL / Azimuth / Dip / Depth + kolom lain dipertahankan),
  **Plan baru (hari ini)**, plan aktif, warna, tampil / sembunyi, hapus.
- **Parameter titik**: Bench, No. berikut, format nama `{BENCH}_{NO}`, Az / Dip / Depth, elevasi collar dari topografi
  atau RL tetap, kolom lain (Distance, Extension, Lift, Drift, Comment); nilai awal dari lubang yang ada (`plInitDef`).
- **Buat titik di 3D**: *Titik* (klik = tambah, tarik = pindah, Shift+klik = hapus), *Garis* (tekan–tarik–lepas, titik
  tiap spasi), *Grid area* (klik sudut, klik ganda / klik titik pertama = selesai, baris searah azimuth, zigzag).
  Esc = batal / selesai. Paling mudah dari tampilan Plan.
- **Terapkan ke semua**, **Nomori ulang**, **Hapus semua titik**, jarak min. ke lubang lama (merah di editor).
- **Editor plan**: sunting sel, hapus / tambah baris, RL dari topografi, geser semua (E / N / RL), ekspor CSV
  (`plExport`: CRLF, RL dibulatkan bila dicentang, nama `_edit` bila diedit).
- Disimpan di bagian `plan` project.

Uji `tests/plan.rs` (paritas `plParse`, `plExport`, `plNextId`, nama titik, `plInitDef`, titik garis / grid terhadap
keluaran HTML). Uji GUI: impor CSV sintetis → tambah titik, geser, hapus, garis, grid → sunting sel, tambah baris,
geser E → ekspor; project disimpan lalu dibuka HTML: ekspor `plExport` HTML **identik byte** dengan ekspor Rust.

## Tahap 5e — Struktur

Menu **Struktur → Struktur…** (panel `<h2>Struktur</h2>` HTML):
- **Tampilan**: kelompok geologi / vein, lapisan titik struktur & bidang, bentuk 3D titik (cakram, bidang, simbol peta
  gaya USGS), ukuran, label dip/arah, panjang × tinggi & arah bidang, transparansi, label nama bidang.
- **Titik struktur**: formulir tambah (kategori, jenis, ID otomatis, E/N/RL, *Ambil dari 3D*, dip + dip direction atau
  strike, tebal vein, keterangan); impor CSV (Tambah / Ganti semua, kategori otomatis, RL kosong = dari topografi),
  template & ekspor CSV; daftar per kategori dengan ubah / lihat / hapus.
- **Jejak dari pemetaan** (`sl`): *Jadikan / Perbarui bidang* dan *Jadikan semua bidang*; dip & dip direction dari
  atribut, dari bentuk 3D jejak, atau dari isian `dip/dipdir` di baris jejak (pengganti `prompt` HTML).
- **Bidang struktur**: *Gambar struktur* (tekan–tarik–lepas di 3D, dip bawaan & tinggi dari isian), impor
  .str / .dxf / .msh / .dtm+.str / .obj (jejak datar → dip dari isian; selain itu bidang hasil fit / mesh), ekspor
  .str / .dxf / CSV, daftar bidang (tampil, warna, kategori, nama, ubah strike / dip / posisi / ukuran, catatan, hapus).
- **Usulan dari log bor**: kode log sesar disimpan; tombol *Interpretasi struktur* aktif di tahap 5g Analisis.
- Disimpan di bagian `titikStruktur`, `struktur` ({list, tolak, codes}) dan `ui` (stpm…, stdip, sth, stlab …).

Uji `tests/struktur.rs` (paritas `stpCsv`, ekspor, JSON) dan `tests/struktur_bidang.rs` (`eig3`, `stFit`, impor
.str / .dxf, ekspor .str / .dxf / CSV, jejak pemetaan → bidang) terhadap keluaran HTML. Uji GUI: jejak → bidang, impor
3 berkas, gambar bidang, hapus, ubah strike / catatan, sembunyikan → simpan → dibuka HTML: ekspor `stExport`
CSV / DXF **identik byte**, STR identik kecuali baris tanggal; status tampil & suntingan terbawa.

## Tahap 5f — Pemetaan lapangan, Arsip GIS & georeferensi

Menu **Pemetaan → Pemetaan lapangan…** (panel `<h2>Pemetaan lapangan</h2>` HTML):
- **Titik pick-up** (.csv / .txt / .str): impor beberapa berkas, pemeriksaan otomatis (duplikat, loncatan RL, jarak
  ekstrem, kode tak dikenal), koreksi RL ke topografi, pecah berkas per kode, buat fitur dari pick-up.
- **Fitur pemetaan**: digitasi 3D (tempel ke pick-up / topografi / bidang datar), formulir atribut per jenis (vein,
  kontak, struktur, poligon litologi / alterasi, channel, grab, observasi), edit verteks, interval channel, layer /
  sesi, daftar & pencarian repositori.
- **Impor DXF pemetaan** (garis per layer, sampel berkadar, strike-dip) dan **ekspor**: channel → CSV bor (4 berkas) /
  dataset, grab CSV, fitur CSV, semua fitur .str, Shapefile pemetaan.
- **Tampilan**: label fitur, perbesar / perkecil, bentuk vein, warna kadar (gradasi / kelas), tempel semua ke
  topografi; disimpan di `ui`.
- **Arsip GIS (MapInfo / Shapefile)**: impor .TAB/.DAT/.MAP/.ID (+ .WOR kelas warna) dan .shp/.dbf/.shx/.prj atau ZIP;
  per tabel: tampil, warna, warna menurut kolom (kelas angka / kategori + legenda), ukuran titik, isi poligon, label,
  teks MapInfo, ⇩ CSV / DXF / SHP, ➜ *Jadikan data pemetaan* (kelas → jenis fitur, atribut ikut); gaya arsip pudar;
  arahkan kursor = atribut ringkas, klik ganda = semua atribut. Disimpan di bagian `gis`.
- **Georeferensi gambar (geofisika)** (menu Permukaan): titik kontrol di gambar PNG / JPG, E / N diketik atau diambil
  dari 3D; 2 titik = sejajar sumbu, ≥ 3 = afin kuadrat terkecil dengan residu & RMS; kotak potong, putih jadi
  transparan, opasitas, world file. Peta → daftar Ortofoto (drape); penampang vertikal (jarak / RL + garis E/N) →
  bidang tegak di 3D (bagian `geov`, grup *Gambar geofisika* di Project tree).

Uji `tests/pemetaan*.rs`, `tests/dxf_fm.rs`, `tests/gis.rs` (MapInfo, DBF, SHP, ZIP, ekspor SHP pemetaan / GIS,
*jadikan* — identik byte / sama dengan keluaran HTML) dan `tests/georef.rs` (`__geo.fit`). Uji GUI: impor MapInfo &
Shapefile, kelas warna, ekspor CSV / DXF / SHP, jadikan pemetaan, georeferensi peta & penampang → simpan → dibuka
HTML: ortofoto (alpha) dan penampang `GEOV` terbangun.

## Tahap 5g — Analisis

Jendela **Analisis** (toolbar / menu), tab seperti HTML:
- **Dashboard geokimia** (statistik, korelasi, distribusi, profil, per bench / kelompok, scatter, ringkasan, batas
  oksidasi → lapisan 3D *Dasar oksida* / *Puncak sulfida*), **Domain**, **Ringkasan**, **Long section**, **Profil
  strike**, **Pertemuan vein**, **Profil vertikal**, **Envelope** adaptif (RBF), **Belum teruji** (zona GC).
- **⚙ Interpretasi struktur**: usulan sesar dari ujung / pergeseran domain, log sesar, kelurusan paralel dan pengukuran
  lapangan; ✓ Terima / ✗ Tolak masuk daftar Struktur; hubungan kadar per bidang.
- **⚑ Potensi terbuka**: bukti ujung lubang termineralisasi, PDH di bawah dasar GC, tepi terbuka long section → zona P#,
  lapisan 3D, CSV, **→ Plan bor** (lubang usulan menembus zona, plan *Usulan potensi terbuka*).
- **★ Peta level**: peta horizontal RL ± tebal — kadar interpolasi anisotropik (mode anomali / di dalam domain), arsir
  alterasi dominan, garis tengah / outline domain, lubang tembus, plan bor, titik & pergeseran struktur, kontur
  topografi, judul, panah utara & skala, legenda, grid; geser (seret), zoom (roda), klik ganda = reset.
- **Unsur aktif** (toolbar & kepala jendela Analisis): Au atau kolom assay lain → warna lubang + legenda, penampang,
  long section / profil / pertemuan vein, envelope, peta level; kelas peta level diingat per unsur.

Uji `tests/analisis.rs` (paritas dengan keluaran HTML: intercept, Ore Geometry, envelope, interpretasi struktur,
potensi terbuka, peta level + garis tengah), `tests/geokimia*.rs`, unit `unsur`. Perbaikan: `toPrecision` membulatkan
seri ke atas seperti JS (16,5 → "17"; dulu "16").

## Tahap 5h — Studio Pemodelan

- **Studio Eksplisit** (tab *Studio*, gaya Micromine): digit string penampang (alat V / D / I / X / T / B / C / M), snap
  (kontak bor, titik string, grid, ortho), solid antar-penampang dengan ujung per sisi (runcing / datar / diteruskan),
  cabang + union ke induk (union lokal cepat), potong topografi / bidang struktur, ekspor OBJ / DXF / STR+DTM / string DXF,
  Intip 3D (Tab; kepala bisa diseret), panel **☰ Lapisan**, **↺ Setelan awal** pemula (arah tegak lurus jurus vein,
  langkah = jarak pagar bor), Shift + klik di penampang vertikal = penampang Level di RL itu.
- **Info solid**: lencana kerapatan (spasi vs tebal string), saran mode Level untuk solid 1-string, peringatan union
  terpisah dari induk + *Perpanjang ujung ke induk +5 m*, pita **intercept miring** (lubang yang memotong vein dengan
  sudut lancip: lebar tampak ×f), sorot string ujung yang sedang disetel.
- **Sumber snap Kontak bor**: batas sampel assay (bawaan), kontak log geologi kolom pilihan, atau batas ore set
  Komposit sampel aktif (penanda belah ketupat).
- **Studio Implisit — Vein (RBF)**: domain + cabang (union), flag dari kolom / kode, string HW / FW, serap / eksak,
  bangun ulang otomatis, urung (Ctrl+Z), ekspor; disimpan di bagian `pemodelan` (`lain.implisit`).
- **Studio Implisit — Stratified / Laterit**: profil lapisan (preset laterit Ni / bauksit / stratiform), kode log →
  lapisan, kontak per lubang (sensor, sesar), permukaan IDW grid, solid per lapisan + atap batuan dasar, laporan volume /
  DMT / kadar per lapisan, ekspor CSV / grid / OBJ / DXF / STR, kontak di penampang (`lain.strata`).

Uji `tests/implisit*.rs`, `tests/strata.rs` (paritas keluaran HTML, data sintetis), unit `pemodelan` (kerapatan,
perpanjang, intercept miring), `penampang` (sumber snap, setelan awal), `csg` (union lokal = BSP).

## Tahap 5i — Layout peta (PNG / PDF)

- Jendela **Layout peta** (toolbar, menu *Pemetaan*, panel Pemetaan lapangan): lembar A4 / A3 lanskap / potret pada
  150 dpi, digambar di CPU (vello_cpu, huruf Liberation Sans = metrik Arial) sehingga PNG, PDF dan pratinjau identik.
- Lapisan: ortofoto, kontur + label, string topografi, desain pit, arsip GIS, jejak bor (warna kadar unsur aktif /
  abu-abu, tipis / sedang / tebal), poligon, kontak, jejak struktur, vein, channel (+ Sample_ID & Au), grab, observasi,
  titik pick-up, titik struktur (simbol), garis penampang, bidang struktur, wireframe (garis tengah / proyeksi), grid.
- Elemen: inset lokasi (kolom legenda / di dalam peta, topografi opsional), hingga 3 **kotak detail** (pembesaran
  2–10×, Hole ID), grid garis / tanda + / tepi, panah utara, batang skala, legenda berkelompok otomatis, kop peta
  (perusahaan, proyek, pemeriksa, penyetuju, no. lembar, revisi, sistem koordinat, sumber data, tanggal, logo).
- Pratinjau: gulir = zoom, seret = geser, seret bilah inset = pindah, klik dua kali = posisi awal, ⛶ Besar, Pas.
- Ekspor **PNG** dan **PDF** (1 halaman, JPEG q92, ukuran kertas sebenarnya); nama berkas `Peta_<judul>_<tanggal>`.
- Pengaturan disimpan di project (`ui.fl`, format `flxSave` HTML) dan dipulihkan saat dibuka.

Uji `tests/layout_peta.rs` (simpan → buka `ui.fl`, ekspor PNG / PDF), unit `kanvas` (klip, lebar teks = Arial, PDF
xref) dan `layout_peta` (JSON opsi, kontur, jejak, render lanskap / potret, skala, nama berkas).

## Tahap 5k — Studio Pemetaan, folder Project Tree, UI/UX 0.38, demo

- **Studio Pemetaan (F8)**, tab "Studio Pemetaan": meja gambar plan 2D. Latar kontur topografi, ortofoto, string pit,
  pick-up, lubang bor, fitur dan strike/dip (☰ Latar). RL titik dari topografi / pick-up / RL tetap, filter RL, snap,
  ortho, grid. Alat V (pilih / seret titik, Ctrl+klik sisip, klik kanan hapus titik), 1–8 (vein, channel, kontak,
  struktur, poligon, grab, strike/dip dengan Ctrl+seret = strike, observasi), M ukur, W garis dinding → **muka dinding**
  (digit di bidang tegak). Urungkan / ulangi sendiri, daftar fitur + cari + "Di layar", panel atribut, Intip 3D.
- **Folder Project Tree** gaya Leapfrog (bagian `pohon`): folder bersarang, pindahkan objek, folder aktif (dipakai
  Analisis dan Studio; objek baru masuk ke folder aktif), klik kanan objek: Ganti nama, Properti, Pindahkan,
  Ekspor (solid / wireframe → DXF 3DFACE, OBJ, STR + DTM), Hapus.
- **UI/UX 0.38**: skala tampilan 80–150 % (Ctrl + / − / 0, menu Tampilan; tersimpan di preferensi), Maksimalkan
  viewport (Ctrl+Shift+F, tombol ⛶), Mode presentasi (Ctrl+Shift+P, Esc keluar).
- **Demo terpandu** (Bantuan): Studio Pemetaan, Analisis & folder Project Tree, dan per sistem vein ▶ Eksplisit /
  ▶ Implisit. Sistem "Bercabang vertikal (Y)" punya Demo Implisit khusus: flag VY1–3 → satu domain, bangun dari
  kontak bor (celah Y terisi), digit string tertutup Y per penampang, lalu lajur otomatis + union.
  `OW_DEMO=peta|ana|<sistem>[:imp]` memulai demo saat aplikasi dibuka.
- **Demo berkursor** (Bantuan → 🖱 Demo berkursor, kecepatan 2×): kursor bergerak gaya manusia (minimum-jerk, waktu
  hukum Fitts, sedikit lewat sasaran) dan **menekan / mengetik lewat input egui asli**: setiap klik menu, isian dan
  titik string benar-benar melewati antarmuka. Tiga naskah: Wireframe eksplisit (En echelon + Silang), Wireframe
  implisit (Sigmoid + Bercabang Y), Studio Analisis lengkap (12 tab). Kartu penjelas kecil transparan di kiri bawah.
  `OW_DEMO=vid-eks|vid-imp|vid-ana` memulainya saat aplikasi dibuka; `OW_REKAM=keluar.mp4` merekam bingkai-tetap
  30 fps lewat ffmpeg. Lokasi widget diambil dari kait `CATAT_WIDGET` di egui vendor (`vendor/egui/PATCH-OREWORKS.md`).
- **Perbaikan**: union lajur splay / Union semua / Union induk kini digeser ke pusat dulu (seperti `MFB._pusat`
  HTML). Sebelumnya boolean di koordinat proyek kehilangan presisi: volume membengkak (98 401 m³ vs 50 366 m³ di
  HTML untuk demo Y) dan solid pecah jadi belasan bagian. Serpihan cangkang terbalik / < 0,1 % dibuang.

Uji: `studio_peta` (plan ↔ layar, muka dinding, ortho, ukur), `pohon` + `tests/pohon.rs` (simpan → buka folder),
`demo_peta` (geometri singkapan, CSV pick-up, ortofoto, skenario, skenario Y), `pref` (langkah skala),
`tests/implisit.rs::union_lajur_koordinat_besar` (union di E ~60 000 = union di titik nol).
Demo berkursor: `kursor` (lintasan minimum-jerk, Fitts, seret), `naskah::uji` (setiap titik string = satu klik asli,
poligon Y lengkap, 12 tab Analisis dikunjungi).

## Build dari sumber

```bash
cargo build --release                                   # Linux
cargo build --release --target x86_64-pc-windows-gnu    # Windows (silang, perlu mingw-w64)
```

Di Windows langsung: pasang Rust (rustup, tanpa admin), lalu `cargo build --release`.

## Struktur kode

- `src/format.rs` — dekoder `.owproj`
- `src/simpan.rs` — simpan `.owproj` dengan tambalan bagian (salin → tambal → VACUUM → ganti nama), project baru
- `src/impor.rs` — pembaca permukaan STR / DXF (port `strRead`), pembaca bertahap berkas besar (`topoStream`)
- `src/delaunay.rs` — port Delaunator v5 + robust-predicates (urutan segitiga sama dengan HTML)
- `src/kontur.rs` — kontur TIN & aturan bawaan permukaan (port `konturTIN` / `sfBuild`)
- `src/gabung.rs` — gabung topografi periode (port `sfGabung`)
- `src/saring.rs` — filter lubang bor (port `holePass` / `hBench` / `rngs`, kampanye turunan)
- `src/wireframe.rs` — pembaca wireframe .msh / .dtm / .obj / .dxf (port `readMsh` / `readDtm` / `readObj` / `readDxfMesh`)
- `src/orto.rs` — impor ortofoto: world file, batas manual, GeoTIFF (port `orWorld` / `orTiff` / `orSrc`)
- `src/bor.rs` — impor dataset bor CSV (port `csvRead` / `desurvey` / `dsBuild`)
- `src/validasi.rs` — pemetaan kategori kolom impor & validasi tabel bor (port `vg*`)
- `src/log_geo.rs` — log geologi penampang: palet kode, nilai interval, format angka id-ID
- `src/kanal.rs` — channel / trench ke Pemetaan (port `dsChToFm` / `fmChDs`)
- `src/model.rs` — model project (permukaan, wireframe, dataset)
- `src/lapangan.rs` — ortofoto, struktur, pemetaan, titik pick-up, GIS, kampanye, `ui`
- `src/medan.rs` — kueri Z permukaan (drape)
- `src/penampang.rs` — inti penampang / level (proyeksi, jarak slab, potong mesh)
- `src/scene_lapangan.rs` — mesh ortofoto/struktur/pemetaan/GIS + label
- `src/tin.rs` — port `sfTin`
- `src/warna.rs` — skala warna Au & elevasi
- `src/scene.rs` — pembentuk mesh (permukaan, garis, tabung lubang, collar)
- `src/kamera.rs`, `src/render3d.rs` — kamera orbit & renderer wgpu
- `src/main.rs` — status aplikasi & pembangun latar
- `src/tema.rs`, `src/ui_atas.rs`, `src/ui_pohon.rs`, `src/ui_kanan.rs`, `src/ui_viewport.rs`, `src/ui_penampang.rs`, `src/ui_tabel.rs`, `src/ui_simpan.rs`, `src/ui_impor.rs`, `src/ui_bor.rs`, `src/ui_gabung.rs`, `src/ui_orto.rs`, `src/ui_wireframe.rs`, `src/ui_filter.rs` — antarmuka; `src/ekspor.rs` — ekspor CSV data bor; `src/poligon.rs` — filter posisi & poligon; `src/komposit.rs` + `src/ui_komposit.rs` — komposit sampel (gaya HTML)
- `src/pemodelan.rs` + `src/ui_pemodelan.rs` + `src/ui_studio.rs` — Studio Pemodelan eksplisit (string, solid, ujung,
  info solid, intercept miring); `src/csg.rs` — boolean mesh (union lokal & BSP)
- `src/implisit.rs` + `src/implisit_mesin.rs` + `src/ui_implisit.rs` — Studio Implisit Vein (RBF);
  `src/strata.rs` + `src/ui_strata.rs` — Studio Implisit Stratified / Laterit
- `tests/strata.rs` (+ `tests/alat/strata_acuan.js`, `tests/strata_acuan.json`) — tahap 5h-6 terhadap keluaran HTML
- `tests/bor.rs` — impor data bor terhadap angka `dsBuild` HTML (CSV sintetis tertanam)
- `tests/saring.rs` — tahap 5c-1 (filter lubang & kampanye) terhadap angka HTML
- `tests/ekspor.rs` — tahap 5c-2 / 5c-3 (ekspor data bor terfilter, filter geologi / poligon) terhadap keluaran CSV HTML
- `tests/poligon.rs` — tahap 5c-3 (pembaca & ekspor poligon) terhadap HTML
- `tests/komposit.rs` — tahap 5c-4 (komposit sampel) terhadap `KM.hitung` / set HTML; `tests/umum/` = project sintetis bersama
- `tests/wireframe.rs` — tahap 5b (pembaca wireframe) terhadap angka HTML
- `tests/permukaan.rs`, `tests/orto.rs` — tahap 5a terhadap angka HTML (berkas sintetis dibuat oleh uji; acuan di `tests/acuan_*.in`)
- `aset/simbol.ttf` — font cadangan simbol (subset DejaVu Sans, lisensi `aset/LISENSI-DejaVu.txt`)
- `tests/kesetaraan.rs` — uji kesetaraan terhadap angka versi HTML (data di luar repo, lihat kepala berkas)
