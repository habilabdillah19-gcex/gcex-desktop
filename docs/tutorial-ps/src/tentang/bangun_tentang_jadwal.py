"""Bangun "Tentang Pit Studio" (Indonesia) dan "About Pit Studio" (English), PDF: umum -> penjadwalan -> performa JS vs Rust.

    python docs/tutorial-ps/src/tentang/bangun_tentang_jadwal.py

Angka performa dari bench_jadwal_2026-12-23.json (pitstudio-rs/alat/bench_jadwal.js + ps-core/examples/bench_jadwal.rs,
data demo K yang FIKTIF). Gambar: img/jw_*.jpg. Butuh: reportlab. Dokumen tanya-jawab lama (untuk ahli IT / investor)
tetap Tentang_Pit_Studio_for_Desktop.pdf.
"""
import json
from pathlib import Path
from statistics import median
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import cm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_CENTER
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, Image, Table, TableStyle, PageBreak, KeepTogether
from reportlab.graphics.shapes import Drawing, String, Rect
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfbase.pdfmetrics import registerFontFamily
from reportlab.lib.utils import ImageReader

FD = "/usr/share/fonts/truetype/dejavu/"
pdfmetrics.registerFont(TTFont("DV", FD + "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("DVB", FD + "DejaVuSans-Bold.ttf"))
registerFontFamily("DV", normal="DV", bold="DVB", italic="DV", boldItalic="DVB")

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
B = json.load(open(HERE / "bench_jadwal_2026-12-23.json", encoding="utf-8"))
V_JS, V_RS = B["versi_html"], B["versi_native"]
K = {(k["ukuran"], k["strategi"]): dict(k, js=median(k["js_ms"]), rs=median(k["rs_ms"])) for k in B["kasus"]}
assert all(k["sama"] for k in B["kasus"]), "hasil JS dan Rust tidak identik"
BLUE = colors.HexColor("#185FA5"); GREY = colors.HexColor("#5F5E5A"); LIGHT = colors.HexColor("#EEF4FA")
C_RS = colors.HexColor("#C8553D")

st = {
    "title": ParagraphStyle("t", fontName="DVB", fontSize=26, leading=32, textColor=BLUE, spaceAfter=4),
    "sub": ParagraphStyle("s", fontName="DV", fontSize=11, leading=16, textColor=GREY, spaceAfter=3),
    "h1": ParagraphStyle("h1", fontName="DVB", fontSize=14, leading=19, textColor=BLUE, spaceBefore=12, spaceAfter=5, keepWithNext=1),
    "h2": ParagraphStyle("h2", fontName="DVB", fontSize=10.5, leading=14, spaceBefore=7, spaceAfter=3, keepWithNext=1),
    "p": ParagraphStyle("b", fontName="DV", fontSize=9, leading=13.4, spaceAfter=5),
    "li": ParagraphStyle("li", fontName="DV", fontSize=9, leading=13, leftIndent=12, bulletIndent=2, spaceAfter=2.5),
    "small": ParagraphStyle("sm", fontName="DV", fontSize=7.8, leading=10.8, textColor=GREY, spaceBefore=3, spaceAfter=5),
    "cap": ParagraphStyle("cap", fontName="DV", fontSize=7.8, leading=10.8, textColor=GREY, alignment=TA_CENTER, spaceBefore=2, spaceAfter=8),
    "cell": ParagraphStyle("c", fontName="DV", fontSize=8, leading=10.8),
    "cellb": ParagraphStyle("cb", fontName="DVB", fontSize=8, leading=10.8, textColor=colors.white),
}
P = lambda t, s="p": Paragraph(t, st[s])
LI = lambda t: Paragraph(t, st["li"], bulletText="•")


def tabel(rows, widths):
    data = [[P(c, "cellb") for c in rows[0]]] + [[P(str(c), "cell") for c in r] for r in rows[1:]]
    t = Table(data, colWidths=[w * cm for w in widths], repeatRows=1)
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), BLUE), ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LINEBELOW", (0, 0), (-1, -1), 0.4, colors.HexColor("#C9C7BE")),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, LIGHT]),
        ("LEFTPADDING", (0, 0), (-1, -1), 4), ("RIGHTPADDING", (0, 0), (-1, -1), 4),
        ("TOPPADDING", (0, 0), (-1, -1), 3), ("BOTTOMPADDING", (0, 0), (-1, -1), 3)]))
    return t


