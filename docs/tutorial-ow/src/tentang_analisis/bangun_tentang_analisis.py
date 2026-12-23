"""Bangun "Tentang — Studio Analisis" (Indonesia) dan "About — Analysis Studio" (English), PDF.

    python docs/tutorial-ow/src/tentang_analisis/bangun_tentang_analisis.py   (keluaran: docs/tutorial-ow/)

Gambar: tangkapan layar Ore Works (Rust) pada data SIMULASI (sistem vein fiktif "Sigmoid + ekor kuda"),
gbr/id_*.jpg dan gbr/en_*.jpg. Butuh: reportlab.
"""
import sys
from datetime import date
from pathlib import Path
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import cm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_JUSTIFY, TA_CENTER
from reportlab.platypus import (SimpleDocTemplate, Paragraph, Spacer, Image, Table, TableStyle, PageBreak,
                                KeepTogether)
from reportlab.platypus.tableofcontents import TableOfContents
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfbase.pdfmetrics import registerFontFamily

FD = "/usr/share/fonts/truetype/dejavu/"
pdfmetrics.registerFont(TTFont("DV", FD + "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("DVB", FD + "DejaVuSans-Bold.ttf"))
registerFontFamily("DV", normal="DV", bold="DVB", italic="DV", boldItalic="DVB")

HERE = Path(__file__).resolve().parent
GBR = Path(sys.argv[2]) if len(sys.argv) > 2 else HERE / "gbr"
ROOT = HERE.parents[3]
VERSI = next(l.split('"')[1] for l in open(ROOT / "oreworks-rs" / "Cargo.toml", encoding="utf-8") if l.startswith("version"))
BLUE = colors.HexColor("#185FA5"); GREY = colors.HexColor("#5F5E5A"); LIGHT = colors.HexColor("#E6F1FB")
TEAL = colors.HexColor("#0F766E"); SOFT = colors.HexColor("#F4F7FA")

st = {
    "title": ParagraphStyle("t", fontName="DVB", fontSize=26, leading=32, textColor=BLUE, alignment=TA_CENTER, spaceAfter=6),
    "sub": ParagraphStyle("s", fontName="DV", fontSize=12.5, leading=17, textColor=GREY, alignment=TA_CENTER, spaceAfter=4),
    "h1": ParagraphStyle("h1", fontName="DVB", fontSize=14.5, leading=19, textColor=BLUE, spaceBefore=8, spaceAfter=6),
    "h2": ParagraphStyle("h2", fontName="DVB", fontSize=11, leading=14.5, textColor=TEAL, spaceBefore=8, spaceAfter=3),
    "p": ParagraphStyle("b", fontName="DV", fontSize=9, leading=13.2, alignment=TA_JUSTIFY, spaceAfter=5),
    "li": ParagraphStyle("li", fontName="DV", fontSize=9, leading=13, leftIndent=12, bulletIndent=2, spaceAfter=2),
    "small": ParagraphStyle("sm", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, spaceAfter=4),
    "cap": ParagraphStyle("cap", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, alignment=TA_CENTER, spaceAfter=8),
    "cell": ParagraphStyle("c", fontName="DV", fontSize=8, leading=10.6),
    "cellb": ParagraphStyle("cb", fontName="DVB", fontSize=8, leading=10.6, textColor=colors.white),
    "kunci": ParagraphStyle("k", fontName="DVB", fontSize=8, leading=10.6, textColor=TEAL),
    "toc1": ParagraphStyle("toc1", fontName="DV", fontSize=9.5, leading=14, leftIndent=8),
}
P = lambda t, s="p": Paragraph(t, st[s])
LI = lambda t: Paragraph(t, st["li"], bulletText="•")


class Dok(SimpleDocTemplate):
    """dokumen dengan daftar isi otomatis dari judul h1"""

    def afterFlowable(self, f):
        if isinstance(f, Paragraph) and f.style.name == "h1":
            self.notify("TOCEntry", (0, f.getPlainText(), self.page))


def tabel(rows, widths, kunci_kiri=False):
    data = [[P(c, "cellb") for c in rows[0]]]
    for r in rows[1:]:
        data.append([P(str(c), "kunci" if (kunci_kiri and j == 0) else "cell") for j, c in enumerate(r)])
    t = Table(data, colWidths=[w * cm for w in widths], repeatRows=1)
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), BLUE), ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("GRID", (0, 0), (-1, -1), 0.4, colors.HexColor("#B4B2A9")),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, LIGHT]),
        ("LEFTPADDING", (0, 0), (-1, -1), 4), ("RIGHTPADDING", (0, 0), (-1, -1), 4),
        ("TOPPADDING", (0, 0), (-1, -1), 3), ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
    ]))
    return t


def kotak(isi):
    """kotak ringkas berlatar lembut (fungsi / masukan / keluaran per tab)"""
    t = Table([[isi]], colWidths=[17 * cm])
    t.setStyle(TableStyle([("BACKGROUND", (0, 0), (-1, -1), SOFT), ("BOX", (0, 0), (-1, -1), 0.5, colors.HexColor("#C9D6E3")),
                           ("LEFTPADDING", (0, 0), (-1, -1), 7), ("RIGHTPADDING", (0, 0), (-1, -1), 7),
                           ("TOPPADDING", (0, 0), (-1, -1), 5), ("BOTTOMPADDING", (0, 0), (-1, -1), 5)]))
    return t


def gambar(f, lebar_cm, cap):
    from reportlab.lib.utils import ImageReader
    w, h = ImageReader(str(f)).getSize()
    im = Image(str(f), width=lebar_cm * cm, height=lebar_cm * cm * h / w)
    return KeepTogether([im, P(cap, "cap")])


