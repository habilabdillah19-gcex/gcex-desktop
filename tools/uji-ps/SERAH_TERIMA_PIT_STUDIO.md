# Serah terima Pit Studio — 4 Des 2026

> **16 Des 2026 — migrasi ke aplikasi native portabel (Rust):** lihat `pitstudio-rs/SERAH_TERIMA_NATIVE.md`
> (sudah di `main` sejak 24 Des 2026; native 0.9.1 terbit di Release). Daftar pekerjaan tersisa, termasuk dua bug HTML yang belum
> diperbaiki, ada di bagian "Pekerjaan berikutnya" berkas itu.

Pemilik pindah ke akun Claude lain (bukan migrasi akun). **Project claude.ai "GC-EX" (catatan `claude/*.md`) dan memori Claude
TIDAK ikut**; yang tersisa untuk sesi baru hanya repo ini. Baca `CLAUDE.md` (aturan rilis & push) lalu catatan ini.

## Keadaan terakhir
- Pit Studio **0.1.22** (`builder-ps.json`), commit `6d1923b`, installer di Release tag `v0.46.11` (CI sukses 3 Des 2026).
- Sumber `web-src-ps/*.js` + `body.html` → `app-ps/index.html` lewat `python web-src-ps/bangun_ps.py` (daftar & urutan berkas ada di sana;
  CI menolak bila sumber dan hasil selisih: `--cek`). Bangun + cek sintaks: `bash tools/uji-ps/rb.sh`.
- Semua variabel aplikasi ada di dalam closure; uji otomatis memakai kait `window.__PS3.*`
  (`demo`, `rb`, `warna`, `orto`, `fit`, `ct`, `ap`, `say`, …) dan `__PS3_curR()`.
- Bahasa antarmuka: pemilik geolog (bukan programmer), balasan dalam Bahasa Indonesia, singkat; kirim HTML hasil setiap perubahan.

## Fitur yang ditambahkan 30 Nov – 3 Des 2026
| Modul | Isi |
|---|---|
| `a93_rainbow.js` | Desain → Rainbow Contour: selisih dua permukaan, kelas interval / kustom (diskret), drape, PNG/PDF, lapisan, Layout. Desain hanya dipakai di bawah topografi tertinggi (+0,05 m). Demo bab Q. |
| `a94_winfit.js` | Jendela mengambang selalu dijepit di dalam kanvas 3D (tidak terpotong panel kanan). Audit: `fit.py` (33 jendela). |
| `a95_warna.js` | Warna garis per lapisan (klik kotak warna di panel Lapisan / legenda sayatan), simpan di localStorage `psWarna` + project `pj.warna`. Demo bab R. |
| `a96_orto.js` | File → Ortofoto (GeoTIFF/JPG/PNG + world file; pembaca dari Ore Works), di atas topo dengan hillshade, kontur tetap tampil, ikut Layout & project (`pj.orto`). Demo bab S. |
| `a7_out.js` | Layout peta gaya peta tambang (grid, title block, Diperiksa/Disetujui/Perusahaan/No. gambar), legenda Rainbow/Ortofoto/Catchment. |
| `a97_catchment.js` | Desain → Catchment area: D8 di topo atau topo + desain (min), priority-flood, cekungan dangkal (≤ "isi cekungan s/d") terisi, alur air (ambang sel), catchment per muara/cekungan/titik keluaran pilihan (klik 3D), luas & limpasan (hujan mm × koef.). Demo bab T. |
| `a98_ctpoly.js` | Catchment → poligon dengan BATAS BERSAMA (arc + L/R), Douglas-Peucker; edit titik (seret, klik-dua-kali tambah, Shift+klik / Delete hapus; simpul 3 arc tidak bisa dihapus); label nama (ganti di tabel) + luas dengan anti-tumpang-tindih `LBLS`; DXF (polyline 3D per layer `CATCH_…`, `ALUR_AIR`, `TITIK_KELUARAN`) & STR; simpan di project `pj.catch` (poligon, bukan raster). Luas = luas proyeksi mendatar. |
| `a68_autosched.js` | Jadwal otomatis: **Kuncian** pilih satu `tg.lock` = `sr` / `grade` (kadar min–maks) / `oks` (porsi ore sulfida = sasaran ± toleransi; sulfida bila rata-rata kolom sulfur blok tambang ≥ batas, kolom otomatis S/SXS/SCIS/STOT atau dipilih). Periode saat jenis yang dibutuhkan belum terbuka = "dimaklumi". **Pola loading dari arah** `sq.dir` (azimut, 8 arah). Model demo: kolom `sxs` rekaan (oksida di atas RL ±285). |

