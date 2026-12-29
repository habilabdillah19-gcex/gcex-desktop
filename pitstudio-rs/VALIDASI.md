# Validasi rekayasa Pit Studio

Uji paritas (`cargo test`) hanya membuktikan bahwa native = HTML. Halaman ini menjawab pertanyaan lain: **apakah pit yang diekspor memang sesuai
parameter yang diketik, dan apakah volumenya benar?** Alat ukurnya `alat/validasi_pit.py`: Python terpisah yang hanya membaca berkas ekspor
(.str, .dxf permukaan, topografi .dxf) dan tidak memakai kode aplikasi.

## Toleransi (ditetapkan 29 Des 2026, sebelum pengukuran pertama)

| Besaran | Cara ukur | Batas |
|---|---|---|
| Volume terhadap rumus analitik | pit kotak / segi enam di topografi datar, jumlah limas terpancung | ±0,5 % |
| Volume terhadap ukur ulang | integral topografi − pit atas segitiga .dxf permukaan (aplikasi memakai sel grid) | ±0,5 % |
| Tinggi bench | selisih RL string crest–toe berurutan | ±0,05 m |
| Sudut muka bench | crest → toe terdekat satu bench di bawahnya, tanpa sampel di sekitar jalan | median ±0,5°; 95 % sampel dalam ±2° |
| Lebar berm | toe → crest terdekat di RL yang sama, tanpa sampel di sekitar jalan | median ±0,1 m; 95 % sampel ≥ rencana − 0,2 m |
| Kemiringan jalan | tepi jalan per 10 m mendatar | 95 % panjang ≤ rencana + 0,5 poin persen |
| Lebar jalan | jarak antar tepi pada RL yang sama | median ±0,2 m; 5 % tersempit ≥ rencana − 0,5 m |
| Terhadap software komersial (volume) | permukaan yang sama, dihitung di software itu | ±1 % |
| Terhadap software komersial (sudut, berm, kemiringan) | diukur pengguna di software itu | ±0,5°; ±0,2 m; ±0,5 poin persen |

Aturan main: batas tidak dilonggarkan sesudah melihat hasil. Yang tidak lulus dicatat sebagai temuan, lalu diperbaiki atau dijelaskan.

## Hasil (29 Des 2026, native 0.9.7)

79 pemeriksaan lulus, 4 di luar batas (kasus 8 dan 8c: tepi dan lebar jalan di tikungan sempit). 0.9.6: 54 lulus, 6 di luar batas pada sembilan kasus pertama. Pit fiktif, dibuat `ps-core/examples/validasi.rs`.

Ulangi (dari folder `pitstudio-rs`): `cargo run --release --example validasi -- <folder>` lalu `python3 alat/validasi_pit.py <folder>`.