# ------------------------------------------------------------------ isi dwibahasa
# setiap tab: (nomor gambar, judul, fungsi, masukan/parameter [daftar], keluaran [daftar], keterangan gambar)
L = {
"id": dict(
    berkas="Tentang_Studio_Analisis.pdf",
    judul="Tentang Studio Analisis",
    sub=f"Ore Works (Rust) {VERSI} · jendela Analisis",
    sub2="Referensi sistematis: tujuan, alur kerja, 12 tab, lapisan 3D, ekspor, dan batasan",
    catatan_data="Semua gambar memakai data SIMULASI (sistem vein fiktif \"Sigmoid + ekor kuda\", 41 lubang bor fiktif). "
                 "Tidak ada nama perusahaan, Hole ID, atau koordinat proyek nyata.",
    daftar_isi="Daftar isi",
    h_ringkas="1. Ringkasan",
    ringkas=[
        "<b>Studio Analisis</b> adalah jendela di Ore Works yang mengubah data bor (collar, survey, assay, log geologi) "
        "dan wireframe domain menjadi <b>intercept per domain vein</b>, lalu menghitung statistik geokimia, geometri "
        "bijih, dan target pemboran dari intercept itu. Semua perhitungan berjalan di komputer pengguna, tanpa koneksi.",
        "Hasilnya tampil sebagai tabel dan grafik di jendela, sebagai <b>lapisan 3D</b> di viewport, sebagai peta level "
        "yang bisa dibawa ke Layout peta, dan sebagai berkas CSV. Analisis mengikuti <b>folder aktif</b> di Project Tree "
        "(Data bor, Wireframe, Solid) dan dihitung ulang saat data berubah.",
    ],
    tujuan_h="Pertanyaan yang dijawab",
    tujuan=[
        "Seberapa tebal dan berkadar tiap vein, dan bagaimana sebarannya sepanjang jurus dan kedalaman?",
        "Di mana vein saling bertemu, dan apakah pertemuan itu lebih kaya?",
        "Bagian mana yang belum diuji bor grade control, dan zona mana yang masih terbuka?",
        "Struktur apa yang menggeser atau memotong vein?",
    ],
    h_buka="2. Membuka jendela dan tata letak",
    buka=[
        "Buka lewat menu <b>Analisis → Analisis (domain, long section, profil)…</b> atau tombol <b>Analisis</b> di bilah alat. "
        "Jendela bisa digeser dan diubah ukurannya; viewport 3D tetap aktif di belakangnya.",
    ],
    tata_letak=[
        ["Bagian", "Isi"],
        ["Unsur aktif", "Unsur kadar yang dipakai semua tab (bawaan Au). Mengubahnya menghitung ulang kadar, GT, warna, dan legenda."],
        ["Baris tab", "12 tab dalam dua baris: Dashboard geokimia, Domain, Ringkasan, Long section, Profil strike, Pertemuan vein, "
                      "Profil vertikal, Envelope, Belum teruji, ⚙ Interpretasi struktur, ⚑ Potensi terbuka, ★ Peta level."],
        ["Lapisan 3D", "Kotak centang untuk menampilkan hasil di viewport: Envelope (dengan opasitas), Pertemuan ≥ 2 vein, "
                       "Zona belum teruji GC, ■ Dasar oksida, ■ Puncak sulfida, ⚑ Potensi terbuka."],
        ["Isi tab", "Parameter tab di bagian atas, lalu tabel atau grafik. Arahkan kursor ke titik grafik untuk melihat lubang, RL, dan kadar."],
    ],
    cap_buka="Gambar 1. Data simulasi di viewport 3D sebelum jendela Analisis dibuka.",
    h_alur="3. Alur kerja",
    alur=[
        ["Langkah", "Yang dilakukan", "Tab"],
        ["1. Data", "Impor collar / survey / assay / geologi dan topografi; susun folder aktif bila perlu.", "—"],
        ["2. Domain", "Tentukan sumber domain: wireframe impor bernama Domain, atau kolom log geologi (mis. Vein_Type).", "Domain"],
        ["3. Ringkas", "Periksa jumlah intercept, tebal, dan kadar per domain.", "Ringkasan, Dashboard geokimia"],
        ["4. Geometri", "Lihat sebaran sepanjang jurus dan kedalaman, pertemuan vein, dan selubung kadar.", "Long section, Profil strike, Pertemuan vein, Profil vertikal, Envelope"],
        ["5. Target", "Cari bagian yang belum diuji, usulan struktur, dan zona terbuka; buat peta level.", "Belum teruji, Interpretasi struktur, Potensi terbuka, Peta level"],
        ["6. Bawa keluar", "Nyalakan lapisan 3D, ekspor CSV, kirim lubang usulan ke Plan bor, peta ke Layout peta.", "Lapisan 3D, ⇩ CSV"],
    ],
    h_domain="4. Domain dan intercept",
    domain=[
        "Semua tab bekerja pada <b>intercept</b>: potongan lubang bor yang berada di dalam satu domain vein. Ada dua sumber:",
    ],
    domain_li=[
        "<b>Wireframe impor</b> yang diberi nama Domain (panel Wireframe): lubang disampel tiap ≤ 1 m; sampel di dalam wireframe menjadi intercept.",
        "<b>Kolom log geologi</b> (centang <i>Domain dari kolom geologi</i>): tiap kode menjadi satu domain; interval berurutan "
        "bernilai sama (celah ≤ 0,5 m) digabung. Lubang yang kolomnya terisi memakai domain logging dan menggantikan sumber lain.",
    ],
    h_tab="5. Referensi per tab",
    tab_intro="Setiap tab di bawah ini dijelaskan dengan pola yang sama: <b>fungsi</b>, <b>masukan dan parameter</b> (dengan nilai bawaan), "
              "<b>keluaran</b>, lalu tangkapan layar dari data simulasi.",
    ringkas_tab=[
        ["Tab", "Pertanyaan", "Keluaran utama"],
        ["Dashboard geokimia", "Bagaimana statistik assay?", "Kartu KPI, box plot, korelasi, distribusi, profil vertikal unsur"],
        ["Domain", "Dari mana domain berasal?", "Tabel domain · intercept · lubang · total panjang"],
        ["Ringkasan", "Seberapa tebal dan kaya tiap domain?", "Tabel per domain (tebal, kadar, GT, RL, panjang strike)"],
        ["Long section", "Di mana intercept sepanjang jurus?", "Grafik jarak strike × RL, warna GT"],
        ["Profil strike", "Bagaimana GT dan tebal berubah sepanjang jurus?", "Kurva per bin + puncak & dasar intercept"],
        ["Pertemuan vein", "Apakah pertemuan vein lebih kaya?", "Perbandingan GT / tebal / kadar, rasio"],
        ["Profil vertikal", "Bagaimana kadar berubah terhadap RL / kedalaman?", "Profil per pita, unsur / rasio / % kode"],
        ["Envelope", "Seberapa luas selubung kadar tiap domain?", "Lembar 3D + tabel titik, segitiga, kadar, RL"],
        ["Belum teruji", "Bagian mana di bawah dasar GC belum dibor?", "Lembar zona belum teruji + grafik"],
        ["⚙ Interpretasi struktur", "Struktur apa yang menggeser vein?", "Usulan bidang dengan uji signifikansi"],
        ["⚑ Potensi terbuka", "Zona mana yang masih terbuka?", "Zona berperingkat P1, P2, … + lubang usulan"],
        ["★ Peta level", "Seperti apa kadar di satu RL?", "Peta horizontal siap Layout peta"],
    ],
    fungsi="Fungsi", masukan="Masukan dan parameter", keluaran="Keluaran", bawaan="bawaan",
    tabs=[
        (1, "5.1 Domain", "Mengatur sumber domain dan membentuk intercept untuk semua tab.",
         ["<i>Domain dari kolom geologi</i> + pilihan kolom (mis. Vein_Type)", "<i>Abaikan nilai</i>: 0; -; NA; N/A; W; WASTE; NONE",
          "<i>Jarak gabung ≤</i> (bawaan 3 m) dan <i>GT min</i>", "<i>Hitung ulang sekarang</i> atau <i>Otomatis saat data berubah</i>"],
         ["Tabel Domain · Intercept · Lubang · Total panjang, urut jumlah intercept",
          "Baris status: jumlah zona pertemuan vein dan bin belum teruji"],
         "Gambar 2. Tab Domain: domain dari kolom Vein_Type, empat domain VS1–VS4."),
        (2, "5.2 Ringkasan", "Merangkum geometri bijih per domain dari intercept.",
         ["Domain (semua / satu domain)", "Strike (°), bin (bawaan 25 m), cut-off GT (bawaan 0,60)", "<i>hanya GC</i>, tombol Hitung, ⇩ CSV"],
         ["Per domain: intercept, lubang, tebal sebenarnya median, kadar median, GT median, % GT ≥ cut-off, RL min / maks, panjang strike",
          "CSV <i>Intercept_ore_geometry.csv</i>"],
         "Gambar 3. Tab Ringkasan. Contoh: VS1 37 intercept, tebal median 1,47 m, GT median 6,03 g/t·m."),
        (3, "5.3 Dashboard geokimia", "Statistik otomatis seluruh sampel assay, ditimbang panjang sampel.",
         ["Bilah saring: Sumber (semua / GC / eksplorasi / channel), Kelompok, Domain, Bench, Unsur",
          "<i>Log</i>, <i>Bobot panjang</i>, <i>DL dihitung</i>, ⇩ CSV"],
         ["Kartu: jumlah sampel, panjang, lubang / channel, rata-rata tertimbang, top-cut P97,5, % = DL",
          "Panel: statistik deskriptif (box plot / batang / histogram / tabel), korelasi antarunsur Spearman (≥ 8 pasangan), "
          "distribusi (histogram / probabilitas), profil vertikal unsur dan rasio, rasio sendiri",
          "Dasar oksida dan puncak sulfida per lubang (lapisan 3D)"],
         "Gambar 4. Dashboard geokimia: kartu KPI dan box plot Au / Ag."),
        (5, "5.4 Long section", "Menampilkan posisi intercept sepanjang jurus terhadap RL.",
         ["Domain, Strike, bin, cut-off GT, hanya GC, Hitung"],
         ["Grafik jarak sepanjang strike (m) × RL: warna = GT (log 0,2 → 8 g/t·m), ukuran ∝ tebal sebenarnya, "
          "garis tebal = lubang eksplorasi; jejak struktur (putus-putus = usulan)"],
         "Gambar 5. Long section dengan cut-off GT 1,5."),
        (6, "5.5 Profil strike", "Melihat perubahan GT dan tebal sepanjang jurus per bin untuk satu domain.",
         ["Domain (mis. VS1), Strike, bin, cut-off GT"],
         ["Kurva GT median dan tebal sebenarnya median per bin", "Grafik puncak dan dasar intercept per bin"],
         "Gambar 6. Profil strike domain VS1."),
        (7, "5.6 Pertemuan vein", "Mencari zona tempat dua domain atau lebih bertemu di sepanjang lubang dan membandingkan kadarnya.",
         ["Zona = intercept yang bersambung dalam jarak gabung; dianggap pertemuan bila ≥ 2 domain dan GT ≥ GT min",
          "Domain, Strike, bin, cut-off GT"],
         ["Batang GT, tebal sepanjang lubang, dan kadar tertimbang: pertemuan ≥ 2 vs vein tunggal",
          "Baris ringkas: jumlah zona, % pertemuan, rasio GT, rasio kadar", "Lapisan 3D titik pertemuan (warna ∝ GT, persentil 90)"],
         "Gambar 7. Pertemuan vein: pada data simulasi GT pertemuan ±3× vein tunggal."),
        (8, "5.7 Profil vertikal", "Melihat kadar terhadap RL atau kedalaman dari topografi.",
         ["Domain, Sumbu (RL / Kedalaman dari topografi), Pita (bawaan 10 m), min sampel per pita",
          "Baris: Unsur, Rasio (mis. Ag/Au), % kode geologi (mis. Lith = QV); + Panel, ⇩ CSV"],
         ["Satu profil per baris; angka kecil = jumlah sampel per pita"],
         "Gambar 8. Profil vertikal per pita 10 m: Au, rasio Ag/Au, % QV."),
        (9, "5.8 Envelope", "Membentuk selubung kadar per domain sebagai lembar 3D.",
         ["Envelope adaptif: bidang tengah RBF ± ½ tebal sebenarnya, dibatasi GT ≥ cut-off dan jangkauan dari intercept; tepi membulat (lensa)",
          "GT min (0,60 g/t·m), grid (4 m), jangkauan (50 m), min intercept (8)",
          "<i>Hitung ulang envelope saat data berubah</i>, <i>Hitung envelope sekarang</i>"],
         ["Tabel per domain: titik lembar, segitiga, kadar min / median / maks, RL min / maks",
          "Lapisan 3D berwarna kadar, opasitas diatur dengan slider"],
         "Gambar 9. Envelope empat domain; lapisan 3D tampil di belakang jendela."),
        (10, "5.9 Belum teruji", "Menunjukkan bagian domain di bawah dasar grade control yang belum ditembus bor.",
         ["Strike, dip, sampai RL (target), bin, min lubang", "Dasar GC per bin: Median / Persentil 25 / Terdalam",
          "Trajektori GC, PDH / eksplorasi, Collar, Hole ID eksplorasi; Hitung ulang"],
         ["Grafik: titik oranye = dasar (EOH) lubang GC, garis = dasar GC per bin, kuning = zona belum teruji sampai RL target",
          "Lapisan 3D lembar zona belum teruji"],
         "Gambar 10. Zona belum teruji sampai RL 120, bin 20 m."),
        (11, "5.10 ⚙ Interpretasi struktur", "Mengusulkan bidang struktur dari geometri intercept dan data lapangan.",
         ["Empat sumber usulan: (1) ujung ore — GT bin ≥ cut-off lalu turun tajam padahal ada data bor; "
          "(2) pergeseran bidang tengah domain antar bin; (3) kelompok log sesar (kode di menu Struktur); (4) domain sejajar 5–40 m",
          "GT cut-off (0,60), ujung turun < 0,25 × GT, pergeseran ≥ 15 m, signifikansi p ≤ 0,050 (Mann-Whitney), selisih ≥ 2 σ, min lubang per sisi 3, maks usulan per domain 3"],
         ["Grafik dan tabel usulan (bukti, skor, pergeseran)", "<i>✓ Terima</i> → masuk menu Struktur (bisa diedit); <i>✗ Tolak</i> → tidak diusulkan lagi",
          "Hubungan struktur – kadar; pengukuran vein lapangan dibandingkan dengan domain"],
         "Gambar 11. Interpretasi struktur: usulan ujung VS1 dan VS3 ke utara."),
        (12, "5.11 ⚑ Potensi terbuka", "Menggabungkan bukti bahwa mineralisasi belum tertutup bor menjadi zona berperingkat.",
         ["Bukti: lubang berakhir di mineralisasi (Au ujung ≥ 0,50 g/t pada 3 m terakhir), intercept PDH di bawah dasar GC, "
          "tepi sel long section (10 m) tanpa intercept dalam 25 m", "GT intercept ≥ 0,60, koridor bidang domain ± 15 m, zona di 3D 15, ukuran simbol"],
         ["Zona P1, P2, … berperingkat", "Lapisan 3D (kerucut ujung lubang, oktahedron PDH, panah tepi, bola zona teratas)",
          "CSV <i>Potensi_terbuka.csv</i>; lubang usulan ke plan <i>Usulan potensi terbuka</i> (Az / Dip dari Plan bor, menembus zona + 10 m)"],
         "Gambar 12. Potensi terbuka: 22 zona berperingkat."),
        (13, "5.12 ★ Peta level", "Membuat peta horizontal pada satu RL dari hasil analisis.",
         ["RL (bawaan 160), tebal irisan ± 5 m, langkah 5", "Mode Anomali (interpolasi) atau kelas Au (mis. 0,4; 0,5; 1; 3)",
          "Anisotropi: tegak lurus strike 4,0, jangkauan searah strike 40 m, resolusi sel 1,5 m", "Arsir alterasi dominan, wireframe (garis tengah / outline), kontur topografi"],
         ["Kadar interpolasi anisotropik (IDW, 16 tetangga), arsir alterasi, titik tembus lubang, garis tengah domain, struktur, plan bor",
          "Judul, panah utara, skala, legenda, grid; siap dibawa ke Layout peta (PNG / PDF)"],
         "Gambar 13. Peta level RL 160 ± 5 m."),
    ],
    h_3d="6. Lapisan 3D",
    lap=[
        ["Lapisan", "Isi di viewport", "Sumber"],
        ["Envelope", "Lembar selubung kadar per domain, warna kadar, opasitas diatur slider", "Envelope"],
        ["Pertemuan ≥ 2 vein", "Titik tengah zona pertemuan, warna ∝ GT", "Pertemuan vein"],
        ["Zona belum teruji GC", "Lembar dari dasar GC per bin turun ke RL target", "Belum teruji"],
        ["■ Dasar oksida / ■ Puncak sulfida", "Titik batas oksidasi per lubang + permukaan Delaunay", "Dashboard geokimia"],
        ["⚑ Potensi terbuka", "Simbol bukti dan bola zona teratas", "Potensi terbuka"],
    ],
    cap_3d="Gambar 14. Hasil analisis di 3D setelah jendela ditutup: envelope dan potensi terbuka tetap tampil.",
    h_ekspor="7. Ekspor dan tindak lanjut",
    ekspor=[
        "<b>⇩ CSV</b> di Ringkasan / Long section / Profil strike: <i>Intercept_ore_geometry.csv</i>.",
        "<b>⇩ CSV</b> di Dashboard geokimia dan Profil vertikal: statistik dan profil.",
        "<b>Potensi terbuka</b>: <i>Potensi_terbuka.csv</i> dan lubang usulan ke Plan bor.",
        "<b>Interpretasi struktur</b>: usulan yang diterima masuk menu Struktur.",
        "<b>Peta level</b>: dibawa ke Layout peta untuk PNG / PDF.",
    ],
    h_batas="8. Catatan dan batasan",
    batas=[
        "Hasil analisis adalah <b>pendukung keputusan</b>. Pengguna yang kompeten wajib memverifikasinya sebelum dipakai untuk keputusan teknis.",
        "Kualitas hasil bergantung pada data: survey, log geologi yang konsisten, dan penamaan domain.",
        "Analisis mengikuti folder aktif; periksa folder aktif bila hasil terasa berbeda dari yang diharapkan.",
        "Fitur analisis belum diverifikasi pada data proyek nyata yang lengkap.",
    ],
    h_glos="9. Glosarium",
    glos=[
        ["Istilah", "Arti"],
        ["Intercept", "Potongan lubang bor di dalam satu domain vein."],
        ["Tebal sebenarnya", "Tebal intercept tegak lurus bidang vein (bukan panjang sepanjang lubang)."],
        ["GT", "Kadar × tebal (g/t·m); ukuran kandungan logam per satuan luas vein."],
        ["GC / PDH / EXP / CH", "Grade control / bor pra-produksi / eksplorasi / channel sampling."],
        ["EOH", "End of hole, dasar lubang bor."],
        ["Top-cut P97,5", "Batas atas kadar pada persentil 97,5 untuk meredam nilai ekstrem."],
        ["DL", "Detection limit, batas deteksi laboratorium."],
        ["Spearman", "Korelasi peringkat antarunsur, tahan terhadap nilai ekstrem."],
        ["Mann-Whitney", "Uji beda dua kelompok tanpa asumsi distribusi; dipakai untuk signifikansi usulan struktur."],
        ["RBF", "Radial basis function, interpolasi permukaan halus dari titik."],
        ["IDW", "Inverse distance weighting, interpolasi dengan bobot jarak terbalik."],
    ],
    kaki="Ore Works (Rust) · Tentang Studio Analisis",
    hal="hal.",
),
"en": dict(
    berkas="About_Analysis_Studio.pdf",
    judul="About the Analysis Studio",
    sub=f"Ore Works (Rust) {VERSI} · Analysis window",
    sub2="A systematic reference: purpose, workflow, the 12 tabs, 3D layers, exports and limits",
    catatan_data="All figures use SIMULATED data (fictitious vein system \"Sigmoid + horsetail\", 41 fictitious drillholes). "
                 "No real company names, Hole IDs or project coordinates.",
    daftar_isi="Contents",
    h_ringkas="1. Overview",
    ringkas=[
        "The <b>Analysis Studio</b> is the Ore Works window that turns drillhole data (collar, survey, assay, geology log) "
        "and domain wireframes into <b>intercepts per vein domain</b>, then computes geochemical statistics, orebody "
        "geometry and drilling targets from those intercepts. Everything runs on the user's computer, offline.",
        "Results appear as tables and charts in the window, as <b>3D layers</b> in the viewport, as a level map that can "
        "go to Map layout, and as CSV files. The analysis follows the <b>active folder</b> in the Project Tree "
        "(Drillhole data, Wireframe, Solid) and is recomputed when the data change.",
    ],
    tujuan_h="Questions it answers",
    tujuan=[
        "How thick and how rich is each vein, and how does that vary along strike and with depth?",
        "Where do veins meet, and are those intersections richer?",
        "Which parts have not been tested by grade-control drilling, and which zones are still open?",
        "Which structures offset or cut the veins?",
    ],
    h_buka="2. Opening the window and layout",
    buka=[
        "Open it from <b>Analysis → Analysis (domain, long section, profile)…</b> or the <b>Analysis</b> toolbar button. "
        "The window can be moved and resized; the 3D viewport stays live behind it.",
    ],
    tata_letak=[
        ["Part", "Content"],
        ["Active element", "The grade element used by every tab (Au by default). Changing it recomputes grade, GT, colours and legend."],
        ["Tab rows", "12 tabs in two rows: Geochemistry dashboard, Domain, Summary, Long section, Strike profile, Vein intersections, "
                     "Vertical profile, Envelope, Untested, ⚙ Structural interpretation, ⚑ Open potential, ★ Level map."],
        ["3D layers", "Check boxes that show results in the viewport: Envelope (with opacity), Intersections ≥ 2 veins, "
                      "GC untested zone, ■ Oxide base, ■ Sulphide top, ⚑ Open potential."],
        ["Tab body", "Tab parameters on top, then a table or chart. Hover a chart point to see hole, RL and grade."],
    ],
    cap_buka="Figure 1. Simulated data in the 3D viewport before the Analysis window is opened.",
    h_alur="3. Workflow",
    alur=[
        ["Step", "What you do", "Tab"],
        ["1. Data", "Import collar / survey / assay / geology and topography; arrange the active folder if needed.", "—"],
        ["2. Domains", "Choose the domain source: imported wireframes with a Domain name, or a geology-log column (e.g. Vein_Type).", "Domain"],
        ["3. Summarise", "Check intercept count, thickness and grade per domain.", "Summary, Geochemistry dashboard"],
        ["4. Geometry", "Look at distribution along strike and with depth, vein intersections and the grade shell.", "Long section, Strike profile, Vein intersections, Vertical profile, Envelope"],
        ["5. Targets", "Find untested ground, structure proposals and open zones; make a level map.", "Untested, Structural interpretation, Open potential, Level map"],
        ["6. Take it out", "Turn on 3D layers, export CSV, send proposed holes to Drill plan, the map to Map layout.", "3D layers, ⇩ CSV"],
    ],
    h_domain="4. Domains and intercepts",
    domain=["Every tab works on <b>intercepts</b>: the parts of a drillhole that lie inside one vein domain. There are two sources:"],
    domain_li=[
        "<b>Imported wireframes</b> given a Domain name (Wireframe panel): holes are sampled every ≤ 1 m; samples inside the wireframe become intercepts.",
        "<b>A geology-log column</b> (tick <i>Domain from geology column</i>): every code becomes a domain; consecutive intervals "
        "with the same value (gap ≤ 0.5 m) are merged. Holes with that column filled use the logged domains and override other sources.",
    ],
    h_tab="5. Tab-by-tab reference",
    tab_intro="Each tab below follows the same pattern: <b>purpose</b>, <b>inputs and parameters</b> (with defaults), <b>outputs</b>, "
              "then a screenshot on the simulated data.",
    ringkas_tab=[
        ["Tab", "Question", "Main output"],
        ["Geochemistry dashboard", "What do the assay statistics look like?", "KPI cards, box plot, correlation, distribution, element vertical profile"],
        ["Domain", "Where do the domains come from?", "Table of domain · intercepts · holes · total length"],
        ["Summary", "How thick and rich is each domain?", "Per-domain table (thickness, grade, GT, RL, strike length)"],
        ["Long section", "Where are the intercepts along strike?", "Strike distance × RL chart coloured by GT"],
        ["Strike profile", "How do GT and thickness change along strike?", "Per-bin curves + intercept top & base"],
        ["Vein intersections", "Are vein intersections richer?", "GT / thickness / grade comparison and ratios"],
        ["Vertical profile", "How does grade change with RL / depth?", "Per-band profiles of element / ratio / % code"],
        ["Envelope", "How large is each domain's grade shell?", "3D sheet + table of points, triangles, grade, RL"],
        ["Untested", "Which ground below the GC base is undrilled?", "Untested-zone sheet + chart"],
        ["⚙ Structural interpretation", "Which structures offset the veins?", "Plane proposals with a significance test"],
        ["⚑ Open potential", "Which zones are still open?", "Ranked zones P1, P2, … + proposed holes"],
        ["★ Level map", "What does grade look like at one RL?", "Horizontal map ready for Map layout"],
    ],
    fungsi="Purpose", masukan="Inputs and parameters", keluaran="Outputs", bawaan="default",
    tabs=[
        (1, "5.1 Domain", "Sets the domain source and builds the intercepts used by every tab.",
         ["<i>Domain from geology column</i> + column choice (e.g. Vein_Type)", "<i>Ignore values</i>: 0; -; NA; N/A; W; WASTE; NONE",
          "<i>Merge distance ≤</i> (default 3 m) and <i>GT min</i>", "<i>Recalculate now</i> or <i>Automatic when data change</i>"],
         ["Table Domain · Intercepts · Holes · Total length, sorted by intercept count",
          "Status line: number of vein-intersection zones and untested bins"],
         "Figure 2. Domain tab: domains from the Vein_Type column, four domains VS1–VS4."),
        (2, "5.2 Summary", "Summarises orebody geometry per domain from the intercepts.",
         ["Domain (all / one)", "Strike (°), bin (default 25 m), cut-off GT (default 0.60)", "<i>GC only</i>, Compute button, ⇩ CSV"],
         ["Per domain: intercepts, holes, median true thickness, median grade, median GT, % GT ≥ cut-off, RL min / max, strike length",
          "CSV <i>Intercept_ore_geometry.csv</i>"],
         "Figure 3. Summary tab. Example: VS1 37 intercepts, median thickness 1.47 m, median GT 6.03 g/t·m."),
        (3, "5.3 Geochemistry dashboard", "Automatic statistics on all assay samples, weighted by sample length.",
         ["Filter bar: Source (all / GC / exploration / channel), Group, Domain, Bench, Element",
          "<i>Log</i>, <i>Length weighting</i>, <i>DL included</i>, ⇩ CSV"],
         ["Cards: sample count, length, drillholes / channels, weighted mean, P97.5 top-cut, % = DL",
          "Panels: descriptive statistics (box plot / bars / histogram / table), Spearman inter-element correlation (≥ 8 pairs), "
          "distribution (histogram / probability), vertical profile of elements and ratios, custom ratios",
          "Oxide base and sulphide top per hole (3D layer)"],
         "Figure 4. Geochemistry dashboard: KPI cards and Au / Ag box plots."),
        (5, "5.4 Long section", "Shows where intercepts sit along strike against RL.",
         ["Domain, Strike, bin, cut-off GT, GC only, Compute"],
         ["Distance along strike (m) × RL chart: colour = GT (log 0.2 → 8 g/t·m), size ∝ true thickness, "
          "bold outline = exploration hole; structure traces (dashed = proposed)"],
         "Figure 5. Long section with a GT cut-off of 1.5."),
        (6, "5.5 Strike profile", "Shows how GT and thickness change along strike per bin for one domain.",
         ["Domain (e.g. VS1), Strike, bin, cut-off GT"],
         ["Median GT and median true-thickness curves per bin", "Intercept top and base per bin"],
         "Figure 6. Strike profile of domain VS1."),
        (7, "5.6 Vein intersections", "Finds zones where two or more domains meet along a hole and compares their grade.",
         ["Zone = intercepts joined within the merge distance; an intersection needs ≥ 2 domains and GT ≥ GT min",
          "Domain, Strike, bin, cut-off GT"],
         ["Bars of GT, thickness along hole and weighted grade: intersections ≥ 2 vs single vein",
          "Summary line: zone count, % intersections, GT ratio, grade ratio", "3D layer of intersection points (colour ∝ GT, 90th percentile)"],
         "Figure 7. Vein intersections: on the simulated data intersection GT is about 3× the single-vein GT."),
        (8, "5.7 Vertical profile", "Shows grade against RL or depth below topography.",
         ["Domain, Axis (RL / Depth from topography), Band (default 10 m), min samples per band",
          "Rows: Element, Ratio (e.g. Ag/Au), % geology code (e.g. Lith = QV); + Panel, ⇩ CSV"],
         ["One profile per row; small numbers = sample count per band"],
         "Figure 8. Vertical profile per 10 m band: Au, Ag/Au ratio, % QV."),
        (9, "5.8 Envelope", "Builds a grade shell per domain as a 3D sheet.",
         ["Adaptive envelope: RBF mid-plane ± ½ true thickness, limited by GT ≥ cut-off and range from intercepts; rounded closed edges (lens)",
          "GT min (0.60 g/t·m), grid (4 m), range (50 m), min intercepts (8)",
          "<i>Recalculate envelope when data change</i>, <i>Compute envelope now</i>"],
         ["Per-domain table: sheet points, triangles, grade min / median / max, RL min / max",
          "3D layer coloured by grade, opacity set with a slider"],
         "Figure 9. Envelopes of four domains; the 3D layer shows behind the window."),
        (10, "5.9 Untested", "Shows the parts of a domain below the grade-control base that no hole has reached.",
         ["Strike, dip, down to RL (target), bin, min holes", "GC base per bin: Median / 25th percentile / Deepest",
          "GC trajectory, PDH / exploration, Collar, exploration Hole ID; Recalculate"],
         ["Chart: orange dots = GC hole base (EOH), line = GC base per bin, yellow = untested zone down to the target RL",
          "3D layer of the untested-zone sheet"],
         "Figure 10. Untested zone down to RL 120, 20 m bins."),
        (11, "5.10 ⚙ Structural interpretation", "Proposes structural planes from intercept geometry and field data.",
         ["Four proposal sources: (1) ore edge — bin GT ≥ cut-off then drops sharply where holes exist; "
          "(2) offset of the domain mid-plane between bins; (3) fault-log groups (codes in the Structure menu); (4) parallel domains 5–40 m apart",
          "GT cut-off (0.60), edge drop < 0.25 × GT, offset ≥ 15 m, significance p ≤ 0.050 (Mann-Whitney), difference ≥ 2 σ, min holes per side 3, max proposals per domain 3"],
         ["Chart and table of proposals (evidence, score, offset)", "<i>✓ Accept</i> → goes to the Structure menu (editable); <i>✗ Reject</i> → not proposed again",
          "Structure–grade relationship; field vein measurements compared with domains"],
         "Figure 11. Structural interpretation: proposed northern ends of VS1 and VS3."),
        (12, "5.11 ⚑ Open potential", "Combines evidence that mineralisation is not yet closed off into ranked zones.",
         ["Evidence: holes ending in mineralisation (end Au ≥ 0.50 g/t over the last 3 m), PDH intercepts below the GC base, "
          "long-section cell edges (10 m) with no intercept within 25 m", "Intercept GT ≥ 0.60, domain-plane corridor ± 15 m, 15 zones in 3D, symbol size"],
         ["Ranked zones P1, P2, …", "3D layer (cones at hole ends, PDH octahedra, edge arrows, spheres for top zones)",
          "CSV <i>Potensi_terbuka.csv</i>; proposed holes to the plan <i>Open potential proposals</i> (Az / Dip from Drill plan, through the zone + 10 m)"],
         "Figure 12. Open potential: 22 ranked zones."),
        (13, "5.12 ★ Level map", "Makes a horizontal map of the analysis at one RL.",
         ["RL (default 160), slice thickness ± 5 m, step 5", "Mode Anomaly (interpolation) or Au classes (e.g. 0.4; 0.5; 1; 3)",
          "Anisotropy: perpendicular to strike 4.0, range along strike 40 m, cell resolution 1.5 m", "Dominant alteration hatching, wireframe (centre line / outline), topography contours"],
         ["Anisotropic interpolated grade (IDW, 16 neighbours), alteration hatching, hole pierce points, domain centre lines, structures, drill plan",
          "Title, north arrow, scale, legend, grid; ready for Map layout (PNG / PDF)"],
         "Figure 13. Level map at RL 160 ± 5 m."),
    ],
    h_3d="6. 3D layers",
    lap=[
        ["Layer", "In the viewport", "Source"],
        ["Envelope", "Grade-shell sheet per domain, grade colours, opacity slider", "Envelope"],
        ["Intersections ≥ 2 veins", "Centre points of intersection zones, colour ∝ GT", "Vein intersections"],
        ["GC untested zone", "Sheet from the GC base per bin down to the target RL", "Untested"],
        ["■ Oxide base / ■ Sulphide top", "Oxidation boundary points per hole + Delaunay surface", "Geochemistry dashboard"],
        ["⚑ Open potential", "Evidence symbols and spheres for the top zones", "Open potential"],
    ],
    cap_3d="Figure 14. Analysis results in 3D after the window is closed: envelope and open potential stay visible.",
    h_ekspor="7. Exports and follow-up",
    ekspor=[
        "<b>⇩ CSV</b> in Summary / Long section / Strike profile: <i>Intercept_ore_geometry.csv</i>.",
        "<b>⇩ CSV</b> in Geochemistry dashboard and Vertical profile: statistics and profiles.",
        "<b>Open potential</b>: <i>Potensi_terbuka.csv</i> and proposed holes to Drill plan.",
        "<b>Structural interpretation</b>: accepted proposals go to the Structure menu.",
        "<b>Level map</b>: taken to Map layout for PNG / PDF.",
    ],
    h_batas="8. Notes and limits",
    batas=[
        "Analysis results are <b>decision support</b>. A competent person must verify them before they are used for technical decisions.",
        "Result quality depends on the data: surveys, consistent geology logging and domain naming.",
        "The analysis follows the active folder; check it when results differ from what you expect.",
        "The analysis features have not yet been verified on complete real project data.",
    ],
    h_glos="9. Glossary",
    glos=[
        ["Term", "Meaning"],
        ["Intercept", "The part of a drillhole inside one vein domain."],
        ["True thickness", "Intercept thickness perpendicular to the vein plane (not the length along the hole)."],
        ["GT", "Grade × thickness (g/t·m); metal content per unit vein area."],
        ["GC / PDH / EXP / CH", "Grade control / pre-production drilling / exploration / channel sampling."],
        ["EOH", "End of hole."],
        ["P97.5 top-cut", "Upper grade cap at the 97.5th percentile to damp extreme values."],
        ["DL", "Laboratory detection limit."],
        ["Spearman", "Rank correlation between elements, robust to extreme values."],
        ["Mann-Whitney", "Distribution-free test of a difference between two groups; used for structure-proposal significance."],
        ["RBF", "Radial basis function, smooth surface interpolation from points."],
        ["IDW", "Inverse distance weighting interpolation."],
    ],
    kaki="Ore Works (Rust) · About the Analysis Studio",
    hal="p.",
),
}


