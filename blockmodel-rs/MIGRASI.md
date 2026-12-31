# Peta migrasi GC-Ex Block Model HTML → native (Rust)

- **Acuan:** `app/index.html` 0.24.133 (tahap 0–9 dikerjakan terhadap 0.24.125, tahap 10 terhadap 0.24.127; dipindah ke 0.24.132 bersama perbaikan sub-blok di batas permukaan dan laporan B1–B14. Dari perbaikan sub-blok, angka di kunci jawaban tidak berubah; yang berubah hanya keterangan sumber sub-blok minimum, nomor versi, dan digit ke-15 kadar di Ringkasan per RL. Dipindah ke 0.24.133 bersama tiga keputusan 26 Des 2026: volume nol, model berotasi, dan pulau vein terbuka kini sama di keduanya). **Desain:** `docs/superpowers/specs/2026-12-24-blockmodel-native-design.md`.
- **Aturan pemilik (24 Des 2026, pilihan B):** tidak ada berkas native Block Model di Release dan tidak ada merge ke `main`
  sampai semua tahap selesai. Branch kerja boleh di-push di setiap akhir tahap.
- **Ukuran selesai:** `INVENTARIS.md` (dibuat `alat/inventaris.py`), bukan tabel di bawah.
  Batasnya: tombol yang dipasang lewat `addEventListener` / atribut data (mis. menu Slicer dan Ukur) tidak punya butir sendiri,
  hanya tercakup butir modulnya. Karena itu butir modul baru boleh "selesai" setelah **isi berkasnya dibaca**.
- **Acuan dikunci pada commit** (`COMMIT` di `alat/bm_html.py`), jadi pembaruan HTML di `main` tidak mengubah kunci jawaban.
- **Metode:** rekam kunci jawaban dari HTML (`alat/rekam_*.py`) → uji paritas → port → uji mutasi → UI.

| Tahap | Isi | Status |
|---|---|---|
| 0 | Kerangka, perekam kunci jawaban, inventaris, jendela | **selesai** |
| 1 | Project, folder, kunci, SQLite, lisensi | **selesai**; `gcex_proyek.db`: tabel `digblock` terisi sejak tahap 4, `asmined` tahap 6 |
| 2 | Impor CSV / .mdl, 3D, 2D, sayatan, atribut, legenda, ukur | **selesai**; cache .mdl di disk (backend Python) diganti pembacaan langsung |
| 3 | Data spasial, referensi, wireframe, ortofoto | **selesai** |
| 4 | Flitch, dig block, flagging, tujuan, multi-elemen, SG | **selesai** |
| 5 | Laporan grade × tonase, ekspor, layout PDF | **selesai** |
| 6 | As-Mined, register, Excel, laporan periode | **selesai** |
| 7 | Reporting BM, ringkasan per RL, pit & progres, Topo × Pit | **selesai** |
| 8 | Solid vein aktual | **selesai** |
| 9 | Kerapian UI, bahasa, demo, panduan | **selesai** |
| 10 | Kejar selisih HTML, uji Windows, CI, rilis | selisih HTML 0.24.127, lisensi, paket, dan langkah CI **selesai**; percobaan pemilik, merge, dan Release menunggu |

## Di luar cakupan
Panel lama yang tombolnya disembunyikan (`hidden`) di HTML 0.24.125 sehingga pengguna tidak bisa membukanya: Geostatistik
sayatan (variogram, estimasi OK, KNA), Plan bor, Warna, Geologi, dan Data (kartu impor database bor). Diperiksa di DOM aplikasi, 24 Des 2026. Pustaka Plotly juga
bertanda `luar` karena grafiknya diganti egui / wgpu, bukan karena fiturnya hilang.