| Kasus | Besaran | Pit Studio | Acuan | Rincian | Hasil |
|---|---|---:|---:|---|---|
| 1_kotak_naik | Volume vs ukur ulang | 1,244,910 | 1,244,827 | +0.01 % | LULUS |
| 1_kotak_naik | Volume vs analitik | 1,244,910 | 1,244,801 | +0.01 % | LULUS |
| 1_kotak_naik | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 1_kotak_naik | Dinding tanpa berm (maks.) | 5.00 | 5.00 | RL berm 255, 260, 265, 270, 275, 280, 285, 290, 295, 300 | LULUS |
| 1_kotak_naik | Sudut muka bench | 70.00 | 70.00 | 95 % dalam ±0.00°, 3048 sampel | LULUS |
| 1_kotak_naik | Lebar berm | 4.00 | 4.00 | 5 % tersempit 4.00 m, 3121 sampel | LULUS |
| 2_segi_enam_naik | Volume vs ukur ulang | 1,487,420 | 1,487,444 | -0.00 % | LULUS |
| 2_segi_enam_naik | Volume vs analitik | 1,487,420 | 1,487,904 | -0.03 % | LULUS |
| 2_segi_enam_naik | Tinggi bench | 10.00 | 10.00 | maks. selisih 0.000 m | LULUS |
| 2_segi_enam_naik | Dinding tanpa berm (maks.) | 20.00 | 20.00 | RL berm 260, 280, 300 | LULUS |
| 2_segi_enam_naik | Sudut muka bench | 60.01 | 60.00 | 95 % dalam ±0.02°, 1672 sampel | LULUS |
| 2_segi_enam_naik | Lebar berm | 6.00 | 6.00 | 5 % tersempit 6.00 m, 926 sampel | LULUS |
| 3_kotak_turun | Volume vs ukur ulang | 1,719,222 | 1,719,419 | -0.01 % | LULUS |
| 3_kotak_turun | Volume vs analitik | 1,719,222 | 1,722,140 | -0.17 % | LULUS |
| 3_kotak_turun | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 3_kotak_turun | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 270, 280, 290 | LULUS |
| 3_kotak_turun | Sudut muka bench | 64.98 | 65.00 | 95 % dalam ±1.00°, 3207 sampel | LULUS |
| 3_kotak_turun | Lebar berm | 5.00 | 5.00 | 5 % tersempit 4.99 m, 1205 sampel | LULUS |
| 4_topo_miring | Volume vs ukur ulang | 1,296,548 | 1,296,605 | -0.00 % | LULUS |
| 4_topo_miring | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 4_topo_miring | Dinding tanpa berm (maks.) | 5.00 | 5.00 | RL berm 255, 260, 265, 270, 275, 280, 285, 290, 295, 300, 305, 310, 315 | LULUS |
| 4_topo_miring | Sudut muka bench | 70.00 | 70.00 | 95 % dalam ±0.63°, 3028 sampel | LULUS |
| 4_topo_miring | Lebar berm | 4.00 | 4.00 | 5 % tersempit 4.00 m, 3040 sampel | LULUS |
| 5_urat_tanpa_jalan | Volume vs ukur ulang | 5,211,481 | 5,211,716 | -0.00 % | LULUS |
| 5_urat_tanpa_jalan | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 5_urat_tanpa_jalan | Dinding tanpa berm (maks.) | 15.00 | 15.00 | RL berm 255, 270, 285, 300, 315, 330, 345, 360 | LULUS |
| 5_urat_tanpa_jalan | Sudut muka bench | 64.99 | 65.00 | 95 % dalam ±0.46°, 10904 sampel | LULUS |
| 5_urat_tanpa_jalan | Lebar berm | 4.00 | 4.00 | 5 % tersempit 3.99 m, 3547 sampel | LULUS |
| 6_urat_dengan_jalan | Volume vs ukur ulang | 5,785,955 | 5,786,183 | -0.00 % | LULUS |
| 6_urat_dengan_jalan | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 6_urat_dengan_jalan | Dinding tanpa berm (maks.) | 15.00 | 15.00 | RL berm 255, 270, 285, 300, 315, 330, 345, 360 | LULUS |
| 6_urat_dengan_jalan | Sudut muka bench | 65.01 | 65.00 | 95 % dalam ±0.45°, 8970 sampel | LULUS |
| 6_urat_dengan_jalan | Lebar berm | 4.00 | 4.00 | 5 % tersempit 3.99 m, 2880 sampel | LULUS |
| 6_urat_dengan_jalan | Kemiringan jalan, tepi (95 %) | 10.16 | 10.00 | median 9.54 %, maks. 11.68 % | LULUS |
| 6_urat_dengan_jalan | Kemiringan jalan, garis tengah (95 %) | 9.99 | 10.00 | median 9.50 %, maks. 13.15 % | LULUS |
| 6_urat_dengan_jalan | Lebar jalan | 11.99 | 12.00 | 5 % tersempit 11.69 m | LULUS |
| 7_switchback | Volume vs ukur ulang | 47,661,595 | 47,661,982 | -0.00 % | LULUS |
| 7_switchback | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 7_switchback | Dinding tanpa berm (maks.) | 15.00 | 15.00 | RL berm 15, 30, 45, 60, 75, 90, 105, 120, 135, 150, 165, 180, 195, 210, 225, 240, 255, 270, 285, 300, 315, 330, 345 | LULUS |
| 7_switchback | Sudut muka bench | 64.98 | 65.00 | 95 % dalam ±1.16°, 29773 sampel | LULUS |
| 7_switchback | Lebar berm | 4.00 | 4.00 | 5 % tersempit 3.99 m, 10080 sampel | LULUS |
| 7_switchback | Kemiringan jalan, tepi (95 %) | 10.41 | 10.00 | median 9.17 %, maks. 16.18 % | LULUS |
| 7_switchback | Kemiringan jalan, garis tengah (95 %) | 10.04 | 10.00 | median 9.08 %, maks. 11.91 % | LULUS |
| 7_switchback | Lebar jalan | 11.99 | 12.00 | 5 % tersempit 11.81 m | LULUS |
| 8_batas_topo | Volume vs ukur ulang | 795,329 | 795,044 | +0.04 % | LULUS |
| 8_batas_topo | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 8_batas_topo | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 320, 330, 340, 350, 360 | LULUS |
| 8_batas_topo | Sudut muka bench | 60.01 | 60.00 | 95 % dalam ±1.68°, 1382 sampel | LULUS |
| 8_batas_topo | Lebar berm | 5.01 | 5.00 | 5 % tersempit 4.92 m, 718 sampel | LULUS |
| 8_batas_topo | Kemiringan jalan, tepi (95 %) | 11.88 | 10.00 | median 9.46 %, maks. 13.32 % | **DI LUAR BATAS** |
| 8_batas_topo | Kemiringan jalan, garis tengah (95 %) | 10.19 | 10.00 | median 9.88 %, maks. 11.70 % | LULUS |
| 8_batas_topo | Lebar jalan | 11.98 | 12.00 | 5 % tersempit 9.38 m | **DI LUAR BATAS** |
| 8b_batas_topo_tanpa_jalan | Volume vs ukur ulang | 831,251 | 830,962 | +0.03 % | LULUS |
| 8b_batas_topo_tanpa_jalan | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 8b_batas_topo_tanpa_jalan | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 320, 330, 340, 350, 360 | LULUS |
| 8b_batas_topo_tanpa_jalan | Sudut muka bench | 60.02 | 60.00 | 95 % dalam ±1.47°, 2062 sampel | LULUS |
| 8b_batas_topo_tanpa_jalan | Lebar berm | 5.01 | 5.00 | 5 % tersempit 4.97 m, 981 sampel | LULUS |
| 8c_batas_topo_besar | Volume vs ukur ulang | 3,173,106 | 3,172,734 | +0.01 % | LULUS |
| 8c_batas_topo_besar | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 8c_batas_topo_besar | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 300, 310, 320, 330, 340, 350, 360 | LULUS |
| 8c_batas_topo_besar | Sudut muka bench | 60.02 | 60.00 | 95 % dalam ±1.38°, 4273 sampel | LULUS |
| 8c_batas_topo_besar | Lebar berm | 5.01 | 5.00 | 5 % tersempit 4.98 m, 2124 sampel | LULUS |
| 8c_batas_topo_besar | Kemiringan jalan, tepi (95 %) | 10.88 | 10.00 | median 8.12 %, maks. 12.44 % | **DI LUAR BATAS** |
| 8c_batas_topo_besar | Kemiringan jalan, garis tengah (95 %) | 10.07 | 10.00 | median 9.12 %, maks. 10.18 % | LULUS |
| 8c_batas_topo_besar | Lebar jalan | 11.98 | 12.00 | 5 % tersempit 11.45 m | **DI LUAR BATAS** |
| 8d_batas_topo_bench_10 | Volume vs ukur ulang | 2,435,897 | 2,434,831 | +0.04 % | LULUS |
| 8d_batas_topo_bench_10 | Tinggi bench | 10.00 | 10.00 | maks. selisih 0.000 m | LULUS |
| 8d_batas_topo_bench_10 | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 300, 310, 320, 330, 340, 350, 360 | LULUS |
| 8d_batas_topo_bench_10 | Sudut muka bench | 65.02 | 65.00 | 95 % dalam ±0.58°, 1960 sampel | LULUS |
| 8d_batas_topo_bench_10 | Lebar berm | 6.01 | 6.00 | 5 % tersempit 5.98 m, 2006 sampel | LULUS |
| 8e_batas_topo_bidang_miring | Volume vs ukur ulang | 626,449 | 626,427 | +0.00 % | LULUS |
| 8e_batas_topo_bidang_miring | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 8e_batas_topo_bidang_miring | Dinding tanpa berm (maks.) | 10.00 | 10.00 | RL berm 280, 290, 300, 310 | LULUS |
| 8e_batas_topo_bidang_miring | Sudut muka bench | 69.99 | 70.00 | 95 % dalam ±1.71°, 1456 sampel | LULUS |
| 8e_batas_topo_bidang_miring | Lebar berm | 4.01 | 4.00 | 5 % tersempit 3.84 m, 666 sampel | LULUS |
| 9_impor_diperdalam | Volume vs ukur ulang | 8,154,891 | 8,155,169 | -0.00 % | LULUS |
| 9_impor_diperdalam | Tinggi bench | 5.00 | 5.00 | maks. selisih 0.000 m | LULUS |
| 9_impor_diperdalam | Dinding tanpa berm (maks.) | 15.00 | 15.00 | RL berm 240, 255, 270, 285, 300, 315, 330, 345, 360 | LULUS |
| 9_impor_diperdalam | Sudut muka bench | 64.98 | 65.00 | 95 % dalam ±0.78°, 10631 sampel | LULUS |
| 9_impor_diperdalam | Lebar berm | 4.00 | 4.00 | 5 % tersempit 3.99 m, 3431 sampel | LULUS |
| 9_impor_diperdalam | Kemiringan jalan, tepi (95 %) | 9.54 | 10.00 | median 8.93 %, maks. 16.89 % | LULUS |
| 9_impor_diperdalam | Kemiringan jalan, garis tengah (95 %) | 9.54 | 10.00 | median 8.94 %, maks. 11.07 % | LULUS |
| 9_impor_diperdalam | Lebar jalan | 11.99 | 12.00 | 5 % tersempit 11.71 m | LULUS |

