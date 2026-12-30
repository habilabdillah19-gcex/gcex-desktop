# Catatan kerja malam 24–25 Des 2026 (untuk dibaca pemilik)

Permintaan: lanjutkan tahap 3 sampai selesai tanpa konfirmasi, catat selama pekerjaan.
**Yang sengaja tidak dilakukan tanpa Anda:** merge ke `main`, menerbitkan Release, menghapus versi HTML.

> **30 Des 2026:** semua butir "Perlu keputusan Anda" di bawah yang masih meniru HTML sudah diperbaiki di kedua versi (HTML 0.24.132,
> native 0.15.0), kecuali DTM biner 29 bita. Daftarnya di `../docs/PANDUAN_INSTALL.md` bagian 414. Catatan di bawah dibiarkan apa adanya.

## Ringkas
- Tahap 3 sampai 9 selesai; tahap 10 selesai kecuali yang memang menunggu Anda. Versi native sekarang **0.12.0**.
- Uji regresi terakhir: semua lulus (254 uji Rust, 32 berkas kunci jawaban dari HTML 0.24.127, inventaris 846 fungsi, buka-silang project
  native ↔ HTML). Semuanya memakai data buatan.
- **Yang belum terbukti:** pemakaian di laptop kantor, kirim register ke Excel sungguhan, dan angka pada model Anda yang sebenarnya.
- **Yang saya minta dari Anda:**
  1. Coba `GCEx-BlockModel.exe` 0.12.0 pada salinan project nyata, bandingkan tonase dan kadarnya dengan versi HTML.
  2. Jawab sisa butir "Perlu keputusan Anda" di tahap 3, 4, 5, 6, dan 8. Tiga yang paling berpengaruh ke angka sudah dijawab dan dikerjakan
     (bagian berikut); sisanya masih meniru HTML.

## Keputusan pemilik 26 Des 2026 — dikerjakan di 0.12.0 (native sengaja berbeda dari HTML)
1. **Model berotasi (tahap 4 butir 2):** tonase, kadar, dan dig block otomatis mengikuti arah blok. *Koreksi catatan saya:* sebelumnya
   tonasenya kosong dan dig block otomatis ditolak (HTML juga), bukan salah angka seperti yang tertulis di bawah.
2. **Volume as-mined nol (tahap 6 butir 1):** ditulis 0 t. Berlaku juga untuk poligon yang sudah terkunci, jadi Excel yang terlanjur dikirim bisa
   masih memuat angka lama.
3. **Pulau vein tidak tertutup (tahap 8):** tidak ikut total, report, maupun kolom volume dan tonase di CSV. Rekonsiliasi berhenti sampai
   poligonnya dibetulkan.
- **Bug migrasi saya, ditemukan saat mengerjakan butir 1:** As-Mined di 0.11.0 menghitung model berotasi seolah sejajar utara, tanpa peringatan.
  HTML menolaknya. Mulai 0.12.0 native juga menolak. Hasil As-Mined dari native 0.11.0 pada model berotasi jangan dipakai.
- Masih kurang pada model berotasi: komposit warna flitch dan statistik per kelas belum ada, sehingga blok tidak tergambar di PDF (HTML sama).
- Butir keputusan lain di bawah masih meniru HTML.

## Kemajuan
### Tahap 3 — data spasial, data referensi, wireframe, ortofoto: selesai
- Topografi, pit, ortofoto, permukaan DTM, wireframe, titik survey, dan string bisa diimpor, tampil di 3D dan 2D, tersimpan, dan terbuka lagi.
- Pembacaan berkas dicocokkan dengan HTML pada data buatan; hasilnya sama.
- **Perlu keputusan Anda:** garis profil topografi di penampang dihitung dari string, bukan dari permukaan. Topografi berupa titik XYZ lepas
  tidak punya garis profil. HTML juga begitu; saya tiru. Saya sarankan nanti memakai permukaannya.
- Pemeriksa independen menemukan 12 masalah, semuanya sudah diperbaiki. Yang terpenting: topografi salah koordinat mengunci project;
  titik tanpa Z memakai topografi lama; data yang dihapus selama import muncul lagi; GeoTIFF rusak menutup aplikasi; ortofoto JPG
  besar ditolak; data referensi yang tidak terbaca terhapus saat disimpan. Delapan di antaranya punya uji yang gagal di kode lama.
  Dua tidak diuji langsung karena butuh file sangat besar: ortofoto beberapa GB (sekarang dipetakan, tidak dibaca utuh) dan ortofoto
  di atas DTM > 4 juta segitiga.
