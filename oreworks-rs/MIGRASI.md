# Peta migrasi Ore Works HTML → Rust

Acuan: `app-ow/index.html` (Ore Works 0.40.2). Setiap modul diport dengan uji paritas terhadap
fungsi HTML-nya (CSV / berkas sintetis, angka sama ≤ 1e-9) dan berkas hasil Rust harus terbuka
di HTML tanpa galat. Centang = sudah ada di versi Rust.

## Sudah

- [x] Buka `.owproj` (semua bagian, biner, deflate), viewer 3D wgpu, Project tree, Properti
- [x] Ortofoto (tampil), kampanye (filter), struktur, pemetaan, titik pick-up, Arsip GIS (tampil)
- [x] Penampang, Peta level, Belah 3D | Penampang, Tabel atribut
- [x] Simpan / Simpan sebagai (tambal bagian), Project baru
- [x] Impor permukaan STR (teks / biner) / DXF
- [x] Impor data bor CSV + desurvey, kampanye saat impor, channel / trench ke Pemetaan
- [x] 5a: topografi berkas besar (`topoStream`), aturan bawaan + kontur (`sfBuild` / `konturTIN`), Delaunator v5,
      gabung topografi periode, impor ortofoto (world file, batas manual, GeoTIFF), panel ortofoto (sunting / hapus)
- [x] 5c-1: filter lubang bor (Hole_ID, bench, RL, intercept ore, kadar, di bawah topografi, cakupan kampanye),
      jadikan kampanye, kelola kampanye (tambah / ubah / bekukan / hapus / gabung / aturan awalan), warna collar
- [x] 5c-2: ekspor data bor terfilter & ekspor kampanye (CSV, paritas `f2exp`)
- [x] 5c-3: filter geologi, di dalam desain pit, area poligon (`F2`)
- [x] 5c-4: komposit sampel (`KM`)
- [x] 5c-5: tampilan lubang (bentuk lubang / collar, trajektori, collar, label Hole ID)
- [x] 5c-6: log geologi, label kadar & komposit di penampang
- [x] 5c-7: pemetaan kategori kolom impor & validasi (`vgGuess` / `vgCheck`)
- [x] 5c-8: editor tabel bor (Validasi & edit tabel, ekspor, proses / bangun ulang dataset)
- [x] 5c-9: buka / simpan `.gcv.json` (format lama)
- [x] 5c-10: sisa kampanye (pindah lubang, ubah jenis, aturan awalan data lama, warna kolom collar)
- [x] 5b: impor wireframe .msh / .dtm + .str / .obj / .dxf, panel wireframe (warna, opasitas, domain, analisis,
      ganti berkas, hapus)

## Berikutnya (urutan kerja)

### 5a. Permukaan & ortofoto
- [x] Impor topografi bertahap berkas besar (`topoStream`: potong ke area bor, penjarangan)
- [x] Gabung topografi (periode)
- [x] Impor ortofoto JPG / PNG + world file, batas manual, GeoTIFF
- [x] Kualitas ortofoto **Tajam** (tile 1.024 px dari GeoTIFF asli saat kamera mendekat, maks 48 tile; GeoTIFF asli
      diingat per sesi, tombol "Sambungkan GeoTIFF asli…")
- [x] Hover RL string, tampil garis string / sisi segitiga DTM (menu Tampilan)

### 5b. Wireframe
- [x] Impor .msh (Leapfrog), .dtm + .str (Surpac), .obj, DXF 3DFACE, nama domain
- [x] Daftar wireframe, hapus / perbarui
- [x] Tampil sisi segitiga semua wireframe (centang `wie`, menu Tampilan)

### 5c. Data bor lanjutan
- [x] Panel Filter (Hole_ID, bench, RL collar, intercept, kadar, di bawah topografi) + jadikan kampanye
- [x] Kelola kampanye (+ kampanye, aturan awalan, gabung), warna kepala collar
- [x] 5c-10: pindahkan lubang ke kampanye (`kpPindahDlg`), ubah jenis kampanye berisi lubang, aturan awalan untuk
      data lama, warna collar menurut kolom collar