### Yang berubah pada alat ukur setelah pengukuran pertama

Batas tidak diubah. Pengukuran pertama memberi 15 di luar batas; sebagian karena alat ukurnya salah memasangkan string, bukan karena pitnya:

- RL tanpa berm hanya punya satu string (crest bench bawah = toe bench atas). Alat semula mencari string `toe` saja, sehingga satu bench terbaca 10–15 m.
- Titik yang terdekat ke **ujung** string terbuka (string habis di topografi atau di mulut jalan) tidak diukur, karena jaraknya bukan lebar bench.
- Garis melintang di ujung ruas jalan tidak lagi dihitung sebagai tepi jalan. Kemiringan garis tengah ditambahkan di samping kemiringan tepi.
- Ditambah satu pemeriksaan: **dinding tanpa berm** tidak boleh lebih tinggi dari N × tinggi bench. Pemeriksaan ini yang menangkap temuan 1.

## Temuan

**1. Berm pit impor hilang saat diperdalam — diperbaiki (HTML 0.1.50, native 0.9.6).** Kasus 9 semula punya dinding 45 m tanpa berm, padahal
rencananya 15 m. Dua sebab: (a) berm terbawah pit lama menjadi RL acuan, dan `isBerm` selalu mengecualikan RL acuan; (b) bila lantai lama tepat di
RL berm, dinding baru menyambung langsung ke dinding lama. Kini kedua berm ada dan lantai dilebarkan secukupnya, jadi volumenya bertambah
(kasus 9: 7,30 → 8,15 juta m³). Berlaku juga untuk Push Back / Shrinkage dan bentuk ulang bench. Uji: `berm_pit_impor_tidak_hilang`, regresi HTML 39.