def gambar(n, w=17.0):
    f = str(HERE / "img" / n); iw, ih = ImageReader(f).getSize()
    return Image(f, width=w * cm, height=w * cm * ih / iw)


def grafik(baris, judul, fmt):
    """Batang tunggal: (label, nilai); nilai ditulis di ujung batang, jadi tanpa sumbu."""
    w, t = 17 * cm, 0.52 * cm
    h = t * len(baris) + 0.9 * cm
    d = Drawing(w, h); x0 = 6.6 * cm; mx = max(v for _, v in baris)
    d.add(String(0, h - 0.4 * cm, judul, fontName="DVB", fontSize=8.5))
    for i, (nm, v) in enumerate(baris):
        y = h - 0.9 * cm - (i + 1) * t + 0.12 * cm
        d.add(String(0, y + 0.06 * cm, nm, fontName="DV", fontSize=7.6))
        bw = (w - x0 - 1.6 * cm) * v / mx
        d.add(Rect(x0, y, bw, 0.3 * cm, fillColor=C_RS, strokeColor=None))
        d.add(String(x0 + bw + 0.12 * cm, y + 0.06 * cm, fmt(v), fontName="DV", fontSize=7.6))
    return d


def isi(en):
    T = (lambda e, i: e) if en else (lambda e, i: i)

    def A(v, d=0):
        s = f"{v:,.{d}f}"
        return s if en else s.replace(",", "§").replace(".", ",").replace("§", ".")
    waktu = lambda ms: f"{A(ms / 1000, 1)} s" if ms >= 1000 else f"{A(ms)} ms"
    s = []
    # ---------------------------------------------------------------- sampul
    s += [P("About Pit Studio" if en else "Tentang Pit Studio", "title"),
          P(T("What it does, how it schedules a pit, and how the web and native builds compare",
              "Kegunaannya, cara menjadwalkan pit, dan perbandingan versi web dengan versi native"), "sub"),
          P(T(f"Web build {V_JS} · Native build {V_RS} (prototype) · 23 December 2026 · GC-Ex family",
              f"Versi web {V_JS} · Versi native {V_RS} (prototipe) · 23 Desember 2026 · keluarga GC-Ex"), "sub"), Spacer(1, 0.25 * cm),
          gambar(f"jw_js_{'en' if en else 'id'}.jpg"),
          P(T("Web build: final pit, 631 mining blocks and a finished schedule on the fictitious training project.",
              "Versi web: pit final, 631 blok tambang dan jadwal yang sudah selesai pada proyek latihan fiktif."), "cap"),
          P(T("Pit Studio is a Windows desktop application for open-pit mine design and scheduling. It takes topography, design strings and a block model, "
              "and carries them through pit design, haul roads, staging, scheduling and reporting in one program. Everything runs on the user's own computer, without a server or an internet connection.",
              "Pit Studio adalah aplikasi desktop Windows untuk desain dan penjadwalan tambang terbuka. Aplikasi ini mengolah topografi, string desain dan block model "
              "melalui desain pit, jalan angkut, staging, penjadwalan sampai laporan dalam satu program. Semuanya berjalan di komputer pengguna, tanpa server dan tanpa internet.")),
          P(T("All example data is fictitious. © 2026 Habil Abdillah.", "Semua data contoh fiktif. © 2026 Habil Abdillah."), "small"), PageBreak()]
    # ---------------------------------------------------------------- 1 umum
    s += [P(T("1. Pit Studio in general", "1. Pit Studio secara umum"), "h1"), P(T("The problem it addresses", "Masalah yang dijawab"), "h2"),
          P(T("Designing a pit and recalculating its reserves usually means moving files between several programs and a spreadsheet. Each design change starts another round of export, import and recalculation. "
              "Pit Studio keeps design, reserves and schedule together, so the effect of a change on tonnes, grade and strip ratio is visible about a second later.",
              "Mendesain pit dan menghitung ulang cadangannya biasanya berarti memindahkan berkas antara beberapa program dan spreadsheet. Setiap perubahan desain memulai lagi ekspor, impor dan hitung ulang. "
              "Pit Studio menyatukan desain, cadangan dan jadwal, sehingga dampak perubahan pada ton, kadar dan stripping ratio terlihat sekitar satu detik kemudian.")),
          P(T("Who uses it", "Untuk siapa"), "h2")]
    for e, i in [("<b>Mine planners</b> design the final pit, stages and haul roads, and schedule each fleet.", "<b>Mine planner</b> mendesain pit final, staging dan jalan angkut, serta menjadwalkan tiap fleet."),
                 ("<b>Grade control geologists</b> check what a design does to ore, grade and strip ratio, on plan and in section.", "<b>Geolog grade control</b> memeriksa dampak desain pada ore, kadar dan SR, di denah maupun sayatan."),
                 ("<b>Supervisors and management</b> read the grade and tonnage per period and per fleet.", "<b>Pengawas dan manajemen</b> membaca grade dan tonase per periode dan per fleet.")]:
        s.append(LI(T(e, i)))
    s += [P(T("What it covers", "Cakupan fitur"), "h2"),
          tabel([[T("Area", "Bagian"), T("Functions", "Fungsi")],
                 [T("Data", "Data"), T("Topography and strings (.str, .dxf), Surpac block model (.mdl version 4, including octree sub-blocks)", "Topografi dan string (.str, .dxf), block model Surpac (.mdl versi 4, termasuk sub-blok octree)")],
                 [T("Pit design", "Desain pit"), T("Automatic, guided or manual design from the floor or from the crest; geotechnical zones; pit shell optimisation", "Desain otomatis, terpandu atau manual, dari lantai atau dari puncak; zona geoteknik; optimasi pit shell")],
                 [T("Haul roads", "Jalan angkut"), T("Spiral and switchback ramps, connecting and external roads with cut and fill", "Ramp spiral dan switchback, jalan penghubung dan jalan luar dengan potong dan timbun")],
                 [T("Staging and editing", "Staging dan edit"), T("Stages limited by the final pit; deepening, sumps, trimming, moving points", "Fase dibatasi pit final; perdalam pit, sump, trim, pindah titik")],
                 [T("Schedule", "Jadwal"), T("Mining blocks, automatic mining sequence, timeline, equipment animation, period report (section 2)", "Blok tambang, urutan gali otomatis, lini waktu, animasi alat, laporan per periode (bagian 2)")],
                 [T("Output", "Keluaran"), T("Sections with the block model, measuring, map layout, .str, .dxf, .csv and .png export", "Sayatan dengan block model, alat ukur, layout peta, ekspor .str, .dxf, .csv dan .png")]], [3.6, 13.4]),
          P(T("Two builds", "Dua versi"), "h2"),
          P(T("The <b>web build</b> is the official application and has all functions listed above. The <b>native build</b> is a rewrite in Rust that is still in progress; it is a portable prototype. "
              "Its calculation engine is checked against the web build, and functions are added group by group.",
              "<b>Versi web</b> adalah aplikasi resmi dan memiliki semua fungsi di atas. <b>Versi native</b> adalah penulisan ulang dalam Rust yang masih berjalan, berupa prototipe portabel. "
              "Mesin hitungnya diperiksa terhadap versi web, dan fungsinya ditambahkan kelompok demi kelompok.")),
          tabel([["", T("Web build", "Versi web"), T("Native build", "Versi native")],
                 [T("Status", "Status"), T("Official application", "Aplikasi resmi"), T("Prototype, migration in progress", "Prototipe, migrasi masih berjalan")],
                 [T("Technology", "Teknologi"), T("JavaScript and three.js in Electron, with a local Python backend for large block models", "JavaScript dan three.js di Electron, dengan backend Python lokal untuk block model besar"),
                  T("Rust, egui interface, wgpu graphics (DirectX 12, Vulkan or OpenGL)", "Rust, antarmuka egui, grafis wgpu (DirectX 12, Vulkan atau OpenGL)")],
                 [T("Distribution", "Distribusi"), T("Installer per user, no administrator rights", "Installer per pengguna, tanpa hak administrator"), T("ZIP with one executable, nothing to install", "ZIP berisi satu exe, tanpa instalasi")],
                 [T("Download size", "Ukuran unduhan"), f"{A(B['unduh_html'] / 1e6)} MB", f"{A(B['unduh_native'] / 1e6, 1)} MB"],
                 [T("Project file", "Berkas proyek"), ".pit.json", T(".pit.json, readable in both directions", ".pit.json, terbaca dua arah")],
                 [T("Licence", "Lisensi"), T("GC-Ex key per computer, verified offline", "Kunci GC-Ex per komputer, diverifikasi offline"), T("Activation not yet included in the prototype", "Aktivasi belum ada di prototipe")]], [3.2, 7.1, 6.7]),
          P(T("Data and privacy", "Data dan privasi"), "h2"),
          P(T("Neither build sends data out or checks for updates. New versions are handed out by the administrator from the GitHub Release. The installers are not yet code-signed, so Windows SmartScreen may show a warning the first time.",
              "Kedua versi tidak mengirim data keluar dan tidak memeriksa pembaruan. Versi baru dibagikan admin dari GitHub Release. Berkas programnya belum ditandatangani, sehingga Windows SmartScreen dapat memberi peringatan saat pertama dibuka."))]
    # ---------------------------------------------------------------- 2 jadwal
    s += [PageBreak(), P(T("2. Scheduling", "2. Penjadwalan"), "h1"),
          P(T("Pit Schedule turns a pit into a sequence of dig periods. It answers three questions: which block is dug next, what each period delivers in ore, grade and waste, and whether that sequence can really be mined with trucks and excavators.",
              "Pit Schedule mengubah pit menjadi urutan periode gali. Tiga hal yang dijawab: blok mana yang digali berikutnya, apa yang dihasilkan tiap periode dalam ore, kadar dan waste, dan apakah urutan itu benar-benar bisa ditambang dengan truk dan excavator.")),
          P(T("Four steps", "Empat langkah"), "h2"),
          tabel([[T("Step", "Langkah"), T("What happens", "Yang dikerjakan")],
                 [T("1 Data and area", "1 Data dan area"), T("Choose the topography, the reference design and the limit of the phase.", "Pilih topografi, desain acuan dan batas fase.")],
                 [T("2 Mining blocks", "2 Blok tambang"), T("The volume between topography and design is divided into blocks by bench, strip and length. Each block gets volume, ore tonnes, grade and waste from the block model.",
                                                          "Volume antara topografi dan desain dibagi menjadi blok menurut bench, strip dan panjang. Tiap blok mendapat volume, ton ore, kadar dan waste dari block model.")],
                 [T("3 Mining sequence", "3 Urutan gali"), T("Set periods, fleets, targets and rules, then run the automatic sequence.", "Atur periode, fleet, target dan aturan, lalu jalankan urutan otomatis.")],
                 [T("4 Results and report", "4 Hasil dan laporan"), T("Read the plan on the timeline, in 3D and in the table, and save it as CSV.", "Baca rencana di lini waktu, 3D dan tabel, lalu simpan sebagai CSV.")]], [4.0, 13.0]),
          P(T("Mining rules", "Aturan tambang"), "h2"),
          P(T("A sequence that only looks at grade digs a narrow hole straight down to the best ore. The rules below keep the plan mineable.",
              "Urutan yang hanya melihat kadar akan menggali lubang sempit lurus ke ore terbaik. Aturan berikut menjaga rencana tetap dapat ditambang."))]
    for e, i in [
        ("<b>Bench above first.</b> A block opens only after the block above it is gone, and neighbouring blocks may differ by a limited number of benches.", "<b>Bench atas dulu.</b> Blok baru terbuka setelah blok di atasnya habis, dan beda bench antara blok bertetangga dibatasi."),
        ("<b>Drop cut from the haul road.</b> The first block of each bench must lie beside the road at that elevation, because that is where trucks can get in.", "<b>Drop cut dari jalan angkut.</b> Blok pertama tiap bench harus berada di dekat jalan pada elevasi itu, karena dari sanalah truk masuk."),
        ("<b>Working floor.</b> A lower bench opens only after a set number of blocks above it has been mined, which leaves room to load and turn.", "<b>Lantai kerja.</b> Bench bawah baru dibuka setelah sejumlah blok di atasnya tergali, sehingga ada ruang untuk memuat dan berputar."),
        ("<b>Working slope and access.</b> Optional: a cone in all directions at a chosen angle, and benches that widen from existing openings.", "<b>Lereng kerja dan akses.</b> Opsional: kerucut ke semua arah dengan sudut pilihan, dan bench yang melebar dari bukaan yang sudah ada."),
        ("<b>Exposed ore and fleet distance.</b> A minimum stock of exposed ore, and a safe distance between fleets.", "<b>Stok ore terbuka dan jarak fleet.</b> Stok minimum ore yang sudah terbuka, dan jarak aman antar-fleet.")]:
        s.append(LI(T(e, i)))
    s += [KeepTogether([gambar("jw_rs_aturan.jpg", 15.2), P(T("Native build: targets and mining rules beside the 3D view. Blocks are coloured by mining order, blue first and red last. The timeline below shows each day.",
                                                 "Versi native (tampilan bahasa Inggris): target dan aturan tambang di samping tampilan 3D. Warna blok menunjukkan urutan gali, biru lebih dulu dan merah terakhir. Lini waktu di bawah menampilkan tiap hari."), "cap")]),
          P(T("Targets", "Target"), "h2"),
          P(T("Each period can have a maximum strip ratio, a grade range, an ore limit or an oxide and sulphide split. A lock sets the share of periods that must meet the target, for example 90 %. Periods that miss it are outlined in red on the timeline.",
              "Tiap periode dapat diberi SR maksimum, rentang kadar, batas ore atau pembagian oksida dan sulfida. Kuncian menentukan berapa persen periode yang wajib memenuhi target, misalnya 90 %. Periode yang meleset diberi garis merah di lini waktu.")),
          P(T("Strategies", "Strategi"), "h2"),
          tabel([[T("Strategy", "Strategi"), T("How it digs", "Cara menggali")],
                 [T("Chase ore", "Kejar ore"), T("Opens the face in the ore zone and strips waste outwards, ring by ring.", "Membuka front di zona ore dan mengupas waste ke luar, lapis demi lapis.")],
                 [T("Dynamic loading point", "Titik muat dinamis"), T("Picks the next block from all blocks that may be dug, according to what the period needs.", "Memilih blok berikutnya dari semua blok yang boleh digali, sesuai kebutuhan periode.")],
                 [T("From the centre point", "Dari titik pusat"), T("Opens at the centre and widens like a cone while it deepens.", "Membuka di tengah lalu melebar seperti kerucut sambil turun.")],
                 [T("From the edge to the centre", "Dari tepi ke tengah"), T("Starts on the top bench at the limit and works inwards and down.", "Mulai dari bench teratas di tepi batas, lalu ke tengah dan ke bawah.")]], [4.6, 12.4]),
          KeepTogether([P(T("What the rules change: one example", "Pengaruh aturan: satu contoh"), "h2"),
          P(T("The same 631 blocks and the same fleet, scheduled four ways on the training project. Every plan takes 427 days; what changes is whether it can be mined and whether the plant is fed.",
              "631 blok dan fleet yang sama, dijadwalkan dengan empat cara pada proyek latihan. Semua rencana memakan 427 hari; yang berubah adalah apakah rencana itu dapat ditambang dan apakah pabrik terus mendapat ore.")),
          tabel([[T("Plan", "Rencana"), T("Benches opened too early*", "Bench dibuka terlalu dini*"), T("Days without ore", "Hari tanpa ore"), T("Periods on SR target", "Periode sesuai target SR")],
                 [T("No rules", "Tanpa aturan"), T("4 of 13", "4 dari 13"), "112", T("no target", "tanpa target")],
                 [T("Drop cut and working floor of 6 blocks", "Drop cut dan lantai kerja 6 blok"), T("0 of 13", "0 dari 13"), "116", T("no target", "tanpa target")],
                 [T("Same, with maximum SR 1.5", "Sama, dengan SR maksimum 1,5"), T("0 of 13", "0 dari 13"), "2", "96 %"],
                 [T("From the centre, 35° slope, maximum SR 2", "Dari titik pusat, lereng 35°, SR maksimum 2"), T("0 of 13", "0 dari 13"), "3", "98 %"]], [6.6, 3.9, 3.0, 3.5]),
          P(T("* Benches opened with fewer than 3 blocks mined on the bench above. The rules make the plan safe; the strip ratio target makes it steady.",
              "* Bench yang dibuka ketika bench di atasnya baru tergali kurang dari 3 blok. Aturan membuat rencana aman; target SR membuat pasokan ore stabil."), "small")]),
          P(T("Checking the plan", "Memeriksa rencana"), "h2")]
    for e, i in [("Click any day on the timeline to see the pit at the end of that day, or press play to run the whole life of the pit.", "Klik hari mana pun di lini waktu untuk melihat pit di akhir hari itu, atau tekan putar untuk menjalankan seluruh umur pit."),
                 ("Equipment animation shows the loader following the block order and trucks hauling to the pit edge.", "Animasi alat menampilkan alat muat mengikuti urutan blok dan truk mengangkut ke tepi pit."),
                 ("Draw a section line to cut the coloured blocks open, or look at one bench at a time on plan.", "Tarik garis sayatan untuk membelah blok berwarna, atau lihat satu bench saja di denah."),
                 ("The period table lists volume, ore, grade, metal, waste, strip ratio, capacity used and status, and exports to CSV.", "Tabel periode memuat volume, ore, kadar, logam, waste, SR, pemakaian kapasitas dan status, dan dapat diekspor ke CSV.")]:
        s.append(LI(T(e, i)))
    s += [KeepTogether([gambar("jw_rs_sayat.jpg", 15.2), P(T("Native build: the schedule cut along a section line A–B. Upper benches are mined first (blue), the deepest last (red).",
                                                "Versi native (tampilan bahasa Inggris): jadwal dibelah sepanjang garis sayatan A–B. Bench atas digali lebih dulu (biru), yang terdalam terakhir (merah)."), "cap")]),
          P(T("Which scheduling functions are in which build", "Fungsi penjadwalan di tiap versi"), "h2"),
          tabel([[T("Function", "Fungsi"), T("Web", "Web"), T("Native 0.8.0", "Native 0.8.0")],
                 [T("Automatic sequence, all four strategies, targets and mining rules", "Urutan otomatis, keempat strategi, target dan aturan tambang"), T("Yes", "Ada"), T("Yes, identical results", "Ada, hasil identik")],
                 [T("Timeline, equipment animation, sections, period table and CSV", "Lini waktu, animasi alat, sayatan, tabel periode dan CSV"), T("Yes", "Ada"), T("Yes", "Ada")],
                 [T("Manual sequence by clicking blocks", "Urutan manual dengan klik blok"), T("Yes", "Ada"), T("Engine ready, no interface yet", "Mesin siap, antarmuka belum ada")],
                 [T("Editing fleets and the working calendar", "Mengubah fleet dan kalender kerja"), T("Yes", "Ada"), T("Not yet; uses the project's settings", "Belum; memakai setelan dari proyek")],
                 [T("Excavated surface at the end of each period", "Permukaan galian di akhir tiap periode"), T("Yes", "Ada"), T("Not yet", "Belum")]], [8.6, 2.4, 6.0]),
          P(T("A schedule is a planning aid. Equipment productivity, weather, blasting and geotechnical limits still need the judgement of the responsible engineer.",
              "Jadwal adalah alat bantu perencanaan. Produktivitas alat, cuaca, peledakan dan batas geoteknik tetap memerlukan pertimbangan engineer yang bertanggung jawab."), "small")]
    # ---------------------------------------------------------------- 3 performa
    uk = {"A": "20×40×10 m", "B": "20×20×5 m", "C": "10×10×5 m", "D": "10×10×2.5 m" if en else "10×10×2,5 m"}
    sn = {"tanpa": T("chase ore, no rules", "kejar ore, tanpa aturan"), "aturan": T("chase ore, rules, SR 1.5", "kejar ore, aturan, SR 1,5"), "pusat": T("from centre, 35°, SR 2", "titik pusat, 35°, SR 2")}
    rows = [[T("Block size", "Ukuran blok"), T("Blocks", "Blok"), T("Plan", "Rencana"), T("Web (JavaScript)", "Web (JavaScript)"), T("Native (Rust)", "Native (Rust)"), T("Native is faster by", "Native lebih cepat")]]
    bar = []
    for u in "ABCD":
        for v in ("tanpa", "aturan", "pusat"):
            k = K[u, v]; x = k["js"] / k["rs"]
            rows.append([uk[u], A(k["blok"]), sn[v], waktu(k["js"]), waktu(k["rs"]), f"{A(x, 1)}×"])
            bar.append((f"{A(k['blok'])} {T('blocks', 'blok')} · {sn[v]}", x))
    sp = [x for _, x in bar]; Dm = K["D", "aturan"]; Am = K["A", "aturan"]
    mem = [k["js_rss_mb"] for k in B["kasus"]]
    s += [P(T("3. Performance: JavaScript and Rust", "3. Performa: JavaScript dan Rust"), "h1"),
          P(T(f"The native build calculates the same schedule {A(min(sp))} to {A(max(sp))} times faster. A plan with 631 blocks is immediate in both builds. The difference matters with small blocks: "
              f"with {A(Dm['blok'])} blocks one run takes {waktu(Dm['js'])} in the web build and {waktu(Dm['rs'])} in the native build.",
              f"Versi native menghitung jadwal yang sama {A(min(sp))} sampai {A(max(sp))} kali lebih cepat. Rencana dengan 631 blok terasa seketika di kedua versi. Bedanya terasa pada blok kecil: "
              f"dengan {A(Dm['blok'])} blok, satu kali jalan memakan {waktu(Dm['js'])} di versi web dan {waktu(Dm['rs'])} di versi native.")),
          tabel(rows, [2.6, 1.7, 4.9, 2.7, 2.4, 2.7]),
          Spacer(1, 0.4 * cm), grafik(bar, T("How many times faster the native build is", "Berapa kali versi native lebih cepat"), lambda v: f"{A(v, 1)}×"),
          P(T("Same results", "Hasil yang sama"), "h2"),
          P(T(f"Speed is only useful if the answer is the same. In all {len(B['kasus'])} cases both builds put the same blocks in the same days, in the same order. "
              "The automated tests of the native build also compare further schedule variants with the web build, period by period.",
              f"Kecepatan hanya berguna bila jawabannya sama. Pada semua {len(B['kasus'])} kasus kedua versi menempatkan blok yang sama di hari yang sama, dengan urutan yang sama. "
              "Uji otomatis versi native juga membandingkan variasi jadwal lain dengan versi web, periode demi periode.")),
          P(T("Memory and size", "Memori dan ukuran"), "h2"),
          tabel([["", T("Web (JavaScript)", "Web (JavaScript)"), T("Native (Rust)", "Native (Rust)")],
                 [T("Memory in use, 631 blocks", "Memori terpakai, 631 blok"), f"± {A(Am['js_rss_mb'])} MB", f"± {A(B['native_rss_mb'])} MB"],
                 [T(f"Memory in use, {A(Dm['blok'])} blocks", f"Memori terpakai, {A(Dm['blok'])} blok"), f"± {A(max(mem))} MB", T("not measured", "tidak diukur")],
                 [T("Download", "Unduhan"), f"{A(B['unduh_html'] / 1e6)} MB", f"{A(B['unduh_native'] / 1e6, 1)} MB"]], [6.4, 5.3, 5.3]),
          P(T("The memory figures are not a like-for-like comparison. The web build had the whole training project open (topography, final pit, roads and blocks) and the figure is the sum of all browser processes; the native build had only the blocks and the schedule open. Read them as an order of magnitude.",
              "Angka memori bukan perbandingan yang setara. Versi web membuka seluruh proyek latihan (topografi, pit final, jalan dan blok) dan angkanya jumlah semua proses browser; versi native hanya membuka blok dan jadwal. Bacalah sebagai gambaran besaran."), "small"),
          P(T("How it was measured", "Cara mengukur"), "h2")]
    for e, i in [
        (f"Both builds received identical input: the fictitious training project, divided into mining blocks of four sizes, with a 427-day plan and one fleet.", "Kedua versi menerima masukan yang identik: proyek latihan fiktif yang dibagi menjadi blok tambang dalam empat ukuran, dengan rencana 427 hari dan satu fleet."),
        ("The time covers the automatic sequence only, not drawing or reading files. Each figure is the median of five runs, or three runs in the web build when one run takes longer than 8 seconds.", "Waktu hanya mencakup urutan otomatis, tidak termasuk menggambar atau membaca berkas. Tiap angka adalah median lima kali jalan, atau tiga kali di versi web bila satu kali jalan lebih dari 8 detik."),
        (f"Machine: {B['cpu'].replace('(R)', '')}, {B['inti']} cores, Linux; Chromium {B['chromium']} (the browser engine family used by Electron) and {B['rustc']}, {B['tanggal']}.", f"Mesin: {B['cpu'].replace('(R)', '')}, {B['inti']} inti, Linux; Chromium {B['chromium']} (keluarga mesin browser yang dipakai Electron) dan {B['rustc']}, {B['tanggal']}."),
        ("It is a shared virtual machine: single runs varied by up to about 1.8 times. Times on a Windows computer will differ; the ratios are indicative.", "Mesin ini virtual dan dipakai bersama: antar-ulangan berbeda sampai sekitar 1,8 kali. Waktu di komputer Windows akan berbeda; nisbahnya bersifat indikatif."),
        ("3D frame rate was not compared, because the test machine has no graphics card.", "Kelancaran 3D (FPS) tidak dibandingkan, karena mesin uji tidak punya kartu grafis.")]:
        s.append(LI(T(e, i)))
    s += [KeepTogether([P(T("Which build to use", "Versi mana yang dipakai"), "h2"),
          tabel([[T("Situation", "Situasi"), T("Recommended", "Disarankan")],
                 [T("Daily work, from design to report", "Pekerjaan harian, dari desain sampai laporan"), T("Web build", "Versi web")],
                 [T("Manual sequencing, several fleets, own calendar", "Urutan manual, beberapa fleet, kalender sendiri"), T("Web build", "Versi web")],
                 [T("Comparing many scenarios on thousands of blocks", "Membandingkan banyak skenario pada ribuan blok"), T("Native build", "Versi native")],
                 [T("Computer where nothing may be installed", "Komputer yang tidak boleh dipasangi program"), T("Native build (portable)", "Versi native (portabel)")]], [10.5, 6.5]),
          P(T("Until the migration is finished, treat the web build as the reference and the native build as a prototype for trial use.",
              "Sampai migrasi selesai, jadikan versi web sebagai acuan dan versi native sebagai prototipe untuk uji coba."), "small")])]
    return s


def halaman(en):
    def f(c, d):
        c.saveState(); c.setFont("DV", 7); c.setFillColor(GREY)
        c.drawString(2 * cm, 1.2 * cm, ("About" if en else "Tentang") + f" Pit Studio · web {V_JS} · native {V_RS}")
        c.drawRightString(A4[0] - 2 * cm, 1.2 * cm, str(d.page)); c.restoreState()
    return f


for en, nama in [(False, "Tentang_Pit_Studio.pdf"), (True, "About_Pit_Studio.pdf")]:
    out = ROOT / "docs" / "tutorial-ps" / nama
    doc = SimpleDocTemplate(str(out), pagesize=A4, leftMargin=2 * cm, rightMargin=2 * cm, topMargin=1.8 * cm, bottomMargin=1.8 * cm,
                            title=("About" if en else "Tentang") + " Pit Studio", author="Habil Abdillah")
    doc.build(isi(en), onFirstPage=halaman(en), onLaterPages=halaman(en))
    print(out.relative_to(ROOT), out.stat().st_size, "byte")
