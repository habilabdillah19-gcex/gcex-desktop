# Serah terima — migrasi Pit Studio HTML → aplikasi native portabel (diperbarui 26 Des 2026)

Pemilik melanjutkan di sesi Claude lain (akun berbeda). Memori / riwayat sesi lama TIDAK ikut: yang tersisa hanya repo ini.
Baca berurutan: `CLAUDE.md` (aturan repo) → berkas ini → `pitstudio-rs/MIGRASI.md` (peta tahap + bug HTML) → `pitstudio-rs/README.md`.

## Prompt untuk sesi baru (salin ke sesi Claude Code)
```
Lanjutkan migrasi Pit Studio HTML → aplikasi native portabel (Rust + egui 0.38 + wgpu) di repo
habilabdillah19-gcex/gcex-desktop, branch claude/pitstudio-native-migrasi. Baca dulu CLAUDE.md, lalu
pitstudio-rs/SERAH_TERIMA_NATIVE.md, pitstudio-rs/MIGRASI.md dan pitstudio-rs/README.md.
Jawab dalam Bahasa Indonesia. Metode: port JS → Rust dengan semantik JS persis, setiap modul diuji paritas
terhadap kunci jawaban dari HTML (Playwright; terakhir 0.1.46), lalu uji mutasi untuk membuktikan ujinya bisa gagal.
Tabel tahap 1-17 sudah tuntas; kerjakan "Pekerjaan berikutnya" di berkas ini
mulai dari nomor 1 (syarat penggunaan + lisensi), dan ikuti setiap pembaruan HTML.
Jangan push ke main tanpa permintaan pemilik;
commit ke branch kerja ini boleh untuk menyimpan kemajuan.
```

## Keadaan
- **0.9.1 sudah di `main`** (`088e125`, 26 Des 2026) dan terbit di Release `v0.46.16` sebagai `Pit-Studio-Native-Portabel-0.9.1.zip`
  (CI run 51893176791 sukses). Tidak ada kode Pit Studio yang tertinggal di branch; HTML 0.1.46 sudah diperiksa.
- Aplikasi native **0.9.1** (`pitstudio-rs/ps-app/Cargo.toml`). Tahap 1–17 di `MIGRASI.md` tuntas terhadap HTML **0.1.46**, dengan
  pengecualian yang ditulis di bagian 16 (tempel panel a44, label pembaca layar) dan bagian tahap masing-masing.
- Perubahan di luar `pitstudio-rs/` (bagian dari migrasi, ikut commit ini): `.github/workflows/build-windows.yml` (langkah
  *Pit Studio native*: uji paritas + zip portabel), `tools/rilis/kemas_rilis.py` bagian 5 (`psrs_zip`), `.gitignore`
  (`dist-psrs/`), `README.md`, `docs/PANDUAN_INSTALL.md`. Ingat aturan `CLAUDE.md`: commit yang menyentuh workflow tidak
  bisa menjadi titik tag Release baru → saat merge ke `main` nanti susulkan commit lain.
- Uji: `alat/uji_paralel.sh [P] [regex]` (profil `uji`, ±15–20 menit penuh). Jangan mengubah sumber / kamus ps-app selama uji
  berjalan: `semua_teks_ada_di_kamus` memindai sumber hidup.

## Membangun & menguji (kontainer Linux)
```
cd pitstudio-rs
export CARGO_TARGET_DIR=/tmp/psrs-target          # target di luar repo
cargo test  --release --locked --offline -p ps-core
cargo build --release --locked --offline -p ps-app                               # Linux (uji headless)
cargo build --release --locked --offline -p ps-app --target x86_64-pc-windows-gnu # PitStudio.exe portabel
```
- Uji app sungguhan tanpa layar: `xvfb-run -a -s "-screen 0 1600x900x24" alat/jalankan_headless.sh <ps-app> layar.png 25`
  dengan `PITSTUDIO_PIT=…/k.pit.json PITSTUDIO_BUAT=1 PITSTUDIO_EKSPOR=folder` (berkas ekspor lalu dibandingkan dengan
  `data/ekspor/keluaran_k.json`). Jangan set `WGPU_BACKEND=gl` di Xvfb (surface gagal); Vulkan lavapipe jalan.
- Wine di kontainer crash (double free) saat menjalankan exe 0.8.0 — masalah lingkungan; **uji di Windows asli belum
  dilakukan untuk 0.8.0** (FFI tanggal `GetLocalTime` di `ps-app/src/pit_ui.rs`, dialog simpan, render DX12).