## Asal salinan
| Berkas di sini | Asal | Commit asal | Perubahan |
|---|---|---|---|
| `bm-core/src/js.rs`, `jsmath.rs` | `pitstudio-rs/ps-core/src/` | 8843bad | komentar kepala |
| `bm-core/tests/jsmath_paritas.rs`, `data/jsmath/trig_k.json.gz` | `pitstudio-rs/` | 8843bad | nama crate |
| `bm-core/src/lisensi.rs`, `tests/lisensi_paritas.rs`, `data/lisensi/` | `pso-rs/` | 8843bad | kode aplikasi `bm`, folder setelan `GC-Ex` |
| `bm-app/src/render3d.rs` | `pitstudio-rs/ps-app/` | 8843bad | kotak instansi, tembus pandang, rotasi model |
| `bm-app/src/tema.rs`, `bm-app/fonts/` | `pitstudio-rs/ps-app/` | 8843bad | nama berkas preferensi; palet periode dibuang |

## Jebakan yang sudah ditemukan
- **Playwright Python mengirim `0.0` sebagai `-0`** lewat argumen `pg.evaluate(js, arg)`. Kirim masukan sebagai literal dengan
  `bm_html.js()`; tanpa itu tanda nol di kunci jawaban salah.

## Bug HTML yang ditemukan
| Tempat | Gejala | Di native |
|---|---|---|
| `SA.prjOpen` | Membuka `.prj` saat project lain terbuka memuat ulang halaman di tengah pembukaan, sehingga `.prj`-nya bisa tidak jadi terbuka (terlihat saat uji silang) | langsung terbuka |
| `SA.openProjFile`, `FP.openFolder` | Project senama di peramban tertimpa tanpa bertanya, termasuk pekerjaan yang belum masuk folder | yang lama diamankan dengan nama baru |
| `sambung.js` | Sesudah "Lewati", file senama berukuran beda tetap dipakai | ukuran berbeda ditolak kecuali pengguna memilihnya sendiri |
| `bxInfer` (import CSV tanpa kolom ukuran; diperbaiki di HTML 0.24.126) | Mulai 100.000 baris ukuran blok ditebak dari cuplikan baris; pada kisi teratur cuplikannya bisa seirama, mis. 100 × 100 × 20 blok 10 m terbaca 40 m di X, sehingga **volume dan tonase 4 kali** | kedua tebakan ditampilkan; bila berbeda, pengguna harus memilih |
| `anch` / `G` (menurut kode, tidak dijalankan di HTML) | Import ulang model yang lebih luas: penggeser sayatan tetap berhenti di batas model pertama | batas penggeser mengikuti model |
| `ukur.js` (menurut kode, tidak dijalankan di HTML) | Titik ukur 2D tidak dihapus saat bidang sayatan berganti, jaraknya mencampur dua sumbu | titik dihapus |
| `electron/main.js` | Satu tanggal tetap, sehingga teks syarat 2026-11-27 tidak pernah diminta persetujuannya (diperbaiki di Block Model 0.24.127) | versi mengikuti teks yang ditampilkan |
| `SA.readSurvey` | CSV titik survey dengan dua kolom bernama sama: keduanya berisi kolom pertama | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| `SA.readMeshes` | DTM biner dengan rekaman 29 bita ditolak "record DTM biner tidak dikenali" | ditiru, menunggu contoh berkas dari pemilik |
| dig block otomatis berlubang | Lubang disambung ke garis luar dengan celah selebar nol; pemeriksaan dig block lalu melaporkan "garis saling memotong" pada poligon buatan sendiri | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| `lyCsv` / `flCsvAll` | Kolom metal memakai ton total di ringkasan satu flitch, tetapi ton berkadar di rekap semua flitch: dua angka untuk dig block yang sama bila ada blok tanpa kadar | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| model terotasi | HTML menghentikan dig block otomatis, tonase flitch, dan as-mined. | **diperbaiki di keduanya** (HTML 0.24.133, native 0.12.0): dig block, tonase, dan audit CSV dihitung di kerangka model; as-mined tetap ditolak di keduanya |
| dig block otomatis: luas minimum | Poligon di bawah luas minimum tetap terbentuk (ambang setengah, pembulatan sel ke bawah, lalu dipangkas penghalusan) dan kantong kelas tinggi yang kecil hilang | **ditegakkan**; kantong kecil turun ke kelas di bawahnya (0.13.0, disetujui pemilik) |
| kelas dig block | Satu unsur; dig block otomatis satu flitch per klik | **unsur kedua** opsional (`rAttr2`, `lo2`, `hi2` di `bx.ui`, hanya ditulis bila dipakai) dan dig block otomatis untuk **rentang RL** (0.13.0, permintaan pemilik). HTML hanya membaca batas unsur pertama |
| kop lembar PDF | "Sumber data" otomatis tidak pernah memuat nama berkas topografi / pit (kode membaca field yang tidak ada) | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| label dig block di PDF | Satuan kadar pada label selalu tertulis "g/t", juga bila elemennya % atau ppm | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| profil topo / pit | Garis profil penampang dihitung dari perpotongan string, bukan dari permukaannya: string yang sejajar penampang dan titik XYZ lepas tidak menghasilkan profil | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| `lySummary` | Halaman ringkasan PDF A4 hanya memuat 49 dig block; sisanya **dan baris TOTAL** hilang tanpa peringatan | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| kadar total | Bila ada blok tanpa kadar: TOTAL di halaman peta membagi dengan seluruh ton, di halaman ringkasan dengan ton berkadar (contoh uji: 1,00 dan 2,00 untuk dig block yang sama) | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| `flCsvAll` | Material atau tujuan yang memuat koma tidak diberi tanda kutip, sehingga kolom sesudahnya bergeser | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| teks PDF | Karakter di luar ASCII menjadi "-": legenda "≥ 2,7" tercetak "- 2.7" | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |
| `flGroups` | String tertutup tanpa tanda flitch dengan tebal berbeda dihitung di dua flitch; rekap CSV semua flitch menghitungnya dua kali | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0): dihitung sekali, di flitch miliknya sendiri |
| `amInfo` | Poligon as-mined yang volume hitungnya **nol** (mis. atap di bawah lantai) tetap mendapat tonase luas × tebal flitch di register, tanpa pemberitahuan. Contoh uji: 5.200 t untuk volume 0 | **diperbaiki di keduanya** (HTML 0.24.133, native 0.12.0): 0 t, dengan peringatan di register |
| `amMdl` | Atribut sel di luar sebaran block model ditulis sebagai teks "undefined" di .mdl as-mined (menurut kode dan kunci jawaban) | **diperbaiki di keduanya** (HTML 0.24.132, native 0.15.0) |

