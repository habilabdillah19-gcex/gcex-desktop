# Blok di batas permukaan (topografi dan desain)

## 1. Masalahnya

Permukaan topografi atau desain pit memotong blok secara miring. Sebagian blok di dalam, sebagian di luar. Ada empat cara menghitungnya:

| Kode | Cara | Volume blok yang terpotong | Dipakai untuk |
|---|---|---|---|
| **M1** | Blok dipecah ke **sub-blok minimum**; tiap sub-blok dinilai dari **titik pusatnya** | kelipatan sub-blok minimum | Bawaan. Dugaan aturan constraint biasa Surpac |
| M2 | Blok utuh dinilai dari pusatnya, induk tidak dipecah | 0% atau 100% | **Salah** untuk model octree. Ini kesalahan lama GC-Ex |
| M3 | Dari sub-blok minimum dipecah lagi 2ᵖ per sumbu, lalu dihitung berapa sel yang di dalam | persentase | Dugaan aturan *partial percentage* Surpac, ketelitian p |
| M4 | Volume sebenarnya | persentase eksak | Pembanding; didekati "cara GC-Ex" (kolom n × n, selang Z dihitung langsung) |

Sebab selisihnya: M1 membulatkan setiap sub-blok ke dalam atau ke luar. Pada permukaan luas, kelebihan dan kekurangan saling
menghapus; pada volume kecil atau permukaan landai yang sejajar bidang blok, tidak.

## 2. Seberapa besar (uji C, data rekaan)

Batas: di bawah topografi **dan** di atas desain pit. Sub-blok minimum 5 × 5 × 2,5 m.

| Cara | Volume (m³) | Tonase (t) | au (g/t) | Selisih volume dari M4 |
|---|---:|---:|---:|---:|
| M1 pusat sub-blok minimum | 56.312,50 | 157.216,25 | 2,8290 | −2,7% |
| M2 blok utuh | 55.562,50 | 155.123,75 | 2,8219 | −4,0% |
| M3 p = 1 | 57.062,50 | 159.110,23 | 2,8105 | −1,4% |
| M3 p = 2 | 58.354,49 | 162.645,85 | 2,8068 | +0,8% |
| M3 p = 3 | 57.626,59 | 160.669,36 | 2,8112 | −0,5% |
| **M4 sebenarnya** | **57.895,28** | **161.397,35** | **2,8094** | 0 |

Block Model 0.24.128 dan 0.24.132: cara Surpac = M1 persis; cara GC-Ex 4 × 4 = 57.898,26 m³ dan 8 × 8 = 57.895,45 m³ (selisih dari M4 di bawah 0,01%).
Semua angka (S1 sampai S5) ada di `uji_emas/permukaan/jawaban_permukaan.json`.

## 3. Yang diketahui tentang Surpac, dan sumbernya

Halaman aslinya tidak bisa saya buka. Yang saya punya hanya cuplikan hasil pencarian dari buku latihan *Surpac Block Modelling*.
Anggap ini **petunjuk, bukan bukti**:

- Constraint biasa: blok dipecah sampai ukuran minimum, lalu pusatnya diuji. Blok yang sebagian di atas DTM tetap masuk bila pusatnya di bawah.
- *Partial percentage*: dipecah lebih halus menurut faktor ketelitian 1 sampai 5, dihitung, lalu disimpan sebagai atribut persen.
- **Tidak diketahui:** berapa pecahan per tingkat ketelitian (2ᵖ per sumbu hanyalah dugaan), dan pengaruh pilihan *volume adjustment* serta
  *keep blocks partially in the constraint*.