## Demo
Bab A–T (indeks 0–19). Semua demo fitur memakai SATU pit final dari bab B (`dmPitFinal()` / `dmPfOk()` di `a32_demo3.js`);
bab E dan I hanya contoh desain. Lihat `BACA_SAYA.md` untuk regresi (`demo_diag.py`), gambar tutorial (`demo_run3.py` → `mk_tut3.py`)
dan video (`rec2.py`, `runrec30.sh`).

## 0.1.23 (6 Des 2026): log galat, cadangan otomatis, berkas rusak
- `a0_galat.js` (modul PERTAMA): tangkap error / unhandledrejection / console.error → localStorage `psGalat` + console.error berawalan
  `[Pit Studio galat]` (Electron menulisnya ke berkas log). Nomor baris dipetakan lewat `window.PS_SRCMAP` yang ditulis `bangun_ps.py`
  di akhir HTML. Jendela: `a99_galat.js` (Bantuan → Log galat). Kait: `__PS3.galat`.
- `a99_cadangan.js`: IndexedDB `pitstudio_cadangan` (BUKAN `pitstudio` milik riwayat edit a14), 3 versi; isi diambil dengan menjalankan
  tombol Simpan sambil membelokkan `dl()` (pembungkus jadwal a31 ikut). `pjParse`/`pjCek` dipanggil a7 SEBELUM `pjReset`;
  handler buka mengembalikan `false` bila ditolak dan a31 lalu tidak menyentuh jadwal. Kait: `__PS3.bk`.
- `ptWajar()` (a1_core) dipakai `readFileL` dan impor blok tambang a40.

## 0.1.25 (8 Des 2026): video demo per fitur
- `a47b_dmvideo.js`: `dmIsi` (isian riil: ketik per huruf, daftar pilihan tiruan, centang), `dmMenuAtas`, `dmOrbit`/`dmSorot`,
  caption ringkas (`__PS3.demo.ringkas(true)`), tabel `DMORB` = langkah hasil yang diikuti kamera mengitari (mode video saja),
  `dmPerkenalan` (awal bab A, mode video saja). Bab baru U (`a99a_demo_jadwal.js`, SENGAJA modul sesudah a97 supaya indeks bab lama
  tetap: O = 14 dipakai uji kasus 7) dan V (akhir `a99_cadangan.js`, basis data cadangan `pitstudio_cadangan_demo`).
- Perekam: `tools/uji-ps/rec_fitur.py` (FROM = indeks bab, NAMA, PISAH="A · Perkenalan" untuk memisahkan video perkenalan).
  Indeks: A0 B1 C2 D3 E4 F5 G6 H7 I8 J9 K10 L11 M12 N13 O14 P15 Q16 R17 S18 T19 U20 V21.
- Mine plan di demo jadwal: jalur bebas (Tarik jalur alat) menggali flitch RELATIF terhadap muka tiap sel → lantai ikut topografi;
  `rlmin`/`fm` berlaku per fleet. Karena itu J memakai Klik blok (`mbSchedAdd`, `mbz` = lantai bench → rata per bench).
  `dmAkses()` (a47b) = blok terdekat `HXD(600800,9200885)` (ujung jalan angkut), arah strip menjauhi akses, strip sebelah;
  dipakai L dan M (drop cut 1/2/3 bench + pelebaran bench atas). O dan U memilih arah loading 45° (Timur laut).
- `#dmoList` dibangun ulang oleh `dmListe()` lewat `setTimeout(…,0)` sesudah semua modul (dulu hanya A–N); tombol Menu =
  `dmoPerkenalan()` (entri DMCH sementara). Uji kasus 14.

## 0.1.44 (22 Des 2026): demo berbahasa Inggris
- `a114_demo_en.js` (sesudah semua i18n): kamus `DEN` judul Indonesia → [judul, teks] Inggris (teks bisa fungsi untuk angka), `DSEC`
  untuk label bagian. Membungkus `dmoPlay`: bila LANG = en, 400 ms sesudah mulai → kotak keterangan `data-noi18n` + MutationObserver
  mengganti teks; bila semua bab yang diputar ada di `DOK` (9,10,11,12,16,20) → `i18Apply('en')`. Pembungkus a29 tetap
  mengembalikan bahasa di akhir. Bab baru masuk `DOK` hanya setelah diputar penuh dalam EN tanpa galat.