## Beda yang disengaja (tahap 2)
| Hal | HTML | Native |
|---|---|---|
| Posisi sayatan | kelipatan 0,5 m dari ujung bawah penggeser | persis seperti yang diketik |
| Garis bebas sepanjang nol | pesan tentang sudut pandang | "Garis terlalu pendek." |
| Ukur di 3D | menempel ke titik data ≤ 14 px | permukaan blok di bawah kursor; menempel ke sudut blok ≤ 14 px |
| Kotak di 3D | sampai 60.000 | sampai 400.000 / 150.000 / 60.000 (Pengaturan tampilan) |
| Bagian 2D | satu gambar raster | kotak 3D diproyeksikan; blok terdepan menutupi yang di belakang |
| Mode ringan | sakelar sendiri | pilihan Kinerja "Hemat" dan sakelar keterangan blok |

## Beda yang disengaja (tahap 3)
| Hal | HTML | Native |
|---|---|---|
| Ortofoto drape | kisi `orRes` meter di atas topografi | mengikuti segitiga topografi apa adanya; isian resolusi kisi tidak ada |
| JPG / PNG + world file yang diperkecil | penyaring gambar peramban | penyaring sendiri; warna bisa beda tipis. GeoTIFF tanpa JPEG sama persis |
| Hapus topografi / pit / ortofoto | lewat kartu Data | menu node masing-masing, dengan pertanyaan |
| Berkas dan data yang gagal dibaca | tulisan di panel | jendela pesan |