## Membuat kunci jawaban baru dari HTML
1. `python pitstudio-rs/alat/buat_html_uji.py app-ps/index.html /tmp/ps_T.html` (menambah `window.__T(s)` = eval di
   lingkup skrip aplikasi; untuk 0.1.39 hasilnya identik dengan berkas yang dipakai merekam semua kunci di `data/`).
2. `NODE_PATH=$(npm root -g) node pitstudio-rs/data/<kelompok>/ekspor_*.js /tmp/ps_T.html <k.pit.json> <keluaran.json[.gz]>`
   (`k.pit.json` = `gunzip -k pitstudio-rs/data/proyek/k.pit.json.gz`). Buka project: `setInputFiles('#pjo', …)` lalu
   tunggu 2,5 s; `$('id')` memakai id TANPA `#`.
3. Penelusur sumber (jalankan dari `web-src-ps/`): `alat/telusur_panggilan.py <fungsi>` (penutupan panggilan + ukuran per
   berkas) dan `alat/cari_pembungkus.py <fungsi>` (rantai pembungkus / monkey-patch menurut `URUT` di `bangun_ps.py` —
   fungsi a5 sering dibungkus a11/a14/a16/a21…; port harus mengikuti rantai ini).

## Catatan semantik JS yang terbukti penting
- `Math.round` = floor lalu +1 bila pecahan ≥ 0,5 (bukan `floor(x+0.5)`); `toFixed` membulatkan seri (tie) menjauhi nol
  → `ps_core::js::to_fixed` (format! Rust = half-even, salah). `proyek_pit::r3` masih memakai `format!` (kandidat perbaikan).
- `Math.exp` di Chromium perekam = dibulatkan benar → `desain::klip::js_exp` (double-double). Trig browser (sin/cos/tan/atan/
  atan2/acos) juga dibulatkan benar dan berbeda 1 ulp dari `libm` pada 3–17 % sampel → `ps_core::jsmath` (uji
  `jsmath_paritas`, 30 000+ sampel bit-sama); jangan memakai `libm` / `f64::sin` dkk. di ps-core.
- Float32Array → `f32`; `Math.hypot` → `tin::js_hypot`; urutan sisipan objek/Map JS → `IndexMap`.

## Pekerjaan berikutnya (26 Des 2026, urut prioritas)

**A. Wajib sebelum native menggantikan installer HTML**
1. **Gerbang syarat penggunaan + lisensi (belum dimulai).** Sekarang siapa pun yang memegang ZIP bisa menjalankannya.
   - Rujukan perilaku: `electron/license.js`, `electron/syarat.js`, `electron/main.js` (syarat dulu, baru aktivasi).
   - Padanan Rust: `pso-rs/pso-core/src/lisensi.rs` (inti), `pso-rs/pso-app/src/gerbang.rs` (layar), uji
     `pso-rs/pso-core/tests/lisensi_paritas.rs` + kunci `pso-rs/data/mesin/lisensi_k.json`, perekam `pso-rs/tools/ekspor_lisensi.js`.
     Versi Block Model: `blockmodel-rs/bm-core/src/lisensi.rs`.
   - Yang harus disesuaikan: kode aplikasi `ps`; teks `legal-ps/SYARAT_PENGGUNAAN.txt`; folder setelan Pit Studio (PSO memakai
     `Pit Shell Optimization/settings.json`; cocokkan dengan folder versi Electron). Versi syarat dibaca dari teksnya ("Terms version"),
     jangan ditulis tetap. Berkas lisensi dipakai bersama aplikasi GC-Ex lain di komputer yang sama.
   - Crate baru: `ed25519-dalek` 2, `sha2` 0.10, `base64` 0.22 (perbarui `Cargo.lock`, `LISENSI_PIHAK_KETIGA`). Teks baru wajib masuk `kamus.tsv`.
   - Kait uji headless, demo dan perekam (`PITSTUDIO_*`) serta uji exe di CI harus tetap jalan, tanpa menjadi jalan pintas lisensi di exe rilis.
   - Hanya kunci PUBLIK di repo; kunci privat tidak pernah masuk. Naikkan versi `ps-app/Cargo.toml`.
2. **Uji di Windows asli** (belum pernah; perlu komputer pemilik): buka project, Buat pit, simpan, ekspor, Demo terpandu, render 3D DX12.

**B. Pelengkap native**
3. **Push Back / Shrinkage desain terbuka tanpa lantai tertutup**: `ps-core/src/desain/edit_resize.rs` `run_resize` masih
   `Err("belum diport: … (tinSec)")`. Sumber: `tinSec` di `web-src-ps/a6_edit.js` (irisan TIN per RL). Perlu kunci HTML baru.