- [x] Filter kadar untuk unsur selain Au (`gfe` = kolom assay) di 3D dan ekspor terfilter
- [x] 5c-2: ekspor data bor terfilter (Collar / Survey / Assay / Geologi CSV) + ekspor kampanye sebagai dataset (⇩)
- [x] 5c-3: filter geologi (kolom + kode), hanya di dalam desain pit, poligon filter (gambar di 3D, impor DXF / CSV / STR,
      ekspor DXF + CSV), disimpan di `filter2`
- [x] 5c-4: komposit sampel (economic composite Basic, set tersimpan, pratinjau, ekspor CSV, 3D)
- [x] 5c-5: Tampilan lubang (bentuk lubang / collar, trajektori, collar, label Hole ID), disimpan di `ui`
- [x] 5c-6: Log geologi penampang (kiri / kanan, label, lebar, legenda, hover), label kadar, komposit di penampang
- [x] Komposit di Studio (5h-8: sumber snap Kontak bor = batas ore set komposit aktif)
- [x] 5c-7: pemetaan kategori kolom impor (templat), validasi slot impor, `gcat` / `raw` dataset
- [x] 5c-8: Editor tabel bor (grid sel bermasalah, sunting, ekspor, proses / bangun ulang dataset, `GantiItem`)
- [x] 5c-9: Buka / simpan `.gcv.json` (paket zona `bawaan` belum)

### 5d. Plan bor
- [x] Impor CSV plan, plan baru, editor plan, parameter titik, elevasi dari topografi
- [x] Buat titik di 3D (titik / garis / grid), nomori ulang, jarak min. ke lubang lama
- [x] Ekspor CSV
- [x] Usulan dari potensi terbuka (tab Potensi terbuka → Plan bor)

### 5e. Struktur
- [x] Tambah titik struktur, impor / ekspor CSV titik struktur
- [x] Gambar bidang di 3D, impor .str / .dxf / .msh / .dtm, ekspor .str / .dxf / CSV
- [x] Jejak dari pemetaan (Jadikan / Perbarui bidang, Jadikan semua bidang)
- [x] Usulan dari log bor (Interpretasi struktur di Analisis)

### 5f. Pemetaan lapangan
- [x] Impor pick-up (.csv / .txt / .str) + pemeriksaan otomatis
- [x] Impor DXF pemetaan (garis per layer, grab Au, strike-dip)
- [x] Digitasi 3D, formulir atribut, edit verteks, drape
- [x] Ekspor: channel → CSV bor / dataset, grab CSV, fitur CSV, .str
- [x] Arsip GIS: SHP / DBF / ZIP / MapInfo .TAB impor & ekspor
- [x] Georeferensi gambar (peta / penampang geofisika) — masuk Arsip GIS

### 5g. Analisis
- [x] 5g-1…5: Dashboard geokimia, domain, ringkasan, profil vertikal, long section, profil strike (Ore Geometry Lite)
- [x] Envelope adaptif (RBF), pertemuan vein, zona belum teruji GC
- [x] 5g-6/7: Potensi terbuka & target usulan bor (→ Plan bor), interpretasi struktur (Terima / Tolak usulan)
- [x] Batas oksidasi per lubang (dasar oksida / puncak sulfida + lapisan 3D)
- [x] 5g-8: Peta level (kadar anisotropik, arsir alterasi, garis tengah domain, kontur, plan, pergeseran struktur)
- [x] 5g-9: Unsur aktif (toolbar & Analisis): warna lubang + legenda, penampang, long section, envelope, peta level

### 5h. Studio Pemodelan
- [x] Digitasi string penampang (V / D / I / X / T / B / C / M), snap, Intip 3D, mode level
- [x] Solid, union, ekspor .str / .dxf / .obj
- [x] Studio Implisit — Vein (RBF): domain, flag, string HW / FW, cabang + union, serap / eksak, ekspor
- [x] Studio Implisit — Stratified / Laterit: profil lapisan + preset, kontak, permukaan IDW, solid per lapisan, laporan
- [x] Info solid (kerapatan, saran Level, union terpisah + perpanjang), intercept miring, sorot ujung
- [x] Sumber snap Kontak bor (assay / log geologi / komposit), setelan awal pemula, Shift+klik = Level,
      panel Lapisan & Intip 3D digeser