## Beda yang disengaja (tahap 4)
| Hal | HTML | Native |
|---|---|---|
| Hitungan flitch dan tonase dig block | di jendela, menahan klik | di latar; daftar memakai angka lama sampai yang baru selesai. "Otomatis" sendiri tetap di jendela (5 ms pada 1 juta blok) |
| Dig block otomatis mengganti yang lama | tidak bisa diurungkan | "Urungkan hapus" mengembalikannya satu kali; string yang dibuat atau diubah sesudahnya tidak ikut hilang |
| Garis ganda | nama dan tujuannya dari flitch aktif | dari flitch milik stringnya |
| Ekspor sesudah string berubah | memakai hasil pemeriksaan lama | diperiksa ulang; jam pemeriksaan ikut tercantum |
| Folder baru tanpa `gcex_proyek.db` | mewarisi database folder senama di komputer ini | mulai dari kosong |
| Titik kembar pada string bebas | tetap tersimpan | dibuang bila berimpit di E, N, dan Z |
| Nomor string bentrok saat ekspor | OK = nomor baru, Batal = ekspor apa adanya | dua tombol bernama, dan Batal benar-benar batal |
| `gcex_proyek.db` rusak di folder | diganti salinan komputer ini, riwayat lama hilang | diberitahukan, berkasnya tidak ditimpa |
| Satuan elemen | diketik `nama=satuan` | dipilih per elemen di menu Elemen laporan |

## Beda yang disengaja (tahap 5)
| Hal | HTML | Native |
|---|---|---|
| Isi PDF | | sama bita dengan HTML untuk data yang sama (`lembar_paritas.rs`) |
| Pratinjau | gambar SVG | unsur yang sama digambar di jendela; huruf layar bukan Helvetica / Times, tetapi PDF-nya tetap |
| Satuan elemen | node sendiri | satu node dengan Elemen laporan |
| Urutan kolom running grade | nama, material, tujuan, luas, volume, ton, kadar | nama, ton, kadar dahulu supaya terlihat tanpa menggeser |

## Beda yang disengaja (tahap 6)
| Hal | HTML | Native |
|---|---|---|
| Kirim ke Excel | `xlsx_patch.py` | isi sel, rumus, dan peta kolom sama; `calcPr` ditaruh di urutan skema yang benar; cadangan lama yang dibersihkan hanya milik workbook yang sama; peringatan bila baris tujuan sudah berisi; tabel ber-Total Row ditolak |
| Mengganti block model | poligon tetap, setup register kembali bawaan | poligon **dan** setup register tetap, disertai peringatan bahwa angka lama perlu dihitung ulang |
| Menghapus block model | data as-mined ikut hilang dari project | data as-mined tetap di project |
| 3D hasil kerja | keadaan terbuka bisa tersimpan sebagai "block model disembunyikan" | ditutup sendiri saat Penampang 2D dibuka; yang tersimpan adalah keadaan sebelumnya |
| Hitungan | jendela berhenti selama menghitung | di latar; bila poligon atau setelan berubah selagi menghitung, hasil basinya dibuang dan dihitung lagi |
| Tanggal | pemilih tanggal peramban | teks TTTT-BB-HH; tanggal yang tidak ada di kalender ditolak |