4. **Terjemahan peringatan mesin** (teks yang dibentuk `ps-core`; kamus baru mencakup teks `ps-app`).
5. **Pembaca layar** (`accesskit` eframe, khusus Windows).

**C. Bug yang masih ada di HTML (native sudah benar)** — bila HTML diperbaiki: naikkan versi `builder-ps.json`, tambah kasus di `uji_regresi_ps.py`.
6. Bench melingkar penuh bisa hilang: penyederhanaan garis cincin tertutup runtuh. Perbaikan native: `sm_line` di
   `ps-core/src/desain/halus.rs` (titik terjauh sebagai pembagi kedua); HTML: `smLine` di `web-src-ps/a16_smooth.js`. Setelah HTML
   diperbaiki, rekam ulang kunci paritas dan hapus `CINCIN_RUNTUH_SEPERTI_HTML` (hanya dipakai uji).
7. Mengunci bench yang bukan teratas membuat satu bench di atasnya tidak pernah terjadwal (`MIGRASI.md`, "Beda yang disengaja";
   uji native `kunci_bench_dalam`).

**D. Menunggu keputusan pemilik**
8. **Rekam ulang video pit final?** Teks kartu "dinding utara bersih" di video yang sudah dikirim hanya benar di atas ±RL 125; naskah sudah
   diperbaiki. Perintah: `alat/rekam_pit.sh keluaran.mp4` (±25 menit pada 1080p). Video tidak disimpan di repo.
9. **Tutorial PDF HTML** (±61 MB) dikecilkan? Belum memuat bab T dan kuncian / arah jadwal otomatis.
10. **Demo bab E** HTML: tetap sebagai contoh desain atau dihapus?

**E. Temuan saat merekam video demo (28 Des 2026, belum dikerjakan)**
11. **Peringatan sudut lantai sempit** di sump muncul atau tidak karena selisih milimeter pada zona, dan berbunyi "luas < 0 m²" saat batas luas 0.
    Sebaiknya: potongan yang sangat kecil jadi catatan biasa, bagian luas tidak ditulis bila 0.
12. **Pemeriksaan akses jadwal**: berapa bench dibuka jauh dari jalan (kini hanya dihitung naskah video, `naskah_pamer.rs::ringkas`) layak jadi baris di
    Hasil rencana.
13. **Jendela Rainbow Contour** menutupi pit saat dibuka; letak awal lebih baik di tepi panel Properti.
14. **Layar 1366×768**: tombol Buat pit ada di bawah layar pada panel parameter (tombol di bilah alat tetap terlihat); label Geser pada Section terpisah
    dari isiannya bila baris terlipat.
15. Selisih volume nol tertulis "−0 BCM".
16. **Batas SR melemahkan akses**: dengan SR maks 2, bench yang dibuka > 100 m dari jalan naik lagi dari 1 menjadi 2 dari 8 (demo K). Aturan drop cut
    hanya memilih blok *terdekat* yang tersedia; pertimbangkan jarak maksimum ke jalan sebagai batas keras, atau peringatan per bench.
17. **Lini masa** tetap tergulir di periode terakhir sesudah diputar; tombol kembali ke awal akan membantu.

**Video & Demo langsung:** pakem dan cara rekam ulang di `PAKEM_VIDEO_DEMO.md`.

**Aturan tetap:** setiap pembaruan `web-src-ps/` di `main` diport ke sini dan dicatat di `MIGRASI.md` (permintaan pemilik). Push ke `main`
hanya atas permintaan pemilik, saat tidak ada build sesi lain yang berjalan (`CLAUDE.md`). DB-Ex ditunda pemilik: jangan dikerjakan atau
ditawarkan tanpa diminta. Satu build CI ±2 jam.

