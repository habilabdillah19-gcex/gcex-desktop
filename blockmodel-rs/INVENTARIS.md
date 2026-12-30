# Inventaris fungsi GC-Ex Block Model (acuan HTML 0.24.132)

Dibuat `alat/inventaris.py`; jangan disunting. Tahap dan status diubah di `data/inventaris/tahap.tsv`.
Migrasi selesai bila semua butir di luar tahap "luar" berstatus **selesai**.

| Tahap | Butir | Belum | Sebagian | Selesai |
|---|---|---|---|---|
| 1 | 44 | 0 | 0 | 44 |
| 2 | 96 | 0 | 0 | 96 |
| 3 | 56 | 0 | 0 | 56 |
| 4 | 133 | 0 | 0 | 133 |
| 5 | 71 | 0 | 0 | 71 |
| 6 | 179 | 0 | 0 | 179 |
| 7 | 68 | 0 | 0 | 68 |
| 8 | 93 | 0 | 0 | 93 |
| 9 | 48 | 0 | 0 | 48 |
| luar | 61 | 61 | 0 | 0 |

## Tahap 1

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `proj` | Proyek | selesai |
| menu | `proj > Simpan sekarang` | Simpan sekarang | selesai |
| menu | `proj > Simpan sebagai file .prj…` | Simpan sebagai file .prj… | selesai |
| menu | `proj > Buka file .prj…` | Buka file .prj… | selesai |
| menu | `proj > Simpan salinan proyek (.dh#d)…` | Simpan salinan proyek (.dh#d)… | selesai |
| menu | `proj > Menu proyek & folder…` | Menu proyek & folder… | selesai |
| perintah | `SA.pjMenu` | Proyek ▾ | selesai |
| perintah | `SA.saveNow` | 💾 Simpan sekarang | selesai |
| perintah | `SA.downloadProj` | ⇩ Simpan salinan proyek (.dh#d)… | selesai |
| perintah | `FP.pick` | 📁 Buka / pilih folder proyek | selesai |
| modul | `brand.js` | GC-Ex 0.19: identitas visual bersama + nama project site | selesai |
| modul | `fp2.js` | FOLDER PROYEK v2: folder per proyek, bilah peringatan, perangkat sama, cek izin, retry, konflik, peringatan tu | selesai |
| modul | `prj.js` | FILE PROYEK .prj (satu file untuk dikirim ke rekan) — GC-Ex Block Model & GC-Ex Drillhole | selesai |
| modul | `projdb.js` | GC-Ex 0.20.3: DATABASE PROYEK (SQLite) di folder proyek | selesai |
| modul | `sambung.js` | sambung.js — "Sambungkan file": file sumber proyek yang pindah / hilang (BM 0.24.114, DH 0.24.116). | selesai |
| modul | `wm.js` | Watermark hak cipta (kedua aplikasi) | selesai |
| node | `proj.db` | hanya muncul pada keadaan tertentu (projdb.js) | selesai |
| perintah | `FP.restore` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.askUser` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.menu` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.confLoad` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.confKeep` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.saveNow` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.reconnectViewer` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.restoreUI` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.connectViewer` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.copySrc` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.detach` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.reconnect` | fungsi di gcex_base.html § FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| perintah | `FP.connectNow` | fungsi di fp2.js | selesai |
| perintah | `FP.retryNow` | fungsi di fp2.js | selesai |
| perintah | `SA.prjSave` | fungsi di prj.js | selesai |
| perintah | `SA.prjOpen` | fungsi di prj.js | selesai |
| perintah | `SA.prjExtract` | fungsi di prj.js | selesai |
| perintah | `PDB.sync` | fungsi di projdb.js | selesai |
| perintah | `PDB.show` | fungsi di projdb.js | selesai |
| bagian | `ZIP / XLSX` | ZIP / XLSX | selesai |
| bagian | `FOLDER PROYEK` | FOLDER PROYEK (penyimpanan tim, File System Access API) | selesai |
| ekspor | `gcex_base.html : SA.downloadProj` | jendela simpan dari SA.downloadProj | selesai |
| ekspor | `prj.js : saveBlob` | jendela simpan dari saveBlob | selesai |
| ekspor | `prj.js : SA.prjExtract` | jendela simpan dari SA.prjExtract | selesai |
| rute | `/proj/db/info` | /proj/db/info | selesai |
| rute | `/proj/db/load` | /proj/db/load | selesai |
| rute | `/proj/db/sync` | /proj/db/sync | selesai |

## Tahap 2

| Jenis | Id | Judul | Status |
|---|---|---|---|
| menu | `proj > Import ulang (data lain dipertahankan)…` | Import ulang (data lain dipertahankan)… | selesai |
| node | `bm` | Block Model | selesai |
| menu | `bm > Import block model dari file (.mdl / CSV)…` | Import block model dari file (.mdl / CSV)… | selesai |
| menu | `bm > Hapus block model` | Hapus block model | selesai |
| panel | `BM / Block model` | BM / Block model | selesai |
| node | `bm.cur` | SIM_BM_GC_kadar | selesai |
| node | `bm.attr` | Atribut | selesai |
| node | `bm.a.<atribut>` | bm.a.<atribut> | selesai |
| node | `bm.cls` | Warna & kelas kadar | selesai |
| panel | `BM / Block model / Warna` | BM / Block model / Warna | selesai |
| node | `bm.flt` | Filter & SG | selesai |
| panel | `BM / Block model / Filter` | BM / Block model / Filter | selesai |
| node | `bm.stat` | Statistik | selesai |
| panel | `BM / Block model / Statistik` | BM / Block model / Statistik | selesai |
| node | `set` | Pengaturan tampilan | selesai |
| node | `set.v` | Tampilan & performa | selesai |
| panel | `View` | View | selesai |
| perintah | `SA.reopen` | ⇧ Import / ganti data | selesai |
| perintah | `setCam` | Tampak atas | selesai |
| perintah | `viewSection` | Kamera tegak lurus bidang sayatan | selesai |
| perintah | `stepPos` | ▼ Mundur | selesai |
| perintah | `savePNG` | Simpan gambar PNG | selesai |
| perintah | `drawOpen` | Gambar garis sayatan | selesai |
| perintah | `lineFlip` | Tukar P# dan P# (arah dip berbalik) | selesai |
| perintah | `setDip` | #° | selesai |
| perintah | `bxDlg` | ⇧ Import BM | selesai |
| perintah | `bxClear` | Hapus block model | selesai |
| perintah | `bxClsDel` | Hapus kelas | selesai |
| perintah | `bxClsAdd` | + Kelas | selesai |
| perintah | `bxClsQ` | Kuantil | selesai |
| perintah | `bxClsCut` | Pakai cut-off | selesai |
| perintah | `KIN.salin` | Salin laporan kinerja | selesai |
| perintah | `drawFit` | Fit | selesai |
| perintah | `drawClose` | Batal | selesai |
| perintah | `SA.go` | Buka block model → | selesai |
| perintah | `toggle2D` | Lihat sayatan yang aktif sebagai penampang #D | selesai |
| modul | `bm2dimg.js` | GC-Ex Block Model 0.14: blok BM di Penampang 2D sebagai SATU gambar raster | selesai |
| modul | `bmrot.js` | bmrot.js — block model terotasi (rotasi bearing / sumbu Z), BM 0.24.112. | selesai |
| modul | `delaunator.min.js` | delaunator.min.js | selesai |
| modul | `glskip.js` | 3D: jangan kirim ulang lapisan yang tidak berubah (Drillhole 0.24.42; Block Model 0.24.47 — berkas bersama web | selesai |
| modul | `kinerja.js` | Kinerja: diagnosa GPU + catatan jeda nyata di mesin pemakai (Block Model 0.24.47 / Drillhole 0.24.54) | selesai |
| modul | `mdlattr.js` | Pembaca DAFTAR ATRIBUT block model Surpac .mdl (Version 4.0) — dipakai GC-Ex Block Model & Drillhole | selesai |
| modul | `mdlbig.js` | GC-Ex Desktop: prompt(), alert(), confirm(), drag-drop | selesai |
| modul | `palet.js` | GC-Ex Block Model 0.24.109 / Drillhole 0.24.111: GANTI PALET WARNA (10 palet) | selesai |
| modul | `sec_bm.js` | GC-Ex Block Model 0.14: UI sayatan SAMA dengan GC-Ex Drillhole | selesai |
| modul | `skala.js` | GC-Ex (Block Model 0.24.91 / Drillhole 0.24.100): SKALA DI SETIAP JENDELA 2D & 3D | selesai |
| modul | `theme_ui.js` | GC-Ex: tipografi grafik seragam (font UI sistem) | selesai |
| modul | `ukur.js` | GC-Ex (Block Model 0.24.99 / Drillhole 0.24.102): UKUR JARAK DI 3D & PENAMPANG / PETA 2D | selesai |
| pintasan | `gcex_base.html : Escape` | Escape | selesai |
| pintasan | `sec_bm.js : Escape` | Escape | selesai |
| pintasan | `sec_bm.js : Enter` | Enter | selesai |
| pintasan | `sec_bm.js : PageDown PageUp` | PageDown PageUp | selesai |
| pintasan | `ukur.js : baris lain` | lihat penangan keydown di ukur.js | selesai |
| perintah | `orthoChanged` | fungsi di gcex_base.html | selesai |
| perintah | `updatePlot` | fungsi di gcex_base.html | selesai |
| perintah | `modeChanged` | fungsi di gcex_base.html | selesai |
| perintah | `ptChanged` | fungsi di gcex_base.html | selesai |
| perintah | `dipChanged` | fungsi di gcex_base.html | selesai |
| perintah | `dUpdate` | fungsi di gcex_base.html | selesai |
| perintah | `lightChanged` | fungsi di gcex_base.html | selesai |
| perintah | `perfApply` | fungsi di gcex_base.html | selesai |
| perintah | `drawRender` | fungsi di gcex_base.html | selesai |
| perintah | `bxSet` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(attr)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxCatSet` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxCatC` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxClsSet` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(fAttr)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(fOp)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(fVal)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(op)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(sg)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `bxSet(sgCol)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxDlgClose` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxDlgFile` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxDlgGo` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `bxE` | fungsi di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| perintah | `SA.mdlCacheGanti` | fungsi di mdlbig.js | selesai |
| perintah | `elToggle` | fungsi di multiel.js | selesai |
| perintah | `s3Paint` | fungsi di sec_bm.js | selesai |
| perintah | `s3Off` | fungsi di sec_bm.js | selesai |
| bagian | `BLOCK MODEL` | BLOCK MODEL (menu Block Model) | selesai |
| bagian | `helpers` | helpers (port dari modul VBA) | selesai |
| bagian | `susun data viewer` | susun data viewer (sama dengan modul VBA) | selesai |
| bagian | `block model CSV` | block model CSV | selesai |
| bagian | `jalankan viewer` | jalankan viewer | selesai |
| bagian | `init` | init | selesai |
| bagian | `Surpac block model .mdl` | Surpac block model .mdl (Version 4.0, biner big-endian, octree) | selesai |
| bagian | `panel pilihan import .mdl` | panel pilihan import .mdl (dipakai popup awal & dialog Block Model) | selesai |
| rute | `/mdl/benches` | /mdl/benches | selesai |
| rute | `/mdl/cache` | /mdl/cache | selesai |
| rute | `/mdl/cache/root` | /mdl/cache/root | selesai |
| rute | `/mdl/cancel` | /mdl/cancel | selesai |
| rute | `/mdl/open` | /mdl/open | selesai |
| rute | `/mdl/stat` | /mdl/stat | selesai |
| rute | `/mdl/subset` | /mdl/subset | selesai |

## Tahap 3

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `sp` | Data Spasial | selesai |
| menu | `sp > Topografi (STR / DXF / XYZ)…` | Topografi (STR / DXF / XYZ)… | selesai |
| menu | `sp > Desain pit (STR / DXF / XYZ)…` | Desain pit (STR / DXF / XYZ)… | selesai |
| menu | `sp > Orthofoto (GeoTIFF / JPG + world file)…` | Orthofoto (GeoTIFF / JPG + world file)… | selesai |
| menu | `sp > Pengaturan overlay…` | Pengaturan overlay… | selesai |
| node | `sp.topo` | Topografi | selesai |
| menu | `sp.topo > Tambah file topografi (STR / DXF / XYZ)…` | Tambah file topografi (STR / DXF / XYZ)… | selesai |
| menu | `sp.topo > Ganti topografi dengan file…` | Ganti topografi dengan file… | selesai |
| menu | `sp.topo > Surface (permukaan)` | Surface (permukaan) | selesai |
| menu | `sp.topo > Garis (kontur / crest-toe)` | Garis (kontur / crest-toe) | selesai |
| menu | `sp.topo > Surface + garis` | Surface + garis | selesai |
| panel | `Overlay` | Overlay | selesai |
| node | `sp.pit` | Desain pit | selesai |
| menu | `sp.pit > Import desain pit (STR / DXF / XYZ)…` | Import desain pit (STR / DXF / XYZ)… | selesai |
| node | `sp.ortho` | Orthofoto | selesai |
| menu | `sp.ortho > Import orthofoto… (GeoTIFF / JPG + world file)` | Import orthofoto… (GeoTIFF / JPG + world file) | selesai |
| node | `sp.+topo` | + Import topografi… | selesai |
| node | `sp.+pit` | + Import desain pit… | selesai |
| node | `ref` | Data Referensi (DTM, titik, string) | selesai |
| menu | `ref > Permukaan pit / topografi (DTM)…` | Permukaan pit / topografi (DTM)… | selesai |
| menu | `ref > String (.str / .dxf)…` | String (.str / .dxf)… | selesai |
| panel | `Model` | Model | selesai |
| node | `ref.models.<n>.<nama>` | ref.models.<n>.<nama> | selesai |
| menu | `ref.models.<n>.<nama> > Pindahkan ke Import Wireframe Geologi` | Pindahkan ke Import Wireframe Geologi | selesai |
| menu | `ref.models.<n>.<nama> > Hapus` | Hapus | selesai |
| panel | `Model / Permukaan` | Model / Permukaan | selesai |
| node | `ref.+` | + Tambah data referensi… | selesai |
| node | `wf` | Import Wireframe Geologi | selesai |
| menu | `wf > Tambah wireframe geologi…` | Tambah wireframe geologi… | selesai |
| panel | `Wf` | Wf | selesai |
| node | `wf.<n>.<nama>` | wf.<n>.<nama> | selesai |
| menu | `wf.<n>.<nama> > Pindahkan ke Data Referensi (permukaan pit / topo)` | Pindahkan ke Data Referensi (permukaan pit / topo) | selesai |
| menu | `wf.<n>.<nama> > Hapus wireframe ini` | Hapus wireframe ini | selesai |
| node | `wf.+` | + Tambah wireframe geologi… | selesai |
| node | `set.o` | Overlay | selesai |
| perintah | `lyrToggle` | Layer: tampil / sembunyikan semua elemen #D & Sayatan #D | selesai |
| perintah | `mdDel` | Hapus | selesai |
| perintah | `SA.spRender` | Hapus | selesai |
| perintah | `SA.spDel` | Hapus | selesai |
| modul | `bigline.js` | GC-Ex: pembaca garis berukuran jumbo (topografi / desain pit .str, .dxf, .csv/.xyz) | selesai |
| modul | `geotiff.js` | geotiff.js 2.1.3 (MIT, https://github.com/geotiffjs/geotiff.js) -- pembaca GeoTIFF untuk ortofoto Ore Works (o | selesai |
| modul | `hires.js` | GC-Ex — TOPOGRAFI & ORTHOFOTO RESOLUSI SANGAT TINGGI TANPA KORBAN PERFORMA (0.24 / 0.14) | selesai |
| modul | `ortho2d_bm.js` | ORTHOFOTO RESOLUSI TINGGI DI PENAMPANG 2D & FLITCH (GC-Ex Block Model) | selesai |
| modul | `tinhr.js` | GC-Ex — PERMUKAAN TOPOGRAFI & DESAIN PIT RESOLUSI PENUH (TIN) — Block Model & Drill Hole (0.24.50 / 0.24.57) | selesai |
| modul | `tinz.js` | GC-Ex — INTERPOLASI Z DARI TITIK DENGAN TRIANGULASI (TIN), cara Surpac DTM — Block Model 0.24.59 | selesai |
| perintah | `SA.openProjFile` | fungsi di gcex_base.html § Data Spasial langsung dari menu ⋯ Project Tree (Block Model | selesai |
| perintah | `SA.addSp` | fungsi di gcex_base.html § data spasial | selesai |
| kendali | `SA.addSp(topo)` | isian di gcex_base.html § data spasial | selesai |
| kendali | `SA.addSp(pit)` | isian di gcex_base.html § data spasial | selesai |
| kendali | `SA.addSp(ortho)` | isian di gcex_base.html § data spasial | selesai |
| perintah | `SA.openProj` | fungsi di gcex_base.html § Data Spasial langsung dari menu ⋯ Project Tree (Block Model | selesai |
| perintah | `SA.delProj` | fungsi di gcex_base.html § Data Spasial langsung dari menu ⋯ Project Tree (Block Model | selesai |
| perintah | `SA.dirty` | fungsi di gcex_base.html § Data Spasial langsung dari menu ⋯ Project Tree (Block Model | selesai |
| bagian | `data spasial` | data spasial | selesai |
| bagian | `Data Spasial langsung dari menu ⋯ Project Tree` | Data Spasial langsung dari menu ⋯ Project Tree (Block Model 0.24.44, permintaan pemilik 8 Nov 2026) | selesai |
| bagian | `permukaan grid dari string` | permukaan grid dari string (topografi / desain pit) | selesai |

## Tahap 4

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `fl` | Flitch Aktif | selesai |
| menu | `fl > Terapkan flitch (buka Sayatan #D)` | Terapkan flitch (buka Sayatan #D) | selesai |
| node | `fl.2d` | Buat Flitch Aktif | selesai |
| panel | `BM / Dig block / fl` | BM / Dig block / fl | selesai |
| node | `dig` | Dig Block | selesai |
| menu | `dig > Buat dig block otomatis (flitch aktif)` | Buat dig block otomatis (flitch aktif) | selesai |
| menu | `dig > Hapus semua dig block di flitch aktif…` | Hapus semua dig block di flitch aktif… | selesai |
| node | `dig.auto` | Otomatis (kelas kadar) | selesai |
| panel | `BM / Dig block / auto` | BM / Dig block / auto | selesai |
| node | `dig.dest` | Tujuan (DEST) per material | selesai |
| panel | `BM / Dig block / dest` | BM / Dig block / dest | selesai |
| node | `dig.man` | Digit manual (snap sudut blok) | selesai |
| panel | `BM / Dig block / man` | BM / Dig block / man | selesai |
| node | `dig.str` | Rekap & edit string | selesai |
| panel | `Dig` | Dig | selesai |
| node | `dig.qc` | Pemeriksaan dig block | selesai |
| menu | `dig.qc > Periksa flitch aktif` | Periksa flitch aktif | selesai |
| menu | `dig.qc > Periksa semua flitch` | Periksa semua flitch | selesai |
| menu | `dig.qc > Lihat hasil terakhir` | Lihat hasil terakhir | selesai |
| menu | `dig.qc > ↓ Export CSV` | ↓ Export CSV | selesai |
| node | `dig.pst` | Preset kelas kadar & tujuan | selesai |
| menu | `dig.pst > ➕ Simpan pengaturan sekarang sebagai preset…` | ➕ Simpan pengaturan sekarang sebagai preset… | selesai |
| perintah | `dgStart` | ✎ Mulai | selesai |
| perintah | `dgFinish` | Selesai sebagai string terbuka (Enter) | selesai |
| perintah | `dgUndo` | Backspace | selesai |
| perintah | `dgCancel` | Esc | selesai |
| perintah | `lyApply` | Terapkan flitch | selesai |
| perintah | `elAll` | Semua | selesai |
| perintah | `elUnitDlg` | Ubah satuan elemen (g/t, %, ppm) | selesai |
| perintah | `dbRDel` | Hapus kelas | selesai |
| perintah | `dbRAdd` | + Kelas | selesai |
| perintah | `dbStdSave` | Simpan tabel kelas & warna material ini sebagai standar komputer ini ( | selesai |
| perintah | `dbStdUse` | Belum ada standar tersimpan | selesai |
| perintah | `lyDestDel` | Hapus aturan | selesai |
| perintah | `lyDestAdd` | + Aturan tujuan | selesai |
| perintah | `dbAuto` | ▦ Buat dig block otomatis | selesai |
| perintah | `afAdd` | + Aturan flag | selesai |
| perintah | `dbInner` | Perbarui garis ganda | selesai |
| perintah | `dbPanel` | Perbarui garis ganda | selesai |
| perintah | `dbDig` | ✎ Mulai | selesai |
| perintah | `dgQtImport` | Baca string dig block yang dibuat penampil #D Qt (gcex_dig_qt.json di | selesai |
| perintah | `lyU` | Kembalikan semua nama ke templat | selesai |
| node | `fl.list` | Semua flitch (#) | selesai |
| node | `fl.<rl>` | fl.<rl> | selesai |
| menu | `fl.<rl> > Buka flitch ini (Sayatan #D)` | Buka flitch ini (Sayatan #D) | selesai |
| menu | `fl.<rl> > Hapus semua dig block di flitch ini…` | Hapus semua dig block di flitch ini… | selesai |
| menu | `fl.<rl> > Jadikan flitch aktif & buka Sayatan #D` | Jadikan flitch aktif & buka Sayatan #D | selesai |
| menu | `fl.<rl> > Lihat running grade & tonase flitch ini` | Lihat running grade & tonase flitch ini | selesai |
| panel | `BM / Dig block` | BM / Dig block | selesai |
| node | `fl.<rl>.db` | fl.<rl>.db | selesai |
| node | `fl.<rl>.db.<id>` | fl.<rl>.db.<id> | selesai |
| menu | `fl.<rl>.db.<id> > Buka flitch & sorot` | Buka flitch & sorot | selesai |
| menu | `fl.<rl>.db.<id> > Edit bentuk…` | Edit bentuk… | selesai |
| node | `dig.fl` | Per flitch (#) | selesai |
| node | `dig.fl.<rl>` | dig.fl.<rl> | selesai |
| node | `dig.fl.<rl>.<id>` | dig.fl.<rl>.<id> | selesai |
| menu | `dig.fl.<rl>.<id> > Edit bentuk…` | Edit bentuk… | selesai |
| menu | `dig.fl.<rl>.<id> > Hapus dig block…` | Hapus dig block… | selesai |
| perintah | `dgGo` | Buka bidang string ini di Sayatan #D | selesai |
| perintah | `dgEditShape` | Edit bentuk: tarik titik, tarik titik tengah = tambah, Shift+klik = ha | selesai |
| perintah | `dgDel` | Hapus | selesai |
| perintah | `lyFlOff` | matikan | selesai |
| modul | `digman.js` | GC-Ex Block Model 0.14: digitasi manual dig block setara otomatis | selesai |
| modul | `digqt.js` | digqt.js -- membaca string dig block yang dibuat PENAMPIL 3D Qt (`gcex_dig_qt.json`). | selesai |
| modul | `flrev_bm.js` | GC-Ex Block Model 0.20: ADDITIONAL FLAGGING + REVIEW FLITCH PER FLITCH | selesai |
| modul | `inner_z.js` | String ganda / flagging sejajar dengan string induknya (BM 0.24.116, pemilik 27-11-2026) | selesai |
| modul | `multiel.js` | MULTI-ELEMEN: elemen laporan yang bisa dicentang (Au, Ag, Cu, Pb, Zn, SxS, ...) | selesai |
| modul | `sgfix.js` | SG terpusat, metode tonase "Seperti Surpac", audit blok per poligon | selesai |
| node | `dig.pst.<…>` | hanya muncul pada keadaan tertentu (gcops_bm.js) | selesai |
| node | `fl.ortho` | hanya muncul pada keadaan tertentu (ortho2d_bm.js) | selesai |
| pintasan | `gcex_base.html : Backspace Enter Escape` | Backspace Enter Escape | selesai |
| pintasan | `gcex_base.html : Enter Escape z` | Enter Escape z | selesai |
| pintasan | `gcex_base.html : baris lain` | lihat penangan keydown di gcex_base.html | selesai |
| pintasan | `digman.js : baris lain` | lihat penangan keydown di digman.js | selesai |
| perintah | `dDraft` | fungsi di gcex_base.html | selesai |
| perintah | `mdSet` | fungsi di gcex_base.html | selesai |
| kendali | `mdSet(models)` | isian di gcex_base.html | selesai |
| kendali | `mdSet(pts)` | isian di gcex_base.html | selesai |
| kendali | `mdSet(str)` | isian di gcex_base.html | selesai |
| perintah | `mdStrToDig` | fungsi di gcex_base.html | selesai |
| perintah | `dbSet` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(wOn)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(wG)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(wSG)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(dbMode)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(bodyGap)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(rAttr)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbRSet` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `lyDestSet` | fungsi di gcex_base.html § komposit flitch: kadar tiap kolom XY | selesai |
| kendali | `dbSet(mmw)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(mmwMode)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(dbMin)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(chamf)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sfOff)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(dbClose)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(dbFill)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sfOn)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sfAttr)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sfCodes)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sxsAttr)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(sxsThr)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `dbSet(dbMat)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| kendali | `bxSet(snap)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| kendali | `dbSet(strD)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbPickT` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbStrSet` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbDel` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbEdStart` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbPickAll` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbDelSel` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbDelFlitch` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbUndoDel` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbPopClose` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbStrKelas` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbKelasBuka` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbEdUndo` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dbEdEnd` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `bxSGset` | fungsi di sgfix.js | selesai |
| kendali | `bxSGset(_x)` | isian di sgfix.js | selesai |
| perintah | `dbPop` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dgmSetMat` | fungsi di digman.js | selesai |
| perintah | `dbSNset` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `dgmToDb` | fungsi di digman.js | selesai |
| perintah | `afDirty2` | fungsi di flrev_bm.js | selesai |
| kendali | `dbSet(sfCol)` | isian di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| perintah | `afWarnaSemua` | fungsi di flrev_bm.js | selesai |
| perintah | `afSet` | fungsi di flrev_bm.js | selesai |
| perintah | `afDel` | fungsi di flrev_bm.js | selesai |
| kendali | `bxSGset(sgZero)` | isian di sgfix.js | selesai |
| kendali | `bxSGset(sgRep)` | isian di sgfix.js | selesai |
| perintah | `dbU` | fungsi di gcex_base.html § DIG BLOCK per FLITCH (otomatis + digit manual + running grad | selesai |
| bagian | `komposit flitch` | komposit flitch: kadar tiap kolom XY = rata-rata tertimbang tebal x SG dari semua blok di dalam flitch | selesai |
| bagian | `DIG BLOCK per FLITCH` | DIG BLOCK per FLITCH (otomatis + digit manual + running grade & tonnage) | selesai |

## Tahap 5

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `rep` | Laporan Grade × Tonnage | selesai |
| node | `rep.run` | Running grade & tonnage | selesai |
| panel | `BM / Dig block / rep` | BM / Dig block / rep | selesai |
| node | `rep.el` | Elemen laporan & kadar tonase | selesai |
| panel | `BM / Dig block / el` | BM / Dig block / el | selesai |
| node | `rep.unit` | Satuan elemen… | selesai |
| node | `rep.csv` | Tabel dig block flitch aktif (CSV) | selesai |
| node | `rep.day` | Ringkasan harian (flitch aktif) | selesai |
| menu | `rep.day > Buka ringkasan harian…` | Buka ringkasan harian… | selesai |
| menu | `rep.day > ↓ Export CSV` | ↓ Export CSV | selesai |
| menu | `rep.day > Export CSV` | Export CSV | selesai |
| node | `out` | Layout & Ekspor Dig Plan | selesai |
| node | `out.ly` | Layout & plot PDF | selesai |
| panel | `BM / Layout` | BM / Layout | selesai |
| node | `out.str` | Export STR / DXF (Surpac) | selesai |
| panel | `BM / Dig block / exp` | BM / Dig block / exp | selesai |
| node | `out.png` | Simpan gambar PNG | selesai |
| perintah | `lyAuditCsv` | Daftar setiap blok per poligon dengan perhitungan kedua metode | selesai |
| perintah | `SWN.imporSitusUI` | Pilih berkas .ssi dari Surpac (mis. styles situs atau .ssi sebuah stri | selesai |
| perintah | `dbExport` | Surpac STR binary: StringId, Y, X, Z (format sama dengan contoh) | selesai |
| perintah | `lyPanel` | Kembalikan semua nama ke templat | selesai |
| perintah | `LX.noteAdd` | + Catatan | selesai |
| perintah | `LX.posReset` | Kembalikan semua posisi | selesai |
| perintah | `lyPreview` | 👁 Pratinjau | selesai |
| perintah | `lyPdfGo` | ⇩ PDF | selesai |
| perintah | `lyCsv` | ⇩ Ringkasan tonase (CSV) | selesai |
| node | `rep.fl` | Per flitch (#) | selesai |
| node | `rep.fl.<rl>` | rep.fl.<rl> | selesai |
| node | `rep.fl.<rl>.<id>` | rep.fl.<rl>.<id> | selesai |
| node | `rep.all` | Rekap semua flitch (CSV) | selesai |
| modul | `gcops_bm.js` | ALAT HARIAN GRADE CONTROL — GC-Ex Block Model | selesai |
| modul | `layx_bm.js` | BM 0.24.87: pengayaan lembar Layout & Plot PDF (layx_bm.js) | selesai |
| modul | `strwarna_bm.js` | GC-Ex Block Model 0.24.94: SATU NOMOR STRING = SATU WARNA (STR & DXF) | selesai |
| perintah | `lySet` | fungsi di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(paper)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(orient)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(mode)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(gap)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(scale)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(grid)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(colMode)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(col)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| perintah | `lyShow` | fungsi di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(fh)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(top)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(bot)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(flMode)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(gAttr)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| kendali | `lySet(onlyPass)` | isian di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| perintah | `lySel` | fungsi di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| perintah | `lyNm` | fungsi di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| perintah | `lyFmt` | fungsi di gcex_base.html § LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| perintah | `GCO.qcClose` | fungsi di gcops_bm.js | selesai |
| perintah | `GCO.qcRun` | fungsi di gcops_bm.js | selesai |
| perintah | `GCO.qcCsv` | fungsi di gcops_bm.js | selesai |
| perintah | `GCO.dayClose` | fungsi di gcops_bm.js | selesai |
| perintah | `GCO.dayCsv` | fungsi di gcops_bm.js | selesai |
| perintah | `LX.set` | fungsi di layx_bm.js | selesai |
| kendali | `LX.set(lx)` | isian di layx_bm.js | selesai |
| perintah | `LX.noteSet` | fungsi di layx_bm.js | selesai |
| perintah | `LX.noteDel` | fungsi di layx_bm.js | selesai |
| perintah | `SWN.lupaSitus` | fungsi di strwarna_bm.js | selesai |
| bagian | `LAYOUT & PLOT PDF` | LAYOUT & PLOT PDF (dig plan / oreblock) | selesai |
| ekspor | `gcex_base.html : dgExport` | jendela simpan dari dgExport | selesai |
| ekspor | `gcex_base.html : lyPdfGo` | jendela simpan dari lyPdfGo | selesai |
| ekspor | `gcex_base.html : lyCsv` | jendela simpan dari lyCsv | selesai |
| ekspor | `gcex_base.html : dbExport` | jendela simpan dari dbExport | selesai |
| ekspor | `gcops_bm.js : row` | jendela simpan dari row | selesai |
| ekspor | `multiel.js : lyCsv` | jendela simpan dari lyCsv | selesai |
| ekspor | `sgfix.js : lyAuditCsv` | jendela simpan dari lyAuditCsv | selesai |
| ekspor | `strwarna_bm.js : denganSsi` | jendela simpan dari denganSsi | selesai |

## Tahap 6

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `am` | As-Mined | selesai |
| node | `am.1` | Setup register, model & kelas | selesai |
| panel | `AM / Setup` | AM / Setup | selesai |
| node | `am.2` | Sampel (collar / assay) | selesai |
| panel | `AM / Sampel` | AM / Sampel | selesai |
| node | `am.3` | Flitch, poligon, lantai & atap | selesai |
| panel | `AM / Poligon` | AM / Poligon | selesai |
| node | `am.4` | Parameter estimasi | selesai |
| panel | `AM / Parameter` | AM / Parameter | selesai |
| node | `reg` | Register & Laporan As-Mined | selesai |
| menu | `reg > Kirim register ke Excel…` | Kirim register ke Excel… | selesai |
| menu | `reg > Salin register ke Excel` | Salin register ke Excel | selesai |
| menu | `reg > Register (CSV)` | Register (CSV) | selesai |
| menu | `reg > Report rekonsiliasi (PDF)` | Report rekonsiliasi (PDF) | selesai |
| menu | `reg > Rekonsiliasi (CSV)` | Rekonsiliasi (CSV) | selesai |
| menu | `reg > Block model as-mined (.mdl)` | Block model as-mined (.mdl) | selesai |
| node | `reg.1` | Register poligon | selesai |
| panel | `AM / Register` | AM / Register | selesai |
| node | `reg.2` | Layout as-mined | selesai |
| panel | `AM / Layout` | AM / Layout | selesai |
| node | `reg.db` | Register untuk database (report harian & kunci) | selesai |
| panel | `AM / Register untuk database` | AM / Register untuk database | selesai |
| node | `reg.3d` | #D hasil kerja (dig block → as-mined) | selesai |
| menu | `reg.3d > Tampilkan / sembunyikan di #D` | Tampilkan / sembunyikan di #D | selesai |
| node | `reg.puz` | Rekap semua flitch | selesai |
| menu | `reg.puz > Hitung semua flitch` | Hitung semua flitch | selesai |
| node | `reg.exp` | Ekspor As-Mined | selesai |
| menu | `reg.exp > Report rekonsiliasi (PDF)` | Report rekonsiliasi (PDF) | selesai |
| menu | `reg.exp > Block model as-mined (.mdl)` | Block model as-mined (.mdl) | selesai |
| menu | `reg.exp > Sub-blok as-mined semua flitch (CSV)` | Sub-blok as-mined semua flitch (CSV) | selesai |
| menu | `reg.exp > Kirim register ke Excel…` | Kirim register ke Excel… | selesai |
| node | `reg.prd` | Laporan periode (mingguan / bulanan) | selesai |
| menu | `reg.prd > Buka laporan periode…` | Buka laporan periode… | selesai |
| menu | `reg.prd > Minggu ini` | Minggu ini | selesai |
| menu | `reg.prd > Minggu lalu` | Minggu lalu | selesai |
| menu | `reg.prd > Bulan ini` | Bulan ini | selesai |
| menu | `reg.prd > Bulan lalu` | Bulan lalu | selesai |
| menu | `reg.prd > Hitung flitch yang belum dihitung (#)` | Hitung flitch yang belum dihitung (#) | selesai |
| menu | `reg.prd > ↓ Export CSV` | ↓ Export CSV | selesai |
| perintah | `amApplyDef` | Terapkan pit, tanggal & shift default ke semua poligon flitch aktif | selesai |
| perintah | `amClsDel` | Hapus kelas | selesai |
| perintah | `amClsAdd` | + Kelas | selesai |
| perintah | `amDstDel` | × | selesai |
| perintah | `amDstAdd` | + Aturan tujuan | selesai |
| perintah | `AMN.pakaiKelas` | Samakan batas kelas As-Mined dengan aturan kelas di block model | selesai |
| perintah | `amUpSet` | File baru menggantikan seluruh data jenis itu | selesai |
| perintah | `amApply` | Terapkan flitch (buka Sayatan #D) | selesai |
| perintah | `amDig` | ✎ Digit poligon as-mined | selesai |
| perintah | `amBndFromDig` | Salin string tertutup dari menu Digitasi / dig block di flitch ini | selesai |
| perintah | `amLyPreview` | 👁 Pratinjau layout | selesai |
| perintah | `amLyPdf` | ⇩ Layout PDF | selesai |
| perintah | `amAuditCsv` | 🔍 Audit blok per poligon as-mined (CSV) | selesai |
| perintah | `amStr` | ⇩ String poligon (.str) | selesai |
| perintah | `amDxf` | Layer = String ID, warna = warna String ID | selesai |
| perintah | `amPdf` | ⇩ Report rekonsiliasi | selesai |
| perintah | `amCsv` | ⇩ Rekon CSV | selesai |
| perintah | `amCells` | ⇩ Sub-blok CSV | selesai |
| perintah | `amMdl` | Butuh block model resmi dari file .mdl dan hasil hitung | selesai |
| perintah | `amRun` | ⚙ Hitung flitch RL #–# | selesai |
| perintah | `amClearRes` | Buang sub-blok hasil hitung flitch aktif dari Sayatan #D / #D; poligon | selesai |
| perintah | `am3RunAll` | Jalankan as-mined untuk setiap flitch yang punya poligon | selesai |
| perintah | `am3Toggle` | ◫ Lihat #D hasil kerja | selesai |
| perintah | `AMN.zoom` | Dekatkan tampilan ke poligon as-mined flitch aktif (#D: kamera; plan # | selesai |
| perintah | `amRegCopy` | Salin kolom input A–H (tanpa header) untuk ditempel ke sheet register | selesai |
| perintah | `amRegCsv` | ⇩ Register CSV | selesai |
| menu | `fl.<rl> > Buka daftar poligon as-mined flitch ini` | Buka daftar poligon as-mined flitch ini | selesai |
| menu | `fl.<rl> > Hapus semua poligon as-mined di flitch ini…` | Hapus semua poligon as-mined di flitch ini… | selesai |
| menu | `fl.<rl>.db.<id> > Pindahkan ke As-Mined (jadikan poligon as-mined)…` | Pindahkan ke As-Mined (jadikan poligon as-mined)… | selesai |
| node | `fl.<rl>.am` | fl.<rl>.am | selesai |
| node | `fl.<rl>.am.<id>` | fl.<rl>.am.<id> | selesai |
| menu | `fl.<rl>.am.<id> > Buka di Register poligon as-mined` | Buka di Register poligon as-mined | selesai |
| menu | `fl.<rl>.am.<id> > Edit bentuk…` | Edit bentuk… | selesai |
| menu | `fl.<rl>.am.<id> > Hapus poligon as-mined…` | Hapus poligon as-mined… | selesai |
| menu | `dig.fl.<rl>.<id> > Pindahkan ke As-Mined (jadikan poligon as-mined)…` | Pindahkan ke As-Mined (jadikan poligon as-mined)… | selesai |
| node | `am.fl` | Per flitch (#) | selesai |
| node | `am.fl.<rl>` | am.fl.<rl> | selesai |
| node | `am.fl.<rl>.r` | am.fl.<rl>.r | selesai |
| node | `am.fl.<rl>.a` | am.fl.<rl>.a | selesai |
| menu | `am.fl.<rl>.a > Hapus semua poligon as-mined di flitch ini…` | Hapus semua poligon as-mined di flitch ini… | selesai |
| node | `am.fl.<rl>.<id>` | am.fl.<rl>.<id> | selesai |
| menu | `am.fl.<rl>.<id> > Buka di Register poligon as-mined` | Buka di Register poligon as-mined | selesai |
| menu | `am.fl.<rl>.<id> > Edit bentuk…` | Edit bentuk… | selesai |
| menu | `am.fl.<rl>.<id> > Hapus poligon as-mined…` | Hapus poligon as-mined… | selesai |
| node | `reg.fl` | Per flitch (#) | selesai |
| node | `reg.fl.<rl>` | reg.fl.<rl> | selesai |
| perintah | `amEdShape` | Edit bentuk poligon (geser / sisip / hapus titik) | selesai |
| perintah | `amBndDel` | Hapus poligon | selesai |
| perintah | `amPOpen` | VeinA_Simulasi_#_?_#DS_LG_? | selesai |
| modul | `am2.js` | AS-MINED v2: REGISTER POLIGON (selaras dig block & register Excel) | selesai |
| modul | `am3d.js` | GC-Ex Block Model 0.14: 3D hasil kerja & model as-mined gabungan (puzzle) | selesai |
| modul | `am_aman.js` | AS-MINED: digitasi aman & hapus poligon dari Project Tree (BM 0.24.116, pemilik 27-11-2026) | selesai |
| modul | `amedit.js` | GC-Ex Block Model 0.14: poligon as-mined bisa diedit langsung | selesai |
| modul | `amfloor.js` | AS-MINED: elevasi pick-up / boundary yang tidak rata & tidak tepat di RL flitch | selesai |
| modul | `amkunci.js` | GC-Ex Block Model 0.24.58: As-Mined — KUNCI TANGGAL-SHIFT, REPORT PER TANGGAL, TAMPALAN | selesai |
| modul | `amnyata.js` | AS-MINED: penyesuaian sesudah diuji dengan data nyata (GC-Ex Block Model 0.24.54) | selesai |
| modul | `amroof.js` | AS-MINED: ATAP (ROOF) dari pick-up survey | selesai |
| modul | `amups.js` | GC-Ex Block Model 0.14: sampel as-mined (channel & bor) — Ganti / Upsert / Append | selesai |
| modul | `mode_kerja.js` | mode_kerja.js — pindah mode Dig Block <-> As-Mined & tombol "Nol & simpan" (GC-Ex Block Model). | selesai |
| modul | `period_bm.js` | LAPORAN PERIODE (MINGGUAN / BULANAN) — GC-Ex Block Model | selesai |
| pintasan | `mode_kerja.js : 0 1 2` | 0 1 2 | selesai |
| perintah | `dgVis` | fungsi di gcex_base.html | selesai |
| perintah | `amSet` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amE` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amClearSet` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amFile` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amSetG` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| kendali | `amSet(dipNeg)` | isian di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amPanel` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amPtsClear` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amPtsFile` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amD` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amBndFile` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amBndOn` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| kendali | `amSet(mode)` | isian di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| kendali | `amSet(attr)` | isian di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amDel` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| kendali | `amSet(period)` | isian di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| perintah | `amRSet` | fungsi di am2.js | selesai |
| kendali | `amRSet(tpl)` | isian di am2.js | selesai |
| perintah | `amClsSet` | fungsi di am2.js | selesai |
| kendali | `amClsSet(ws)` | isian di am2.js | selesai |
| kendali | `amRSet(sxsLo)` | isian di am2.js | selesai |
| kendali | `amRSet(sxsThr)` | isian di am2.js | selesai |
| perintah | `amDstSet` | fungsi di am2.js | selesai |
| kendali | `amRSet(block)` | isian di am2.js | selesai |
| perintah | `AMN.vis` | fungsi di amnyata.js | selesai |
| perintah | `amPSet` | fungsi di am2.js | selesai |
| kendali | `amRSet(auto)` | isian di am2.js | selesai |
| kendali | `amRSet(lyBlk)` | isian di am2.js | selesai |
| kendali | `amRSet(lyPit)` | isian di am2.js | selesai |
| kendali | `amRSet(lyTopo)` | isian di am2.js | selesai |
| kendali | `amRSet(xlMode)` | isian di am2.js | selesai |
| perintah | `amXlPick` | fungsi di am2.js | selesai |
| perintah | `amXlPlan` | fungsi di am2.js | selesai |
| perintah | `amXlSend` | fungsi di am2.js | selesai |
| perintah | `am3Bm` | fungsi di am3d.js | selesai |
| perintah | `amColSet` | fungsi di amedit.js | selesai |
| perintah | `amDirty` | fungsi di gcex_base.html § Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| kendali | `amRSet(flDn)` | isian di am2.js | selesai |
| perintah | `amAuto` | fungsi di am2.js | selesai |
| kendali | `amRSet(flUp)` | isian di am2.js | selesai |
| kendali | `amRSet(flBuf)` | isian di am2.js | selesai |
| kendali | `amRSet(flCode)` | isian di am2.js | selesai |
| perintah | `AMK.set` | fungsi di amkunci.js | selesai |
| kendali | `AMK.set(mode)` | isian di amkunci.js | selesai |
| kendali | `AMK.set(shift)` | isian di amkunci.js | selesai |
| kendali | `AMK.set(date)` | isian di amkunci.js | selesai |
| kendali | `AMK.set(date2)` | isian di amkunci.js | selesai |
| perintah | `AMK.unlock` | fungsi di amkunci.js | selesai |
| perintah | `AMK.keXl` | fungsi di amkunci.js | selesai |
| perintah | `amRoofFile` | fungsi di amroof.js | selesai |
| perintah | `amRoofClear` | fungsi di amroof.js | selesai |
| kendali | `amRSet(roof)` | isian di am2.js | selesai |
| kendali | `amRSet(rfModel)` | isian di am2.js | selesai |
| kendali | `amRSet(rfStat)` | isian di am2.js | selesai |
| perintah | `PRD.isi` | fungsi di period_bm.js | selesai |
| perintah | `PRD.set` | fungsi di period_bm.js | selesai |
| kendali | `PRD.set(from)` | isian di period_bm.js | selesai |
| kendali | `PRD.set(to)` | isian di period_bm.js | selesai |
| kendali | `PRD.set(tgt)` | isian di period_bm.js | selesai |
| kendali | `PRD.set(tgtG)` | isian di period_bm.js | selesai |
| kendali | `PRD.set(prev)` | isian di period_bm.js | selesai |
| kendali | `PRD.set(tren)` | isian di period_bm.js | selesai |
| perintah | `PRD.close` | fungsi di period_bm.js | selesai |
| perintah | `PRD.run` | fungsi di period_bm.js | selesai |
| perintah | `PRD.csv` | fungsi di period_bm.js | selesai |
| perintah | `amBndAll` | fungsi di am2.js | selesai |
| bagian | `Model AS-MINED` | Model AS-MINED (rekonsiliasi bulanan) — menu khusus | selesai |
| ekspor | `gcex_base.html : amCsv` | jendela simpan dari amCsv | selesai |
| ekspor | `gcex_base.html : amCells` | jendela simpan dari amCells | selesai |
| ekspor | `am2.js : amLyPdf` | jendela simpan dari amLyPdf | selesai |
| ekspor | `am2.js : amRegCsv` | jendela simpan dari amRegCsv | selesai |
| ekspor | `am2.js : amStr` | jendela simpan dari amStr | selesai |
| ekspor | `am2.js : amAuditCsv` | jendela simpan dari amAuditCsv | selesai |
| ekspor | `amkunci.js : AMK.csv` | jendela simpan dari AMK.csv | selesai |
| ekspor | `period_bm.js : row` | jendela simpan dari row | selesai |
| ekspor | `strwarna_bm.js : amL` | jendela simpan dari amL | selesai |
| ekspor | `strwarna_bm.js : amDxf` | jendela simpan dari amDxf | selesai |
| rute | `/excel/register-write` | /excel/register-write | selesai |

## Tahap 7

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `sp.tp` | Topo × Pit (gabungan) | selesai |
| menu | `sp.tp > Gabungkan topografi × desain pit` | Gabungkan topografi × desain pit | selesai |
| menu | `sp.tp > Ekspor DTM + STR` | Ekspor DTM + STR | selesai |
| menu | `sp.tp > Garis kontur topografi & jenjang pit` | Garis kontur topografi & jenjang pit | selesai |
| menu | `sp.tp > Hapus permukaan gabungan` | Hapus permukaan gabungan | selesai |
| panel | `TP` | TP | selesai |
| menu | `bm > Laporan grade × tonase model (dalam constraint)` | Laporan grade × tonase model (dalam constraint) | selesai |
| menu | `bm > Ringkasan seluruh model per RL…` | Ringkasan seluruh model per RL… | selesai |
| node | `bm.rep` | Laporan model dalam constraint | selesai |
| panel | `Rep` | Rep | selesai |
| node | `bm.rep.1` | Atribut & ringkasan per RL | selesai |
| node | `bm.rep.2` | Constraint | selesai |
| node | `bm.rep.3` | Hasil grade × tonase | selesai |
| node | `rep.x` | Per desain pit & progres topo-ke-topo | selesai |
| menu | `rep.x > Laporan per desain pit` | Laporan per desain pit | selesai |
| menu | `rep.x > Progres penambangan topo-ke-topo` | Progres penambangan topo-ke-topo | selesai |
| menu | `rep.x > Hitung ulang` | Hitung ulang | selesai |
| menu | `rep.x > Export CSV hasil terakhir` | Export CSV hasil terakhir | selesai |
| node | `bm.rl` | Ringkasan seluruh model per RL | selesai |
| perintah | `bsOpen` | 📊 Ringkasan seluruh model per RL… | selesai |
| perintah | `TP.gabung` | ▲ Gabungkan topografi × desain pit | selesai |
| perintah | `TP.legSet` | Kecilkan | selesai |
| modul | `mdlsum.js` | ringkasan SELURUH block model per RL (dihitung backend dari cache, model besar) | selesai |
| modul | `rpbm.js` | GC-Ex Block Model: REPORTING BLOCK MODEL (grade × tonase dengan constraint) | selesai |
| modul | `rpmetode.js` | REPORTING BM: BANDINGKAN METODE TONASE (Surpac vs presisi GC-Ex) | selesai |
| modul | `rppit.js` | REPORTING: BEBERAPA DESAIN PIT & PROGRES TOPO-KE-TOPO | selesai |
| modul | `rpsfrac.js` | REPORTING BM: PROPORSI VOLUME BLOK TERHADAP PERMUKAAN (cara GC-Ex) | selesai |
| modul | `rpsub.js` | Blok INDUK octree dipecah ke sub-blok minimum (Reporting BM & ringkasan per RL) | selesai |
| modul | `topopit_bm.js` | GC-Ex Block Model 0.24.73 — TOPO × PIT, BATAS PERMUKAAN BLOK, BUKA ATAP, LEGENDA | selesai |
| kendali | `bxSubSet(mode)` | isian di rpsub.js | selesai |
| perintah | `bsClose` | fungsi di mdlsum.js | selesai |
| perintah | `bsRender` | fungsi di mdlsum.js | selesai |
| perintah | `bsRun` | fungsi di mdlsum.js | selesai |
| perintah | `bsCsv` | fungsi di mdlsum.js | selesai |
| perintah | `bsPilih` | fungsi di mdlsum.js | selesai |
| perintah | `bxSubSet` | fungsi di rpsub.js | selesai |
| perintah | `rpPanel` | fungsi di rpbm.js | selesai |
| perintah | `rpAtt` | fungsi di rpbm.js | selesai |
| perintah | `rpFlNow` | fungsi di rpbm.js | selesai |
| perintah | `rpSx` | fungsi di rpbm.js | selesai |
| perintah | `rpImpStr` | fungsi di rpbm.js | selesai |
| perintah | `rpRun` | fungsi di rpbm.js | selesai |
| perintah | `rpCsv` | fungsi di rpbm.js | selesai |
| perintah | `rpShow` | fungsi di rpbm.js | selesai |
| perintah | `RPX.open` | fungsi di rppit.js | selesai |
| perintah | `RPM.run` | fungsi di rpmetode.js | selesai |
| perintah | `RPM.csv` | fungsi di rpmetode.js | selesai |
| perintah | `RPM.open` | fungsi di rpmetode.js | selesai |
| perintah | `RPX.set` | fungsi di rppit.js | selesai |
| perintah | `RPX.pit` | fungsi di rppit.js | selesai |
| perintah | `RPX.pilihFile` | fungsi di rppit.js | selesai |
| kendali | `RPX.set(allAtt)` | isian di rppit.js | selesai |
| perintah | `RPX.run` | fungsi di rppit.js | selesai |
| perintah | `RPX.csv` | fungsi di rppit.js | selesai |
| perintah | `RPX.panel` | fungsi di rppit.js | selesai |
| perintah | `rpSet` | fungsi di rpbm.js | selesai |
| kendali | `rpSet(sfrac)` | isian di rpbm.js | selesai |
| kendali | `rpSet(sfN)` | isian di rpbm.js | selesai |
| perintah | `TP.box` | fungsi di topopit_bm.js | selesai |
| perintah | `TP.ekspor` | fungsi di topopit_bm.js | selesai |
| perintah | `TP.vis` | fungsi di topopit_bm.js | selesai |
| perintah | `TP.setGaris` | fungsi di topopit_bm.js | selesai |
| perintah | `TP.op` | fungsi di topopit_bm.js | selesai |
| kendali | `bxSet(tpB)` | isian di gcex_base.html § BLOCK MODEL (menu Block Model) | selesai |
| ekspor | `mdlsum.js : bsCsv` | jendela simpan dari bsCsv | selesai |
| ekspor | `rpbm.js : rpCsv` | jendela simpan dari rpCsv | selesai |
| ekspor | `rpmetode.js : tulis` | jendela simpan dari tulis | selesai |
| ekspor | `rppit.js : RPX.csv` | jendela simpan dari RPX.csv | selesai |

## Tahap 8

| Jenis | Id | Judul | Status |
|---|---|---|---|
| node | `sv` | Solid Vein Aktual (trial) | selesai |
| menu | `sv > Tambah periode…` | Tambah periode… | selesai |
| menu | `sv > Bangun solid periode aktif` | Bangun solid periode aktif | selesai |
| menu | `sv > + Tambah periode…` | + Tambah periode… | selesai |
| panel | `SV` | SV | selesai |
| node | `sv.+` | + + Tambah periode… | selesai |
| node | `sv.p.<periode>` | sv.p.<periode> | selesai |
| menu | `sv.p.<periode> > Lihat di #D (zoom ke vein)` | Lihat di #D (zoom ke vein) | selesai |
| menu | `sv.p.<periode> > Bangun solid` | Bangun solid | selesai |
| menu | `sv.p.<periode> > Export DTM + STR Surpac` | Export DTM + STR Surpac | selesai |
| menu | `sv.p.<periode> > Export DXF #DFACE` | Export DXF #DFACE | selesai |
| menu | `sv.p.<periode> > Export CSV volume` | Export CSV volume | selesai |
| menu | `sv.p.<periode> > Ganti nama…` | Ganti nama… | selesai |
| menu | `sv.p.<periode> > Hapus periode…` | Hapus periode… | selesai |
| node | `sv.p.<periode>.pts` | sv.p.<periode>.pts | selesai |
| node | `sv.p.<periode>.poly` | sv.p.<periode>.poly | selesai |
| menu | `sv.p.<periode>.poly > + Digit poligon di flitch kerja` | + Digit poligon di flitch kerja | selesai |
| node | `sv.p.<periode>.lv.<rl>` | sv.p.<periode>.lv.<rl> | selesai |
| node | `sv.p.<periode>.poly.+` | sv.p.<periode>.poly.+ | selesai |
| node | `sv.p.<periode>.par` | sv.p.<periode>.par | selesai |
| node | `sv.p.<periode>.rep` | sv.p.<periode>.rep | selesai |
| node | `sv.p.<periode>.res` | sv.p.<periode>.res | selesai |
| perintah | `SV.addPer` | Periode baru (mingguan / bulanan) | selesai |
| perintah | `SV.renPer` | Ganti nama | selesai |
| perintah | `SV.delPer` | Hapus periode | selesai |
| perintah | `SV.flApply` | ✓ Flitch kerja RL #–# di Sayatan #D | selesai |
| perintah | `SV.dig` | Digit poligon tertutup di plan flitch kerja Solid Vein (snap ke titik | selesai |
| perintah | `SV.dariTitikAtap` | Garis luar (alpha shape) dari titik pick-up ATAP di As-Mined, untuk fl | selesai |
| perintah | `SV.dariAM` | Salin poligon As-Mined aktif di flitch aktif menjadi poligon batas Sol | selesai |
| perintah | `SV.auto` | Usulan poligon untuk SEMUA file ber-flitch: garis luar gugus titik pic | selesai |
| perintah | `SV.goLv` | Buka flitch ini | selesai |
| perintah | `SV.edit` | Edit titik: geser (snap ke titik atap), sisip di tengah sisi, hapus ti | selesai |
| perintah | `SV.delPoly` | Hapus | selesai |
| perintah | `SV.lihat` | Poligon digambar di RL atas flitchnya; kamera #D didekatkan ke sana | selesai |
| perintah | `SV.run` | Bangun solid | selesai |
| modul | `manifold.js` | manifold-3d 3.5.4 (Apache License 2.0, https://github.com/elalish/manifold) -- boolean mesh untuk menyatukan s | selesai |
| modul | `mfbool.js` | BOOLEAN MESH (MFB) -- dipakai GC-Ex Drill Hole & GC-Ex Block Model | selesai |
| modul | `svbool_bm.js` | SOLID VEIN AKTUAL: SATUKAN PULAU (boolean union) -- GC-Ex Block Model 0.24.71 | selesai |
| modul | `svein_bm.js` | SOLID VEIN AKTUAL (trial) — GC-Ex Block Model | selesai |
| modul | `svrek_bm.js` | SOLID VEIN AKTUAL: REKONSILIASI DENGAN WIREFRAME MODEL -- GC-Ex Block Model 0.24.71 | selesai |
| node | `sv.p.<…>.isl.<…>` | hanya muncul pada keadaan tertentu (svein_bm.js) | selesai |
| perintah | `SVB.set` | fungsi di svbool_bm.js | selesai |
| perintah | `SV.report` | fungsi di svein_bm.js | selesai |
| perintah | `SV.repCopy` | fungsi di svein_bm.js | selesai |
| perintah | `SV.repCsv` | fungsi di svein_bm.js | selesai |
| perintah | `SV.selPer` | fungsi di svein_bm.js | selesai |
| perintah | `SV.per` | fungsi di svein_bm.js | selesai |
| perintah | `SV.dirty` | fungsi di svein_bm.js | selesai |
| perintah | `SV.import` | fungsi di svein_bm.js | selesai |
| perintah | `SV.clearPts` | fungsi di svein_bm.js | selesai |
| perintah | `SV.fileOn` | fungsi di svein_bm.js | selesai |
| perintah | `SV.files` | fungsi di svein_bm.js | selesai |
| perintah | `SV.setFl` | fungsi di svein_bm.js | selesai |
| perintah | `SV.delFile` | fungsi di svein_bm.js | selesai |
| perintah | `SV.setFilt` | fungsi di svein_bm.js | selesai |
| kendali | `SV.setFilt(z0)` | isian di svein_bm.js | selesai |
| kendali | `SV.setFilt(z1)` | isian di svein_bm.js | selesai |
| perintah | `SV.flSet` | fungsi di svein_bm.js | selesai |
| kendali | `SV.flSet(fh)` | isian di svein_bm.js | selesai |
| kendali | `SV.flSet(top)` | isian di svein_bm.js | selesai |
| kendali | `SV.flSet(bot)` | isian di svein_bm.js | selesai |
| perintah | `SV.setPar` | fungsi di svein_bm.js | selesai |
| kendali | `SV.setPar(aEdge)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(snap)` | isian di svein_bm.js | selesai |
| perintah | `SV.edDone` | fungsi di svein_bm.js | selesai |
| perintah | `SV.polyOn` | fungsi di svein_bm.js | selesai |
| kendali | `SV.setPar(dmax)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(method)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(zMode)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(rIdw)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(zTol)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(capPts)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(sg)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(gab)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(kum)` | isian di svein_bm.js | selesai |
| kendali | `SV.setPar(reg)` | isian di svein_bm.js | selesai |
| perintah | `SV.islVis` | fungsi di svein_bm.js | selesai |
| perintah | `SV.expDtm` | fungsi di svein_bm.js | selesai |
| perintah | `SV.expDxf` | fungsi di svein_bm.js | selesai |
| perintah | `SV.expCsv` | fungsi di svein_bm.js | selesai |
| perintah | `SVK.setMod` | fungsi di svrek_bm.js | selesai |
| perintah | `SVK.set` | fungsi di svrek_bm.js | selesai |
| kendali | `SVK.set(buf)` | isian di svrek_bm.js | selesai |
| perintah | `SVK.hitung` | fungsi di svrek_bm.js | selesai |
| perintah | `SVK.lihat` | fungsi di svrek_bm.js | selesai |
| perintah | `SVK.ekspor` | fungsi di svrek_bm.js | selesai |
| perintah | `SVK.csv` | fungsi di svrek_bm.js | selesai |
| ekspor | `svein_bm.js : SV.expDtm` | jendela simpan dari SV.expDtm | selesai |
| ekspor | `svein_bm.js : SV.expDxf` | jendela simpan dari SV.expDxf | selesai |
| ekspor | `svein_bm.js : SV.expCsv` | jendela simpan dari SV.expCsv | selesai |
| ekspor | `svein_bm.js : SV.repCsv` | jendela simpan dari SV.repCsv | selesai |
| ekspor | `svrek_bm.js : SVK.ekspor` | jendela simpan dari SVK.ekspor | selesai |
| ekspor | `svrek_bm.js : SVK.csv` | jendela simpan dari SVK.csv | selesai |

## Tahap 9

| Jenis | Id | Judul | Status |
|---|---|---|---|
| perintah | `dmMenu` | Demo | selesai |
| perintah | `dmStart` | ▶ Tur lengkap | selesai |
| perintah | `dmStartRec` | ● Tur lengkap + rekam video | selesai |
| perintah | `uiTab` | Data | selesai |
| perintah | `uiSide` | Sembunyikan / tampilkan panel | selesai |
| perintah | `uiStats` | Ringkasan ▾ | selesai |
| perintah | `dmPrev` | Sebelumnya | selesai |
| perintah | `dmToggle` |  | selesai |
| perintah | `dmNext` | Berikutnya | selesai |
| perintah | `dmStop` | ■ Stop | selesai |
| modul | `bahasa.js` | bahasa.js — pemilih bahasa antarmuka GC-Ex (Block Model + Drillhole), tahap 1: menu, tombol, judul panel, labe | selesai |
| modul | `bahasa_kamus.js` | DIBUAT OTOMATIS oleh tools/bahasa/buat_kamus.py dari web-src/bahasa/kamus.tsv - jangan diedit langsung. | selesai |
| modul | `brand.css` | GC-Ex 0.19: identitas visual bersama (selaras DB-Ex) | selesai |
| modul | `demodata.js` | DATA LATIHAN BAWAAN UNTUK TOMBOL DEMO | selesai |
| modul | `demohalus.js` | GC-Ex (BM 0.24.104 / DH 0.24.107): DEMO SEHALUS VIDEO TANGKAPAN LAYAR | selesai |
| modul | `demox.js` | TOMBOL DEMO: URUTAN TUTORIAL, TEKS PENDEK, TEMPO LEBIH CEPAT | selesai |
| modul | `desk_dense.css` | GC-Ex: jarak rapat (padding / margin) — dipakai GC-Ex Block Model & GC-Ex Drillhole | selesai |
| modul | `desk_skin.css` | GC-Ex: kulit desktop (dipakai GC-Ex Block Model & GC-Ex Drillhole) | selesai |
| modul | `desk_text.js` | GC-Ex Desktop: teks antarmuka tanpa istilah "browser" | selesai |
| modul | `guide.js` | GC-Ex: panduan langkah (GC-Ex Block Model & GC-Ex Drillhole) | selesai |
| modul | `keluarga_bm.css` | GC-Ex Block Model 0.24.108: palet "Keluarga GC-Ex" (disetujui pemilik 17 Nov 2026) | selesai |
| modul | `popout.js` | GC-Ex (Block Model 0.24.60+ / Drillhole 0.24.63+): BAGIAN PANEL → JENDELA POP-UP | selesai |
| modul | `ptree.js` | GC-Ex: PROJECT TREE (dipakai GC-Ex Block Model & GC-Ex Drillhole) | selesai |
| modul | `ptree_bm.js` | GC-Ex Block Model: isi PROJECT TREE (urut langkah kerja grade control) | selesai |
| modul | `rata_panel.js` | Perataan panel PROPERTI yang adaptif (BM 0.24.116, pemilik 27-11-2026) | selesai |
| modul | `shell_bm.js` | GC-Ex Block Model 0.24.78: shell ala Ore Works (tahap 1 + 2) | selesai |
| modul | `skin_bm.js` | GC-Ex Block Model 0.24.74 — TEMA "RASA SOFTWARE" TAHAP 1: PROJECT TREE & PANEL PROPERTI | selesai |
| modul | `skin_bm_solid.css` | GC-Ex Block Model: tampilan PADAT (tanpa transparansi / gradasi pudar) | selesai |
| modul | `theme_earthy.css` | GC-Ex Block Model: tema EARTHY (membumi & redup) + tipografi UI sistem | selesai |
| modul | `tutup.js` | GC-Ex (BM 0.24.103 / DH 0.24.106): KOTAK MELAYANG BISA DITUTUP + TEKS PENJELAS DIRINGKAS | selesai |
| modul | `ui19.js` | GC-Ex 0.19: perbaikan UI bersama (Block Model & Drillhole Ultimate) | selesai |
| modul | `ui_layer.js` | UI SERAGAM GC-Ex (diselaraskan dengan GC-Ex Drillhole Ultimate) | selesai |
| pintasan | `gcex_base.html : ArrowLeft ArrowRight Escape Spasi` | ArrowLeft ArrowRight Escape Spasi | selesai |
| pintasan | `guide.js : Escape` | Escape | selesai |
| pintasan | `ptree.js : Enter Escape` | Enter Escape | selesai |
| pintasan | `ptree.js : ArrowDown ArrowLeft ArrowRight ArrowUp ContextMenu F10 F2 Spasi` | ArrowDown ArrowLeft ArrowRight ArrowUp ContextMenu F10 F2 Spasi | selesai |
| pintasan | `ptree.js : Escape` | Escape | selesai |
| pintasan | `shell_bm.js : Escape` | Escape | selesai |
| perintah | `dmClick` | fungsi di gcex_base.html | selesai |
| perintah | `dmSpd` | fungsi di gcex_base.html | selesai |
| perintah | `PT.select` | fungsi di popout.js | selesai |
| perintah | `DLAT.muat` | fungsi di demodata.js | selesai |
| perintah | `POP.set` | fungsi di popout.js | selesai |
| perintah | `lyrState` | fungsi di ui_layer.js | selesai |
| perintah | `lyrSet` | fungsi di ui_layer.js | selesai |
| perintah | `lyrPreset` | fungsi di ui_layer.js | selesai |
| bagian | `Demo GC-Ex Block Model` | Demo GC-Ex Block Model (tur langkah demi langkah, 5 fps, rekam video) | selesai |
| ekspor | `gcex_base.html : rec.onstop` | jendela simpan dari rec.onstop | selesai |

## Di luar cakupan

| Jenis | Id | Judul | Status |
|---|---|---|---|
| menu | `ref > Titik survey (CSV)…` | [impor database bor, di luar cakupan] Titik survey (CSV)… | belum |
| perintah | `gsToggle` | [tombolnya disembunyikan di HTML 0.24.127] Geostatistik | belum |
| perintah | `autoQ` | [tombolnya disembunyikan di HTML 0.24.127] Auto kuartil | belum |
| perintah | `trajMode` | [tombolnya disembunyikan di HTML 0.24.127] Grade | belum |
| perintah | `geoReset` | [tombolnya disembunyikan di HTML 0.24.127] Reset warna | belum |
| perintah | `plTool` | [tombolnya disembunyikan di HTML 0.24.127] Titik | belum |
| perintah | `plImport` | [tombolnya disembunyikan di HTML 0.24.127] Impor CSV | belum |
| perintah | `plApplyAll` | [tombolnya disembunyikan di HTML 0.24.127] Terapkan Azimuth, Dip, Depth dan elevasi di atas ke semua titik | belum |
| perintah | `plRenum` | [tombolnya disembunyikan di HTML 0.24.127] Nomori ulang | belum |
| perintah | `plClear` | [tombolnya disembunyikan di HTML 0.24.127] Hapus semua | belum |
| perintah | `plExport` | [tombolnya disembunyikan di HTML 0.24.127] ⇩ Export CSV plan bor | belum |
| perintah | `gsRun` | [tombolnya disembunyikan di HTML 0.24.127] ↻ Hitung | belum |
| perintah | `gsTab` | [tombolnya disembunyikan di HTML 0.24.127] Statistik | belum |
| perintah | `gsCsvComp` | [tombolnya disembunyikan di HTML 0.24.127] Unduh komposit (CSV) | belum |
| perintah | `gsCsvVar` | [tombolnya disembunyikan di HTML 0.24.127] Unduh variogram (CSV) | belum |
| perintah | `gsFitAuto` | [tombolnya disembunyikan di HTML 0.24.127] Auto-fit ulang | belum |
| perintah | `gsCopy` | [tombolnya disembunyikan di HTML 0.24.127] Salin teks | belum |
| perintah | `gsTxt` | [tombolnya disembunyikan di HTML 0.24.127] Unduh .txt | belum |
| perintah | `gsSave` | [tombolnya disembunyikan di HTML 0.24.127] + Simpan ke Perbandingan | belum |
| perintah | `okRun` | [tombolnya disembunyikan di HTML 0.24.127] Jalankan estimasi OK | belum |
| perintah | `bmCsv` | [tombolnya disembunyikan di HTML 0.24.127] Unduh block model (CSV) | belum |
| perintah | `knaRun` | [tombolnya disembunyikan di HTML 0.24.127] Jalankan KNA | belum |
| perintah | `gsCsvCmp` | [tombolnya disembunyikan di HTML 0.24.127] Unduh CSV | belum |
| perintah | `gsDraw` | [tombolnya disembunyikan di HTML 0.24.127] Kosongkan | belum |
| perintah | `SA.slotClear` | [impor database bor, di luar cakupan] Hapus | belum |
| modul | `plotly.js` | [pustaka grafik peramban, diganti egui/wgpu] ! For license information please see plotly.min.js.LICENSE.txt | belum |
| perintah | `benchChanged` | fungsi di gcex_base.html | belum |
| perintah | `geoChanged` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `domAttrChanged` | fungsi di gcex_base.html | belum |
| perintah | `plSave` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `plDef` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `plRead` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `plRefresh` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `gsEdit` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `SA.slotFile` | [impor database bor, di luar cakupan] fungsi di gcex_base.html § database: deteksi peran tabel | belum |
| kendali | `SA.slotFile(collar)` | [impor database bor, di luar cakupan] isian di gcex_base.html § database: deteksi peran tabel | belum |
| perintah | `SA.roleChanged` | [impor database bor, di luar cakupan] fungsi di gcex_base.html § database: deteksi peran tabel | belum |
| kendali | `SA.slotFile(survey)` | [impor database bor, di luar cakupan] isian di gcex_base.html § database: deteksi peran tabel | belum |
| kendali | `SA.slotFile(assay)` | [impor database bor, di luar cakupan] isian di gcex_base.html § database: deteksi peran tabel | belum |
| kendali | `SA.slotFile(geo)` | [impor database bor, di luar cakupan] isian di gcex_base.html § database: deteksi peran tabel | belum |
| perintah | `SA.preview` | fungsi di gcex_base.html § susun data viewer (sama dengan modul VBA) | belum |
| perintah | `SA.bmPick` | [impor database bor, di luar cakupan] fungsi di gcex_base.html § data spasial | belum |
| perintah | `SA.addPlotly` | [pustaka grafik peramban, diganti egui/wgpu] fungsi di gcex_base.html § Plotly | belum |
| perintah | `SA.saveStandalone` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html § Plotly | belum |
| perintah | `geoSet` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `domSet` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `domAll` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `knaApply` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `plEdit` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `plDel` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| perintah | `SA.mapChanged` | [impor database bor, di luar cakupan] fungsi di gcex_base.html § database: deteksi peran tabel | belum |
| perintah | `SA.tog` | [impor database bor, di luar cakupan] fungsi di gcex_base.html § database: deteksi peran tabel | belum |
| perintah | `plNameEx` | [tombolnya disembunyikan di HTML 0.24.127] fungsi di gcex_base.html | belum |
| bagian | `database` | [impor database bor, di luar cakupan] database: deteksi peran tabel | belum |
| bagian | `model vein / solid & titik survey` | [impor database bor, di luar cakupan] model vein / solid & titik survey | belum |
| bagian | `Plotly` | [pustaka grafik peramban, diganti egui/wgpu] Plotly | belum |
| ekspor | `gcex_base.html : bmCsv` | [tombolnya disembunyikan di HTML 0.24.127] jendela simpan dari bmCsv | belum |
| ekspor | `gcex_base.html : gsTxt` | [tombolnya disembunyikan di HTML 0.24.127] jendela simpan dari gsTxt | belum |
| ekspor | `gcex_base.html : gsCsvComp` | [tombolnya disembunyikan di HTML 0.24.127] jendela simpan dari gsCsvComp | belum |
| ekspor | `gcex_base.html : gsCsvVar` | [tombolnya disembunyikan di HTML 0.24.127] jendela simpan dari gsCsvVar | belum |
| ekspor | `gcex_base.html : gsCsvCmp` | [tombolnya disembunyikan di HTML 0.24.127] jendela simpan dari gsCsvCmp | belum |