- [x] Tombol "✎ Sayatan" di Studio (5j-3); Demo Studio terpandu (5j-5, tombol ▶ Demo di kepala Studio)

### 5i. Layout peta
- [x] Layout PNG / PDF (kertas A4 / A3 lanskap / potret, skala tetap / pas, kontur + label, inset lokasi, ≤ 3 inset
      detail, grid garis / tanda + / tepi, panah utara, batang skala, legenda berkelompok, kop peta + logo, tabel tanda
      tangan); pratinjau interaktif (zoom, geser, seret inset, gambar kotak detail); pengaturan di `ui.fl`

### 5j. Umum
- [x] 5j-1: Tema (Terang / Gelap / Kontras tinggi + Gelap ringkas seperti Pit Shell Optimization) + warna aksen, `pref.json`
- [x] 5j-2: Bahasa antarmuka (KAMUS HTML: ID / EN-US / EN-GB / ES / SU) lewat kait terjemahan egui
- [x] 5j-3: Slicing 2D / 3D (Potong 3D = bidang potong di shader, tarik garis sayatan / klik = Level, semua penampang
      tersimpan di 3D, ✎ Sayatan dari Studio)
- [x] 5j-4: Batal / Ulangi penghapusan (titik & bidang struktur, fitur, pick-up; Ctrl+Z / Ctrl+Y, tombol status bar),
      hover lubang / collar / titik struktur / fitur / RL permukaan, menu klik kanan objek 3D
- [x] 5j-5: Demo terpandu Studio (paket data simulasi HTML tertanam, 4 sistem vein, jam virtual, jeda / lompat /
      kecepatan / Stop)

### 5k. Modul HTML 0.34–0.38 yang belum tercatat di peta awal
- [x] Studio Pemetaan (F8): meja gambar plan 2D, latar & lapisan, RL dari topografi, alat 1–8, pilih / seret titik,
      garis dinding (W) & digit di muka dinding (`studio_peta.rs`, `ui_studio_peta.rs`, tab "Studio Pemetaan")
- [x] Project Tree ala Leapfrog: folder (bersarang), pindahkan objek, folder aktif (Analisis / Studio), klik kanan
      objek: Ganti nama, Properti, Pindahkan, Ekspor (solid & wireframe: DXF 3DFACE / OBJ / STR + DTM), Hapus
      (`pohon.rs`, `ui_folder.rs`; bagian `pohon` = HTML `st.pohon`)
- [x] UI/UX 0.38: skala tampilan 80–150 % (Ctrl + / − / 0, menu Tampilan, tersimpan di preferensi), maksimalkan viewport
      (Ctrl+Shift+F, tombol ⛶ di bilah tab), mode presentasi (Ctrl+Shift+P, Esc keluar) — `ui_tampil.rs`. Navigasi menu
      dengan keyboard memakai bawaan egui.
- [x] Demo Implisit (▶ Implisit per sistem vein; sistem "Bercabang vertikal (Y)" memakai skenario khusus HTML `skSplay`:
      flag VY1–3 → satu domain, bangun dari kontak bor, digit string tertutup Y per penampang, lajur otomatis + union),
      Demo Studio Pemetaan, Demo Analisis & folder Project Tree (`demo_peta.rs`, `ui_demo_peta.rs`; menu Bantuan → Demo terpandu;
      `OW_DEMO=<k>` / `<k>:imp` = HTML `?demo=<k>&mode=imp`). Langkah memakai aksi aplikasi langsung, tanpa kursor tiruan.
- [x] Demo berkursor (video demonstrasi): mesin kursor manusia + injeksi input egui asli (`kursor.rs`, `ui_kursor.rs`),
      naskah `naskah.rs` (eksplisit, implisit, Analisis), perekam bingkai-tetap `ui_rekam.rs` (`OW_REKAM`, ffmpeg).