## Beda yang disengaja (tahap 7)
| Hal | HTML | Native |
|---|---|---|
| Hasil yang basi | hilang atau tetap tampil tanpa tanda, tergantung setelannya | tetap tampil, disertai peringatan bahwa setelan atau datanya sudah berubah |
| Batas pit / topo di ringkasan per RL, model termuat sebagian | blok induk dipecah ke blok terkecil yang **dimuat** | dipecah ke blok terkecil di **file** (sama dengan hitungan backend tanpa batas) |
| Ringkasan per RL dari file | lewat cache backend | file .mdl dibaca dua kali, blok tidak disimpan di memori; bisa dibatalkan |
| Grafik per cut-off | dua sumbu dalam satu gambar | dua baris (tonase, kadar) dengan sumbu cut-off yang sama |
| Hanya blok terlapor / batas permukaan | ikut mengurangi tonase dig block hanya bila "Hanya blok yang lolos filter" menyala; as-mined tidak pernah ikut; tanpa keterangan | sama, disertai keterangan di Filter & SG |
| Legenda | Kecilkan dan Tutup | satu tombol Kecilkan / Buka, diingat aplikasi |
| Permukaan referensi dihapus | pilihan di Reporting menunjuk permukaan lain | pilihannya dilepas, urutan sesudahnya digeser |

## Beda yang disengaja (tahap 8, Solid Vein Aktual)
| Hal | HTML | Native |
|---|---|---|
| Pustaka boolean | manifold-3d 3.5.4 (WASM) | `manifold-rust` 0.19 (port Rust Manifold 3.5.4, Apache-2.0); volume dalam 0,01 % |
| Irisan rekonsiliasi, solid aktual yang menembus dirinya sendiri | sebagian volume hilang (contoh uji: 869,557 m³) | neraca dijaga: tergali + dilusi = aktual (870,148 m³) |
| Tanda "bangun solid lagi" | tidak muncul bila titik atap berubah, atau poligon periode sebelumnya berubah pada mode kumulatif | muncul; hilang lagi bila masukannya kembali seperti saat dibangun |
| Ganti flitch selagi mendigit | poligonnya tersimpan di flitch yang baru | digitnya dibatalkan |
| Poligon memotong dirinya sendiri | bertanya sebelum menyimpan | disimpan dengan peringatan |
| SG berubah sesudah rekonsiliasi | ton lama tetap tampil tanpa tanda | hasilnya ditandai hitungan lama |
| Edit bentuk | tidak bisa dibatalkan | ada tombol Batal |

Titik atap CSV `"236,2"` yang dulu terbaca 236 sudah diperbaiki di keduanya (HTML 0.24.132, native 0.15.0). Pertemuan banyak poligon
atas dan bawah yang tidak bisa dipasangkan rapi tetap dapat menghasilkan solid **tidak tertutup**; sejak HTML 0.24.133 / native 0.12.0 pulau itu tidak ikut
total, report, CSV, dan rekonsiliasi di keduanya (contoh uji: total lama 23.200 m³, yang tertutup hanya 400 m³).

## Beda yang disengaja (tahap 8, sesudah pemeriksaan)
| Hal | HTML | Native |
|---|---|---|
| Project disimpan saat solid perlu dibangun lagi, lalu dibuka ulang | solid disusun dari poligon baru, tabelnya tetap angka lama | solid tidak disusun; ekspor dan report meminta Bangun solid dulu |
| Solid terdaftar yang dihapus dari Import Wireframe Geologi | tidak tampil di mana pun | tetap tampil di 3D lewat Solid Vein |
| Titik atap yang sama diimpor ulang | | tidak menandai solid basi; urutan berkas tidak berpengaruh |