Sumber: [Block Modelling](https://www.scribd.com/document/672258436/Block-Modelling),
[Surpac Block Modelling](https://www.scribd.com/document/374289162/Surpac-Block-Modelling),
[partial percentages (GEOVIA)](https://3dswym.3dexperience.3ds.com/post/geovia-user-community/minesched-tip-improving-accuracy-with-partial-percentages_l6AwdEyFRTe3ZvbEbFbz6A).

**Penentunya uji C di Surpac Anda** (`Uji_Surpac_C_dan_D.zip`, sudah dikirim ke pemilik; tidak ada di repo). Bila laporan S1 sampai S5 = M1 dan S2-p1/p2/p3 = M3, dugaan di atas benar.
Bila tidak, aturan di aplikasi harus mengikuti angka Surpac, bukan sebaliknya.

## 4. Empat kelemahan versi lama, sudah diperbaiki di Block Model 0.24.132 dan native 0.15.0

| Butir | Dulu | Sekarang | Bukti (lama → baru) |
|---|---|---|---|
| 4a | Ukuran minimum = blok terkecil yang **termuat**. Bila hanya blok induk yang termuat, induk tidak dipecah | Urutan di bawah | S4: 24.000 → 24.750 m³ |
| 4b | Ketinggian permukaan disimpan per 0,5 m | Dibaca di koordinat pusat kolom sebenarnya | sub-blok 0,25 m: 584,375 → 590,938 m³ |
| 4c | Saat membaca `.mdl` sebagian, induk dibuang bila **pusatnya** di luar area | Dipertahankan bila **kotaknya** menyentuh area; dipotong tepat di laporan | induk 48 m di tepi area |
| 4d | Induk > 65.536 sub-blok dibagi lebih kasar | Dihitung per kolom XY, tanpa batas itu | 80.118 → 80.103,25 m³ |

**Ukuran sub-blok minimum**, menurut urutan (panel *Block Model › Sub-blok minimum*, pilihan "Otomatis"):
1. isian pemakai, bila dipilih "Isi sendiri";
2. header `.mdl`: ukuran akar ÷ 2ᴸ;
3. blok terkecil di **seluruh berkas**, dicatat saat membaca, sebelum filter;
4. blok terkecil di model (impor CSV).

Bila header lebih kecil dari blok terkecil di berkas, panel dan laporan menulis **PERHATIAN** dengan kedua angka, dan pemakai bisa memilih salah satunya.
Pilihan ikut tersimpan di proyek; nilai dan sumbernya tercetak di laporan, CSV, dan Ringkasan per RL.
Header memuat tiga angka: 1, tingkat blok pengguna, dan L. Pada berkas asli Surpac yang pernah diperiksa isinya 1/10/10 dan 1/11/12; pada yang kedua
sub-blok satu tingkat lebih halus daripada blok pengguna. Bila L tidak masuk akal, dipakai blok terkecil di berkas.

Laporan lama mana yang angkanya berubah: yang dihitung dari `.mdl` octree dengan filter area / RL saat dimuat, yang sub-bloknya di bawah 0,5 m, atau yang
satu bloknya berisi lebih dari 65.536 sub-blok. Selain itu angkanya sama dengan versi lama.

## 5. Aturan tepi yang harus ditiru

- Topografi: sub-blok dibuang bila `z > z_topo`; tepat di permukaan = masuk.
- Desain pit: sub-blok dibuang bila `z < z_pit`; tepat di permukaan = masuk.
- DTM tambahan "di atas": dibuang bila `z <= z_dtm`. "Di bawah": dibuang bila `z >= z_dtm`.
- Di luar jangkauan segitiga DTM = **tidak dilaporkan**, dihitung di alasan "di luar DTM".
- Permukaan bertingkat (dinding tegak): topografi memakai Z tertinggi, desain pit memakai Z terendah di titik itu.
- Volume bagian = jumlah sub-blok lolos ÷ jumlah sub-blok × volume blok. SG dan kadar memakai nilai blok induknya.
- Jumlah blok dihitung sekali per blok, di kelompok sub-blok pertama yang lolos.

## 6. Pilihan di layar

Reporting BM › *Blok di batas permukaan*:
1. **Pusat sub-blok minimum** (bawaan, untuk dicocokkan dengan Surpac);
2. **Partial percentage**, ketelitian 1–5 (**belum ada**; dibuat setelah aturan pecahannya terbukti dari uji C);
3. **Proporsi GC-Ex**, kolom 2 × 2 sampai 8 × 8.

Judul laporan dan CSV selalu memuat pilihan itu, ukuran sub-blok minimum, dan sumber ukurannya.
Atribut proporsi di dalam model (mis. `sb_frac` dari Drill Hole, terhadap **solid** domain) adalah hal lain dan tidak boleh dicampur dengan pilihan ini.

## 7. Cara mengecek

    python uji_emas/permukaan/uji_permukaan_app.py app/index.html --ketat
    python tools/uji/uji_subblok_batas.py app/index.html

Yang pertama menguji S1 sampai S5; yang kedua menguji 4a sampai 4d dan model acak terhadap hitungan kasar satu per satu sub-blok, di JavaScript dan
Python. Versi 0.24.128 **gagal** di keduanya, versi 0.24.132 lulus. Keduanya dijalankan CI.
Native: `cargo test -p bm-core --test permukaan` (0.13.0 gagal, 0.15.0 lulus).
Untuk membuat ulang kunci jawaban: `python uji_emas/permukaan/buat.py` (perlu numpy dan scipy, ±10 detik).

## 8. Khusus Block Model

- **DTM persis hanya lewat Data Referensi.** Menu Data Spasial (Topografi, Desain pit) menerima `.str`, `.dxf`, dan `.csv`; string dirangkai ulang
  menjadi segitiga, jadi permukaannya bisa berbeda dari DTM Surpac. Untuk hasil setara Surpac: impor `.dtm` di **Data Referensi**, lalu pasang
  di Reporting › *Batas DTM tambahan* (di bawah topografi, di atas desain). Uji S1 sampai S5 memakai jalan ini.
- **Tiga salinan rumus:** `web-src/rpsub.js`, `backend/gcex_backend/laporan.py`, `blockmodel-rs/bm-core/src/reporting.rs` (`SubMin`, `Kolom`).
  Ubah ketiganya bersama; uji di bagian 7 menjaga ketiganya tetap sama.
- **Flitch dan as-mined tidak memakai aturan sub-blok ini.** Cara Surpac di sana menilai blok yang tersimpan apa adanya: utuh bila pusatnya di
  dalam. Pada model octree hasilnya bisa berbeda dari Reporting: 74.750 m³ dan 73.250 m³ untuk poligon dan RL yang sama (`SERAH_TERIMA_GCEX.md` bagian 6).