## Riwayat pengerjaan per tahap (catatan lama; status terbaru di `MIGRASI.md`)
1. **Sisa tahap 9 — jalan**: jalur otomatis (9a–9d) selesai dan teruji (`tests/jalan_paritas.rs`: 11 uji, kunci
   `data/jalan/*_k.json.gz`; `tests/pit_final_paritas.rs` `buat_pit_jalan_sama_dengan_html`). Sisa: a15 jalan luar
   (Dijkstra raster, potong/timbun, `xrFaces`, pembungkus cutPieces/showResult), a18 rekomendasi ramp di luar poligon
   (roRun/roApply), a19 pembungkus kedua
   (lubang area tambahan menyatu — hanya ≥ 2 area, 8e), a26 jalan penghubung dua lantai (LNK). 9e (rs/rv, rx, a19
   bertemu, spiral) selesai: kunci `data/jalan/jalan2_k.json.gz` (set kedua `ekspor_jalan.js … 2`) disimpan RINGKAS
   (tanpa log per panggilan, `ringkas: true`; versi lengkap ±115 MB). Untuk debug per langkah: rekam lengkap ke luar
   repo, pecah per skenario, jalankan uji dengan `JALAN_DBG=<berkas.json>`. UI app belum punya pilihan pola jalan /
   jalan berikutnya (tahap 16). 9f (pola lurus bebas) selesai: kunci set ketiga `data/jalan/jalan3_k.json.gz`
   (`ekspor_jalan.js … 3`, LENGKAP ±2,7 MB, per langkah); sekaligus memperbaiki `_sp0` (lantai dikenali lewat toe
   sebelum taji) yang sebelumnya dianggap tidak terpakai. Cabang `conn` yang belum tersentuh data uji: sambungan antar-bench ≤ 1,5 m
   dan string memotong dirinya sendiri (mutasi keduanya lolos).
2. **Sisa tahap 8 (8e)**: 8e-1 **mode Puncak pit (`base.mode = "top"`) selesai**: `Mesin::run_top` (genDown dari RL dasar +
   genUp dari toe bila topo di tepi dasar > z + 0,5), `sm_below` (a9 smBelow: opening/closing radius psb + pencarian biner
   offset ke dalam), QA jalan showResult untuk top/topo (`road_check` = roadCheck a10 → "Cek jalan: …", akses lantai
   "⚠ Lantai RL … belum punya akses jalan") dan `roadAir` (semua mode bertopo). Kunci `data/desain/top_k.json.gz` dari
   `data/desain/ekspor_top.js` (12 skenario: takik/sisir untuk cabang smBelow, z 360/380 untuk batas `need`, 3 dengan
   jalan); uji `tests/top_paritas.rs`. Mutan setara yang lolos: cabang berm `toe0` (`isBerm(z,z)` selalu false, di HTML
   juga), `zmin` (showResult mengambil min dengan bench terbawah), ambang 0,3 kedua smBelow, celah ≤ 1,5 m roadCheck (tidak
   dihitung switchback/putus), filter `out.length` (hanya jalan fin). `roadCheck.zj` (lompatan jalan) dan `landing`
   belum: zj hanya dipakai pembungkus FOLD a11 mode topo. 10d-1 **staging mode top selesai**: `run_top` dengan CL (genDown &
   genUp dijepit finClamp, adopsi jalan final FA_ saat TURUN: crest = tidy(crest ∪ FA_.C), `b.fa` → nestFix a5, nestFix a27
   dan dnest a27 tidak menjepit crest bench itu; jalan staging diteruskan dari ujung bawah jalan final (lo/lo2, arah dari
   dirv) + peringatan "tidak bertemu ujung atas jalan pit final" (`rm.miss`), joinRoads/__SMX di showResult). Kunci
   `data/stage/stg_top_k.json.gz` (`ekspor_stg_top.js`, 11 skenario), uji `tests/stg_top_paritas.rs`. Mutan cabang lanjutan
   jalan sesudah adopsi turun (pt2/dir/band/first/ref) lolos di kunci ini — jalan di skenario top tidak berlanjut sesudah
   adopsi; diuji di staging topo (10d-2).
   10d-2 **staging mode Batas topo selesai**: `topo_design` (a5 topoDesign: roadStepB → ulang dengan `FIN_HITOP`,
   ujung atas jalan final = puncak potongan miring), `topo_design0` dengan CL (stgRamps → `plan_to_fin_road` a9 +
   geser pintu masuk secant ≤ 5×, `rm.dv`/`rm.toFin`; retry autoLip hanya bila tidak direncanakan; MISS → noAdopt
   (`OpsiBs.fin = None`) + pembanding bibir terendah), `Opsi::no_sfroad` = kotak "Pakai jalan pit final" mati.
   Ikut terport: **switchback antar bench `sbPrev`** (downRamp SB + landasan `Road.landing`: persegi/lingkaran
   datar di titik balik), landasan di benchStrings (lingkaran dikurangi `_rib` bench ini & di atasnya — nestFix kini
   mengembalikan rib) dan roadCheck (celah di satu landasan = tersambung, ≤ 1,1 W → dihitung switchback).
   Kunci `data/stage/stg_topo_k.json.gz` (`ekspor_stg_topo.js`, 20 skenario: tanpa/dengan jalan, sepanjang jalan
   final, arah balik, sfroad mati), uji `tests/stg_topo_paritas.rs`. Catatan: di data latihan staging tidak ada
   poligon yang membuat jalan staging berhasil tiba di jalan final — semua jalan yang direncanakan jatuh ke MISS,
   jadi cabang "ℹ direncanakan" dan sambungan roadStepB/FIN_HITOP tidak tercapai di kunci ini. Mutan yang lolos: ambang tiba
   stgRamps (1,2 m), roadStepB/FIN_HITOP, pembanding bibir terendah MISS (jalan topo selalu autoLip), celah landasan
   roadCheck (tidak ada celah > 1,5 m di landasan), pengaman `!sbk` (pt2 / band / alt — setara di jalur ini).
   8e-2 **mode Batas topo (`base.mode = "topo"`, tanpa staging) selesai**: `desain/topo.rs` (makeProj → `Proyeksi`
   + `proj_at` dengan cache per cm, topoStart), `o.proj` di benchStep turun (bagian crest yang di RL crest masih udara
   mengikuti proyeksi batas), pintu masuk otomatis (areaStart bibir terendah + autoLip di downRamp, cincin terluas),
   `topoDesign0` non-staging (titik masuk tarikan yang menggantung di atas topo → dicoba ulang dengan autoLip), pembungkus
   FOLD a11 (roadCheck.zj + foldCount → ulang dengan `FOLD_ON`/fold2; dipakai bila zj/lipatan hilang, lantai tak lebih
   dangkal, volume ≥ 98 % dan sambungan putus tak bertambah; pesan ke `Hasil.info`, tampil di panel hasil ps-app). Volume
   pembanding = volOf dari permukaan SEBELUM smVerify (seperti HTML). Kunci `data/desain/topo_k.json.gz`
   (`ekspor_topo.js`, 17 skenario: batas di luar topo, batas kecil, zmin/zmax, jalan otomatis & tarikan, bentuk U →
   FOLD gagal/berhasil), uji `tests/topo_paritas.rs`. Belum: staging topo (10d), jalan lurus bebas mode topo
   (lineRamps → `Err`), switchback antar bench `sbPrev` (terport di 10d-2). Mutan setara/tak terjangkau yang lolos:
   cabang bibir terendah areaStart (autoLip selalu memilih bibirnya sendiri), ambang luas 50 m² topoStart (0 < luas < 50
   tak muncul), syarat penerimaan retry autoLip, ambang volume 0,98 dan `turn > 1,5π` FOLD.
   Sisa: digitasi bentuk awal, edit, terrace, toptrim, ≥ 2 area
   (CAPG/capBuild a14, rlCap per area), modul a17 a20 a21 a65 a66 a77 a79 a83 a105; tugas a52: impor .dxf 3DFACE sebagai topografi.