## Beda yang disengaja (tahap 9)
| Hal | HTML | Native |
|---|---|---|
| Data demo | data yang terbuka, atau data latihan bawaan | sama; data latihan dimuat sebagai project `Latihan_BM` sendiri, project lain tidak tersentuh |
| Selama demo | tampilan dikembalikan satu per satu | project, tampilan, dan hitungan disisihkan utuh; demo memakai salinan; tidak ada yang tersimpan ke disk |
| Rekam demo | WebM / MP4 dari peramban | AVI (MJPEG), 5 gambar per detik, tanpa pustaka tambahan |
| Kamus bahasa | 953 baris | baris yang sama + teks khusus native; teks yang memuat nama atau isian yang belum ada di kamus tetap Indonesia |
| Kotak yang ditutup | diingat | diingat, kecuali bilah sayatan yang selalu kembali saat aplikasi dibuka |
| Panel pop-up | potongan panel dipindah ke jendela | panel node yang sama di jendela mengambang; daftar yang dibuka diingat |
| Ukuran blok CSV tanpa kolom ukuran | selalu dihitung dari jarak antar blok (0.24.126: semua baris) | sama, dan bisa diketik sendiri; ukuran yang diketik tetap dipakai saat file dibaca ulang |
| Tombol yang belum bisa dipakai | sebagian tanpa keterangan | menyebutkan alasannya saat ditunjuk |
| Kartu "Kinerja" | GPU dan 40 aksi terakhir | GPU, waktu gambar, dan hitungan terakhir; tetap ada tombol salin |
| .mdl besar | backend Python + cache disk | dibaca langsung berpotongan; bisa dibatalkan; tidak ada cache |

## Aturan menyimpan di jendela (`sesi.rs`)
- Simpanan di komputer ini dan simpanan ke folder berjalan di antrean terpisah; jaringan yang macet tidak menahan simpanan lokal.
- Menutup, membuka project lain, dan melepas folder selalu lewat `sesudah_aman`: simpan dulu, tunggu, tanya bila gagal / 20 detik.
- `ubah`, `aman_lokal`, `aman_folder` = nomor perubahan; "tersimpan" hanya bila nomornya sama.
- Jendela tidak pernah mengunci `lokal` atau mengakses folder jaringan secara langsung.
- Uji UI membuang `textures_delta` sesudah melukis: egui 0.38 memeriksanya di build debug dan panik tanpa GPU.