def bangun(k, keluar):
    t = L[k]
    out = Path(keluar) / t["berkas"]

    def kaki(c, d):
        c.saveState()
        c.setFont("DV", 7.5); c.setFillColor(GREY)
        c.drawString(2 * cm, 1.2 * cm, t["kaki"])
        c.drawRightString(A4[0] - 2 * cm, 1.2 * cm, f"{t['hal']} {d.page}")
        c.setStrokeColor(colors.HexColor("#C9D6E3")); c.line(2 * cm, 1.55 * cm, A4[0] - 2 * cm, 1.55 * cm)
        c.restoreState()

    doc = Dok(str(out), pagesize=A4, leftMargin=2 * cm, rightMargin=2 * cm, topMargin=1.8 * cm, bottomMargin=2 * cm,
              title=t["judul"], author="Ore Works", subject=t["sub"])
    s = []
    # sampul
    s += [Spacer(1, 3 * cm), P(t["judul"], "title"), P(t["sub"], "sub"), P(t["sub2"], "sub"), Spacer(1, 0.6 * cm)]
    s.append(gambar(GBR / f"{k}_3d.jpg", 15.5, ""))
    s += [Spacer(1, 0.3 * cm), P(t["catatan_data"], "cap"), P("Desember 2026" if k == "id" else "December 2026", "cap"), PageBreak()]
    # daftar isi
    toc = TableOfContents(); toc.levelStyles = [st["toc1"]]
    s += [P(t["daftar_isi"], "h2"), toc, PageBreak()]
    # 1
    s.append(P(t["h_ringkas"], "h1"))
    s += [P(x) for x in t["ringkas"]]
    s.append(P(t["tujuan_h"], "h2"))
    s += [LI(x) for x in t["tujuan"]]
    # 2
    s.append(P(t["h_buka"], "h1"))
    s += [P(x) for x in t["buka"]]
    s.append(tabel(t["tata_letak"], [3.2, 13.8], kunci_kiri=True))
    s.append(Spacer(1, 0.3 * cm))
    s.append(gambar(GBR / f"{k}_buka.jpg", 15.5, t["cap_buka"]))
    # 3
    s.append(PageBreak())
    s.append(KeepTogether([P(t["h_alur"], "h1"), tabel(t["alur"], [2.4, 9.4, 5.2], kunci_kiri=True)]))
    # 4
    s.append(P(t["h_domain"], "h1"))
    s += [P(x) for x in t["domain"]]
    s += [LI(x) for x in t["domain_li"]]
    # 5
    s.append(PageBreak())
    s.append(P(t["h_tab"], "h1"))
    s.append(P(t["tab_intro"]))
    s.append(tabel(t["ringkas_tab"], [4.3, 6.2, 6.5], kunci_kiri=True))
    for no, jd, fungsi, masuk, hasil, cap in t["tabs"]:
        isi = [P(jd, "h2"),
               kotak([P(f"<b>{t['fungsi']}.</b> {fungsi}"),
                      P(f"<b>{t['masukan']}</b>", "p")] + [LI(x) for x in masuk] +
                     [P(f"<b>{t['keluaran']}</b>", "p")] + [LI(x) for x in hasil]),
               Spacer(1, 0.25 * cm)]
        s.append(PageBreak())
        s.append(KeepTogether(isi + [gambar(GBR / f"{k}_{no:02d}.jpg", 15.0, cap)]))
    # 6
    s.append(PageBreak())
    s.append(P(t["h_3d"], "h1"))
    s.append(tabel(t["lap"], [4.4, 8.4, 4.2], kunci_kiri=True))
    s.append(Spacer(1, 0.3 * cm))
    s.append(gambar(GBR / f"{k}_3d.jpg", 15.5, t["cap_3d"]))
    # 7, 8, 9
    s.append(P(t["h_ekspor"], "h1"))
    s += [LI(x) for x in t["ekspor"]]
    s.append(P(t["h_batas"], "h1"))
    s += [LI(x) for x in t["batas"]]
    s.append(PageBreak())
    s.append(P(t["h_glos"], "h1"))
    s.append(tabel(t["glos"], [3.8, 13.2], kunci_kiri=True))
    doc.multiBuild(s, onFirstPage=lambda c, d: None, onLaterPages=kaki)
    return out


if __name__ == "__main__":
    keluar = sys.argv[1] if len(sys.argv) > 1 else str(HERE.parents[1])
    for k in ("id", "en"):
        print(bangun(k, keluar))