**2. Batas topo: muka bench di bibir pit terlalu curam dan berm hilang — diperbaiki (HTML 0.1.51, native 0.9.7).** Diukur pada lima bentuk pit
(kasus 8, 8b–8e): 0.9.6 memberi 20 dari 31 pemeriksaan di luar batas (sudut muka menyimpang sampai ±26°, berm hilang atau pindah RL, garis tengah
jalan sampai 12,3 %). Sebab: dinding dihitung dari jarak ke batas dan kedalaman setempat, padahal topografi di sepanjang batas naik turun, sehingga
bidang bench tidak sejajar dan irama berm ikut miring. Aturan yang baru:

- RL bench dan RL berm tetap: RL acuan + k × tinggi bench, sama di semua sisi pit; RL acuan sendiri diberi berm;
- batuan di suatu RL = batuan satu bench di atasnya, dimundurkan satu muka bench (+ berm), ditambah bagian batas yang baru muncul di antara kedua RL;
- di sisi yang permukaannya di bawah RL itu (udara), dinding diteruskan paling jauh satu bench.

Volume **semua** desain Batas topo berubah (kasus 8: 851.672 → 795.329 m³). Uji: regresi HTML 40, `topo_paritas`, `stg_topo_paritas`.

**3. Batas topo: jalan di tikungan lebih curam dari rencana — garis tengah diperbaiki, tepi dalam belum.** Panjang jalan kini dihitung dari garis tengah
bersih (tanpa lipatan), jadi garis tengahnya memenuhi batas di semua kasus. Yang tersisa, 4 pemeriksaan di kasus 8 dan 8c: di tikungan sempit **tepi
dalam** jalan sampai 11,9 % (batas 10,5 %) dan lebar tersempit 9,4 m dan 11,45 m (batas 11,5 m). Tepi dalam tikungan memang lebih pendek daripada garis tengahnya;
memenuhinya perlu radius tikungan yang lebih besar atau jalan yang lebih landai di tikungan. Periksa tikungan di pit kecil sebelum dipakai.