- Hook `__PS3.demoEN.judul/n`. Kasus 30 (GAGAL di 0.1.43: demo memaksa Indonesia).
- Perekam `tools/uji-ps/rec_demo_en.js` (Node Playwright; Python Playwright di kontainer tidak punya ffmpeg perekam).

## 0.1.43 (22 Des 2026): demo penjadwalan logika tambang
- `a32_demo3.js` bab J: `rampK` = blok kolom ramp per bench (kolom o0.b+arah*st pada bench ke-st); BFS tiap bench mulai dari situ; parit tangga awal dihapus. Hook `__PS3._urutJ` (urutan k). Bab L langkah 6: 3 blok bench teratas + 1 drop cut.
- `a113_i18n14.js`: 31 teks + 15 pola regex (Pit Schedule, Rainbow). Ditemukan dengan memutar demo dalam EN dan memindai teks DOM.
- Kasus 29 (GAGAL di 0.1.42: bench 35 dibuka sebelum bench 36 selesai).
- Video EN: perekam memutar demo (demo memaksa UI Indonesia) lalu `__PS3.lang('en')`; keterangan demo diganti teks Inggris berorientasi mine planning lewat skrip injeksi (di luar repo).

## 0.1.42 (21 Des 2026): aturan tambang jadwal otomatis
- `a112_akses_jalan.js`: `apRampAkses(B)` = blok boleh jadi bukaan pertama bench bila dekat titik string `road` (RES.S) pada elevasi
  [top−H−0,5, top+0,5] (≤ 0,75 lebar blok + 10 m, atau blok terdekat bila jalan di luar tapak bench). `a68` avail: `sq.ramp`, `sq.lead2`
  (bench k dibuka bila bench k+1 tergali ≥ min(lead2, jumlah blok bench k+1)); pelonggaran ikut jalur relax. `PL._buka` (hook
  `__PS3.ap.buka/relax`). `plCfgDef` sq bawaan: prec, acc, ramp = true, lead2 = 3. Kuncian Grade `lackG` + `richBelow`.
- Kasus 7/16: `AP` mematok sq lama (prec/acc/ramp mati, lead2 0) = skenario asli. Dengan aturan baru, 2027-02-10 kuncian 12 vs dasar 13
  periode dalam rentang (ore kaya hanya terjangkau di dasar pit / akhir). Kasus 28 = aturan baru (GAGAL di 0.1.41: hook tidak ada;
  aturan mati → bench 35 dibuka sebelum 36).
- Native Rust (`pitstudio-rs/ps-core/src/jadwal.rs`) BELUM memuat ramp / lead2 / lackG (paritas masih terhadap 0.1.39).

## 0.1.41 (21 Des 2026): Kaji ulang pit final (shrinkage)
- Optimasi pit shell, `pshmd` = `ulang`: kolom pit = topografi as-built (`pshRun`, `g.pitD` = desain lama), sisa pit final dinilai ulang
  (`pshSisaFinal`), desain lewat `pshDesainUlang` (lantai shell → atas), hasil `{ulang, eval, final, shell}`. `pshBtn`: label
  "⇲ Jadikan desain baru (dari lantai shell)" bila `R.p.md==='ulang'`. Uji: kasus 25 `k25_kaji_ulang_susut` (GAGAL di 0.1.40 karena label).
- Demo bab W langkah 13 = kaji ulang (mode dikembalikan ke `push` di `finally`); kasus 27.
- Catchment Urungkan (`a111_ctundo.js`): snapshot `ctSave()` setelah ctRun / ctClear / cpApply (beruntun < 0,6 dtk digabung), `ctUndo` → ctRestore / ctClear; Ctrl+Z hanya bila fokus di jendela `ctw` atau edit titik batas; hook `__PS3.ct.undo/nUndo`; kasus 26. Catatan: `__PS3.ct.run` (hook uji) memanggil ctCalc langsung, tidak tercatat.
- Kamus `a110b_i18n13.js` (81 teks; dicari dengan memindai teks DOM yang `i18t(...,'en')` = null). Teks dinamis (hasil hitungan / pesan status) belum dipindai.
- Belum: video tutorial masih tampilan lama (sebelum tema Industri).

