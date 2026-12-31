# Peta migrasi Pit Studio HTML → native (Rust)

Aturan pemilik (15 Des 2026): **tidak ada commit / push** sampai SELURUH modul Pit Studio termigrasi ke aplikasi portabel
dan siap dipakai di laptop Windows. Pekerjaan disimpan di folder kerja `pitstudio-rs/` (+ perubahan CI/rilis yang belum
di-commit: `build-windows.yml`, `kemas_rilis.py` bagian 5, `.gitignore`, `README.md` baris 5ky, `PANDUAN_INSTALL.md` §375).

Ukuran sumber HTML (`web-src-ps/a*.js`, tanpa i18n): ±2,1 MB. Metode tiap tahap: port + uji paritas terhadap HTML 0.1.39
(kunci jawaban diekspor Playwright), lalu UI egui dengan tata letak HTML.

| Tahap | Kelompok | Modul HTML | ±KB | Status |
|---|---|---|---|---|
| 1–6 | Tampilan 3D, jadwal, impor, cadangan, laporan BM | a31 a40 a68 a101 a103 a104 a67 a70 a36 a38 a46 a87 a108 a109 a43 (+ mesin cadangan blok mbCalc) | 310 | **selesai** (native 0.6.0); aturan tambang HTML 0.1.42 (drop cut dari jalan, lantai kerja, kuncian Grade lackG) — 7 varian bit-sama `tests/jadwal_tambang.rs` |
| 7 | Proyek: simpan / buka `.pit.json` (format HTML, bolak-balik identik), project baru, cadangan otomatis, log galat | a7 (bagian project) a99_cadangan a0 a99_galat | 32 | **selesai** (native 0.7.0) |
| 8 | Desain pit: digitasi, parameter, generator (`base` di .pit.json → pit), edit, terrace, trim | a3 a4 a5 a6 a17 a20 a21 a22 a23 a27 a65 a66 a105 a77 a79 a83 | 251 | **tuntas** (native 0.8.0): Clipper 6.4.2, generator mode dari dasar tanpa jalan (10 skenario bitwise), TIN/permukaan pit/volume, *Buat pit* di app; 8e-1 mode Puncak pit (top, dengan/tanpa jalan, smBelow, roadCheck/roadAir showResult — 12 skenario `tests/top_paritas.rs`); 8e-2 mode Batas topo tanpa staging (makeProj/topoStart, autoLip, retry titik masuk, pembungkus FOLD a11 — 17 skenario `tests/topo_paritas.rs`); 8e-3 digitasi bentuk awal di 3D (Properti → Pit final: mode, RL otomatis/isian, parameter prm, garis urat / poligon, Enter/Backspace/Esc/klik ganda → `base` → Buat pit); 8f Edit pit → Perdalam (runDeepen + pushback, jalan meniru jalan lama — 3 skenario `tests/perdalam_paritas.rs` string/tapak/volume identik) Perdalam dengan poligon sump (zona, jalan spiral → switchback, lantai minimum sump — 5 skenario `tests/sump_paritas.rs`), dan Push Back / Shrinkage (runResize seluruh pit / zona poligon + a92 ktMake/KTM — 11 skenario `tests/resize_paritas.rs`); zona digambar di 3D dari panel Edit pit (Gambar / Hapus zona, Jalan ke sump, Lantai sump min; kait uji `PITSTUDIO_ZONA`); a23 Lantai bertingkat + jalan tengah (TER: terBand/terDown/terClip/terRoad — 5 skenario `tests/teras_paritas.rs`, Desain → ☰, kait `PITSTUDIO_TERAS`); a22 Trim topografi (ttSplit/ttApply + ekspor STR/DXF garis/DXF permukaan — 4 kasus `tests/trim_paritas.rs`, Desain → ✂, kait `PITSTUDIO_TRIM`/`PITSTUDIO_TRIM_EKSPOR`); a66 staging menempel pit final per sektor (stgSector + secOff level bertambal — 2 skenario `stage_paritas.rs` pada `data/stage/stg_sec.pit.json`, mutasi 5/5); a77/a79/a83 hanya CSS HTML (tidak berlaku di egui); runEdit bentuk ulang bench di bawah string terpilih, dengan / tanpa bench di atas ikut, tanpa jalan dan meneruskan jalan lama (autoRamp + rampMeasure; 10 skenario `tests/runedit_paritas.rs`, mutasi 12/12; Edit pit → Bentuk ulang: pilih string, geser ± m; kait `PITSTUDIO_BENTUK`). Edit titik string (a14/a65 inti: klik titik, seret = pindah di RL titik, Delete / I sisip / B putus, Ctrl+Z / Ctrl+Y, *Perbarui permukaan* = `pit_final::dari_string` dengan tipe string asli + rlCap — uji `tests/edtitik.rs`: tanpa ubah = volume Buat pit, cincin keluar / ke dalam menambah / mengurangi volume; kait `PITSTUDIO_ETITIK`; catatan: Edit Manual HTML memakai `surfOf(S,foot,40)` yang memberi 358 rb m³ untuk pit 2,9 jt m³ demo K — tidak ditiru). Alat bantu digitasi DGA (angAt, dgaLock, dgaMin, chamferPts, topoSnap, dgaSnap — `ps_core::digit`, `tests/digit_paritas.rs`, mutasi 7/7; di app: snap ke string desain, kunci sudut + Shift, sudut minimum, chamfer poligon). Geoteknik per bench / RL (a62: mesin + jendela Desain → ⛰, paritas 4 skenario `tests/geotek_paritas.rs`). Impor bentuk awal dari berkas (#plf: tombol ⇧ Impor batas, `digit::pilih_batas`, paritas `tests/batas_paritas.rs`). Multi-area tahap 1 (BASE.extra dari dasar tanpa jalan: startSet per RL area + pend, topoAbove kotak semua area; RL atas per area = a14 CAPG (`desain/cap.rs`, topoZ dijepit, keterangan rlTrim); urat berikutnya = veinMerge (`Mesin::area_pa`, vgap 20 m); jalan per area (rampsInit semua area, a19 pembungkus 2: lubang menyatu → jalan muda berhenti); paritas `tests/multi_area_paritas.rs` 31 skenario (dasar / puncak / topo, staging, lantai bertingkat); tombol ✚ Tambah area pit lain + daftar area). **Edit Manual lengkap (tahap 8 tuntas):** `desain/manual.rs` (Sambung A + B, Putus ruas / titik, Potong & Luruskan antara 2 titik, Tutup poligon, Kurangi, Perapat, Haluskan, Offset, Proyeksi RL / topo / pit, Balik, Hapus, Geser, Salin, Perbaiki ujung lepas, Trim string a20, Overcut a20) — 42 skenario `tests/manual_paritas.rs`; kuas Play-Doh a14 (`pit_final::sapu_kuas`) — 8 skenario `tests/kuas_paritas.rs`; edRoadBelow — 4 skenario `runedit_b.json.gz`; pemuatan pit impor `oldS` + `ktRestore` dan tapak `ktFootRings` a92 — 9 skenario `tests/muat_paritas.rs`. Di app (Edit pit → Edit titik): klik memilih Titik / String, Shift / Ctrl = banyak string, klik ganda = ruas, Delete, snap seret titik → garis 12 px → string topografi (Alt = tanpa snap), sorot ujung lepas, Trim string & Overcut, Play-Doh; snap string topografi saat digitasi; kait `PITSTUDIO_MANUAL`. Riwayat edit HTML (daftar langkah a14 `EH`) = Batalkan / Ulangi 100 langkah |
| 9 | Ramp & jalan | a9 a15 a16 a18 a19 a26 a56 a57 a85 | 218 | **tuntas**: jalur otomatis *Buat pit* dengan jalan (rOn) bit-per-bit dengan HTML — 9a downRamp/benchStep/genUp, 9b pembungkus a92 (bersudut vs bulat, skor stCross/stBerm/stWave) + rantai benchStrings jalan, 9c rampInward/genDown, 9d smVerify + `__PS3.conn` (a11 + ketat a27) → string akhir, volume & garis potong ujung ke ujung, 9e arah tarikan `rs/rv` (dirFromVec), jalan berikutnya `base.rx` (a85, maks 2, `flip`), jalan bertemu (a19), pola spiral (`Konteks::rpat`; HTML tidak menyimpannya di .pit.json), `rampEnd` turun lengkap, 9f pola lurus bebas (`rpat` free: `freeStart`, koridor lurus naik sampai topografi, turun → menempel dinding `straight`) + `_sp0` (toe sebelum taji) untuk pengenalan lantai. Trig Chromium = `ps_core::jsmath` (dibulatkan benar). 9g **Hauling Road** a15 lengkap (`ps_core::hauling`: Lurus + titik belok / Berkelok / Zigzag / Spiral, varian & rekomendasi, penghalusan a16, string `JALAN_LUAR` / `CREST_POTONG` / `KAKI_TIMBUNAN` dan 3DFACE ikut di ekspor pit; 19 skenario + ekspor bit-sama dengan 0.1.45, `tests/hauling_paritas.rs`) + jendela *Desain → Hauling Road…* (`hauling_ui.rs`). 9h **Jalan penghubung dua lantai** a26 (`desain/penghubung.rs`: irisan galian digabung ke clamp genUp, dikembalikan sesudah taji jalan, tepi jalan masuk string; 7 skenario bit-sama dengan 0.1.45, `jalan_penghubung_sama_dengan_html`) + jendela *Desain → Jalan penghubung dua lantai…* (`penghubung_ui.rs`, *Pas ke RL bench*). **Cacat HTML**: jalan yang digambar di jendela HTML selalu mendapat RL kosong (`lnkSet` mencari `ar.pts`, padahal area tidak punya `pts`) sehingga tidak berpengaruh pada pit; native memakai RL area terdekat. Label "Simpang jalan RL" & pengecualian roadCheck a26 ada. 9i **Bandingkan ramp di luar poligon** a18 (`desain/ramp_luar.rs`: cara A pit naik dari lantai terluas dengan arah & pola jalan dicoba, cara B poligon diperluas di jalur jalan ≤ 3×, pintu masuk terkunci `base.lockEntry`, `base.src3`; angka, batas baru & pilihan cara sama dengan 0.1.45, `tests/ramp_luar_paritas.rs`) + jendela *Desain → Bandingkan ramp di luar poligon…* (`ramp_luar_ui.rs`, Pakai / Kembali). **Cacat HTML** yang tidak ditiru: (1) saat poligon diperluas, `BASE.PA` & cache topoAbove masih milik poligon lama sehingga jalan dimulai di tepi lama dan hasilnya beda dari project yang dibuka ulang; (2) percobaan pintu bebas memakai hasil percobaan terkunci terakhir sebagai desain sekarang. Native = pit project yang dibuka ulang. 9j **Kerapian & "Cari pengaturan yang lebih rapi"** a11 tidyGet / tidySearch + kandidat a19 (pola jalan, area tambahan tanpa jalan sendiri) & a21 (ujung urat) + tolok ukur bergelombang a20 (`desain/rapi.rs`; 6 skenario termasuk staging & 2 area, semua angka & sarannya sama dengan 0.1.45, `tests/rapi_paritas.rs`; diuji paralel, ±10× lebih cepat dari HTML) + jendela *Desain → Kerapian & rekomendasi…* (`rapi_ui.rs`) + isian Penghalusan / Sudut / Arah / Pola jalan / Tolak lipatan / Ujung urat. Kunci project baru `rpat`, `rFold`, `vrnd` (HTML tidak menyimpannya dan mengabaikannya). **Cacat HTML** yang tidak ditiru: "penghalusan 1 m · sudut bulat" dan "3 m · sudut bulat" sebenarnya sama-sama diuji dengan 8 m (tombol Bulat menaikkannya) → native menyebut 8 m dan mengujinya sekali; sesudah sudut diganti, topoMask / topoAbove / batas FIN HTML masih memakai sudut lama. 9k **Rancang Otomatis** a11 (auCands / auRunOne / auScore / auUse, `auLine` ramp lurus bibir → dasar, `searchFinEntry` pintu masuk menuju jalan pit final) + pola **Lurus bebas mode Batas topo** (`lineRamps`, dulu ditolak "belum diport") (`desain/rancang.rs`; 8 skenario, dua di antaranya staging (satu benar-benar menyusuri jalan pit final): 75 kandidat, semua angka, skor, peringatan & string hasil Pakai sama dengan 0.1.45, `tests/rancang_paritas.rs`; 14 kandidat ±8 dtk, HTML ±140 dtk) + jendela *Desain → Rancang Otomatis…* (`rancang_ui.rs`; kait uji `PITSTUDIO_RANCANG=1/2`). Kunci project baru `rFlip` (= `RFLIP`, HTML tidak menyimpannya). a56 (sorot string di bawah kursor + kedua ujung, konfirmasi klik kedua bila celah sambung > 50 m, uji `celah_jauh_minta_konfirmasi`) selesai; a57 hanya kerangka panel HTML → tidak berlaku di native. 9l a18 di Staging (`tests/ramp_luar_paritas.rs`, 10 skenario) |
| 10 | Staging & plan (auto, manual, guide) + pustaka unit alat (a53) + tombol Reset menurut konteks (a69) | a8 a11 a12 a13 a14 a54 a55 a34 a53 a69 | 271 | **tuntas**: 10a batas pit final `FIN` (`desain/batas.rs`: finFromL, oldS, footOf string lama, rasSec, limAt + level bertambal, finClamp, finRoadStrings) bit-sama; 10b run staging dari dasar TANPA jalan (`Konteks::staging()`: startSet(CL) dengan lantai dijepit + `__FLCW`, genUp dijepit crest/berm, adopsi jalan pit final finRoadAdopt/finRoadBand + `st.FC`, string jalan final apa adanya di benchStrings/roadStubs) — per benchStep, bench, 74 string & peringatan identik (`tests/stage_paritas.rs`, kunci `data/stage/`); 10c staging dengan jalan: jalan staging naik berhenti saat bertemu badan jalan final (`rm.joined`, `b.join`), joinRoads (string jalan final pinjaman: ikut S, penghalang strSmooth `__SMX`, ikut `__PS3.conn` smVerify, tidak ikut triangulasi) + peringatan sambung — sg_1: 50 benchStep (dua putaran a92), 112 string identik. 10e a54 `plRun` (`ps_core::rencana`: cara gali Klik blok — antrean klik `PL.q`/`qN`, kunci periode, isi otomatis a103 terdekat dari blok terakhir — dan Otomatis non-pintar `smart:false`; kerucut a104, akses, target ore/gmin/SR/BCM, banyak fleet) identik untuk 18 varian (`tests/rencana_pl.rs`, kunci `data/jadwal/pl_*`, `data/ekspor_jadwal_pl.js`; UI klik blok di 3D menyusul). Tidak diport: jalur lama `o.oldRamp` (okf/LIM/canJoin di legsFor — tidak dipakai Desain baru), 10d-1 staging mode top (adopsi jalan final saat turun, `b.fa`, 11 skenario `tests/stg_top_paritas.rs`). 10d-2 staging mode Batas topo (topoDesign/roadStepB/FIN_HITOP, stgRamps + planToFinRoad, MISS → noAdopt) + switchback antar bench sbPrev dengan landasan — 20 skenario `tests/stg_topo_paritas.rs`. 10f a12 *Front galian bulanan* (`desain/front.rs`, jendela Edit → Front galian bulanan…) bit-sama untuk 10 skenario (`tests/front_paritas.rs`), lihat bagian 10f. 10g a13 *Desain terpandu* + a9 *Bench demi bench* / *Bench Break* (`desain/ib.rs`, `pandu_ui.rs`) bit-sama untuk 11 skenario (`tests/ib_paritas.rs`), lihat bagian 10g. a69: menu ⟲ Reset menurut konteks (batalkan edit, hapus hasil Pit final / jadwal); "Kosongkan jadwal" di 10n. 10h jenis desain Staging di aplikasi (a2 modeSave/modeLoad, a8 + a66), lihat bagian 10h. 10i blok tambang, unit alat (a53), kalender, cara gali Klik blok / Otomatis dari pit project; 10j Tarik jalur alat (a31), lihat bagian 10i dan 10j. 10k fase ganda + desain dari face position. 10l kunci blok ke periode + cabang rencana, 10m jalur angkut & animasi alat. 10n kontur teras & lapisan jadwal (a34), Kosongkan jadwal, grade × tonnage desain otomatis (a46) |
| 11 | Keluaran: ekspor .str / .dxf, laporan volume | a7 a51 a52 | 43 | **tuntas**: .str / .dxf (3 varian opsi), .dxf permukaan, .csv volume — identik dengan HTML, ujung ke ujung dari project. a52: impor DXF 3DFACE sebagai permukaan (`berkas::wajah`) + Perdalam bukan kelipatan tinggi bench (`Mesin::bagi_rata`), kunci 0.1.45. Ekspor Staging (.str / .dxf 3 varian, .csv; 2 project) bit-sama `ekspor_staging_*` di `pit_final_paritas`; jalan luar lihat 9g. Lihat bagian 11a |
| 12 | Sayatan & ukur | a30 a48 a81 a88 a49 | 55 | **tuntas**: mesin a30/a48/a49 bit-sama (`sayatan_paritas`, `say2_paritas`, `ukur_paritas`); jendela Sayatan & Ukur (A–B ketik/klik 3D, blok model, ringkasan, Ukur, CSV); a81 garis A→B + kursor di 3D, peta kunci. pit *Buat pit* + titik potong crest/toe/road/floor, desain impor sebagai permukaan kedua. PNG dan "Lihat di 3D" ada; a88 Sayat di RL saat digit (bagian 11a) |
| 13 | Optimasi pit shell | a99b a99c a100 a45 | 93 | **tuntas**: mesin a99b bit-sama (`pitshell_paritas`); penyiapan pshGrid/pshPRf/pshMineK/pshEc/pshNilaiA; jendela Alat → Optimasi pit shell (thread latar, tabel kandidat + shell RF, lantai shell di 3D). Wilayah = tapak pit *Buat pit* atau poligon area yang digambar (13e). Shell → desain mode bawaan "Pit final dari lantai shell" (a100 pshPermukaan/pshCellsPoly/pshLantaiShell bit-sama `lantai_shell_paritas`, 74 lantai, sudut bulat & tajam → base poligon mode Dasar → Buat pit; tombol *Jadikan desain*). Mode "Push Back / Perdalam pit sekarang" (a99c pshDesign + pshEval, `shell_desain.rs`: Perdalam sump di jejak shell → Push Back zona dinding shell, jarak persentil terbaik; komponen diuji paritas, perekat tanpa kunci end-to-end). Ekspor shell (pshEkspor + pshKontur: STR titik, DTM, outline crest/lantai, cek volume — 37 shell bit-sama `tests/shell_ekspor_paritas.rs`, tombol *Ekspor shell (STR/DTM)*, kait `PITSTUDIO_SHELL_EKSPOR`). Grafik RF shell bersarang (pshRfSvg: nilai + tonase ore/waste per RF, klik batang = pilih; kait `PITSTUDIO_SHELL_RF`). Warna nilai kolom & garis RF: 13d. Sudut per RL (OVR + a62), kaji ulang pit final vs shell, saran, simpan/buka `pshell`: 13e. a45 = kerangka UI (tahap 16) |
| 14 | Peta & tampilan (warna topo, palet, legenda, grid, ortofoto, kontur, rainbow, solid alat, lapisan) | a59 a60 a62 a71 a72 a73 a75 a78 a92 a93 a95 a96 a107 a102 a39 | 198 | **tuntas** (3D dasar, solid; tema gelap/terang + area kerja bertab gaya PSO; a93 Rainbow Contour: mesin `ps_core::rainbow` bit-sama 6 varian — interval 5/10/2,5, toleransi, tukar A–B, sel tetap, kelas sendiri + warna sendiri — `tests/rainbow_paritas.rs`, kunci `data/rainbow/`; jendela Alat → Rainbow Contour: topografi per lapisan / pit final / desain impor, tabel luas & volume per kelas, drape di 3D, CSV, kait `PITSTUDIO_RAINBOW`. a59 warna topografi + hillshade dan a95 warna garis: bagian 14a. a7 Layout peta + Rainbow PNG: bagian 14b. Palet, tab Data, Rainbow datar: bagian 14h. **tuntas**) |
| 15 | Hidrologi: catchment, poligon CT, buang pit | a97 a98 a86 | 49 | **tuntas**: ctCalc bit-sama (`catchment_paritas`), poligon batas bersama + DXF/STR bit-sama (`ctpoly_paritas`); jendela Alat → Catchment area (permukaan topo / topo+pit / topo+desain, titik keluaran klik 3D, tabel, warna + alur + titik di 3D, ekspor). Ganti nama (klik nama di tabel) dan simpan di project (a98 ctSave/ctRestore: `catch` format HTML, dipulihkan dengan hitung ulang di permukaan yang sama + poligon + nama; simpan → buka → simpan identik). Edit titik poligon di 3D + label: 15b. Layout peta (ctPeta) dan a86 buang pit: selesai |
| 16 | UI: menu, dock, klik kanan, pintasan, ukuran, adaptif, industri, aksesibilitas | a2 a10 a41 a44 a58 a61 a64 a76 a80 a90 a91 a94 a99e a99f a84 a106 | 120 | **tuntas**, lihat bagian 16 (kecuali tempel panel a44; label pembaca layar menunggu paket Windows) |
| 17 | Demo & tutorial (bab demo, video, kartu) | a24_demo a28 a32 a63 a82 a89 a99a a99d a47 a47b a99h | 164 | **tuntas**: Demo terpandu 23 bab A–W (`demo_ui.rs`, `demo_bab.rs`), ID + EN, dijalankan pada data latihan tertanam oleh mesin sebenarnya; lihat bagian 17 |
| — | i18n (ID/EN/ES/SU) | a29 a33 a50 a74 a99g a100b…a106b | 251 | ikut tiap tahap |

Setelah tahap 17: uji menyeluruh di Windows (CI), lalu commit + push sekali (zip portabel terbit di Release).

## Bug HTML yang ditemukan saat migrasi (belum diperbaiki di HTML)

| Temuan | Gejala | Lokasi | Status |
|---|---|---|---|
| Volume pit impor terlalu kecil | `edLoad` memakai `surfOf(S,foot,40)`: segitiga bersisi > 40 m dibuang, lantai / dinding lebar hilang dari volume "Volume galian pit lama" (contoh: 358.604 m³, seharusnya 3.600.418 m³). Setelah diedit atau project dibuka ulang angkanya benar | a6_edit.js:17, :100, :102 | diperbaiki di HTML 0.1.49 (uji regresi 34) |
| `strSmooth` meruntuhkan cincin bench bila project tanpa topografi | Penghalusan string (pss > 0) + tidak ada topo → tiap string crest/toe tinggal 2 titik; *Buat pit* gagal "titik terlalu sedikit" (tanpa jalan) / volume 0 | `web-src-ps/a16_smooth.js` `strSmooth` | dicatat 15 Des 2026; paritas native memakai pss = 0 untuk skenario tanpa topo |
| Garis potong topografi (daylight) hilang dari ekspor | Dengan penghalusan bawaan (pss = 3) string `potong_topo` tinggal 1 titik → tidak ditulis ke .str / .dxf (xcStrings butuh ≥ 3 titik) dan di 3D hanya sebuah titik. Varian "Tutup string" mati menulis 1 titik | `a16_smooth.js` pembungkus `dayOf` → `smLine` | dicatat 16 Des 2026 |
| Akar kedua bug di atas | `smLine` pada cincin tertutup tanpa titik tetap: RDP mulai dari ruas titik 0 → titik m−1 yang panjangnya nol (titik sama), jarak semua titik ke "garis" = 0 → semua titik dibuang | `a16_smooth.js` `smLine` (bagian RDP) | usul perbaikan: untuk cincin, RDP dimulai dari titik terjauh dari titik 0; perlu kasus regresi di `tools/uji/uji_regresi_ps.py`. **Native diperbaiki 24 Des 2026** (`halus.rs sm_line`; perilaku HTML hanya dipakai uji paritas lewat `CINCIN_RUNTUH_SEPERTI_HTML`): pada demo bab I area 2, 11 string bench tinggal garis sehingga bench & jalannya hilang (galian 3.402.128 → 3.394.555 m³). Uji: `tests/bibir_pit.rs`; HTML diperbaiki di 0.1.48, kunci paritas belum direkam ulang |
| Volume (.csv, jendela Volume, KPI) basi setelah jaring pengaman penghalusan | `showResult` menghitung `RES.vol` dari permukaan string halus, lalu `smVerify` mengembalikan string ke asal dan membangun ulang `R.tin`/`R.foot` tanpa menghitung ulang volume. Demo K dengan jalan: semua 38 string dikembalikan, .csv menulis 6 994 975 m³ padahal permukaan yang tampil & diekspor = 7 044 158 m³ (−0,7 %) | `a16_smooth.js` `smVerify` (pembungkus `showResult`) | dicatat 16 Des 2026; usul: `R.vol=volOf(R)` (dan `R.kpi.vol`) sesudah `R.tin` diganti. Hal yang sama berlaku untuk `RES.day` (garis potong topografi dihitung dari tapak sebelum smVerify; demo K jalan: titik bergeser ±4 m). Native menghitung volume & garis potong dari permukaan akhir; uji paritas .csv memakai baris `r.vol` HTML apa adanya |
| `.str` front bulanan terpotong oleh galiannya sendiri | Ekspor `.str` di daftar bulan memakai `topoZ` yang sudah memuat permukaan bulan itu dan bulan sesudahnya (`WS`): string berubah menurut kapan tombol diklik (skenario runcing: 646 baris, dengan permukaan sebelum bulan itu lebih banyak) | `a12_plan.js` `planExport` | dicatat 23 Des 2026; usul: `WS.length=k+1` selama ekspor bulan ke-k |
| *Bench demi bench*: peringatan bertambah berlipat | `ibCommit` menulis peringatan `rlTrim` / `showResult` ke `IB.warn` yang sama tiap kali dipanggil, jadi peringatan yang sama muncul sekali lagi setiap bench diterima | `a9_ramp.js` `ibCommit` | dicatat 23 Des 2026; native memakai salinan segar |
| RL atas / RL dasar Pit final tertukar milik Staging setelah project dibuka ulang | Project yang disimpan saat Staging aktif menulis isian RL Staging ke `prm.srl` / `prm.pZmax`; isian Pit final ditulis ke `fbase` tetapi `fbase` tidak pernah dibaca. Rekaman: `prm.pZmax` = 262 padahal `fbase.zmax` kosong | `a7_out.js` simpan / buka project (`fbase`) | dicatat 23 Des 2026; native menyimpan `prm` milik Pit final dan memulihkannya dari `fbase` saat membuka berkas HTML |
| *Bench demi bench* staging + jalan lurus bebas: pilihan "tanpa adopsi jalan final" tidak konsisten | Pratinjau meneruskan `noAdopt`, tetapi *Otomatis* (`ibauto`) dan pandangan ke depan (`gdOpts`) tidak, sehingga hasil otomatis bisa berbeda dari pratinjaunya | `a9_ramp.js` `ibauto`, `a13_guide.js` `gdOpts` | dicatat 23 Des 2026; native konsisten memakai `noAdopt` |
| *Desain terpandu*: *Selesai* mengubah hasil | `gdHook('end')` memulihkan mode garis lurus (`__BOXY`, sudut) SEBELUM `ibCommit` terakhir, jadi hasil akhir dihaluskan dengan setelan lain dari yang terlihat selama mendesain | `a9_ramp.js` `ibend` | dicatat 23 Des 2026; native memakai satu setelan sampai selesai |
| Zona geoteknik dan RL area kedua rusak setelah project dibuka ulang | Isian kosong (`NaN`) ditulis JSON sebagai `null`, lalu `isFinite(null)` = true sehingga dibaca 0: zona tanpa batas RL tidak berlaku lagi (RL 300: 1 zona sebelum disimpan, 0 sesudah dibuka), berm zona 0 m, lantai area tambahan tanpa RL sendiri jatuh ke RL 0, dan aturan per bench yang hanya mengisi sudut mendapat berm 0 m (demo K: RL 285–290 dan 330–340) | `a7_out.js` (pemuatan project), `a9_ramp.js` `secAt`, `areaZ` | ditemukan 24 Des 2026; **diperbaiki di HTML 0.1.53** (`pjIsi` a115: `null` → `NaN` saat project dibuka, kasus 44). Native membaca `null` sebagai kosong (`desain::ang`, uji `isian_null_dari_project_html_dibaca_kosong`) dan tidak menulis kunci kosong. Kunci paritas lama (sebelum 0.1.53) direkam dari project yang dibuka ulang, jadi `umum::null_seperti_html` menulis 0 pada masukan uji agar kedua mesin dibandingkan pada masukan yang sama |

### 12a-1 Sayatan (a30: sayGeo / sayX / sayProfiles / sayCsv) — `ps-core/src/sayatan.rs`
- Paritas `tests/sayatan_paritas.rs` (kunci `data/sayatan/sayatan_k.json.gz`, perekam `ekspor_sayatan.js`): demo K tanpa/dengan jalan,
  6 garis (mendatar, tegak, miring, offset +37,5, L<1 → null, garis panjang n=1600 offset −12): RL topo & desain, titik potong string, CSV identik.
- Mutasi tertangkap: ambang udara 0,05, ambang X 0,5, arah normal offset, n min 60, saringan tipe string, az +360, L<1.
- Belum teruji paritas: titik potong string pit final impor (`fin`, cabang kedua) — logika sama dengan cabang pertama.

### 12a-2 Sayatan + block model (a48: sy2Blocks, ringkasan ore/waste)
- `sy2_blocks`, `z_at`, `sy2_ringkas` di `sayatan.rs`; paritas `tests/say2_paritas.rs` (kunci `data/sayatan/say2_k.json.gz`, perekam
  `ekspor_say2.js`: demo K prepK + demo_k.mdl, jendela gtEnsure 30 978 blok direkam apa adanya, 4 garis termasuk offset −23,3).
- Mutasi tertangkap: ambang 0,02, uji jarak normal, ambang galian 0,05, blok di atas topo, SG, interpolasi zAt.

### 12a-3 Ukur (a49: ukText / ukBear / ukFmt)
- `uk_text`, `uk_bear` di `sayatan.rs`; paritas `tests/ukur_paritas.rs` (kunci `data/sayatan/ukur_k.json`, `ekspor_ukur.js` — dijalankan di
  Chromium: `Math.atan2` Node berbeda 1 ulp dari Chromium, mis. atan2(5, 50)).
- Format id-ID: pembulatan halfExpand (= toFixed, bukan pembulatan genap Rust `{:.1}`: 0,25 → "0,3") dan "-0,0" untuk negatif kecil.
- **Catatan untuk diperiksa:** `laporan_bm::id` memakai `format!("{:.*}")` (pembulatan genap) dan membuang tanda "-0,0" — bisa berbeda dari
  HTML pada nilai tepat di tengah; belum ada kasus paritas yang memicunya.
- Mutasi tertangkap: tanda −0, tanda negatif, ambang % 0,01, batas kuadran 180, pembulatan toFixed.

### 12b Jendela Sayatan & Ukur (ps-app `sayatan_ui.rs`)
- Menu **Alat → Sayatan & Ukur…** atau Project Tree → Keluaran → Sayatan. Garis A→B: ketik E/N, preset Barat–Timur / Utara–Selatan,
  atau **Pilih A–B di 3D** (klik dua titik; kena mesh → titik kena, selain itu bidang datar RL pusat). Geser sejajar, penampang
  topografi & desain (raster `lapbm`), blok model terpotong (warna kelas, pudar di luar galian) + ringkasan ore/waste, kotak baca
  (RL, tebal galian, kadar blok), Ukur dua titik (ukText), CSV (sayCsv). Kamus 4 bahasa ditambah.
- Diuji di Xvfb (lavapipe + xdotool): ringkasan garis barat–timur bawaan = kunci HTML G0 (ore 13.300 m² @ 1,72 · waste 18.450 m²).
- Kait uji `PITSTUDIO_SAYATAN=1`. Kontainer baru perlu `apt-get install mesa-vulkan-drivers libxkbcommon-x11-0` agar app jalan headless.
- Belum: titik potong string desain (penanda crest/toe di penampang), permukaan desain kedua (staging / edit), PNG, skala tegak.

### 13a Mesin optimasi pit shell (a99b PSC) — `ps-core/src/pitshell.rs`
- agg, polaLereng (+ per level angK), cakramLantai, morfologi, label, Dinic maxflow, rHE, model / masker / nilai (dOre, mineK) /
  statistik, Pemecah (terlarang transitif, skala), cariLantai, run (kandidat top-N + shell bersarang RF).
- Paritas `tests/pitshell_paritas.rs` (kunci `data/pitshell/pitshell_k.json.gz`, data sintetis, `ekspor_pitshell.js` di Chromium):
  4 skenario (dasar + agg, pit eksisting + RF 0,8/1/1,3, sudut & biaya tambang per level + dOre, SR ketat) — voxel, pola, jumlah
  kandidat, nodes, skala, setiap kandidat & shell (statistik + daftar sel) identik.
- Mutasi tertangkap (14): urutan pola, inpit, mineK, dOre, RF=1, kenaP, lantai level k, kerucut, terlarang, SR maks, SG, minOre,
  blok di atas topo, larang luar wilayah. Skala > 10 belum terpicu data uji.

### 15a Catchment (a97 ctCalc) — `ps-core/src/catchment.rs`
- Grid Float32 dari permukaan (baris dari atas), priority-flood (ctHeap: kunci elevasi lalu urutan masuk), cekungan nyata/dangkal,
  D8 pada F (fallback PA), aliran cekungan nyata ke titik terendah, akumulasi topologis, alur air (ambang otomatis
  max(30, round(nv/400))), catchment dari titik keluaran (snap ke akumulasi terbesar) → cekungan → alur keluar tepi, luas, limpasan.
- Paritas `tests/catchment_paritas.rs` (kunci `data/catchment/catchment_k.json.gz`, `ekspor_catchment.js`, Chromium, demo K): 4 skenario
  (bawaan; sel 5 + ambang 50 + titik keluaran; cekungan sintetis Gauss; topo + desain). Grid Z hasil cuplikan HTML ikut disimpan,
  jadi algoritma diuji lepas dari interpolasi topografi. Label per sel, daftar catchment, alur air identik. Mutasi tertangkap 14/14.
### 15b Catchment → poligon (a98) — `ps-core/src/catchment_poligon.rs`
- cpDP, cpBuild (arc bersama L/R, urutan Map JS), cpRings, cpArea, cpZ, cpLayer, cpDxf, cpStr. Paritas `tests/ctpoly_paritas.rs`
  (kunci `ctpoly_k.json.gz`, `ekspor_ctpoly.js`; r.fz = sel terdekat grid Z, nama proyek & tanggal tetap): simpul, arc, cincin, luas,
  layer, DXF dan STR identik pada 3 skenario. Mutasi tertangkap 11/11.
### 15c Jendela Catchment — `ps-app/src/catchment_ui.rs`
- Alat → Catchment area…; kait uji `PITSTUDIO_CATCHMENT=1/2`. Warna catchment di 3D = mesh tersampir (≤ 60.000 sel, z + 0,5 m;
  transparansi disimulasikan dengan campuran warna karena pipeline belum punya alpha), alur (3 kelas) dan titik keluaran = overlay.
- Ekspor DXF / STR membangun poligon dulu, luas tabel lalu mengikuti poligon (seperti cpApply).

### 8e-3 Digitasi bentuk awal — `ps-app/src/digit_ui.rs`
- Padanan digStart/digPoint/digFinish/baseSet (a3) untuk area utama: klik 3D (permukaan, selain itu bidang RL), garis karet,
  RL otomatis seperti HTML (dasar = topo min − 20, puncak = rata-rata, batas topo = densify 2 m + drape, floor(maks/H)·H).
  Parameter prm (pH pA pB pN pF pO rW rG vw) dan rOn diedit di panel. Diuji di Xvfb: demo K tanpa `base` → poligon 5 titik → Buat pit
  (21 bench, jalan). Tidak ada kunci paritas: keluarannya hanya `base` JSON yang lalu dipakai generator yang sudah bit-sama.

### 8f Edit pit → Perdalam — `ps-core/src/desain/edit.rs`
- Port a6 `oldS/estOld/edFloor/cutBelow/rampMeasure/runDeepen/footOfOld`: pit lama = string pit sekarang, bench baru sampai RL target.
  Lantai lama tidak muat → pushback (lebar delta, bench dinding lama dinaikkan `benchStep` sampai menyatu), jalan diteruskan
  dengan lebar/grade/mode hasil `rampMeasure` (override `rp_o`/`mode_o` di Mesin).
- `pit_final::perdalam` → `PitFinal` (permukaan, volume). Paritas `tests/perdalam_paritas.rs` (kunci `data/edit/perdalam_k.json.gz`,
  perekam `ekspor_perdalam.js`): jalan 10 m (pushback 8,18 m, 26 bench naik), jalan 25 m, tanpa jalan — string, tapak, n, zmin, volume identik.
  Mutasi 10/10 tertangkap.
- App: Properti → Pit final → "Edit pit" (RL lantai baru → Perdalam; jarak → Push Back / Shrinkage; thread latar, Batalkan edit).
  Kait uji `PITSTUDIO_PERDALAM=<RL>`, `PITSTUDIO_PUSHBACK=<m>` (negatif = shrinkage).
- Push Back / Shrinkage — `ps-core/src/desain/edit_resize.rs` (a6 runResize tanpa kuas): satu medan geser dari lantai yang dibulatkan
  (dihaluskan di ruang, ±5 m, radius tumbuh dengan jarak), zona poligon opsional (transisi max(2d, 20) m), cincin diam disalin apa adanya,
  ujung potongan jalan dikunci ke pasangannya, gelombang sisa dihaluskan setempat (wvRelax / closing-opening), cek lantai minimum & DMAX
  shrinkage, Push Back menambah bench ke atas (benchStep meniru jalan lama). Desain terbuka tanpa lantai tertutup (tinSec) → galat "belum diport".
- a92 `ps-core/src/desain/kt.rs`: ktDeep / ktTopoLine / ktRuns / ktMouthSegs / KTM / ktMake → `permukaan_pit::surf_of_kt` (titik garis
  tutup kontur & tali mulut jalan string `old` tidak ikut triangulasi). KTM = catatan sesi (Arc di PitUi), seperti global di HTML.
- Paritas `tests/resize_paritas.rs` (kunci `data/edit/resize_k.json.gz`, perekam `ekspor_resize.js`): push 10/25/40, zona 15, shrink 2,
  shrink zona 8, tanpa jalan push 12/30 (bench tambahan) & shrink 6/20, galat lantai minimum — string, tapak, luas lantai, volume identik.

### 10f Front galian bulanan (a12) — `ps-core/src/desain/front.rs`, `ps-app/src/front_ui.rs`
- Port planRun/frontSolve/frontGen/frontGenUp/dropSolve/dropSpiral/accGrid/accEntry/accForce/accessCheck/accAnalyze/planFeas/
  planAdvice/wallOv/wallMeasure/planExport. `Rangkaian` = pit dasar + bulan yang diterima; `Konteks.ws` = permukaan kerja (`WS`),
  `Konteks.kotak` = `__BOXY` (batas raster diluruskan `rdpC`, proyeksi satu RL acuan).
- Paritas `tests/front_paritas.rs` (kunci `data/front/front.json.gz`, perekam `ekspor_front.js`, HTML 0.1.45): volume, geseran, poligon,
  string, tapak, akses, syarat, sudut dinding terukur dan `.str` per bulan sama persis.
- Perbedaan yang disengaja: (1) cache batas pit final `FIN.rc/rcs/rs/rb/cum` di HTML bertahan antar bulan dan masih memakai permukaan
  kerja lama; native selalu menghitung ulang (perekam mengosongkannya). (2) `.str` bulan ke-k dipotong di permukaan kerja SEBELUM
  bulan k digali; di HTML `WS` sudah memuat bulan k dan bulan-bulan sesudahnya, jadi isi berkas berubah menurut kapan tombolnya diklik.
  (3) Di 3D, pit dasar dan bulan lama dipotong oleh bulan sesudahnya (HTML menumpuk mesh utuh).
- Tidak diport: jalur uji `__TRIM` (frontTrim), `__DROPGROW`, `__SPIR`, `__VAR` yang hanya aktif lewat flag pengembang.
- Teks syarat / peringatan yang dirakit mesin masih berbahasa Indonesia di semua bahasa (dirapikan di tahap 16).
- Kait uji `PITSTUDIO_FRONT="rlbase|target|e,n;e,n;…[/poligon 2][|s:e,n][|terima]"`.
- Simbol antarmuka (`≤ ≥ ∞ ℹ Δ` dll.) kini lengkap di font yang dikemas: `alat/subset_simbol.py`, uji `huruf_antarmuka_lengkap` (gagal dengan font lama).

### 10g Desain terpandu & bench demi bench (a13, a9 `IB`) — `ps-core/src/desain/ib.rs`, `ps-app/src/pandu_ui.rs`
- `Ib` = keadaan `window.IB`: `mulai` (ibStart), `terima` / `batalkan` / `otomatis`, `tambah_sb` (switchback manual `sbs`, kini ada di
  `Ramp` / `legs_for`), `arah_jalan` (ibdr), `zona_tambah` (Bench Break, `Mesin.brk`), `ubah_bentuk` (gdApply), `lewati_udara` (gwgo),
  `hasil` (ibCommit); hitungan a13: `vol_bench`, `pandang` (gdLook + gdFinDist), `saran` + `bandingkan` (gdSuggest).
- Paritas `tests/ib_paritas.rs` (kunci `data/ib/ib.json.gz`, perekam `ekspor_ib.js`, HTML 0.1.45): 11 skenario (dasar / puncak / batas
  topo, ± jalan, jalan lurus bebas, ± staging) dengan deretan perintah; sesudah tiap perintah toe, crest, badan jalan, volume,
  peringatan, pandangan, jarak pit final dan teks saran dibandingkan, lalu string hasil akhir.
- Antarmuka: *Desain → Desain terpandu…* (persiapan 1–3, target volume, RL target, garis lurus) dan tombol *Bench demi bench* di panel
  Pit final. `Ib` hidup di satu utas pekerja; perintah baru memotong pandangan ke depan yang sedang dihitung.
- Perbedaan disengaja: tiga butir di tabel bug HTML di atas; tanpa topografi dan tanpa RL atas, *Otomatis* berhenti di 10 bench
  seperti *Buat pit* (HTML: terus sampai 150 langkah); ada tombol *Buang desain ini*; tombol "pindah titik jalan" (`ibmv`) tidak
  diport karena tidak ada lagi di halaman HTML; pilihan "Galian tetap di dalam pit final" menjepit desain terpandu tanpa pindah ke Staging.
- Kait uji `PITSTUDIO_PANDU` (lihat `alat/jalankan_headless.sh`).

### 10h Jenis desain Staging (a2 modeSave / modeLoad, a5 runNew, a8, a66) — `ps-core/src/proyek_pit.rs`, `ps-app/src/staging_ui.rs`
- Project yang terbuka selalu memuat jenis desain yang AKTIF di `base` + `prm.srl` / `prm.pZmax`; milik Pit final disimpan di kunci sesi
  `_final`, milik Staging di `stg`. `pilih_staging` menukar, `untuk_simpan` membentuk berkas (sama dengan HTML, tanpa `_final`),
  `sesudah_buka` memulihkan, `untuk_edit` melepas jepitan untuk alat Edit. Digitasi, geoteknik, Rancang Otomatis, kerapian, bench
  demi bench dan desain terpandu bekerja pada jenis yang aktif tanpa cabang khusus.
- Antarmuka: menu Desain, bilah alat dan Project Tree (Pit final / Staging masing-masing dengan hasilnya sendiri); Properti → Staging →
  Batas pit final (pakai hasil Pit final, muat .str / .dxf, hapus, tampilkan di 3D, jarak tangkap, jalan menuju jalan pit final
  `sfroad`); keterangan RL yang menempel dan persentase batas yang mengikuti string pit final. Reset menghapus hasil jenis yang aktif.
- Paritas `tests/stg_mode_paritas.rs` (kunci `data/stage/stg_mode_k.json.gz`, perekam `ekspor_stg_mode.js`, HTML 0.1.45): 2 project × 4
  setelan (jarak tangkap 12 / 0 / 30, RL atas 262): volume, jumlah bench & string, RL menempel, sektor, nama berkas; berkas simpanan
  dari Staging; Staging tanpa batas = desain baru.
- Perbedaan disengaja: memuat batas pit final tidak otomatis pindah ke Staging (batas yang sama dipakai front bulanan); hasil staging
  dikosongkan saat batasnya diganti; `prm` di berkas selalu milik Pit final (tabel bug HTML). Volume dibandingkan dengan volume permukaan
  akhir HTML, bukan angka basi yang ditampilkannya.
- Kait uji `PITSTUDIO_STAGING="hasil;rl=280;poly=e,n/e,n/…;buat"`.

### 10i Blok tambang & jadwal dari pit project (a31 schGridFit, a40 mbAuto / mbFloor / mbCalc, a41 uxBndDesign, a53, a54 plCal / plQClick, a55, a67)
- `ps-core/src/bentuk_blok.rs`: `Ukuran::sesuaikan` (kotak hitung otomatis), `batas_dari_pit`, `bentuk` (grid, lantai, strip × blok →
  `Proyek`), `isi_blok`, `masukan_jadwal`; `Unit` (pustaka alat, kapasitas BCM/shift) dan `Kalender` (shift / hari / minggu / bulan, hari &
  tanggal libur). `rencana::Klik::klik` = `plQClick`; `HasilPl::ke_jadwal` menyamakan hasil Klik blok dengan hasil jadwal otomatis, jadi lini
  waktu, warna periode, animasi alat dan CSV dipakai bersama.
- Antarmuka `ps-app/src/blok_ui.rs` di Pit Schedule: 1 batas fase (tapak galian pit / poligon), 2 ukuran blok + Hitung, 3 cara gali
  (Klik blok / Otomatis), kalender, fleet, Pengaturan unit alat. Data demo tetap memakai jadwal lama.
- Berkas project: batas fase di `sched.phs[ph].bnd` (dibaca HTML juga); pengaturan lain di kunci baru `jadwal_native` (HTML menyimpannya di
  localStorage, tidak di project; HTML mengabaikan kunci ini). Blok & hasil jadwal dihitung ulang setelah project dibuka, seperti HTML.
- Paritas `tests/blok_paritas.rs` (kunci `data/blok/blok_k.json.gz`, perekam `ekspor_blok.js`, HTML 0.1.45): 5 ukuran / azimut (± kotak
  manual, ± poligon sendiri, ± block model): grid, topografi, lantai, strip, blok (sidik bit), cadangan tiap blok; deretan klik; kapasitas
  10 unit; 5 kalender.
- Fase ganda jadwal blok tidak ada di HTML (`schPhNext` hanya bekerja pada hasil jalur alat), jadi tidak dimigrasi. Kunci blok, cabang rencana, Permukaan per periode dan face position: 10l.
- Kait uji `PITSTUDIO_BLOK` (lihat `bt_kait`).

### 10j Cara gali "Tarik jalur alat" (a31 schRun / schLnPass / schHaul / schBnd / schRows / schCsv / schStr / schToTopo / schPar, a40 `mbz`) — `ps-core/src/jalur.rs`, `ps-app/src/jalur_ui.rs`
- `Tugas` = `SCH.tasks` (nama kolom sama dengan berkas HTML, kolom tak dikenal disimpan utuh), `jalankan` = simulasi kotak per jam, `rentang` /
  `tabel` / `csv` / `str` / `topografi` = keluarannya, `sejajar` = salinan jalur. Jalur ikut tersimpan di `sched.phs[ph].tasks` (terbaca HTML).
- Antarmuka: Pit Schedule langkah 3 → Tarik jalur alat (gambar garis, lebar, lapis per lintasan, urutan, lantai, alat angkut, salin sejajar,
  lereng antar-kotak); alat gali dari fleet + pustaka unit; langkah 4 = armada, tabel per jam / shift / hari / minggu / bulan / flitch / bench,
  .csv, .str, Jadikan topografi baru; lini waktu menampilkan permukaan galian tiap periode.
- 3D: topografi dipotong tepat di tepi kotak tergali (`topo_terpotong`), kotak tergali berundak berwarna periode terakhir yang menggalinya
  (HTML: warna fleet pada jaring sel).
- Paritas `tests/jalur_paritas.rs` (kunci `data/jalur/jalur_k.json.gz`, perekam `ekspor_jalur.js`, HTML 0.1.45): 4 skenario (satu jalur; dua fleet +
  batas fase + lereng 45° + alat angkut + 3 shift + jam awal; jalur demi jalur + lantai blok; area + jalur biasa): permukaan dan lokasi alat per
  jam bit-sama, volume, periode, .csv, .str, topografi baru.
- Animasi hauler dan gambar jalur angkut: 10m.

**Perbaikan 23 Des 2026 — sektor "ikut pit final" (a66) memakai batas yang dirapatkan 2 m (`BASE.src3`), bukan titik aslinya.** Ditemukan oleh skenario
`stg_topo` di `tests/ramp_luar_paritas.rs`: volume 1.073.814 → 1.107.323 m³ (= HTML). Berlaku untuk Staging mode Batas topo dari front bulanan,
desain terpandu dan ramp luar poligon; batas yang dibuka dari berkas project tidak berubah.

**Profil uji:** `cargo test --profile uji` (rilis tanpa LTO, ±2 menit lebih cepat ditautkan); `alat/uji_paralel.sh [P] [regex]` memakainya.

### 10k Fase ganda (a31 schPhGo / schPhNext / schPhUnlock) dan Desain dari face position (a31 schFaceRing / schFaceFloor / schFaceDesign) — `ps-app/src/fase_ui.rs`, `ps-core/src/desain/muka.rs`
- Fase (jalur alat): Kunci & lanjut fase (permukaan akhir = lapisan topografi awal fase berikut, nomor shift bersambung), Buka kunci (fase
  sesudahnya dihapus, minta klik kedua bila berisi), Salin jalur fase sebelumnya, total semua fase. Disimpan di `sched.phs` seperti HTML; seperti
  HTML, hasil tidak disimpan dan kunci lepas saat project dibuka. Project dua fase dari native dibuka di HTML 0.1.45: Fase 2 = 182.532,3 BCM di keduanya.
- Face position: batas dari kotak tergali, lantai dominan, geser batas sampai volumenya = jadwal, 4 pola jalan pada 2 kombinasi terbaik, skor;
  dihitung paralel di utas latar. *Pakai* → pit final. Paritas `tests/muka_paritas.rs` (kunci `data/jalur/muka_k.json.gz`, perekam `ekspor_muka.js`):
  4 skenario, satu di antaranya memang gagal di HTML dan pesannya sama.
- Perbedaan yang disengaja: tidak ada tombol "lihat" / ".str desain" per baris (Pakai, lalu menu Ekspor); hanya untuk jenis desain Pit final.

### 10l Kunci blok, cabang rencana, Permukaan per periode, face position jadwal blok (a54, a68, a102, a105) — `ps-app/src/cabang_ui.rs`, `ps-app/src/muka_ui.rs`, `ps-core/src/muka_jadwal.rs`

- **Kunci blok ke periode** (`PL.lock`): kartu *Kunci & cabang rencana* di langkah 3 dan 4 (Otomatis maupun Klik blok). Tombol aktif lalu klik
  blok di 3D = dikunci ke periode terpilih di lini waktu, Shift + klik = lepas; label P*n* di atas bloknya. Mesin otomatis pintar kini mengenal
  kunci (`jadwal::jalankan_kunci`); blok terkunci yang digali = pelanggaran urutan (`viol`), kartunya bergaris merah.
- **Paritas ulang jadwal otomatis ke HTML 0.1.45**: `data/jadwal/v45.json.gz` = 20 variasi dengan aturan bawaan baru (kerucut, akses, drop cut
  dari titik jalan pit, lantai kerja 3 blok), termasuk dua variasi blok terkunci dan jumlah periode meleset (`plRep`): semuanya identik.
- **Beda yang disengaja (bug di HTML 0.1.45)**: mengunci bench yang bukan teratas membuat HTML kehilangan satu bench di atasnya (contoh: kunci
  24|6|2 ke periode 4 → 34|6|2 tidak pernah terjadwal). Native tetap menjadwalkannya (uji `kunci_bench_dalam`). HTML diperbaiki di 0.1.48.
- **Cabang rencana** (`PL.br`): simpan hasil berikut kunci, target, aturan, fleet dan kalendernya; tabel ore, g/t, SR, sisa, meleset; *Pakai* / hapus.
  Hanya hidup selama sesi (sama dengan HTML). Beda: menghitung ulang blok menghapus cabang, karena hasil lama tidak cocok lagi dengan bloknya.
- **Permukaan per periode** (`plSurfZ`) di langkah 4 dan lini waktu: topografi diturunkan blok yang selesai, warna kelas kadar, periode lama pudar.
- **Face position** (`plFaceLines` + `plFaceHalus`): garis kuning di 3D; ekspor `.str` (periode terpilih, atau semua bila belum memilih; HTML
  selalu semua) dan `.dxf` 3DFACE. Kunci `data/jadwal/face45.json.gz` (perekam `ekspor_face.js`): garis bit-sama, permukaan sama, teks `.str`
  (23,8 MB) dan `.dxf` sama per byte (panjang + FNV-64).
- `js::to_fixed` diberi jalur cepat (nilai tepat di tengah hanya bila pecahan binernya persis d + 1 digit); hasil tidak berubah.
- **Laporan CSV** kini memuat *Sisa cadangan* per bench dan *Blok terjadwal* (blok, periode, fleet, bagian %, BCM, ore, kadar, waste):
  `laporan::csv_blok`, sama per byte dengan `plCsv` (kunci `data/jadwal/csv45.json.gz`, perekam `ekspor_csv.js`).

### 10m Jalur angkut, alat & DT di jalur alat, label RL (a5 labels, a26, a31 schPaint / schAnimStep, a34 Lapisan) — `ps-core/src/jalur_alat.rs`, `ps-app/src/jalur_ui.rs`, `ps-app/src/penghubung_ui.rs`

- **Jalur angkut** (`hr`): *+ Gambar jalur angkut* per jalur gali, berlaku untuk semua jalur armada itu; pilihan jenis DT (`SCHH`); garis hijau di 3D.
- **Excavator & DT** pada hasil jalur alat: letak tiap jam dan DT bolak-balik di jalur angkut (1 menit siklus = 1 detik, tombol kecepatan ikut
  berlaku). Kunci `jalur_k.json.gz` (bagian `alat`): 4 skenario × 4 jam × 3 detik, letak, sudut, muatan, dan jungkit bak sama (≤ 1e-5).
- **Lapisan**: *Pit Schedule · alat & DT*, *Pit Schedule · jalur & batas*, *Label RL*.
- **Label RL** (`labels`): crest tiap bench ke-3, lantai, dan *Simpang jalan RL* (`lnkJct`). Kunci `data/multi_area/simpang.json.gz` (5 skenario):
  teks dan titiknya sama. Beda tampilan: label yang bertumpuk di layar dilewati, label pit disembunyikan saat permukaan jadwal tampil.
- **Sambungan jalan di jalan penghubung** (pembungkus `roadCheck` a26): jalan yang berpangkal di punggungan tidak dihitung putus (`lnk_saring`).
- **Perbaikan**: topografi di 3D memakai Delaunay penuh seperti HTML (`tin::topografi`); sebelumnya segitiga panjang di tepi dibuang sehingga
  tampilan jalur / Permukaan berlubang (uji `topografi_tanpa_lubang`).

### 10n Kontur teras, lapisan jadwal, Kosongkan jadwal (a31 schContour, a34, a69), grade × tonnage desain otomatis (a46)

- **Kontur teras** (`Simulasi::kontur`): garis tiap flitch dan tiap bench + label RL di permukaan periode terpilih. Kunci `jalur_k.json.gz`
  (bagian `kontur`): 4 skenario × 4 jam, setiap ruas dan urutannya bit-sama. Beda tampilan: label yang bertumpuk di layar dilewati.
- **Lapisan**: *Pit Schedule · permukaan*, *· kontur teras*, *Sayatan · garis A→B*. Mode ambil titik (digitasi, Hauling Road, catchment, sayatan)
  saling eksklusif: yang baru dinyalakan mematikan yang lama (`ambil_tunggal`).
- **Reset → Kosongkan jadwal**: jalur, fase, antrean klik, kunci periode, cabang, hasil dihapus; batas area fase pertama tetap; konfirmasi, dan
  konfirmasi kedua bila ada fase terkunci.
- **Grade × tonnage otomatis** (`autogt_ui.rs`, mesin `laporan_bm::ringkas_pit`): Pit final, Staging, desain impor dihitung ulang di utas latar saat
  desain, topografi, aturan kadar, atau tinggi bench laporan berubah; kartu kiri atas 3D + selisih ore / kadar / waste / SR terhadap hitungan
  sebelumnya. Kunci `data/gt_desain/` (cara pusat dan proporsional, bench 10 dan 5 m; semua angka sama ≤ 1e-9). Nyala / mati diingat di
  `PitStudio_lapis.json`. Beda: pemberitahuan tampil di bilah status dan baris selisih yang disorot 8 detik, bukan gelembung di tengah.
- Laporan block model per bench kini bisa memilih desain *Buat pit* / Staging (sebelumnya hanya desain impor atau data hitung project).

### 13d + 16a Permukaan nilai pit shell (a100), menu klik kanan (a90), pintasan (a91), buang pit (a86), Ukur di 3D

- **Permukaan pit shell berwarna nilai kolom** (`pitshell::permukaan_nilai` = `pshSurf`) dan garis crest shell bersarang (`warna_rf` + `kontur` =
  `pshGarisRf`), legenda. Kunci `data/pitshell/shell_nilai_k.json.gz`: 4 kisi, semua kandidat + shell RF; posisi, warna, indeks bit-sama.
  Beda tampilan: permukaan padat (HTML 78 % tembus pandang). Kotak centang *Tampilkan shell di 3D*.
- **Klik kanan tanpa seret** (`klik_ui.rs`): sesuai mode (mendigit, memilih titik, ukur, Edit pit + alat Edit Manual), string di bawah kursor
  (batas laporan dalam / luar / tambah, salin info, ekspor .str / .dxf), titik (salin koordinat, pusatkan, sayatan B–T / S–U, ukur, sayat tampilan
  di RL itu), penampang 2D, dan baris lapisan impor di Project tree.
- **Batas laporan block model** bisa digambar di 3D (*Digit batas di 3D*) atau diambil dari string (`LapBm::bebas`), tidak hanya string 8.
- **Temuan HTML (tidak ditiru)**: `kkStrTxt` / `kkDxfTxt` selalu menulis string sebagai poligon tertutup, juga garis terbuka (jalan). Native menutup
  hanya string yang memang tertutup.
- **Pintasan** (Bantuan / F1): daftar pintasan native; diperiksa terjemahannya oleh uji. **Reset → Tutup & buang pit ini** di mode Edit pit.
- Kait uji: `PITSTUDIO_KK="0.45,0.4"` (menu) · `ukur=fx,fy,fx,fy` · `clip` · `pintasan`.

### 11a. Impor permukaan DXF, kedalaman bebas, sayat saat digit (a52, a88)

- **Impor DXF 3DFACE** (`berkas.rs` `wajah`): tiap muka menjadi cincin tertutup, urut sesudah garis, sama dengan `topoParse` HTML 0.1.45.
  Kunci `data/berkas/wajah_html.json`, uji `dxf_permukaan`.
- **Perdalam bukan kelipatan tinggi bench** (`bangkit.rs` `bagi_rata` + `h_bawah`): tinggi bench di bawah lantai lama dibagi rata supaya
  tepat sampai RL target, dan pesannya tampil. Kunci `data/edit/perdalam_h2.json.gz` (12 m, 4 m, 18 m pada bench 5 m), uji
  `perdalam_bukan_kelipatan`: string, tapak, volume dan jumlah bench bit-sama. Sebelumnya native berhenti di RL kelipatan bench
  yang melewati target.
- **Sayat di RL** (a88): keping di kiri atas 3D hanya selama digit garis urat / poligon dasar atau puncak pit. Tampilan dipotong 0,5 m di atas
  RL, titik jatuh tepat di bidang RL, bawaan mati. Kait `PITSTUDIO_SAYAT=RL`.
- **Pilih pit untuk diedit** (a52, `edit_ui.rs`) + muat pit impor (a6 `edLoad`, `pit_final::muat`): Pit final, Staging, lapisan desain,
  atau berkas .str / .dxf. Parameter pit lama terbaca (`estOld`) dan bisa dipakai lewat *Pakai parameter ini*; bekerja juga di project
  tanpa bentuk awal. Tombol "+ Desain baru" dan "✎ Edit pit" di bilah atas, yang tadinya nonaktif, kini berfungsi. Kunci
  `data/edit/vol_impor.json`, uji `volume_dan_parameter_pit_impor`. Kait `PITSTUDIO_EDIT_IMPOR=berkas` (`-` = jendela saja).
- Lebar panel bisa digeser lewat panel egui; jendela rekomendasi hanya dibuka dari tombolnya.

### 14a. Warna topografi, hillshade, dan warna garis (a59, a95)

- `ps-core/src/topowarna.rs`: lima skema elevasi, hillshade (azimut, tinggi matahari, kekuatan) dari normal titik tertimbang luas, sama
  dengan `tpcPaint` HTML (beda maksimum 1e-6 pada 5 gabungan × 15.555 titik, `tests/warna_paritas.rs`, kunci `data/warna/`). Segitiga
  topografi bertanda `TOPO`, jadi berlaku di semua tampilan: pit final, front galian, jadwal blok, jalur alat.
- `ps-app/src/warna_ui.rs`: Tampilan → Warna topografi / Warna garis…; kotak warna di Lapisan "String desain" dan legenda sayatan bisa
  diklik. Diingat di `PitStudio_warna.json` di samping .exe; warna garis ikut di `.pit.json` (`warna`, format HTML).
- Warna string pit di 3D kini sama dengan HTML (crest merah, toe biru, jalan jingga, lantai hijau); dulu native memakai warna sendiri.
- Tidak ditiru: skala tegak (native tidak memperbesar elevasi) dan transparansi garis kontur 55%.

### 14b. Layout peta (a7), Rainbow dan catchment di lembar, Rainbow PNG

- `ps-core/src/layout.rs` (`lyDraw`, `lyExt`, `lyFit`, `lyFrame`) dan `layout_lapis.rs` (legenda Rainbow, `ctPeta`, `ctLegPeta`, `cpPetaLab`,
  `rbPng`): menghasilkan daftar perintah gambar. `tests/layout_paritas.rs` membandingkannya **perintah demi perintah** dengan kanvas HTML
  (jalur, warna, tebal, teks, letak; toleransi 0,001 px) pada 9 lembar: tanpa pit, A4/A3 lanskap/potret, isian penuh, skala bebas,
  Rainbow interval / kelas sendiri (+ PNG-nya), catchment sel / poligon, staging. Kunci `data/layout/` (`ekspor_layout.js`).
- `ps-app/src/layout_ui.rs`: jendela (Project Tree → Keluaran → Layout peta, atau menu Alat), pratinjau langsung, gulir = zoom, seret = geser.
  `ps-app/src/cetak.rs`: PNG 300 dpi (HTML 150 dpi) dan **PDF vektor** (HTML: gambar JPEG di dalam PDF); huruf sebagai garis luar.
- Sengaja berbeda: isian catchment berpoligon digambar vektor (HTML raster 6×); garis satu titik (tidak terlihat) tidak dikeluarkan;
  subjudul mode Edit "Revisi pit yang sudah ada"; tombol Pas dan skala tetap satu sumber.
- Ortofoto di lembar: lihat 14c.
- Kait uji: `PITSTUDIO_LAYOUT=<folder>` (tulis `layout.png` / `layout.pdf`; dengan `PITSTUDIO_RAINBOW=1` juga `rainbow.png`), `PITSTUDIO_LAYOUT_KERTAS=0..3`.

### 14c. Ortofoto (a96)

- `ps-core/src/orto.rs`: `orWorld`, pengecilan ≤ 4096 px, georeferensi GeoTIFF (scale + tiepoint / transformation, EPSG), `orUV`, bayangan
  `orMesh`. `tests/orto_paritas.rs` (kunci `data/orto/`, `ekspor_orto.js`): uv + bayangan 4 × 421 titik demo K, banyaknya segitiga,
  affine gambar 5000 × 3000 yang dikecilkan.
- `ps-app/src/foto.rs`: JPG / PNG / WebP / GIF / BMP + world file, GeoTIFF RGB / abu-abu / palet / multiband per potongan (memori kecil,
  overview dipakai). `orto_ui.rs`: File → Ortofoto, panel Lapisan, latar Layout peta (PDF: JPEG), simpan / buka `orto` di project.
  Diuji bolak-balik: project native dibuka HTML 0.1.45 dan sebaliknya (gambar, letak, keburaman, bayangan sama).
- Sengaja berbeda: tepi foto dipotong per piksel (HTML membuang segitiga yang satu sudutnya di luar foto → tepi bergerigi); world file
  di folder yang sama ditemukan sendiri; foto yang tidak terbaca di project tidak dibuang saat disimpan ulang; keterangan
  "di luar topografi" tidak muncul bila topografi hanya disembunyikan. GeoTIFF dirata-ratakan (HTML: bilinear).
- Kait uji: `PITSTUDIO_ORTO=foto.jpg;foto.jgw`.

### 14d. Block model 3D di dalam desain (a60), kelas & filter per unsur (a84)

- `ps-core/src/bm3d.rs`: blok yang pusatnya di bawah / pada topografi dan di atas / pada desain (TIN presisi), filter RL, unsur (rentang /
  kelas), kelas otomatis P50 / P75 / P90, enam skema gradasi. `tests/bm3d_paritas.rs` (kunci `data/bm3d/`, `ekspor_bm3d.js`): 15 varian ×
  2 model (demo K, octree) — urutan blok, jumlah & ton per kelas, rentang, warna, kelas otomatis sama persis dengan HTML.
- `ps-app/src/bm3d_ui.rs`: Tampilan → Block model 3D di dalam desain (juga dari Project Tree bila .mdl dimuat), bagian legenda, isi blok di
  kursor, pengaturan di `PitStudio_bm3d.json` di samping .exe. Blok = kotak instansi GPU (`render3d.rs`), jadi jutaan blok tetap ringan;
  transparansi dan celah tidak menghitung ulang.
- Sengaja berbeda: kelas otomatis unsur mengikuti blok desain yang sedang tampil sampai pengguna mengubahnya (HTML membekukan hasil pertama).
- Belum: kelas / filter unsur untuk blok tambang (strip) dari a84 → tahap 13.
- Kait uji: `PITSTUDIO_BM3D=1` bersama `PITSTUDIO_IMPOR="bm:…"`.

### 14e. Lapisan jadwal (a78), legenda (a75), geoteknik per RL (a62 + a4)

- `ps-app/src/lapis_ui.rs`: label blok, Block model 3D, *Hanya permukaan* (panel Lapisan + bilah alat), keburaman blok 0–100 % (warna +
  kerangka). Legenda bisa diseret, diperkecil jadi strip; semuanya diingat di `PitStudio_lapis.json`.
- **Perbaikan bug native:** mematikan *Blok tambang · warna* dulu ikut menyembunyikan topografi, permukaan pit, dan permukaan jadwal; kini
  hanya blok. Blok tersembunyi juga tidak lagi bisa terpilih lewat klik.
- Geoteknik: tabel *Per rentang RL* (a4 `OVR` tanpa bench) dan lebar berm Standar / Catch sendiri. Lebar itu disimpan di project (kunci
  native `gbh`); di HTML tersimpan per komputer (`psGeoBench`), jadi project yang sama di HTML memakai lebar komputer itu.
  Uji: `geotek_paritas::lebar_standar_catch_sendiri`.
- Kait uji: `PITSTUDIO_SOLO=1`.

### 14f. Grade × tonnage jadwal jalur alat (a36, a38) dan *Turun per bench* (a39)

- `ps-core/src/gt_jalur.rs`: tiap blok (blok induk octree: tiap sub-blok) masuk ke periode saat kotak jadwal di atasnya digali melewati
  pusatnya, atau proporsional; ruang galian tanpa blok = waste. Dirinci per periode dan per fleet, CSV sama persis dengan HTML.
  Kunci `data/gt_jalur/` (perekam `ekspor_gt_jalur.js`, 5 skenario × 2 block model), uji `gt_jalur_paritas`.
- Jendela *Laporan block model → Per periode* kini juga untuk jadwal jalur: grafik ton per kelas + garis kadar, kolom kumulatif
  Σ ore / Σ g/t / Σ SR / selesai, rincian per fleet, mode ringkas, klik batang atau baris = pindah periode di 3D. Permukaan 3D bisa
  diwarnai menurut kelas material blok terakhir yang tergali.
- *↓ Turun per bench* (langkah 3): seluruh isi Batas fase digali lapis demi lapis sampai desain; bila ada jalur gali aktif, jalur itu yang
  diikuti dan hanya laporannya per bench.
- Mutasi `gt_jalur.rs`: 15 dari 16 tertangkap; yang lolos (`g.bx.min(g.by)` → `max`) hanya menggeser tepi jendela baca paling jauh satu kotak.
- Kait uji: `PITSTUDIO_BLOK="…;turun=x,y/x,y/…"` dan `gt=fleet,kelas,ringkas`, bersama `PITSTUDIO_IMPOR="bm:…"`.

### 14g. Aturan kadar: kelas & tujuan, kategori ore, unsur lain, preset GC-Ex (a36 `gtRules`, `gtCats`, `gtExList`, `gtPreset`)

- `cadangan::Rinci` (di `Aturan`) + `laporan_bm::{Ambil, Isi, tujuan, preset_gcex, csv_kolom}`; `ps-app/src/aturan_ui.rs` = *Properti block model →
  Aturan kadar*: kelas (nama, ≥ dari, < sampai) kini bisa diedit, ditambah, dan dihapus, dengan tujuan tiap kelas; kategori ore dari satu
  atribut (mis. Oxide / Sulfide); unsur lain; preset dari `gcex_project.json`. Dipakai laporan per bench, per periode jalur, dan CSV-nya.
- Aturan kadar kini juga bisa diatur pada project tanpa data hitung cadangan. Laporan per bench dihitung ulang bila aturan berubah.
- Kunci `data/gt_rinci/` (4 skenario × 2 block model + preset), uji `gt_rinci_paritas`; jadwal jalur berkategori di `gt_jalur_paritas`.
- Kategori dan unsur lain **tidak** ada di laporan per periode jadwal *Klik blok / Otomatis* (sama dengan HTML: cadangan per blok tambang hanya
  menyimpan ton per kelas).
- Atribut kategori tidak tersimpan di preset GC-Ex; bila preset menyalakan sulfida dan belum ada atribut terpilih, native memakai `sxs`.
- Kait uji: `PITSTUDIO_BLOK="…;rinci=sxs:1.28:sxs"`.

### 14h. Palet warna (a73), tab Data (a72), Rainbow datar (a93)

- **Palet** (`tema.rs` `PALET`): 11 palet HTML untuk tema terang, dihasilkan dari `a73_palet.js`; bawaan *Industri* seperti HTML. Tampilan → Palet
  warna; tersimpan di `PitStudio_tema.txt` (`terang malakit`; berkas lama satu kata tetap terbaca). Tema gelap tidak berpalet. Warna data tidak
  berubah. HTML memetakan warna CSS ke jangkar terdekat; native memakai warna perannya langsung. Uji `kontras_palet`.
- **Tab Data**: tabel Desain (Pit final / Staging: bench, volume, string); klik nama berkas = rincian di Properti (di HTML atributnya tersebar di
  tab Data); *Luas bentang* di Properti lapisan.
- **Rainbow**: *Tempel di permukaan* bisa dimatikan = peta datar di `zt + 1`. Bawaan native tetap menempel (HTML: datar). Beda: string pit tetap
  tergambar di atas peta. Kait `PITSTUDIO_RAINBOW=3` (hitung setelah pit dibuat), `PITSTUDIO_RB_DATAR=1`.
- Diperiksa, sudah ada: a92 garis tutup kontur (`desain/kt.rs`), a102 permukaan per periode (10l), a107 solid + animasi (10m).

### 15b. Poligon catchment di 3D: edit titik, label, warna mengikuti poligon (a98)

- `ps-app/src/ct_edit_ui.rs` + `catchment_poligon::{hapus_titik, sisip_titik, titik_batas, label_sel}`: *Jadikan poligon*, *Edit poligon* (seret titik kuning,
  klik dua kali pada garis = tambah, Shift+klik / Delete = hapus, Esc selesai), label nama & luas di 3D dan Layout peta (bisa dimatikan, ikut tersimpan
  di project). Luas, limpasan, dan warna sel di 3D mengikuti poligon.
- Kunci `data/catchment/ctedit_k.json.gz`, uji `ctedit_paritas`: 1.802 titik dihapus satu per satu + hapus beruntun; ruas, luas, dan titik label bit-sama.
- **Temuan HTML (tidak ditiru)**: (1) titik sambungan dua ruas (`cpDel`) baru hilang pada Delete kedua; (2) titik hasil klik dua kali (`cpIns`) memakai
  perbandingan jarak di layar sebagai posisi di dunia, sehingga karena perspektif titiknya bisa meleset belasan piksel dari kursor.
- Beda tampilan: label yang bertumpuk dilewati (HTML menggambarnya bertumpuk).
- Diuji dengan tetikus sungguhan (xdotool): seret, sisip, Shift+klik, Delete, Esc. Kait `PITSTUDIO_CATCHMENT=3` (hitung + poligon + mode edit).

### 13e. Pit shell: poligon area, sudut per RL, kaji ulang pit final, simpan di project (a99c, a100)

- Mesin `ps-core/src/shell_desain.rs` (`sudut_geo`, `wilayah_tambah`, `kolom_final`, `dalam_final`, `banding`, `sebab_kosong`), tampilan
  `ps-app/src/shell_lanjut.rs`. Kunci `data/pitshell/kaji_ulang_k.json.gz`, uji `kaji_ulang_paritas`: sudut per RL (2 set aturan), gabungan
  4 poligon, perbandingan pit final vs shell untuk semua kandidat, sebab + saran bit-sama.
- **Poligon area** digambar di 3D (digabung, ungu); tanpa poligon = tapak pit. **Sudut dari geoteknik** kini per RL (sebelumnya satu sudut).
- **Kaji ulang**: tabel sisa final / shell / dipangkas / ditambah + garis merah bagian yang dipangkas. **Jadikan desain** menampilkan nilai desain baru,
  pit sebelumnya, dan shell. Tombol *Batal*, isian *RL acuan biaya*. Isian bawaan kini = formulir HTML.
- **Simpan / buka** `pshell` format HTML dua arah: project native dibuka di HTML 0.1.45 (poligon, isian, kisi, sel sama) dan simpan → buka → simpan
  identik. Seperti HTML, hanya sel shell terpilih yang tersimpan; *Hitung shell* lagi untuk memilih kandidat lain. Native menambah nilai as-built
  per kandidat (`A`), dilewati HTML.
- Cara Push Back / Perdalam juga menampilkan nilai desain, dengan peringatan bila > 1,02× atau < 0,7× nilai shell.
- Kait: `PITSTUDIO_SHELL_ISI="ulang;geo;b=10;d=20;harga=3000;wil=e,n/e,n/…"` (bersama `PITSTUDIO_SHELL`; `PITSTUDIO_SIMPAN` menunggu hasilnya).

### 10o + 16b. Warna & filter unsur blok tambang, saran, isian parameter, Urungkan catchment (a84, a14, a80, a106, a111, a30)

- **Warna blok tambang menurut unsur** (`ps-app/src/unsur_ui.rs`): per kelas, gradasi, SR, ton ore, kelas dominan; filter unsur (rentang / kelas) dan
  legenda. Kelas unsur sama dengan jendela *Block model 3D*. Menjalankan jadwal mengembalikan warna periode. Kait `PITSTUDIO_UNSUR="gradasi;au;0.8"`.
- **Saran jalan di udara** (`airAdvice`): `Hasil::saran_udara`, kunci `data/udara/udara.json.gz` (9 skenario), uji `udara_paritas`.
- **▶ Jalankan rekomendasi otomatis** (`raRun`): cari pengaturan → pakai yang terbaik → terapkan saran dari peringatan (`rapi::perbaikan`), bisa
  dikembalikan. Peringatan kembar hanya tampil sekali. Kait `PITSTUDIO_RAPI=3`.
- **Isian parameter** (perbaikan native): label `pF` / `pN` di Properti salah ("Lebar berm lebar" / "Berm lebar tiap N bench"), seharusnya
  *Lebar lantai min.* / *Berm setiap*. Isian yang belum ada kini ada: RL atas / bawah galian (`pZmax` / `pZmin`), RL bawah per area (`zBot`), luas lantai
  min., jarak tangkap topografi, landing awal, radius putar, celah gabung urat. `vgap` ikut disimpan di `prm` (HTML tidak menyimpannya).
- **Isian adaptif** (a80): RL atas hanya untuk *Dasar pit*, RL bawah untuk *Puncak pit* / *Batas topo*, isian jalan hanya bila jalan dibuat; isian yang
  sudah berisi nilai tetap tampil.
- **Jadwal** (a106): petunjuk aturan (lereng kerja, akses) dan pesan jadwal dihentikan yang lengkap: SR sisa, SR seluruh area, saran menurut
  penyebabnya; kuncian kadar / sulfida disebut dengan benar (sebelumnya selalu tertulis "SR maks").
- **Urungkan catchment** (a111): 30 langkah, tombol + Ctrl+Z; seret titik = satu langkah.
- **Penampang** (a30): gulir = zoom di kursor, seret = geser, klik ganda / *Paskan* = pas.
- **Kamus**: jendela lantai bertingkat dan trim belum diterjemahkan sejak 8f; kini lengkap. Uji `semua_teks_ada_di_kamus` menolak teks baru tanpa
  terjemahan.
- Diperiksa, sudah ada: a34 (Lapisan jadwal & sayatan), a26 label *Simpang jalan* dan pengecualian cek jalan, a94 (jendela egui selalu di dalam layar).

## 17. Demo terpandu A–W
- **Menu Bantuan → Demo terpandu**: 23 bab sama dengan HTML. Tiap langkah menjalankan perintah aplikasi yang sebenarnya (Buat pit, staging, hauling,
  jadwal, catchment, pit shell, …) pada data latihan tertanam (`k.pit.json.gz`, `demo_k.mdl.gz`), bukan rekaman; jam langkah menunggu hitungan selesai.
- **Project pengguna aman**: project dan tampilan disimpan di memori saat demo mulai dan dikembalikan saat ditutup / selesai. Membuka atau
  membuat project di tengah demo menutup demo lebih dulu.
- Tombol: mundur (mengulang dari awal bab supaya keadaan project cocok), jeda, maju, tutup.
- Kait uji: `PITSTUDIO_DEMO=X[:n]` (bab X, lompat ke langkah n lalu jeda), `PITSTUDIO_DEMO_LOG=1` (hasil / galat tiap langkah). Uji
  `langkah_lengkap_dwibahasa` menuntut urutan A–W, ≥ 3 langkah, dan teks dua bahasa.
- Beda dengan HTML: bab W memakai blok hitung 10 m dan kedalaman tambahan 30 m supaya selesai dalam hitungan detik.
- **Cacat aplikasi yang ditemukan lewat demo, sudah diperbaiki**:
  - Lapisan Topografi dimatikan, tetapi permukaannya tetap tampil (`impor::buang_topo`).
  - Kontur topografi melayang di atas galian (`pit_tergali`).
  - String pit di atas topografi ikut tergambar; kini dipotong seperti `drawStrings` HTML (`PitFinal::potongan_tampil`). Label RL pindah ke bagian tergali.
  - Buat pit dengan lapisan Topografi mati menghasilkan galian 0 m³ tanpa keterangan (HTML juga); native kini memberi peringatan.
  - Kotak ringkasan grade × tonnage menimpa panel Pit Schedule; kini mengikuti lebar area 3D.

## 16. Antarmuka: sisa a10 / a41 / a44 / a58 / a61 / a64 / a76 / a91 / a99e / a99f (diperiksa 24 Des 2026)
Yang belum ada di native, kini ditambahkan:
- **Zona geoteknik (poligon)** (a9 `SECT`, `zona_ui.rs`): gambar di 3D atau impor .str / .dxf, sudut / berm / tiap N bench / rentang RL per zona,
  label di 3D, lapisan *Zona geoteknik*. Sebelumnya mesin memakai zona dari project, tetapi tidak ada alat untuk membuatnya.
- **Profil geoteknik** (a10 `gp*`): parameter lereng + aturan RL + zona disimpan dengan nama di `PitStudio_geotek.json` di samping .exe.
- **Ubah bentuk area** (a64 `BED`, `bentuk_area_ui.rs`): tombol ✎ per area; seret, sisip, hapus titik.
- **Penurunan terkendali** (a58 `kdlClash`, `ps_core::kendali`): jalur gali yang menimpa jalur yang belum dijalankan ditolak; paritas
  `kendali_paritas` (400 kasus acak, 78 bentrok, perekam `data/kendali/ekspor_kendali.js`).
- **Sorot kontur RL** (a3 `topoHL`), **Ukuran tulisan** 90–150 % (a76) dan **Kurangi gerakan** (a99f), diingat per komputer.

Padanan yang sudah ada: alur 4 langkah Pit Schedule (a41), menu dan label adaptif (a61), daftar pintasan F1 (a91), tema industri (a99e), panel yang
bisa digeser / dilipat (jendela egui). Tidak diport: tempel panel ke tepi layar (a44) karena panel native sudah menempel tetap di kiri dan kanan.

## Audit akhir terhadap HTML 0.1.45 (24 Des 2026)
- Uji penuh: 70 biner, semua lulus. Kompilasi untuk Windows (`cargo check --target x86_64-pc-windows-gnu`) tanpa galat;
  jendela dijalankan di Windows sejak 0.9.6 (lihat `VALIDASI.md`).
- Uji mutasi 19 perubahan pada modul yang belum pernah dimutasi: 12 tertangkap, 7 lolos. Dari yang lolos, satu kini diuji
  (`nb` pecahan, `tests/batas_mutasi.rs`), satu setara (`null` jatuh ke cabang NaN lain), lima tidak tersentuh data kunci dan
  dicocokkan langsung dengan sumber HTML: strip bawaan 20 m (a40), jarak angka legenda `sp*0.6` (a93), opasitas catchment
  ≤ 0,6 (a97), bantalan blok akar `/2 ≤ 64 m` dan sisa volume > 0,5 (a36).
- Mutasi tahap sebelumnya yang lolos (front, ib, rancang, rapi, hauling) belum punya kasus uji sendiri: ambang yang tidak
  tersentuh data latihan. Nilainya disalin dari HTML.

### 0.9.1 (25 Des 2026)

- **Bibir pit rapat di 3D** (`PitFinal::mesh_tampil`): segitiga di garis potong pit × topografi dibelah sampai ≤ 1,5 m sebelum dipotong, jadi
  tidak ada celah hitam lagi (demo K: 1.015 → 58 m² denah). Hanya mesh tampilan; ekspor `.dxf` permukaan tetap sama dengan HTML.
- **Galian bertahap** (`PitUi::sampai`, `PitFinal::galian_sampai`): pit final ditampilkan tergali sampai RL tertentu; dipakai perekam video.
- **Video pembentukan pit** `PITSTUDIO_NASKAH=pit` (`naskah_pit.rs`) dengan `PITSTUDIO_PIT` = isi `data/proyek/switchback.pit.json.gz`:
  satu pit dalam, 70 bench, jalan switchback 6 titik balik. Waktu menunggu hitungan mesin tidak ikut direkam.
- Kartu Demo terpandu dibuat tembus pandang dan lebih tipis.
- **HTML 0.1.46 diperiksa (25 Des 2026):** `app-ps/index.html` hanya berubah cap versinya, jadi tidak ada logika yang perlu diport. Persetujuan
  ulang syarat penggunaan ada di `electron/` (`syarat.js`); aplikasi native belum punya gerbang syarat / lisensi (padanannya:
  `pso-rs/pso-core/src/lisensi.rs` + `pso-rs/pso-app/src/gerbang.rs`). Wajib dibuat sebelum native menggantikan installer.
- **HTML 0.1.47 diperiksa (27 Des 2026):** `app-ps/index.html` hanya berubah cap versinya; isinya token backend Python di `electron/`.
  Aplikasi native tidak memakai backend itu, jadi tidak ada yang perlu diport.

### 0.9.11 (31 Des 2026) — aturan proporsional untuk blok gabungan
- **Penyebab**: cabang sub-blok (`each_kol`) hanya dipakai aturan pusat; aturan proporsional memakai `px_frac` 4 × 4 kolom untuk seluruh blok, poligon dan bench dari pusatnya.
- **Perbaikan**: semua mesin (`laporan_desain`, `laporan_topo`, `cadangan::hitung`, `gt_jalur::hitung`) memecah blok gabungan pada kedua aturan. `Kolom::sinar` (= `gtKolSinar`): 4 × 4 sinar per
  kolom sub-blok bila TIN presisi; `Kolom::bagi` (= `gtKolBagi`): irisan antara dua RL per bench menurut pusat sub-blok; `Kolom::irisan` untuk jadwal jalur alat.
- Uji: `proporsional_gabungan` dan `gt_jalur_paritas` (blok gabungan = model terpecah, `umum::pecah`), GAGAL di 0.9.10; regresi HTML 48, GAGAL di 0.1.55.
- Kunci oktree yang memakai aturan proporsional direkam ulang dari HTML asal kunci lama yang modul block modelnya ditambal perubahan 0.1.56; hanya varian proporsional yang berubah.

### 0.9.10 (30 Des 2026) — blok gabungan besar di laporan block model
- **Penyebab** (diaudit dengan model octree nyata, tidak disertakan di repo): (1) `jendela` / `gtEnsure` menyaring blok menurut pusatnya dengan kelonggaran paling banyak 64 m;
  (2) `sub_min` memakai blok terkecil yang termuat; (3) `sub_n` membatasi 65.536 bagian per blok; (4) `Cakupan.mz` = tinggi blok terbesar, sehingga celah di bawah topografi tersembunyi.
- **Perbaikan**: `jendela` menguji tapak blok terhadap kotak dan raster topografi (`Raster::di_atas` = `SA.adaTopo`); `KepalaMdl::level_sub` dari kepala .mdl (tiga bilangan bulat
  sesudah nama model: 1, level blok pengguna, level minimum) atau level terdalam seluruh berkas; `each_kol` + `Kolom` menghitung sub-blok per kolom dengan rumus; `mz` = tinggi sub-blok minimum.
- Di HTML, pembaca .mdl disalin dari GC-Ex; dua penyesuaian Pit Studio dipasang oleh `bangun_ps.py` `mdl()`. **GC-Ex sendiri tidak diubah.**
- Kunci `cadangan`, `laporan_bm`, `gt_rinci`, `gt_jalur`, `gt_desain`, `bm3d` direkam ulang dari HTML 0.1.47 (pit masukan sama dengan kunci lama) yang modul block modelnya diganti versi 0.1.54.
- Uji: `blok_gabungan` (GAGAL di 0.9.9), regresi HTML 45 (GAGAL di 0.1.53).
- **Optimasi pit shell**: `pitshell::agg` (= `PSCF.isi` + `tutup`) membagi volume blok ke voxel menurut irisannya dan memotongnya di topografi kolom (`BlokIn.uk`; `None` = titik pusat,
  aturan lama). Ruang kosong voxel puncak kini hanya bagian di bawah topografi. Di HTML desktop, `/pitshell/run` tidak dipakai lagi: blok diambil lewat `/mdl/subset` per lapisan RL, mesin = JS.
  `backend/gcex_backend/pitshell.py` tidak diubah (masih menurut pusat). Kunci baru `pitshell/pitshell_campur.json.gz` (perekam `ekspor_pitshell.js … campur`), regresi HTML 46.
- **Permukaan string** (audit as-built nyata, tidak disertakan di repo): `tin::dari_string` (= `pxOfStrings`) membuang segitiga > 8 × median yang tersambung ke tepi; pada kontur bertitik
  sangat rapat batas itu hanya ± 1 m dan pembuangan merambat ke seluruh permukaan. Kini batasnya paling sedikit 30 m (`lantai`). Raster desain impor (`tin_html` dengan `max_e`,
  `tin_pit::tin_desain_impor` = `finFromL`) merapatkan string 10 m (`str_rapat`) dan hanya membuang segitiga > 30 m yang tersambung ke tepi (`tepi_panjang` = `tinTepi`); dulu semua dibuang.
  Di HTML opsi `lantai` dipasang ke salinan `tinz.js` oleh `bangun_ps.py`; **GC-Ex tidak diubah** dan memakai resep lama. Regresi HTML 47, native `permukaan_rapat`.
  Pada `stg.pit.json`, raster pit final yang lama kosong di 39 % luasnya, jadi hasil staging ikut berubah. Kunci yang memakainya direkam ulang dari HTML versi asal tiap kunci yang hanya
  `tinFrom` / `finFromL`-nya diganti versi 0.1.54; versi asal tanpa tambalan menghasilkan kunci lama (kecuali tanggal cetak).
- **Tapak impor rapat** (`tapakRapat` / `tapak_rapat`): di atas 50.000 titik, string untuk `footOf` ditipiskan 1 m dan yang seluruhnya di dalam cincin lain dilewati.
- **Belum**: tampilan 3D memilih blok menurut pusatnya. (Aturan proporsional: selesai di 0.9.11.)

### 0.9.9 (30 Des 2026) — lereng menurut azimut + transisi antarzona
- **Mesin** (`desain/azimut.rs` = a115, HTML 0.1.53): kunci project `saz` (`nm, az0, az1, A, B, z0, z1`) dan `sazl` (transisi, m). `off_s` memanggil `off_var` hanya bila
  `az_aktif()`; tanpa sektor dan tanpa transisi, jalur lama dipakai dan hasilnya identik.
- **Arah dinding** diukur terhadap acuan tetap (`az_acu`: bentuk awal; Edit pit: `az_pasang` string / lantai yang dibentuk ulang), bukan bench sebelumnya.
- **Transisi** (`haluskan`): maksimum dalam ± L/2 lalu rata-rata dalam ± L/2 sepanjang cincin, sehingga seluruhnya di sisi yang lebih curam.
- **Pemakai lain**: `down_ramp` (jarak muka di titik jalan), `free_road` (dinding kiri dan kanan koridor), `make_proj` Batas topo (`az_batas`, `off_batu`), lebar lantai Perdalam (`az_maks`).
- **Tabel** `azimut::tabel` / `teks_csv` = `azTabel` / `azCSV`; titik ukur dari `PitFinal::lereng_titik` (`slopePts` a5).
- Uji: `azimut` (sudut muka dan berm tiap arah di 3 bentuk awal, dengan / tanpa jalan dan transisi, Perdalam; 7 skenario paritas `data/azimut/azimut_k.json.gz`, perekam
  `ekspor_azimut.js`) dan `perdalam_paritas` (`edit/perdalam_azimut.json.gz`). Regresi HTML kasus 43.
- **Belum**: sudut optimasi pit shell dan front bulanan (`kotak`) tidak memakai sektor azimut.

### 0.9.8 (29 Des 2026) — jalan menyambung saat Perdalam
- **Penyebab**: `run_deepen` membuat jalan atas (di luar garis lantai) dan jalan bawah (di dalam garis itu) terpisah; ujungnya bergeser satu lebar jalan, ditambah berm bila
  lantai lama tepat di RL berm.
- **Perbaikan** (`desain/edit.rs` `sambung_jalan` = a6 `sambungJalan`, HTML 0.1.52): jalan bawah mulai dari tepi luar ujung jalan atas; garis lantai / dinding di depannya
  digeser ke sana lalu kembali halus (kosinus). Kedua ujung tepi diberikan ke generator lewat `pt` / `pt2`. Dinding tetap: titik ujung jalan lama yang asli dipakai.
- Uji: `perdalam_sambung` (celah < 1 m di 10 kasus), `perdalam_paritas` + kunci baru `edit/perdalam_sambung.json.gz`; `perdalam_k` dan `perdalam_h2` direkam ulang dari 0.1.52.
  Regresi HTML kasus 42.
- **Batas yang diketahui**: lantai lama yang meruncing buntu di depan ujung jalan (demo K, lebar 60 m) membuat jalan berhenti setelah 16 m, dengan peringatan.

### 0.9.7 (29 Des 2026) — Batas topo mengikuti RL

- **Proyeksi dinding Batas topo** (`desain/topo.rs`: `batuan`, `pita`, `lebar_berm` = a9 `makeProj`, HTML 0.1.51): offset berulang per bench dari
  bibir pit, bukan lagi jarak × kedalaman setempat. RL acuan diberi berm (`is_berm` = a4). `topo_fit` tidak dipakai di mode ini. Sudut luar dibulatkan
  selama `benchStep` (pembungkus terluar a19); cache `topoAbove` tetap memakai sudut desain (`sudut_cache` = a9 `SUDUT_LUAR`).
- **Panjang jalan** mode ini dihitung dari garis tengah bersih; pemeriksaan tikungan sempit hanya bila lipatan tidak diterima.
- Kunci direkam ulang dari HTML 0.1.51: `topo`, `stg_topo`, `teras`, `multi_*`, `simpang`, `ramp_luar`, `ib`, `rancang`, `rapi`, `udara`, `muka_k`, `front`; uji-ujinya memanggil
  `umum::kunci_baru()`. Kunci `topo` ditambah dinding runcing (`topo_*kotak*`). `.str` front bulanan native memuat garis potong topografi yang tidak ditulis
  HTML; dulu tersamarkan rekaman lama, sekarang dikecualikan di `front_paritas`. Perekam `ekspor_topo.js` / `ekspor_stg_topo.js` menerima `BAGIAN=i/n` untuk dibagi ke beberapa proses.
- `validasi.rs`: empat bentuk Batas topo baru (8b–8e); argumen kedua = awalan nama kasus.

### 0.9.6 (29 Des 2026) — validasi rekayasa

- **Berm pit impor** (`Mesin::berm0` = a4 `BERM0`, `run_deepen`, HTML 0.1.50): RL acuan Edit pit adalah berm terbawah pit lama, sedangkan `isBerm`
  mengecualikan RL acuan; lantai lama di RL berm juga tersambung langsung ke dinding baru. Rincian dan temuan lain: `VALIDASI.md`.
- Kunci `perdalam`, `resize`, `runedit`, `sump`, `kuas` direkam ulang dari HTML 0.1.50; uji-uji itu memanggil `umum::kunci_baru()`, jadi tidak lagi
  memakai `CINCIN_RUNTUH_SEPERTI_HTML`.
- **Jendela diuji di Windows**: `.github/workflows/uji-ps-windows.yml` (jalan di cabang kerja saat versi `ps-app` naik; tidak menerbitkan apa pun).
- **Layar penuh**: Tampilan → Layar penuh, atau F11. Exe dan jendela kini memakai ikon Pit Studio (`ps-app/build.rs`).
- **Pembuka video di desktop Windows**: `alat/rekam_desktop.ps1` + `.github/workflows/rekam-desktop-ps.yml`, disambung `alat/gabung_pembuka.py`.

### 0.9.5 (29 Des 2026) — celah terhadap HTML ditutup

- **Push Back / Shrinkage pit terbuka** (`edit_resize.rs`, `penampang` = `tinSec`): pit yang string lantainya tidak tertutup. HTML sendiri memberi
  volume 0 untuk kasus ini, jadi diperbaiki dulu di 0.1.49 (tapak dari semua string), lalu dikunci: `resize_paritas`, kunci `data/edit/resize_buka.json.gz`.
- **Jalan ke-2 dan ke-3 per area** (`jalan_area_ui.rs`, padanan a9 *Tarik arah jalan* dan a85 *Jalan berikutnya*): tarik arah, balik, hapus, panah di 3D.
- **Overall slope aktual** (`PitFinal::lereng_total` = a5 `slopeStat`) di panel hasil, merah bila melewati batas `pO`. Paritas: `lereng_paritas`.
- **Bangun ulang bench dari titik yang diseret** (Edit titik → *Bangun ulang bench*): `pit_final::bentuk_ulang_titik` + `edtitik_ui::satu_bench_berubah`.
- **Jalan berbentuk pita tertutup di pit impor** (`belah_pita` / a6 `belahPita`, HTML 0.1.49): ekspor bawaan "Tutup string" menyimpan jalan sebagai
  pita; dulu tidak terbaca sebagai jalan lama, jadi Perdalam membuat bench tanpa jalan. Uji: `pita_jalan.rs`, regresi HTML 36.
- **Edit pit impor tanpa bentuk awal**: panel hasil dan bagian Edit pit dulu tidak muncul bila project belum punya bentuk awal, jadi pit .str yang baru
  diimpor tidak bisa diedit. Dijaga oleh naskah `pamer4` (mulai dari project tanpa bentuk awal).
- **Nama Kuas Dinding** (EN *Wall Brush*) menggantikan nama lama yang memakai merek dagang mainan.
- **Uji klik** fitur di atas di jendela sungguhan: `PITSTUDIO_NASKAH=uji_celah` (harus "0 gagal").
- **Demo langsung ke-4 / video 4** (`pamer4`): pit lama dari string saja → perdalam, push back, sump; garis urat → pit; ramp di dalam vs di luar batas.
- **Ramp luar buntu** (`Sisi::buntu` = a18 `roBuntu`): saran "ramp di luar" dulu hanya memeriksa bibir pit, jadi desain yang jalannya berhenti di RL 315
  dengan lantai RL 270 tetap disarankan. Kini akses sampai lantai ikut menentukan cara A / B, saran, dan tabel. Uji: `ramp_luar_buntu_tidak_disarankan`,
  regresi HTML 38. Kunci `ramp_luar.json.gz` direkam ulang dari HTML 0.1.49 (volume ikut perbaikan bench melingkar 0.1.48).
- HTML 0.1.49 lainnya (native sudah benar): RL jalan penghubung dua lantai dari area terdekat (`lnkSet`, regresi 35).

### 0.9.4 (28 Des 2026) — block model besar

- **Impor per jendela**: .mdl yang perkiraan memorinya > 1 GB menampilkan jendela "Muat block model besar" (`ps-app/src/bm_muat.rs`): perkiraan blok &
  GB, memori bebas komputer, batas XY dan rentang RL, tombol "Pakai batas desain / topografi". Model yang dimuat sebagian ditandai di Properti dan
  bilah status (laporan hanya menghitung blok di dalam jendela). Perkiraan jendela = terhadap ruang model di header, blok dianggap merata (bisa terlalu rendah).
- **Memori** (`ps-core/src/mdl.rs`): larik dipesan sekali di awal (`perkiraan`), atribut kalkulasi tidak lagi lewat larik `Nilai` antara, dan gagal alokasi saat
  membaca menjadi pesan galat (bukan aplikasi tertutup). Uji: `ps-core/tests/mdl_memori.rs`. Ambang uji: `PITSTUDIO_BM_AMBANG_MB`, `PITSTUDIO_BM_JENDELA`.

### 0.9.3 (28 Des 2026)

- Demo langsung / video 1 (`pamer1`): hillshade TIN topografi ditonjolkan (kekuatan 100 %, matahari 40°), kontur 5 m tipis. Tidak ada perubahan mesin.

### 0.9.2 (28 Des 2026)

- **Tiga naskah pamer** `naskah_pamer.rs` (`PITSTUDIO_NASKAH=pamer1|2|3`, rekam: `alat/rekam_pamer.sh`) dan **Bantuan → Demo langsung** memakai
  naskah yang sama (`App::mulai_pamer`, kait uji `PITSTUDIO_PAMER`). Pakem: `PAKEM_VIDEO_DEMO.md`. Hanya native; tidak ada di HTML.
- Naskah `pamer2` memeriksa batas SR benar-benar berlaku dan putaran tampil sebagai permukaan.
- Mesin naskah: tangkapan layar berantai, kartu di atas LAPISAN, tombol panel kanan di luar layar digulir otomatis, teks dua bahasa.
- **Bug: garis pratinjau digitasi melebar** (`Shape::closed_line` pada belokan tajam / titik kembar, vertex NaN) → digambar per ruas
  (`digit_ui::ruas_garis`, uji `garis_digitasi_tidak_melebar`).
- **Bug: Edit titik, seretan cepat tidak menggerakkan titik**: jarak ke titik diukur sesudah kursor bergerak → memakai letak saat ditekan
  (`press_origin`). Uji: naskah `pamer1` 10 fps, langkah "titik benar-benar pindah" (GAGAL sebelum, LULUS sesudah).
- **Bug: roda tetikus tidak menggulir lini waktu** (hanya bisa lewat bilah gulir) → diperbaiki. Uji: naskah `pamer2`, langkah "minggu 2 terpilih" (GAGAL sebelum).
- Block model 3D bisa tampil sebelum ada desain; empat catatan mesin dan label periode mingguan diterjemahkan (`i18n::catatan`, `label_periode`).
- **Daftar pekerjaan tersisa** (urut prioritas, 26 Des 2026): `SERAH_TERIMA_NATIVE.md`, bagian "Pekerjaan berikutnya".