- Keputusan saya: acuan koordinat project dihitung ulang saat topografi / pit dihapus atau diganti, kecuali sudah ada string digitasi.
  Biaya bila salah: string bisa tampak bergeser; karena itu dikecualikan.
- Dua bug kecil HTML ditiru: CSV survey dengan dua kolom senama, dan DTM biner berekaman 29 bita (rincian di MIGRASI.md).

### Tahap 4 — flitch dan dig block: selesai
- Flitch aktif, komposit flitch, dig block otomatis, digitasi manual yang menempel ke sudut blok, edit bentuk, garis ganda / flag,
  tujuan, preset, pemeriksaan, dan ekspor STR teks / STR biner / DXF / CSV / .ssi sudah ada. Batas poligon, tonase, kadar, dan isi berkas
  ekspornya dicocokkan dengan HTML pada data buatan; hasilnya sama.
- `gcex_proyek.db` sekarang terisi tabel dig block setiap project tersimpan ke folder, lengkap dengan riwayatnya.
- **Perlu keputusan Anda (semuanya ditiru dari HTML dulu):**
  1. Kolom metal: CSV satu flitch memakai ton total, CSV semua flitch memakai ton berkadar. Angkanya berbeda bila ada blok tanpa kadar.
     Saran saya: pakai ton berkadar di keduanya.
  2. Model terotasi: tonase dig block dan dig block otomatis menganggap blok sejajar utara, jadi angkanya bisa salah untuk model berotasi (menurut kode; selisihnya belum saya ukur).
     Saran saya: perbaiki di native.
  3. Dig block otomatis yang berlubang dilaporkan "garis saling memotong" oleh pemeriksaan. Saran saya: dikecualikan.
- Keputusan saya: bila `gcex_proyek.db` di folder rusak, native memberi tahu dan tidak menimpanya (HTML menimpa, riwayat lama hilang).
  Biaya bila salah: database berhenti diperbarui sampai berkas rusaknya Anda pindahkan; project tetap tersimpan.
- Pemeriksa independen menemukan 12 masalah; 11 diperbaiki, 7 di antaranya punya uji yang gagal di kode lama. Yang terpenting:
  "Urungkan hapus" ikut membuang pekerjaan sesudahnya; acuan koordinat bisa bergeser bila string belum tersimpan (tonase jadi 0);
  database project tertinggal satu simpanan; folder baru mewarisi database folder senama. Yang ke-12 (dig block otomatis di
  jendela, 5 ms pada 1 juta blok) dibiarkan.

### Tahap 5 — laporan, layout PDF, ringkasan harian: selesai
- Running grade & tonnage, per material / tujuan / flitch, elemen dan satuannya, CSV, ringkasan harian, dan lembar PDF dengan
  pratinjau yang unsurnya bisa diseret. PDF hasilnya **sama bita** dengan HTML untuk data uji yang sama.
- **Perlu keputusan Anda (ditiru dulu):**
  1. "Sumber data" di kop tidak pernah memuat nama berkas topografi / pit, padahal kodenya berniat begitu. Saran: tampilkan.
  2. Label dig block di PDF selalu bertuliskan "g/t", juga untuk elemen yang satuannya %. Saran: ikuti satuan elemennya.
  3. Halaman ringkasan PDF A4 hanya memuat 49 dig block. Sisanya dan baris TOTAL hilang tanpa peringatan. Saran: sambung ke halaman berikutnya.
  4. Kadar TOTAL di halaman peta dan halaman ringkasan bisa berbeda bila ada blok tanpa kadar. Saran: pakai ton berkadar di keduanya.
  5. Rekap CSV semua flitch: material / tujuan yang memuat koma menggeser kolom, dan string tanpa tanda flitch bisa terhitung dua kali. Saran: perbaiki.
  6. Legenda PDF menulis "≥" dan "≤" sebagai "-". Saran: tulis ">=" dan "<=".
- Pemeriksa independen menemukan 12 masalah: lima milik HTML (butir 3–6 di atas), enam diperbaiki di native dan masing-masing punya uji yang
  gagal di kode lama ("Urungkan hapus" menggandakan garis ganda; node laporan tanpa material kosong; jumlah dig block tercetak salah;
  kadar flitch berbeda antar node; jumlah semua flitch terhitung dua kali; satu string rusak menggagalkan semua lembar). Node per material
  kini juga memisahkan tujuan seperti HTML. Dua hal dibiarkan: jendela melambat pada ±3.000 dig block (87 ms per gambar), dan memori besar bila
  ortofoto dicetak "1 lembar per dig block" untuk ratusan dig block.