## 0.1.39 (15 Des 2026): blok induk octree + pembaca .str rinci (umpan balik Mine Design Accuracy)
- `a36_gt.js`: `gtSubMin` (ukuran sub-blok minimum di jendela baca), `gtSubN`, `gtSubBesar`, `gtEachSub` — blok lebih besar dari minimum
  dipecah; tiap sub-blok dinilai dari pusatnya (topografi / desain / poligon / kotak jadwal / bench). Dipakai `gtDesign`, `gtPhase`,
  `gtTopo` (a108) dan cadangan blok tambang (a40). Mode proporsional TIDAK diubah (masih `pxFrac` n × n kolom).
  JANGAN memberi nama `gtBig`: sudah dipakai a38 (jendela laporan besar).
- `gtEnsure`: kotak AOI diperlebar min(64 m, ½ blok akar) — pembaca .mdl menyaring menurut pusat blok terhadap kotak AOI.
- `a109_str_rinci.js`: `strReadRinci(buf,nm)` → `[{sn,p,d}]` (nomor string + deskripsi, teks & biner record panjang berubah-ubah).
  `strRead` / `topoParse` / `topoBin` lama tidak diubah.
- **Ditunda ke sesi modul MDA (keputusan pemilik 15 Des 2026):** pembaca .str baru di backend Python. `backend/gcex_backend/core_topo.py`
  `parse_str` (biner) mengira record selalu 29 byte → salah pada berkas berdeskripsi. Fungsi baru (mis. `parse_str_rinci`) meniru
  `strRinciBin`: cari awal record & urutan byte, record = int32 sn, 3 × float64 (Y, X, Z), teks deskripsi diakhiri 0. Backend ikut terkemas di
  installer Block Model, Drillhole, DB-Ex dan Pit Studio: menambahnya menaikkan versi keempatnya. Data uji: `tulis_str_rinci()` di
  `tools/uji/uji_regresi_ps.py`.

## 0.1.38 (15 Des 2026): gabungan 0.1.30–0.1.37, tampilan Solid + animasi alat, laporan BM di bawah topografi
- 0.1.30–0.1.37 dikembangkan di luar repo (HTML tunggal); modul dipecah kembali ke `web-src-ps/` lewat `PS_SRCMAP`, urutan di `bangun_ps.py`.
  Modul baru: `a100_shell2` (shell bersarang/RF, lereng geotek, biaya per kedalaman, desain lantai/pushback, permukaan shell `#pshvw`),
  `a101_kejar_ore` (strategi bawaan `sq.str='ore'`), `a102_popup_permukaan`, `a103_pusat` (`pusat`/`tepi`), `a104_lereng_kerucut`,
  `a105_rapi_halus`, `a106_audit`, kamus `a100b…a106b_i18n*`, `a107_solid_alat` (Solid + animasi + klik blok), `a108_bm_topo` (laporan di bawah topografi + poligon).
- a107/a108 disisipkan tepat sebelum `a37_desktop.js` (12 baris pertama a37 hanya dialog Electron; urutan setara HTML v25).
- SG: `if(!(sg>=0))sg=GT.sgc` (SG 0 tetap 0, seperti GC-Ex BM).
- a68 kuncian Grade: periode tanpa ore umpan (`P0.oreL`, hanya serpihan `!isOreB`) tidak dihitung meleset; sasaran kadar = rata-rata sisa
  cadangan, dijepit [min+15 %, maks−5 %] rentang (dulu tengah rentang → ore kaya menumpuk di akhir). Sudah diport ke `jadwal.rs` versi native (`g_tg`).
- Kait uji: `__PS3.solid` (`vw`, `pick`, `stat`, `titik`, `klik`, `keys`), `__PS3.bmTopo` (`run`, `cek`, `topo`, `file`, `open`).

## 0.1.29 (14 Des 2026): tampilan "Industri", aksesibilitas, kartu demo ringkas, viridis
- Palet **Industri** (grafit netral + satu aksen oker `#9A620C`) = bawaan baru (`a73_palet.js`); palet lama tetap di Tampilan → Palet warna.
  Gaya khusus palet ini di `a99e_industri.js` (aktif hanya bila `body[data-palet=industri]`).
