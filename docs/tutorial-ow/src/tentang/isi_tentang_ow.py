"""Isi dokumen "Tentang Ore Works" — satu sumber untuk PDF (reportlab) dan Word (docx-js).

Blok: ("cover",), ("h1", teks), ("h2", teks), ("p", teks), ("small", teks), ("ul", [teks]),
("table", baris, lebar_cm), ("fig", berkas, lebar_cm, keterangan), ("qa", tanya, jawab), ("pb",).
Markup sebaris yang dipakai: <b>, <i>, <br/>.
"""


def blok(VER, FIG, SRC):
    B = []
    a = B.append
    a(("cover",))
    # 1
    a(("h1", "1. Ringkasan"))
    a(("p", "Ore Works for Desktop adalah aplikasi Windows 64-bit untuk pemetaan lapangan, pemodelan tubuh bijih (ore body) "
            "secara 3D, analisis geokimia dan struktur, serta visualisasi peta. Seluruh proses berjalan di komputer pengguna. "
            "Aplikasi tidak memerlukan server, koneksi internet, atau unggahan data."))
    a(("p", "Produk didistribusikan sebagai installer NSIS x64 melalui GitHub Release. Pembaruan dipasang manual oleh "
            "admin, karena aplikasi tidak memiliki fitur pembaruan otomatis. Akses dikontrol dengan lisensi per mesin "
            "yang diverifikasi memakai tanda tangan Ed25519."))
    a(("p", "<b>Intinya:</b> offline, data tetap di mesin pengguna, satu berkas aplikasi yang mudah diaudit, lisensi yang "
            "terikat ke perangkat, dan tombol Demo yang memperagakan setiap alur kerja utama dengan data simulasi."))
    # 2
    a(("h1", "2. Apa itu Ore Works for Desktop"))
    a(("p", "Ore Works sebelumnya dikenal sebagai Ore Studio. Nama paket instalasinya Ore Works, dengan App ID "
            "com.gcex.oreworks. Produk ini termasuk dalam keluarga aplikasi GC-Ex, tetapi bekerja sebagai aplikasi mandiri."))
    a(("ul", [
        "<b>Platform:</b> Windows 64-bit, dibungkus Electron dan dipaketkan dengan electron-builder (NSIS).",
        "<b>Antarmuka:</b> satu berkas HTML (app-ow/index.html) dengan JavaScript murni.",
        "<b>Pustaka pihak ketiga:</b> three.js r128 (3D), geotiff.js 2.1.3 (ortofoto GeoTIFF), sql.js (SQLite di peramban). Semuanya berlisensi MIT.",
        "<b>Penyimpanan:</b> file proyek .owproj berbasis SQLite, dipilih dan disimpan pengguna. Susunan folder Project Tree ikut tersimpan.",
        "<b>Tampilan desktop:</b> dok Project (pohon berfolder) dan Properti, tab dokumen, panel lepas-tempel, tema terang / gelap, pilihan bahasa, antarmuka studio gaya CAD.",
        "<b>Ramah pemula:</b> tombol Demo di dalam aplikasi (bagian 5) dan tutorial PDF bergambar.",
        "<b>Skala data:</b> diuji sampai 400.000 baris assay, topografi ratusan MB, dan 20.000 titik pick-up di Studio Pemetaan.",
    ]))
    # 3
    a(("pb",))
    a(("h1", "3. Cara kerja"))
    a(("p", "Gambar 1 menunjukkan batas antara komponen. Pembungkus Electron memuat satu berkas HTML. Berkas itu "
            "membaca dan menulis proyek lokal, memverifikasi lisensi, dan memproses data di memori. Tidak ada jalur "
            "keluar ke jaringan dalam alur kerja normal."))
    a(("fig", f"{FIG}/fig1_arsitektur.png", 12.5, ""))
    a(("p", "Gambar 2 merangkum alur kerja. Data lapangan didigit di Studio Pemetaan (plan 2D di atas topografi, atau "
            "penampang tegak sejajar muka dinding). Pemodelan eksplisit memakai string penampang dan Studio Pemodelan; "
            "pemodelan implisit memakai interpolasi RBF thin-plate untuk setiap domain. Hasil beberapa domain digabung "
            "dengan operasi union. Jendela Analisis menghitung statistik geokimia, pertemuan vein, envelope, pergeseran "
            "struktur dan target pemboran dari data yang sama."))
    a(("fig", f"{FIG}/fig2_alur.png", 16.5, ""))
    a(("p", "Gambar 3 menunjukkan alur lisensi. Pemeriksaan ini hanya aktif pada build terpaket, sehingga pengembangan "
            "tetap bisa berjalan tanpa lisensi."))
    a(("fig", f"{FIG}/fig3_lisensi.png", 16.5, ""))
    # 4
    a(("pb",))
    a(("h1", "4. Yang ditawarkan"))
    a(("table", [
        ["Kemampuan", "Keterangan"],
        ["Impor data", "Data bor (collar, survey, assay, litologi), kanal / trench, DXF, topografi, ortofoto GeoTIFF, gambar geofisika ber-georef, Arsip GIS MapInfo dan Shapefile. Tabel bisa divalidasi dan diedit. File pick-up diperiksa otomatis saat impor (RL terhadap topografi, lompatan jarak, titik balik arah, ID ganda)."],
        ["Kampanye pemboran", "Data bor dikelola per <i>Drilling Campaign</i>: dikenali saat impor dari kolom Campaign, aturan awalan Hole ID, atau jenis lubang. Filter per kampanye; hasil filter bisa dijadikan kampanye turunan (tautan, data tidak digandakan), digabung (merge), dibekukan, atau diekspor sebagai dataset. Kepala collar diwarnai menurut kampanye, intercept ore, kelas kadar, atau kolom collar."],
        ["Topografi", "Kontur poligon dari permukaan; gabung topografi beberapa periode (data terbaru dipakai di area yang bertampalan); ortofoto, poligon, kontak dan jejak struktur menempel (<i>drape</i>) ke segitiga topografi."],
        ["Project Tree berfolder", "Folder bersarang per kelompok seperti Leapfrog; seret-lepas atau klik kanan → Pindahkan. Folder aktif menjadi tujuan objek baru dan saringan di studio serta Analisis. Folder Pemetaan = kolom Layer."],
        ["Klik kanan objek", "Ganti nama, Properti, Ekspor sesuai jenis (wireframe / solid → DXF, OBJ, STR+DTM; permukaan → STR / DXF; struktur → CSV / DXF; pemetaan → Shapefile / DXF), Hapus (bisa Ctrl+Z)."],
        ["Studio Pemetaan (F8)", "Digitasi di plan 2D: vein, channel, kontak, struktur, poligon, grab sample, strike / dip, observasi. Snap ke pick-up, RL dari topografi, tampilan muka dinding, panel Lapisan project, Intip 3D yang bisa digeser. Sesi lapangan sekali isi, atribut ikut fitur terakhir, tabel interval channel di panel Atribut, poligon berlubang / terpotong otomatis, warna poligon per kode, jejak struktur bisa dijadikan bidang struktur."],
        ["Pemodelan eksplisit", "Studio Pemodelan (F9): string penampang gaya CAD, vein bercabang, ujung solid, volume / tonase langsung, panel ☰ Lapisan (L) tanpa keluar studio."],
        ["Pemodelan implisit", "Studio Implisit: interpolasi RBF per domain, snap ke kontak log geologi, splay vein (Y / Triple Y), mode stratified / laterit."],
        ["Analisis", "Dashboard geokimia, pertemuan vein, long section, profil, envelope, interpretasi struktur dengan uji signifikansi, target belum teruji / potensi terbuka, peta level. Mengikuti folder aktif (Data bor, Wireframe, Solid)."],
        ["Penampang & Layout peta", "Penampang 2D dengan log geologi dan kadar, seri penampang, penanda A–A' di 3D; Layout peta dengan kop, grid, legenda, inset lokasi berelief topografi, pratinjau besar; simpan PNG / PDF."],
        ["Demo dan tutorial", "Lima jenis demo di dalam aplikasi (bagian 5) dan tutorial PDF bergambar."],
        ["Proyek", "File .owproj (SQLite) untuk menyimpan dan membuka pekerjaan."],
    ], [4.4, 12.1]))
    a(("small", f"<i>Catatan: daftar ini mengikuti kemampuan pada versi {VER}. Fitur yang belum diuji pada data proyek "
                "penuh ditandai pada bagian 7.</i>"))
    a(("h2", "Pembaruan sejak versi 0.32.6"))
    a(("table", [
        ["Versi", "Perubahan utama"],
        ["0.32.7 – 0.32.9", "Usulan struktur lebih selektif dengan uji signifikansi per lubang; ganti pandangan mempertahankan zoom dan fokus."],
        ["0.33.0 – 0.33.2", "Penanda lokasi penampang di 3D, peta level, seri penampang sekali klik; kerapian antarmuka."],
        ["0.34.0 – 0.34.1", "Studio Pemetaan (F8); demo dan tutorial PDF Studio Pemetaan."],
        ["0.35.0", "Folder di Project Tree (ala Leapfrog) dan folder aktif untuk studio & Analisis; klik kanan lengkap (ganti nama, properti, ekspor, hapus); panel Lapisan di dalam Studio Pemodelan dan Studio Pemetaan; Intip 3D bisa digeser; Demo Analisis dan dialog Demo yang diperbarui."],
        ["0.35.0 (lanjutan)", "Kampanye pemboran, warna kepala collar, filter per kampanye dan merge; pemeriksaan pick-up otomatis; kontur poligon, gabung topografi per periode, drape tepat ke topografi; poligon dalam / memotong poligon; jejak struktur → bidang; sesi lapangan dan tabel interval di Studio; envelope membundar (lensa tertutup); semua label ikut terpotong slicing; tampilan 3D digambar ulang hanya saat ada perubahan (lebih ringan); anotasi tanpa kotak; Layout peta lebih besar."],
    ], [3.2, 13.3]))
    # 5 Demo
    a(("h1", "5. Tombol Demo"))
    a(("p", "Tombol Demo memperagakan alur kerja dari awal seperti video tangkapan layar: kursor bergerak ke tombol dan "
            "mengklik, angka diketik huruf demi huruf, garis digambar perlahan, dan kamera berpindah dengan mulus. Bilah "
            "keterangan di bawah layar menampilkan bab, judul langkah, dan satu kalimat penjelasan. Demo memakai "
            "<b>data simulasi fiktif</b> yang tertanam di aplikasi, jadi bisa dicoba tanpa data proyek."))
    a(("fig", f"{SRC}/gbr_dialog_demo.jpg", 11.5, "Gambar 5. Dialog Demo Ore Works (Bantuan → Demo)."))
    a(("h2", "Cara membuka"))
    a(("ul", [
        "<b>Bantuan → Demo…</b> membuka dialog berisi semua demo (gambar 5).",
        "Tombol <b>▶ Demo</b> di kepala Studio Pemodelan, Studio Pemetaan, dan jendela Analisis langsung membuka demo yang sesuai.",
        "Bila project sedang berisi data, aplikasi meminta konfirmasi lalu dimuat ulang dengan project demo. <b>Simpan project Anda dulu.</b>",
    ]))
    a(("h2", "Daftar demo"))
    a(("table", [
        ["Demo", "Yang diperagakan"],
        ["Studio Pemetaan", "Muat bor, topografi, pick-up dan ortofoto → buka studio, latar & lapisan → digit vein, channel, kontak, struktur, poligon, grab, strike / dip, observasi → edit atribut dan titik → muka dinding → hasil 3D."],
        ["Analisis & folder Project Tree", "Muat bor dan wireframe vein → klik kanan Folder baru, pindahkan objek, jadikan folder aktif → Dashboard geokimia, saring domain, pertemuan vein, long section, envelope, interpretasi struktur, target pemboran, peta → lepas folder aktif."],
        ["Eksplisit (per sistem vein)", "Studio Pemodelan: arah penampang, panel Lapisan, digit string, cabang, ujung solid, volume, lalu dibandingkan dengan vein sebenarnya."],
        ["Implisit (per sistem vein)", "Studio Implisit: flag interval bor per domain, string HW / FW, interpolasi RBF, union."],
        ["Sistem vein", "Empat sistem simulasi: sigmoid + ekor kuda, en echelon + penghubung, silang landai–curam, dan bercabang vertikal (Y)."],
    ], [4.4, 12.1]))
    a(("h2", "Kendali selama demo"))
    a(("ul", [
        "<b>Jeda / lanjut</b> (Spasi), <b>Lompat</b> ke langkah berikutnya (→), <b>Stop</b> (Esc).",
        "Kecepatan 0,5×, 1×, atau 2×.",
        "Setelah selesai atau dihentikan, data demo tetap terbuka untuk dijelajahi sendiri.",
    ]))
    # 6
    a(("h1", "6. Kelebihan"))
    a(("ul", [
        "<b>Offline penuh.</b> Tidak ada server, cloud, atau unggahan. Cocok untuk lokasi dengan jaringan terbatas.",
        "<b>Data tetap di pengguna.</b> Proyek disimpan sebagai berkas lokal; tidak ada pengumpulan data penggunaan.",
        "<b>Mudah diaudit.</b> Logika utama berada dalam satu berkas HTML, sehingga pemeriksaan kode relatif sederhana.",
        "<b>Visualisasi terhubung.</b> Hasil pemetaan, pemodelan dan analisis tampil konsisten di peta 2D, penampang dan 3D dari satu data.",
        "<b>Data tertata.</b> Folder Project Tree mengelompokkan data menurut kepentingannya; studio dan Analisis mengikuti folder aktif.",
        "<b>Ramah pemula.</b> Tombol Demo untuk setiap alur utama dan tutorial PDF bergambar.",
        "<b>Distribusi terkendali.</b> Installer, lisensi per mesin, dan pengujian CI (fuses, asar, gerbang lisensi) berjalan otomatis.",
    ]))
    # 7
    a(("pb",))
    a(("h1", "7. Keterbatasan dan risiko"))
    a(("p", "Bagian ini penting untuk investor dan tim teknis. Hal-hal berikut belum terbukti dan perlu diuji lebih lanjut:"))
    a(("ul", [
        "Fitur analisis, pemodelan dan Studio Pemetaan belum diverifikasi pada data proyek nyata yang lengkap.",
        "Ketepatan model bergantung pada kualitas dan kerapatan data bor atau kanal.",
        "Hanya Windows 64-bit. Tidak ada versi macOS atau Linux.",
        "Rendering 3D bergantung pada WebGL dan GPU. Pada perangkat lemah, tampilan bisa lambat.",
        "Pengembangan saat ini bergantung pada satu pengembang utama.",
    ]))
    a(("fig", f"{FIG}/fig4_risiko.png", 14, ""))
    a(("small", "Penilaian dalam gambar 4 bersifat kualitatif dan disusun dari kondisi produk, bukan dari data pasar."))
    # 8
    a(("pb",))
    a(("h1", "8. Status legal"))
    a(("p", "Bagian ini merangkum <i>legal/SYARAT_PENGGUNAAN.txt</i> dan bukan nasihat hukum. Rujuk teks lengkapnya bila "
            "diperlukan keputusan hukum."))
    a(("table", [
        ["Aspek", "Ringkasan ketentuan"],
        ["Kepemilikan", "Hak cipta dan kepemilikan kode ada pada penyusun (Habil Abdillah, 2026)."],
        ["Hak pengguna", "Lisensi non-eksklusif, tidak dapat dialihkan, dan dapat dicabut."],
        ["Batasan", "Dilarang menjual, menyalin, mengubah, atau melakukan rekayasa balik. Pemberitahuan hak cipta wajib dipertahankan. Nama produk tidak boleh dipakai tanpa izin."],
        ["Komponen pihak ketiga", "three.js, geotiff.js, sql.js, dan polygon-clipping (memuat splaytree, MIT, dan robust-predicates, Unlicense) berlisensi MIT. Teks lisensinya ada di legal-ow/."],
        ["Hasil teknis", "Hasil model dan analisis hanya pendukung keputusan. Pengguna yang kompeten wajib memverifikasinya."],
        ["Jaminan dan tanggung jawab", "Perangkat lunak tanpa jaminan. Batas tanggung jawab diatur dalam ketentuan."],
        ["Data dan privasi", "Data diproses lokal. Tidak ada data yang dikirim keluar. Pencadangan data adalah tanggung jawab pengguna."],
        ["Lisensi kunci", "Kunci dibuat dengan kunci privat yang disimpan offline oleh pemilik."],
    ], [4.2, 12.3]))
    # 9
    a(("pb",))
    a(("h1", "9. Pertanyaan untuk ahli IT dan programmer"))
    a(("qa", "Apa stack-nya?", "Electron 44 sebagai pembungkus, satu berkas HTML dengan JavaScript, three.js r128 untuk 3D, dan sql.js "
                              "untuk SQLite. Tidak ada backend atau server lokal. Paket dibuat dengan electron-builder."))
    a(("qa", "Bagaimana data disimpan?", "Di file .owproj berbasis SQLite yang dipilih pengguna, termasuk susunan folder Project Tree. "
                                         "Tidak ada database terpusat."))
    a(("qa", "Apakah aplikasi memeriksa pembaruan atau mengirim data?", "Tidak. Konfigurasi publish bernilai null, sehingga tidak ada "
                                                                         "pemeriksaan pembaruan online. Pembaruan diberikan lewat installer baru."))
    a(("qa", "Seberapa aman jendela Electron-nya?", "contextIsolation aktif, nodeIntegration mati, sandbox aktif; Electron Fuses mematikan "
                                                   "runAsNode dan inspect serta memvalidasi integritas asar. Tautan web dibuka di peramban sistem."))
    a(("qa", "Bagaimana lisensi diverifikasi?", "Kunci berformat GCEX1 ditandatangani dengan Ed25519. Aplikasi memakai kunci publik untuk "
                                               "memverifikasi tanda tangan, lalu mencocokkan ID mesin (SHA-256 dari MachineGuid). Lisensi "
                                               "disimpan di lisensi.json pada folder data aplikasi pengguna."))
    a(("qa", "Bagaimana kualitas build diperiksa?", "CI membangun installer Windows x64 dan menjalankan pemeriksaan fuses, asar, serta "
                                                   "gerbang lisensi. Setiap rilis menerbitkan installer beserta SHA256SUMS."))
    a(("qa", "Apakah demo mengubah data pengguna?", "Tidak. Demo memakai paket data simulasi di dalam aplikasi. Bila project sedang terbuka, "
                                                   "aplikasi meminta konfirmasi dan memuat ulang sebagai project baru; berkas project yang "
                                                   "tersimpan tidak disentuh."))
    # 10
    a(("pb",))
    a(("h1", "10. Pertanyaan untuk investor teknologi"))
    a(("qa", "Masalah apa yang diselesaikan?", "Pemetaan, pemodelan dan analisis tubuh bijih yang tetap berjalan tanpa koneksi, dengan "
                                              "data yang tidak meninggalkan perangkat. Ini relevan untuk lokasi tambang dengan jaringan "
                                              "terbatas atau kebijakan data yang ketat."))
    a(("qa", "Siapa penggunanya?", "Tim geologi, grade control, dan perencanaan tambang yang bekerja dengan data bor, kanal, dan peta."))
    a(("qa", "Bagaimana pengguna baru belajar?", "Lewat tombol Demo yang memperagakan alur kerja dengan data simulasi, lalu tutorial PDF "
                                                "bergambar per fitur."))
    a(("qa", "Bagaimana model bisnisnya?", "Dokumen ini tidak memuat harga atau model lisensi komersial. Keputusan tersebut ada pada pemilik produk."))
    a(("qa", "Bagaimana posisi kompetitifnya?", "Dokumen ini tidak memuat analisis pasar atau pesaing. Perlu riset terpisah sebelum dipakai "
                                               "untuk keputusan investasi."))
    a(("qa", "Seberapa siap produknya?", f"Versi {VER} sudah memiliki fitur inti yang berjalan dan terdistribusi. Validasi menyeluruh "
                                        "pada data proyek nyata belum dilaporkan. Ini adalah langkah utama yang perlu dibuktikan."))
    a(("qa", "Apa risiko utamanya?", "Ketergantungan pada satu pengembang, belum adanya validasi lapangan yang luas, dan distribusi hanya "
                                    "untuk Windows. Lihat bagian 7."))
    a(("qa", "Apa langkah berikutnya yang logis?", "Validasi pada beberapa data proyek, dokumentasi pengguna yang lebih lengkap, uji "
                                                  "kinerja pada perangkat kelas kantor, dan kajian pasar."))
    # 11
    a(("h1", "11. Sumber dan catatan"))
    a(("ul", [
        "app-ow/index.html: logika aplikasi, termasuk skenario demo.",
        "builder-ow.json: versi dan konfigurasi paket.",
        "legal/SYARAT_PENGGUNAAN.txt dan legal-ow/: ketentuan dan lisensi pihak ketiga.",
        "tools/lisensi/BACA_SAYA.md: skema kunci lisensi.",
        "docs/PANDUAN_INSTALL.md: riwayat fitur per versi.",
    ]))
    a(("small", "Semua contoh pada dokumen ini bersifat umum. Tidak ada nama perusahaan, Hole ID, atau koordinat proyek nyata."))
    return B