### Tahap 6 — As-Mined, register, Excel, laporan periode: selesai
- Setup register dan kelas, sampel channel / bor, pick-up lantai dan atap, digitasi dan impor boundary, hitungan as-mined, register,
  kunci laporan harian, layout PDF, rekonsiliasi, .mdl as-mined, 3D hasil kerja, kirim ke Excel, laporan mingguan / bulanan, dan tombol
  Dig Block / As-Mined / Nol & simpan sudah ada. Angkanya dicocokkan dengan HTML pada data buatan; hasilnya sama.
- Ringkasan harian kini berisi Rencana, Aktual, dan Selisih. `gcex_proyek.db` juga memuat tabel as-mined.
- **Perlu keputusan Anda (ditiru dari HTML dulu):**
  1. Poligon as-mined yang volume hitungnya **nol** tetap dicatat luas × tebal flitch. Contoh uji: atap pick-up di bawah lantai, volume 0,
     tetapi register menulis 5.200 t. Di native angkanya sama, tetapi ada peringatan di barisnya. Saran saya: tulis 0 t.
  2. Block model as-mined (.mdl): atribut sel di luar sebaran model GC berisi teks "undefined". Saran: tulis nilai kosong.
- Keputusan saya: mengganti block model membawa seluruh setup register dan poligon (HTML mengembalikan setup register ke bawaan), dan
  menghapus block model tidak lagi menghapus poligon as-mined. Biaya bila salah: poligon lama perlu Anda hapus sendiri.
- Kirim ke Excel baru dicoba pada workbook buatan. **Belum dibuktikan** di Excel sungguhan dan di workbook register Anda. Salinan
  cadangan selalu dibuat dulu di folder `_backup_gcex`.
- Pemeriksa independen menemukan 9 masalah. Tujuh diperbaiki dan masing-masing punya uji yang gagal di kode lama: laporan bisa memuat
  dan mengunci tonase lama selagi hitungan berjalan; menghapus block model yang belum termuat ikut menghapus poligon as-mined; bentuk
  poligon masih bisa berubah bila terkunci selagi diedit (HTML juga begitu, saya perbaiki); tampalan yang gagal dikurangkan tidak
  ditandai; mengedit poligon masuk ke poligon terkunci menghapusnya; panel register macet pada ribuan poligon; satu titik nyasar
  menggantung hitungan (HTML juga begitu).
- **Dua sisanya sama dengan HTML dan perlu keputusan Anda:**
  3. Kode poligon terkunci masih berubah bila templat kode, kelas, atau aturan tujuan diganti. Akibatnya kirim Excel berikutnya
     menambah baris kedua untuk poligon yang sama. Saran: kode, ore, dan tujuan dibekukan saat dikunci.
  4. Baris yang dilewati saat kirim Excel (kode sudah ada, pilihan "Lewati") tetap ikut dikunci, walau angka di Excel bisa angka lama.
     Saran: hanya baris yang benar-benar ditulis yang dikunci.
- Uji regresi tahap 6 sempat 4 GAGAL. Tiga karena kunci jawaban memuat tanggal hari ini, jadi berganti tiap hari (jamnya sekarang
  dibekukan); satu karena Chromium berhenti mendadak saat merekam, dan rekaman ulangnya identik.

### Tahap 7 — Reporting, ringkasan per RL, Topo × Pit: selesai
- Laporan grade × tonase dengan semua batasnya, perbandingan metode tonase, per desain pit, progres antar survei topografi, ringkasan per
  RL (dari model yang dimuat atau langsung dari file .mdl besar), permukaan gabungan Topo × Pit dengan ekspor DTM + STR, dan batas
  permukaan blok sudah ada. Angkanya dicocokkan dengan HTML pada data buatan; hasilnya sama.
- **Perlu diketahui (sama dengan HTML):** "Tampilkan hanya blok terlapor" dan "Batas permukaan" ikut mengurangi tonase dig block hanya bila
  "Hanya blok yang lolos filter" dicentang (bawaannya mati). Tonase as-mined tidak pernah ikut. Keterangan pertama saya di layar salah
  (tertulis selalu ikut); sudah dibetulkan.