- Font **IBM Plex Sans + Mono** (OFL) ditanam base64 di `web-src-ps/lib/plex.css` (lisensi `lib/OFL-IBM-Plex.txt`), disisipkan `bangun_ps.py`.
- Tree tanpa ikon per baris, lencana teks redup (angka = mono), chip Topo/Geotek & titik status bar dihapus; sel tabel berisi angka
  otomatis `.n` (rata kanan, mono), header kolom angka ikut rata kanan.
- `a99f_akses.js`: tree keyboard (role tree/treeitem), aria-label otomatis untuk tombol simbol & isian, Kurangi gerakan (`psRM`),
  perbaikan zoom ganda panel Lapisan. Skala UI kini 90/100/110/125/135/150 % (`a76_ukuran.js`). Kontras: axe-core 0 pelanggaran WCAG AA.
- `a99h_dmkartu.js`: kartu demo 300 px, hanya di area 3D (#cv, di atas status bar), pindah ke tempat kosong; warna ditulis rgb()
  karena pemeta palet a73 menggeser semua hex di `<style>`.
- `a99g_i18n5.js` (dimuat sesudah a74): kamus EN/ES/SU Optimasi pit shell, demo W, palet, ukuran, Kurangi gerakan.
- Kadar: `mbRamp`, `MBQ` → viridis, waste `MBW` abu; Block model 3D skema viridis/cividis (bawaan viridis); garis shell hitam pekat.
- Demo bab O kini mengembalikan palet semula (dulu selalu ke 'bawaan').
- Logo kiri atas: pit putih tanpa kotak latar.

## 0.1.27 (12 Des 2026): Optimasi pit shell = mesin Pit Shell Optimization
- Backend `gcex_backend/pitshell.py`: agregasi blok → voxel kubus, `model_dari_voxel` (frac = ore/(B³·SG), grade = logam/ore), lalu
  paket `tools/pitshell` (`pola_lereng`, `siapkan` = Pemecah + larang tepi, `cari_lantai` dengan `ParamLantai.simpan_mask=True`).
  Dikemas lewat PyInstaller `--paths tools/pitshell` (workflow). `blockmodel.py` mengimpor matplotlib di dalam `wilayah_poligon`.
- `a99b_shellcore.js` = port JS baris demi baris (pembulatan half-even, label ala scipy urutan C, morfologi tepi 0); paritas penuh
  (kandidat, komponen, sel, masker, nilai) di `backend/tests/test_pitshell.py`. `a99c`: grid = kotak poligon + penyangga lereng,
  tabel kandidat lantai, `pshEkspor` (permukaan, Delaunay buang sisi > 1,44 B, kontur 0,5, cek volume), `pshSave/pshRestore`
  (`pj.pshell`, dipanggil dari a7_out). Hook uji tambahan: `__PS3.shell.ekspor/save/restore`. Kasus uji 17.

## 0.1.26 (12 Des 2026): Optimasi pit shell (Edit Otomatis → 7)
- `a99b_shellcore.js` (PSC, tanpa DOM, diuji di Node): `agg` blok → voxel, `prec` (cakram sudut lereng), `closure` (Dinic iteratif, typed array),
  `quant` (bobot bulat, q = pangkat dua), `floorFilter` (opening(tergali ∪ terbuka) per level dari atas), `stats`, `run`.
  Cermin Python: `backend/gcex_backend/pitshell.py` (+ endpoint `/pitshell/run`, scipy `maximum_flow` dinic). Paritas JS ↔ Python
  diuji di `backend/tests/test_pitshell.py` (butuh node; dilewati bila tidak ada). Himpunan tergali = closure maksimum terkecil (unik).
- `a99c_pitshell.js`: UI langkah 7 (HTML di `body.html`), grid voxel dari poligon + topografi + `surfZf(ED.base)`; desktop → backend,
  browser → `MDLSA.readMDL` tanpa filter topo lalu `PSC.agg`. Shell → desain: Perdalam dulu (sump = jejak shell bila < 80% lantai),
  terima, lalu Push Back sel shell yang belum tergali (zona = sel itu ∩ poligon; jarak dari persentil 50/70/85/95, dipilih menurut `pshEval`).
  Hook uji: `__PS3.shell` (poly, blocks, set, run, sum, pick, design, floor). Demo bab W (`a99d_demo_shell.js`, indeks 22).
- Kuncian Grade (a68, 12 Des 2026): `fMaxG` = fraksi blok ore terbesar yang menjaga kadar periode ≤ maks (blending); blok sebagian
  yang melewati maks tidak dipaksa lanjut kecuali tak ada pilihan (`fbG`/`forceG` = tetap digali, dihitung meleset). Akar kegagalan CI
  kasus 7 (12 Des): kalender jadwal mulai "besok" (`plCfgDef`) → isi periode bulanan berubah tiap hari; bab O kini mulai 2027-01-01.
  Alat ukur: jalankan bab O lalu `AP` dengan `cal.start` beberapa tanggal (kasus 16 memakai 4 tanggal).
- Belum: poligon area & hasil shell belum disimpan di project; ekspor shell ke STR/DTM belum ada (desain hasil sudah bisa diekspor).

## Uji regresi CI (aturan 5 Des 2026)
`tools/uji/uji_regresi_ps.py` — dijalankan CI sebelum installer Pit Studio dibangun; GAGAL = build berhenti. 30 kasus (30 sejak 0.1.44: demo bahasa Inggris; 29 sejak 0.1.43: demo J bench demi bench; 28 sejak 0.1.42: aturan tambang jadwal otomatis; 25–27 sejak 0.1.41: kaji ulang pit final — shrinkage → desain baru lebih kecil, label tombol; urungkan catchment; demo bab W kaji ulang; 23–24 sejak 0.1.39: blok induk octree dipecah ke sub-blok minimum, pembaca .str rinci; 21–22 sejak 0.1.38: klik blok tampilan Solid tidak terhalang topografi, laporan BM di bawah topografi + poligon; kasus 7 arah memakai strategi Titik muat dinamis, kasus 15 memeriksa garis hitam dan desain ulang/pushback; 18–20 sejak 0.1.29: tampilan Industri + aksesibilitas, kartu demo + kamus, skala warna kadar; 17 sejak 0.1.27: ekspor shell + simpan/buka; 15–16 sejak 0.1.26: optimasi pit shell rugi / untung → desain; kuncian Grade di 4 tanggal mulai; 13–14 sejak 0.1.25: tombol Demo semua bab; demo video bab V tidak mengubah data pengguna; 9–12 sejak 0.1.23: berkas masukan aneh, project rusak, log galat, cadangan otomatis): aplikasi
kosong + cap versi, impor 2 topografi sintetis, Rainbow (volume galian silinder), catchment 2 cekungan + poligon + DXF + hapus titik,
ortofoto + world file, simpan → buka project identik, jadwal otomatis (kuncian Grade / oks, arah Utara vs Selatan; memakai demo bab O),
jendela di dalam area 3D. Setiap perbaikan bug / fitur baru Pit Studio WAJIB menambah kasus di skrip itu.
Bukti daya tangkap: pada commit 0.1.21 pertama (`b24b483`, sebelum ortofoto ikut tersimpan) kasus 6 GAGAL karena ortofoto hilang
setelah project dibuka ulang — bug yang memang dilaporkan pemilik saat itu.

## Skrip uji lama (salin ke `/tmp/tut`, halaman di `/mnt/user-data/outputs/Pit_Studio.html`)
| Skrip | Guna |
|---|---|
| `ctt.py` | catchment di pit final demo (luas, cekungan, alur, Layout) |
| `ctz2.py`, `cpz.py`, `cpz2.py`, `del.py` | catchment / poligon / label / simpan-buka project / hapus titik pada topografi milik pengguna: `TOPO=/jalur/topo.str` (data nyata TIDAK masuk repo) |
| `ap.py` | jadwal otomatis: kuncian SR/Grade/oks dan arah, per minggu & bulan, plus kontrol UI |
| `fit.py` | audit 33 jendela tidak keluar kanvas |
| `rbt.py`, `rbt2.py`, `rbd.py`, `rbk.py` | Rainbow Contour |
| `wr.py`, `wl.py` | warna garis |
| `ot.py`, `ot2.py` | ortofoto |
| `ly.py`, `kk.py`, `drg.py`, `clip.py`, `t_ij.py`, `sheet.py`, `mktopo.py` | Layout, klik-kanan, geser jendela, potongan, transisi bab I→J, lembar kontak, topo uji |

## BACKLOG (diperbarui 27 Des 2026 — daftar resmi pekerjaan tertunda Pit Studio)

Untuk sesi / akun Claude berikutnya. Kerjakan per butir, tanya pemilik bila ragu. Aturan yang selalu berlaku (lihat `CLAUDE.md`):
- Push ke `main` hanya atas permintaan pemilik, setelah `git fetch` + `gh run list --limit 5` menunjukkan tidak ada build sesi lain.
- Setiap perbaikan bug = kasus baru di `tools/uji/uji_regresi_ps.py` yang **GAGAL di versi lama dan LULUS di versi baru** (laporkan keduanya).
- HTML: ubah sumber di `web-src-ps/`, lalu `python web-src-ps/bangun_ps.py`; naikkan `builder-ps.json` bila isi installer berubah;
  tambah baris `README.md` + bagian `docs/PANDUAN_INSTALL.md`. Kirim HTML hasil ke pemilik setiap ada perubahan.
- Setiap perubahan `web-src-ps/` di `main` diport ke native (`pitstudio-rs/`) dan dicatat di `pitstudio-rs/MIGRASI.md`.
- Balas pemilik dalam Bahasa Indonesia, ringkas. Pemilik seorang geolog, bukan programmer.

### A. Pit Studio HTML (`web-src-ps/`)
1. **Dua bug yang ditemukan saat migrasi ke native** (native sudah benar; perbaikan HTML perlu persetujuan pemilik dulu).
   - **1a. Bench melingkar penuh bisa hilang.** Penyederhanaan garis cincin tertutup runtuh di `smLine` (`web-src-ps/a16_smooth.js`).
     Rujukan perbaikan: `sm_line` di `pitstudio-rs/ps-core/src/desain/halus.rs` (titik terjauh dipakai sebagai pembagi kedua).
     Sesudah HTML diperbaiki: rekam ulang kunci paritas native dan hapus `CINCIN_RUNTUH_SEPERTI_HTML` (hanya dipakai uji;
     dirujuk di `halus.rs`, `MIGRASI.md`, `SERAH_TERIMA_NATIVE.md`).
   - **1b. Mengunci bench yang bukan teratas membuat satu bench di atasnya tidak pernah terjadwal** (jadwal Pit Schedule).
     Contoh di `pitstudio-rs/MIGRASI.md` ("Beda yang disengaja"): kunci 24|6|2 ke periode 4 → 34|6|2 tidak pernah terjadwal.
     Perilaku benar = uji native `kunci_bench_dalam` (`pitstudio-rs/ps-core/tests/jadwal_v24.rs`).
2. **Ortofoto belum tampil di inset "Peta kunci" sayatan.** Inset dibuat di `web-src-ps/a81_sayx.js` (butir 2 "Peta kunci");
   ortofoto di `web-src-ps/a96_orto.js`.
3. **Jadwal otomatis** (`web-src-ps/a68_autosched.js`):
   - kuncian Grade / oksida masih bekerja per shift (1–2 blok per periode) → perlu bekerja per periode mingguan atau bulanan;
   - penggolongan sulfida masih per sel block model → perlu per blok tambang.

### B. Pit Studio native (Rust, `pitstudio-rs/`) — rincian & urutan prioritas di `pitstudio-rs/SERAH_TERIMA_NATIVE.md`
4. **Gerbang syarat penggunaan + lisensi belum ada** (wajib sebelum native menggantikan installer HTML). Rujukan: `electron/license.js`,
   `electron/syarat.js`, `electron/main.js`; padanan Rust di `pso-rs/pso-core/src/lisensi.rs` + `pso-rs/pso-app/src/gerbang.rs`.
   Hanya kunci PUBLIK di repo.
5. **Belum pernah diuji di Windows asli** (butuh komputer pemilik): buka project, Buat pit, simpan, ekspor, Demo terpandu, render 3D.
6. **Push Back / Shrinkage desain terbuka (tanpa lantai tertutup) belum diport**: `ps-core/src/desain/edit_resize.rs` `run_resize`
   masih `Err("belum diport: … (tinSec)")`. Sumber: `tinSec` di `web-src-ps/a6_edit.js`. Perlu kunci paritas HTML baru.
7. **Terjemahan peringatan mesin** (teks dari `ps-core`) dan **pembaca layar** (`accesskit` di eframe, khusus Windows) belum ada.

Sudah selesai (jangan dikerjakan ulang): kaji ulang pit final / shrinkage di Optimasi pit shell (0.1.41, uji 25, demo bab W langkah 13),
catchment bisa diurungkan (0.1.41), terjemahan EN/ES/SU 81 teks (0.1.41), aturan tambang jadwal otomatis (0.1.42), demo Inggris (0.1.44),
sasaran kadar jadwal diport ke native.