3. **Tahap 10 — staging**: 10a (FIN) dan 10b (run staging tanpa jalan, sg_0) selesai: `Konteks::dari_pit(&pj)?.staging()?`
   (bentuk awal = `pj.stg`, isian RL atas `stg.zmax`, jarak tangkap `pj.snap`), `Mesin::run_stage`. Kunci:
   `data/stage/ekspor_stage.js` (stg.pit.json + fin_k) dan `ekspor_stage_run.js` (sg_k: sg_0 rOn mati, sg_1 rOn hidup,
   log fa/bs/ss/gu + varian sintetis `fav` untuk cabang `prevC` dan `jrv` untuk joinRoads). 10c (sg_1, staging dengan
   jalan) selesai: blok "jalan naik bertemu jalan final" (a9 ±670-685), `b.join`, joinRoads + `__SMX`. Catatan: okf/LIM/
   canJoin di legsFor hanya jalur `o.oldRamp` (Desain baru memakai downRamp) → tidak diport. Berikutnya: mode top/topo
   staging (genDown dengan adopsi saat turun, planToFinRoad — menunggu mode top/topo 8e, karena run_new native belum punya
   mode itu sama sekali), a34 (a11, a12, a13, a14, a53, a54, a55, jalur alat, fase ganda dan face position a31 selesai; lihat MIGRASI.md 10f sampai 14h, termasuk kunci blok, cabang rencana, Permukaan dan face position jadwal blok). Jalur yang belum diport
   mengembalikan `Err("belum diport: …")`, bukan hasil yang salah. Mutan setara yang lolos (data tak menyentuhnya): okp/cap
   untuk jalan final (out selalu kosong), `q.fin` di roadStubs (sg_0 tanpa jalan non-final), batas 60 m startSet,
   jarak sambung 2W→W (ujung jalan staging jauh di dalam badan jalan final), filter lubang crest joinRoads.
   10e: a54 `plRun` → `ps_core::rencana::jalankan_pl` (Klik blok + Otomatis non-pintar), kunci `data/ekspor_jadwal_pl.js`
   (`SCH=data/laporan_bm/sch.js node … <ps_T.html> <folder>`). Mutan setara yang lolos: `lock_of` di langkah "lanjutkan blok
   sebagian" (blok terkunci selalu digali utuh), `!Q.includes` di isi otomatis (blok antrean yang belum digali pasti terkunci di
   periode lain), cabang `rem` di aturan akses (hanya bila blok terkunci dicek saat ada blok sebagian). UI: tombol *Klik blok*
   di ps-app masih nonaktif — perlu pemilihan blok di 3D (tahap 14/16).