- Bila .mdl dimuat sebagian lalu ringkasan per RL dibatasi pit / topografi, HTML memecah blok menurut blok terkecil yang kebetulan dimuat.
  Native memakai blok terkecil di file, jadi hasilnya tidak bergantung pada saringan saat import.
- Bug saya sendiri yang tertangkap uji sebelum commit: batas permukaan tidak berlaku pada blok yang tampil; file survei STR dibaca dengan
  kolom X-Y tertukar; daftar elemen kosong di ringkasan per RL. Yang ketiga baru terlihat dari tangkapan layar.
- Pemeriksa independen menemukan 9 masalah, semuanya diperbaiki. Delapan punya uji yang gagal di kode lama dan lulus sekarang; yang kesembilan
  tulisan di layar (butir di atas). Yang terpenting: batas permukaan, tombol gabung, dan tombol Hitung bisa macet bila project atau block
  model diganti selagi menghitung; menghapus string membuat pilihan poligon laporan menunjuk string lain (di HTML juga begitu); tonase
  dengan saringan lama sempat tertulis ke `gcex_proyek.db`; hasil project lama masih bisa diekspor dari project baru.
- Uji regresi tahap 6 + 7 berakhir 2 GAGAL, keduanya di langkah merekam ulang kunci dari HTML, bukan di aplikasi. Sebabnya semua peramban
  perekam berjalan serentak sampai memori komputer habis. Sekarang dibatasi tiga sekaligus. Kedua perekam itu diulang dan hasilnya identik.

### Tahap 8 — Solid Vein Aktual (trial): selesai
- Periode, titik atap (CSV / TXT / STR / DXF), digit dan edit poligon, garis luar otomatis, salin dari As-Mined, parameter, bangun solid,
  penyatuan pulau, ekspor DTM + STR / DXF / CSV, report block model dalam solid, dan rekonsiliasi (ore tergali, dilusi, ore loss) sudah ada.
- Angkanya dicocokkan dengan HTML pada data buatan: solid sebelum disatukan sama persis, solid hasil penyatuan dan irisan dalam 0,01 %.
  Satu pengecualian yang disengaja: solid aktual yang menembus dirinya sendiri. HTML kehilangan sebagian volumenya (869,557 m³), native
  menjaga supaya tergali + dilusi = aktual (870,148 m³).
- **Perlu keputusan Anda (ditiru dari HTML dulu):** bila beberapa poligon di satu flitch bertemu beberapa poligon di flitch bawahnya dan
  tidak bisa dipasangkan rapi, solidnya bisa tidak tertutup dan volumenya jauh salah. Contoh uji 4 poligon di atas 2 poligon: satu pulau
  yang mestinya ± 560 m³ dilaporkan 10.337 m³. Aplikasi menandainya "tidak tertutup" dan memberi peringatan, tetapi angkanya tetap masuk total.
  Saran saya: pulau yang tidak tertutup tidak ikut dijumlahkan sampai poligonnya dibetulkan.
- Titik atap CSV berpemisah koma dengan Z berkutip berkoma desimal (`"236,2"`) terbaca 236, sama seperti HTML. Saran: perbaiki di native.
- Bug saya sendiri yang tertangkap uji sebelum commit: digit yang belum selesai terbawa ke periode baru.
- Uji kecepatan panel register sempat 1 kali GAGAL (1,53 detik, batas 1,5). Diukur ulang terhadap versi tahap 7: sama cepatnya, jadi
  penyebabnya beban mesin. Batasnya tetap; yang diukur sekarang frame tercepat dari lima.
- Pemeriksa independen menemukan 11 masalah (10 terbukti dengan uji, 1 dugaan yang ternyata benar). Semuanya diperbaiki; sepuluh uji baru
  gagal di kode lama dan lulus sekarang. Yang terpenting: poligon bergeser ikut acuan bila topografi dihapus sebelum simpan otomatis;
  Export DXF bisa memuat periode lain bila periode diganti saat solid sedang disusun; poligon jatuh ke flitch lain bila RL diubah selagi
  mendigit; solid yang perlu dibangun lagi memberi volume tabel dan volume DTM yang berbeda sesudah project dibuka ulang; tonase blok di
  rekonsiliasi memakai SG lama tanpa tanda. Dua yang terakhir juga ada di HTML.
- Kecepatan dengan 200.000 titik atap dan 12 periode: satu gambar 267 → 55 ms, satu centang 1.543 → 46 ms (versi uji, bukan rilis).
  Yang belum disentuh: menyimpan project sebesar itu masih menahan jendela (2,4 detik di versi uji; belum diukur di versi rilis).