**4. "Bandingkan ramp di luar poligon" berhenti dengan galat di HTML — diperbaiki (0.1.51).** Terjadi bila tepi luar jalan punya titik lebih sedikit
dari tepi dalam. Native tidak terkena. Uji: regresi HTML 41.

## Yang belum dibuktikan

- Perbandingan dengan software komersial: berkas dan lembar isian sudah disiapkan, pengukurannya perlu pengguna berlisensi.
- Pit nyata: semua kasus di atas fiktif, termasuk kelima bentuk Batas topo.

## Jendela aplikasi di Windows (29 Des 2026, 0.9.6)
Mesin uji Windows Server 2025 (GitHub Actions, `.github/workflows/uji-ps-windows.yml`), exe portabel di folder berspasi, layar 1920x1080:

| Uji | Hasil |
|---|---|
| Buka project `k` dan `switchback`, Buat pit, ekspor | 8 berkas, isinya identik byte demi byte dengan hasil di Linux |
| Naskah klik `uji_celah` dan `pamer4` (tombol, isian, gambar di 3D) | 0 langkah gagal |

Belum terbukti: GPU sungguhan (mesin uji memakai render perangkat lunak), dialog simpan / buka berkas, dan komputer kantor dengan pembatasan IT.

## Tolok ukur kerapian pada mode Batas topo (0.9.6 → 0.9.7)

Tolok ukur kerapian di aplikasi tetap lima jenis; jumlahnya tidak bertambah. Angka = banyaknya temuan (0 = bersih).

| Kasus | Menggantung | Silang | Tidak dipatuhi | Bergelombang | Tepi jalan | Total |
|---|---|---|---|---|---|---|
| 8 Batas topo | 0 → 0 | 1 → 2 | 1 → 0 | 1 → 1 | 1 → 2 | 4 → 5 |
| 8b tanpa jalan | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| 8c besar | 0 → 0 | 0 → 0 | 0 → 0 | 1 → 0 | 0 → 0 | 1 → 0 |
| 8d bench 10 m | 0 → 0 | 1 → 0 | 0 → 0 | 5 → 0 | 0 → 0 | 6 → 0 |
| 8e bidang miring | 0 → 0 | 1 → 0 | 0 → 0 | 0 → 4 | 0 → 0 | 1 → 4 |
| **Jumlah** | 0 → 0 | 3 → 2 | 1 → 0 | 7 → 5 | 1 → 2 | **12 → 9** |

Kasus 8 dan 8e memburuk, 8c dan 8d membaik. Temuan "melompat" dan "putus" 0 di semua kasus. Kasus 4–7 (bukan Batas topo): 0, kecuali 1 silang di kasus 7.