4. Tahap 12–17 sesuai `MIGRASI.md`; i18n ikut tiap tahap (`ps-app/src/kamus.tsv`, 4 kolom ID/EN/ES/SU).
5. Setelah semua: uji menyeluruh di Windows, merge ke `main` mengikuti `CLAUDE.md` (fetch, `gh run list`, `[lompat]`,
   `kemas_rilis.py --cek`), Release memuat `Pit-Studio-Native-Portabel-<versi>.zip`.

## Keputusan yang menunggu pemilik
Bug HTML ditemukan saat migrasi (tabel di `MIGRASI.md`): antara lain penghalusan `smLine` (cincin runtuh,
daylight hilang dari ekspor) dan volume / garis potong basi setelah smVerify. Versi native mereplikasi perilaku HTML
demi paritas kecuali volume & garis potong (dihitung dari permukaan akhir). Perbaikan di HTML perlu persetujuan
pemilik + kasus regresi di `tools/uji/uji_regresi_ps.py` (GAGAL di versi lama, LULUS di versi baru).

## Tampilan gaya Pit Shell Optimization (22 Des 2026)
- `ps-app/src/tema.rs`: warna jadi fungsi (`pri() navy() tx() redup() panel() toolbar() garis() bd() sorot() menu_tx() latar_3d() kotak() halus()`)
  yang mengikuti tema aktif (`tema::gelap()`). Bawaan **gelap** (palet PSO native), terang = gaya HTML v24. Pilihan di menu
  Tampilan → Tema, disimpan di `PitStudio_tema.txt` di samping .exe. Warna baru jangan ditulis sebagai konstanta terang.
- Area kerja bertab (`App::area_kerja`): Split (3D | penampang) · Level plan (kamera atas) · Section (penampang penuh) · 3D · Log
  (riwayat pesan bilah status). Sayatan dipecah: `say_kontrol` + `say_gambar` + `say_pasca`; tab memakai `say_tab`, jendela
  terapung hanya bila tab bukan Section/Split.
- Pit Schedule didok di kanan area kerja (`ps_dok`, panel bisa diubah lebarnya) — dulu jendela terapung yang menutupi 3D.
- Panel kanan: tab Properti | Data (`panel_data`: ringkasan blok tambang, berkas, tabel per bench — klik = tampilkan bench itu —
  dan per periode jadwal — klik = pit pada akhir periode, merah = meleset target).
- Kait uji: `PITSTUDIO_VTAB=0..4`, `PITSTUDIO_KTAB=0/1`.

## Rainbow Contour (22 Des 2026)
- `ps-core/src/rainbow.rs` = a93 `rbCalc` (paritas `tests/rainbow_paritas.rs`; kunci dibuat `data/rainbow/ekspor_rainbow.js`
  dari HTML 0.1.44 + `k.pit.json`). Warna `rbCol` = hsl hue dibulatkan, tanpa konversi linear (THREE r1xx setStyle hsl → sRGB).
- `ps-app/src/rainbow_ui.rs`: Alat → Rainbow Contour…; permukaan = tiap lapisan topografi (raster `lapbm::dari_string`),
  pit final (dipotong ≤ topografi tertinggi + 0,05 m seperti `rbSurf`), desain impor. Kait `PITSTUDIO_RAINBOW=1|2`.

## Aturan tambang jadwal otomatis HTML 0.1.42 (22 Des 2026)
- `ps-core/src/jadwal.rs`: `sq.ramp` (`ap_ramp_akses` = a112 `apRampAkses`, titik jalan di `InputJadwal::jalan`, ukuran blok
  `GridJ::bx/by`, elevasi atas blok = (k+1)·bh), `sq.lead2` (lantai kerja bench atas, `n_bk`/`left_bk`), pelonggaran bila
  acc‖ramp‖lead2, kuncian Grade `lack_g` + `rich_below`, catatan `HasilJadwal::buka` (= `PL._buka`).