### Tahap 9 — kerapian, bahasa, demo, panduan: selesai
- Project tree: pencarian, papan tik (panah, Enter, F2, Shift+F10), buka / tutup semua cabang, sembunyikan pohon, dan titik status 11 langkah
  kerja. Panel Properti bisa di kanan, di bawah pohon, atau jadi jendela lepas; tiap panel bisa dijadikan jendela pop-up.
- Panel Layer dengan susunan siap pakai (semua, tambang, referensi, kosong); legenda, kompas, skala, dan bilah sayatan bisa ditutup; tiga latar 3D;
  koordinat kursor dan eksagerasi vertikal di bilah status.
- Lima bahasa seperti HTML (Indonesia, Inggris UK / US, Spanyol, Sunda). **Mohon diperiksa:** ± 1.450 teks khusus native saya terjemahkan sendiri;
  Bahasa Sunda dan istilah tambang Spanyol belum dibaca penutur aslinya.
- Demo terpandu 14 bagian, dengan jeda, maju / mundur, empat laju, dan rekam video. Data latihan simulasi ikut di dalam exe.
  Uji menjalankan seluruh demo pada data latihan: setiap sasaran terlihat, dan project kembali sama persis sesudahnya.
- Beda dengan HTML: video demo berformat AVI, bukan WebM / MP4. Biaya bila salah: berkasnya lebih besar dan perlu dikonversi untuk WhatsApp.
- Bug saya sendiri yang tertangkap uji sebelum commit: sesudah demo, laporan pengguna dianggap basi.


### Tahap 10 — kejar selisih HTML, paket, CI: bagian saya selesai
- Selama migrasi, HTML naik dari 0.24.125 ke 0.24.127. Hanya dua perubahan yang menyangkut Block Model: ukuran blok CSV dihitung dari semua
  baris, dan syarat penggunaan yang diperbarui meminta persetujuan ulang (native sudah begitu). Yang pertama sudah saya samakan.
- Project lama yang ukuran bloknya keliru dikoreksi saat CSV-nya dibaca ulang, dengan peringatan, sama seperti HTML. Tambahan native: ukuran
  yang Anda ketik sendiri saat import tetap dipakai.
- Semua kunci jawaban direkam ulang dari HTML 0.24.127. Hasilnya identik; satu berkas berbeda hanya karena memuat nomor versi.
- Paket portabel: satu exe 30,6 MB, BACA_SAYA, syarat, dan teks lengkap lisensi 228 komponen. Pembuatnya menolak exe yang membutuhkan DLL
  di luar Windows bawaan.
- Langkah CI: `blockmodel-rs.yml` menguji dan membangun di Windows pada setiap perubahan PR, lalu membuka exe-nya. Langkah untuk Release ada di
  `build-windows.yml` dan baru bekerja sesudah merge.
- **Menunggu Anda:** percobaan exe di laptop kantor, persetujuan merge ke `main`, dan Release. Commit merge mengubah workflow, jadi
  Release bertag baru perlu satu commit susulan (aturan di CLAUDE.md).

### Pemeriksa independen tahap 9 dan 10: 11 temuan
- Sepuluh diperbaiki. Tujuh di antaranya punya uji yang gagal di kode lama dan lulus sekarang (delapan uji). Yang terpenting:
  - CSV / .mdl yang dibuka selagi demo mengganti block model project Anda diam-diam, sehingga tonase dihitung dari model yang salah.
    Sekarang demo berhenti dulu.
  - Demo yang dimulai saat register sedang ditulis ke Excel: angkanya masuk workbook, tetapi poligonnya tidak terkunci. Import yang masih
    dibaca juga hilang tanpa kabar. Sekarang demo meminta ditunggu.
  - Enter / Escape di kotak pencarian atau isian menutup atau membuang poligon yang sedang didigit. HTML tidak begitu.
  - Panel di jendela pop-up (report vein, Flitch Aktif) menampilkan angka lama sesudah SG atau RL diganti.
  - "Muat data latihan" kedua kali membuat project kedua yang kosong.
- Tiga lagi diperbaiki tanpa uji yang gagal dulu: paket tanpa daftar lisensi bisa ikut terbit; langkah CI bisa lulus padahal yang terbuka kotak
  galat; rekaman demo di layar 4K bisa menghabiskan memori.
- Satu temuan (akhir baris Windows) tidak berlaku: pengaturan repo sudah mencegahnya.