## Uji mutasi
| Modul | Kerusakan sengaja | Hasil |
|---|---|---|
| `satuan.rs` | aturan ppm dipindah ke bawah awalan unsur | tertangkap (363 dari 10.058 beda) |
| `folder.rs` | pemeriksaan konflik dimatikan | tertangkap |
| `folder.rs` | batas kunci 3 menit → 0 | awalnya **lolos**; ujinya ditambah, sekarang tertangkap |
| `folder.rs` | cadangan tidak dipangkas | tertangkap |
| `projdb.rs` | baris terhapus tidak dicatat | tertangkap |
| `folder.rs` | versi lama dari sesi sendiri boleh menimpa | tertangkap |
| `tampil.rs` | sumbu rotasi kotak tertukar; tampilan tidak disimpan; model tidak dilepas saat ganti project | tertangkap; yang ketiga awalnya **lolos**, ujinya ditambah |
| `pandang.rs` | blok terjauh, bukan terdepan, di bawah kursor | tertangkap |
| `sayatan.rs` | tebal slab dipersempit | tertangkap |
| `pilih.rs` | SG pengganti dianggap nol | awalnya **lolos**; ujinya ditambah (angka hitung tangan) |
| temuan pemeriksa tahap 2 | semua perbaikannya dikembalikan sekaligus | uji barunya gagal, lihat `uji_ui.rs` |
| `sesi.rs` | tidak menunggu simpanan selesai; tidak menyimpan dulu; simpanan lokal gagal diabaikan | ketiganya tertangkap |
| `mesh.rs` | pilihan penomoran titik DTM | awalnya **lolos**; kasus `dtm_pisah_jauh` ditambah |
| `spasial.rs`, `orto.rs` | batas kupas TIN, LZW, penyederhanaan garis tanpa Z | ketiganya tertangkap |
| `flitch.rs`, `digblock.rs`, `warna.rs`, `ekspor.rs` | tebal irisan komposit; luas minimum; saringan kadar; warna nomor string; saring luas saat ekspor | kelimanya tertangkap |
| `tonase.rs` | dig block besar di dalam dig block lain tidak dianggap lubang | awalnya **lolos**; uji lubang besar ditambah |
| `lembar.rs` | warna teks, jarak gabung halaman, titik label, lebar huruf | keempatnya tertangkap |
| `lembar.rs` | urutan kelompok bernama angka | awalnya **lolos**; `urutan_kunci_seperti_javascript` ditambah |
| `asmined/`: `hitung`, `atap`, `sampel`, `kunci`, `periode`, dan `xlsx` | 18 kerusakan (radius, sampel minimum, komposit, top-cut, arah poligon, capaian target, baris judul, rumus Excel, dll.) | 14 tertangkap (2 di antaranya sesudah ditambah uji), 1 tidak terkompilasi, 3 setara (tidak mengubah hasil) |
| `asmined/hitung.rs`, `atap.rs` | atap di bawah lantai; jarak bawaan titik lantai | awalnya **lolos**; dua uji UI ditambah |
| `asmined/hitung.rs`, `blok3d.rs`, `register.rs` | tiga penjaga ganda dimatikan | lolos karena penjaga lain memberi hasil yang sama |
| `reporting.rs`, `ringkas.rs`, `topopit.rs` | 14 kerusakan (batas tepat, sb_frac, kadar kosong, sub-blok, SG, level terdalam) | 11 tertangkap; 3 awalnya **lolos**, ujinya ditambah |
| `lapor.rs`, `pandang.rs`, `ui_spasial.rs` | 8 kerusakan (urutan permukaan, batas tertukar, kolom Y-X, topeng gabungan, urutan hitung) | 7 tertangkap; 1 setara (keadaannya dikosongkan lagi oleh panel) |
| `vein/`: `bangun`, `boolean`, `laporan`, `mod` | 18 kerusakan (jarak sambung, arah volume, kumulatif, saringan flitch, toleransi, koma desimal, dll.) | 14 tertangkap; 4 awalnya **lolos**, tiga uji hitung tangan dan kasus `jembatan` ditambah, sekarang tertangkap |
| `vein.rs`, `tambang.rs` | 8 kerusakan (tanda basi, digit ditinggalkan, kunci rekonsiliasi, hapus periode, tempel, dll.) | 7 tertangkap; 1 awalnya **lolos** (daftar ulang solid), ujinya ditambah |
| `rapi.rs`, `demo.rs`, `rekam.rs`, `bahasa.rs`, `tampil.rs` | 11 kerusakan (gulir ke node, pop-up, pencarian, pulihkan sesudah demo, ukuran AVI, ejaan AS, dll.) | 8 tertangkap; 3 awalnya **lolos** (nama dan nomor project sesudah demo, status basi, gulir lewat tombol langkah), ujinya ditambah |

## Membangun
```
cd blockmodel-rs
cargo test --release                                              # uji paritas
cargo build --release -p bm-app --target x86_64-pc-windows-gnu    # GCEx-BlockModel.exe (perlu mingw-w64)
python ../tools/uji/uji_regresi_bm_native.py                      # semua uji (perlu Playwright)
```
| Tanggal | Versi | Ukuran exe | DLL | Diuji di |
|---|---|---|---|---|
| 24 Des 2026 | 0.1.0 | 13,5 MB | hanya bawaan Windows | Linux Xvfb; **belum** di Windows |
| 24 Des 2026 | 0.2.0 | 18,2 MB | hanya bawaan Windows | Linux Xvfb; **belum** di Windows |
| 24 Des 2026 | 0.3.0 | 19,6 MB | hanya bawaan Windows | Linux Xvfb; **belum** di Windows |
| 24 Des 2026 | 0.6.0 | 23,4 MB | hanya bawaan Windows | Linux Xvfb; **belum** di Windows |
| 25 Des 2026 | 0.11.0 | 30,6 MB | hanya bawaan Windows (`alat/kemas.py` menolak yang lain) | Linux Xvfb; Windows: `blockmodel-rs.yml` |