- Paritas `tests/jadwal_tambang.rs` (7 varian, kunci `data/jadwal_tambang/` dari HTML 0.1.44 lewat
  `ekspor_jadwal_tambang.js` + `data/laporan_bm/sch.js`); mutasi: ramp / lead2 / lackG masing-masing dimatikan → GAGAL.
- App: titik jalan diambil dari string `road` pit final aktif setiap jadwal dijalankan; konfigurasi demo mendapat
  `ramp:true, lead2:3` bila belum ada (setara `plCfgDef` 0.1.42); dua pilihan baru di Aturan penggalian.

## Geoteknik per bench / RL (22 Des 2026)
- Mesin a62 (`prm_at` / `p_b` / `off_s` di `desain/bangkit.rs`) kini punya paritas sendiri: `tests/geotek_paritas.rs`
  (4 skenario: isi daftar, Catch / Tanpa, Muka ° + Berm m, Zona tanpa poligon) — string & volume identik dengan HTML 0.1.44;
  kunci `data/geotek/` dibuat `ekspor_geotek.js`.
- `ps-app/src/geotek_ui.rs`: Desain → ⛰ Geoteknik per bench / RL… (isi daftar = gbFill, tabel tipe berm / zona / muka / berm,
  kolom Hasil). Mengubah `ovr` project langsung (kosong = kunci dihapus = NaN di mesin); diterapkan saat Buat pit.
  Kait `PITSTUDIO_GEOTEK=1`. Lebar Standar / Catch = bawaan HTML (berm umum, maks(2×, 8 m)); isian lebar sendiri belum.

## Demo terpandu bab J & L (22 Des 2026; padanan HTML 0.1.43 / 0.1.44)
- `ps-app/src/demo_ui.rs`, menu Bantuan → Demo terpandu. Langkah = aksi nyata ke mesin jadwal (bukan rekaman), keterangan
  Inggris bila bahasa aplikasi English (seperti a114), selain itu Indonesia. Kontrol |◀ ❚❚ ▶| ■, kait `PITSTUDIO_DEMO=J` / `L:5`.
- Data: demo K + titik jalan angkut pit final (`data/jadwal_tambang/input.json`, ditanam). `jalankan_jadwal` tidak lagi
  menimpa jalan masukan dengan daftar kosong bila pit final tidak punya jalan.
- Bab J: blok tambang → aturan tambang (drop cut + lantai kerja 3 blok) → Jalankan → drop cut → putar + animasi alat → tabel.
- Bab L: jadwal tanpa aturan vs dengan aturan; urutan pembukaan bench + jumlah bench yang dibuka dengan < 3 blok atas tergali
  (demo K: 4 → 0). Uji `demo_ui::uji::bab_l_aturan_menghapus_sumur`.
- Belum: bab lain (demo HTML punya ±25 bab), keterangan ES/SU.

## Impor bentuk awal dari berkas (22 Des 2026)
- Panel Bentuk awal & parameter → ⇧ Impor batas (.str / .dxf)… (padanan `#plf` HTML): string tertutup terbesar (luas) atau
  terpanjang (× 0,001) dipilih; RL = isian RL, bila kosong rata-rata RL string dibulatkan. `ps_core::digit::pilih_batas`,
  kait `PITSTUDIO_BATAS=berkas`. Paritas `tests/batas_paritas.rs` (kunci `data/batas/` dari HTML 0.1.44, berkas sintetis).

## Multi-area tahap 1 (22 Des 2026)
- `desain::Base.extra` (BASE.extra) + `Mesin::areas / area_p / area_z_of / start_set / gen_up_pend / run_multi`: area tambahan
  dari dasar tanpa jalan; lantai per RL area digabung saat bench mencapai RL itu (benchStep `pend`).
- Perbaikan bersama: `topo_above` memakai kotak batas src SEMUA area (a9:292) — dengan satu area hasilnya tidak berubah.
  Ditemukan lewat varian kunci DEBUG=1 di `data/multi_area/ekspor_multi.js` (mentah / hanya satu tahap / tanpa satu tahap):
  selisih hanya muncul bila nestFix aktif.
- `run_multi` menolak dengan pesan jelas: mode selain Dasar pit, staging, jalan, urat tambahan (veinMerge), RL atas per area
  (capBuild / areaRegions), lantai bertingkat — tahap berikutnya.
- UI: Bentuk awal → ✚ Tambah area pit lain (gambar / impor berikutnya masuk extra), daftar area (RL lantai, RL atas, hapus).
- Tahap 2 (RL atas per area): a14 `capBuild` → `desain/cap.rs` `CapG` (grid 2 m Float32, bilinear), `Mesin::topo_z` dijepit,
  `Hasil.cap` dipakai `pit_final` untuk permukaan / volume; `rl_trim` hanya keterangan; rlCap tidak dipakai bila ≥ 2 area.
  Paritas skenario atas_satu / atas_dua (CAPG t & k, keterangan, string, volume). `areaRegions` (__CAPOLD) tidak diport.
- Tahap 3 (urat berikutnya, a3 ADDV + `veinMerge`): `Mesin::area_pa` = areaP tiap area lalu penggabungan dasar urat per RL
  (closing bulat selebar `vgap` — isian HTML tidak tersimpan di project, jadi selalu 20 m; `Konteks::num` mengembalikan 0 untuk
  isian yang tidak ada, karena itu vgap dibaca terpisah). Lantai terpisah dimiliki urat berjalan. Dipakai `start_set` & `cap_build`;
  BASE.P tetap gabungan areaP sebelum veinMerge (seperti baseApply). Paritas urat_dekat / urat_jauh / urat_rl_lain.
  UI: ✚ Tambah urat lain (garis urat berikutnya → extra {vein, noRamp, w = Lebar dasar urat}).
- Tahap 4 (jalan per area): `ramps_init` membuat jalan A, B, C … untuk tiap area tanpa noRamp (`area_start` memakai
  geometri area itu sendiri: titik awal & jurus urat), `St.pend` + `Mesin::pend0` = o.pend genUp berjalan / rampInward,
  a19 pembungkus 2 di `bench_step_j` (st.P sebelum pend digabung). PENTING: P harus tetap objek (Rc) yang sama bila tidak
  ada lantai yang digabung — nestFix membandingkan identitas `B[i-1].crest === B[i].toe` (selisih 1–2 cm bila putus).
  Paritas *_jalan 5 skenario. UI: centang "jalan" per area di daftar area.
- Tahap 5 (staging & mode lain): `run_stage` = startSet(CL) per area (topoFit → batas pit final → mundur lereng → gabung per RL),
  sisanya `pend0`; tanpa rampInward. Puncak pit = gabungan area pada RL dasar; Batas topo hanya memakai BASE.src (area tambahan
  tidak menambah galian, sama dengan HTML — tombol ✚ disembunyikan di mode ini). Kunci: `ekspor_multi_stage.js`, `ekspor_multi_mode.js`.
- Bug lama diperbaiki: lantai bertingkat pada mode dari dasar memakai `ter_z0` NaN (string jalan RL NaN, volume −19 %) → diisi
  `ter_z0_awal()` di run_new (bot_ter / bot_ter1).
- Uji penuh cepat: `alat/uji_paralel.sh` (biner uji dijalankan bersamaan; keluar ≠ 0 bila ada yang gagal).

## Video demonstrasi dan tolok ukur jadwal (23 Des 2026)
- **Naskah berkursor** `ps-app/src/naskah.rs` (mesin: kursor, klik, seret, ketik, kartu tembus pandang di panel kiri, kamera halus) +
  `naskah_jadwal.rs` (bab Scheduling, English). Masukan disuntik sebagai kejadian egui asli; letak tombol dari pohon AccessKit, kunci = teks Indonesia.
  Angka di kartu dihitung dari hasil jadwal, bukan ditulis tangan. Rekam: `PITSTUDIO_NASKAH=jadwal PITSTUDIO_REKAM=out.mp4
  PITSTUDIO_REKAM_FPS=30 PITSTUDIO_UKURAN=1920x1080 PITSTUDIO_ZOOM=1.1` (kecepatan `PITSTUDIO_REKAM_LAJU`, bawaan 1,5; `PitStudio_bahasa.txt` = `en`).
  Akhir log harus "0 gagal" (termasuk `Op::Periksa` = kasus regresi UI). Coba cepat dengan FPS 4, tetapi durasi baru benar di FPS 30
  (4:22 per 23 Des 2026). Sesudahnya `python alat/haluskan_video.py masuk.mp4 keluar.mp4`. `ffmpeg` wajib ada.
- **Tolok ukur** JS vs Rust: `alat/bench_jadwal.js` lalu `cargo run --release -p ps-core --example bench_jadwal -- <folder>` (gagal bila ada blok yang beda).
  Dipakai `docs/tutorial-ps/src/tentang/bangun_tentang_jadwal.py` → `Tentang_Pit_Studio.pdf` / `About_Pit_Studio.pdf`.
- Perbaikan app yang ikut: MSAA 4x, format angka English, legenda mengikuti pojok 3D, sayatan dari tab Split tertutup saat pindah tab,
  ringkasan jadwal lama terhapus bersama hasilnya, garis karet A → kursor saat memilih B.
