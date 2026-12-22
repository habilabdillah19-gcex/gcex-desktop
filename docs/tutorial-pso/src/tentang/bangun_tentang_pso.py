"""Bangun "Tentang Pit Shell Optimization" (Indonesia) dan "About Pit Shell Optimization" (English), PDF.

    python docs/tutorial-pso/src/tentang/bangun_tentang_pso.py

Isi: kedua versi (web/JavaScript di Electron dan native/Rust), cara distribusi (installer & portabel), fitur,
kesamaan hasil, dan perbandingan performa dari bench_2026-12-22.json (pso-rs/tools/bench_pso.py, data SINTETIS).
Gambar: tangkapan layar model sintetis bawaan (js_*.jpg, rs_*.jpg). Butuh: reportlab.
"""
import json
from pathlib import Path
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import cm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_JUSTIFY, TA_CENTER
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, Image, Table, TableStyle, PageBreak, KeepTogether
from reportlab.graphics.shapes import Drawing, String
from reportlab.graphics.charts.barcharts import HorizontalBarChart
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfbase.pdfmetrics import registerFontFamily

FD = "/usr/share/fonts/truetype/dejavu/"
pdfmetrics.registerFont(TTFont("DV", FD + "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("DVB", FD + "DejaVuSans-Bold.ttf"))
registerFontFamily("DV", normal="DV", bold="DVB", italic="DV", boldItalic="DVB")

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
V_JS = json.load(open(ROOT / "builder-pso.json", encoding="utf-8"))["extraMetadata"]["version"]
V_RS = next(l.split('"')[1] for l in open(ROOT / "pso-rs" / "pso-app" / "Cargo.toml", encoding="utf-8") if l.startswith("version"))
BENCH = json.load(open(HERE / "bench_2026-12-22.json", encoding="utf-8"))
K = {k["id"]: k for k in BENCH["kasus"]}
BLUE = colors.HexColor("#185FA5"); GREY = colors.HexColor("#5F5E5A"); LIGHT = colors.HexColor("#E6F1FB")
C_JS = colors.HexColor("#E0A800"); C_RS = colors.HexColor("#C8553D")

st = {
    "title": ParagraphStyle("t", fontName="DVB", fontSize=24, leading=30, textColor=BLUE, alignment=TA_CENTER, spaceAfter=8),
    "sub": ParagraphStyle("s", fontName="DV", fontSize=12, leading=17, textColor=GREY, alignment=TA_CENTER, spaceAfter=4),
    "h1": ParagraphStyle("h1", fontName="DVB", fontSize=14, leading=19, textColor=BLUE, spaceBefore=10, spaceAfter=5),
    "h2": ParagraphStyle("h2", fontName="DVB", fontSize=10.5, leading=14, spaceBefore=6, spaceAfter=3),
    "p": ParagraphStyle("b", fontName="DV", fontSize=9, leading=13.2, alignment=TA_JUSTIFY, spaceAfter=5),
    "li": ParagraphStyle("li", fontName="DV", fontSize=9, leading=13, leftIndent=12, bulletIndent=2, spaceAfter=2),
    "small": ParagraphStyle("sm", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, spaceAfter=4),
    "cap": ParagraphStyle("cap", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, alignment=TA_CENTER, spaceAfter=8),
    "cell": ParagraphStyle("c", fontName="DV", fontSize=8, leading=10.6),
    "cellb": ParagraphStyle("cb", fontName="DVB", fontSize=8, leading=10.6, textColor=colors.white),
}
P = lambda t, s="p": Paragraph(t, st[s])
LI = lambda t: Paragraph(t, st["li"], bulletText="•")


def tabel(rows, widths):
    data = [[P(c, "cellb") for c in rows[0]]] + [[P(str(c), "cell") for c in r] for r in rows[1:]]
    t = Table(data, colWidths=[w * cm for w in widths], repeatRows=1)
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), BLUE), ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("GRID", (0, 0), (-1, -1), 0.4, colors.HexColor("#B4B2A9")),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, LIGHT]),
        ("LEFTPADDING", (0, 0), (-1, -1), 4), ("RIGHTPADDING", (0, 0), (-1, -1), 4),
        ("TOPPADDING", (0, 0), (-1, -1), 2.5), ("BOTTOMPADDING", (0, 0), (-1, -1), 2.5)]))
    return t


def angka(v, d, en):
    s = f"{v:,.{d}f}"
    return s if en else s.replace(",", "§").replace(".", ",").replace("§", ".")


def grafik(nilai_js, nilai_rs, label, judul, satuan, en):
    """Batang horizontal berpasangan (web vs native) per kasus."""
    w, h = 16.5 * cm, 0.62 * cm * len(label) + 2.1 * cm
    d = Drawing(w, h)
    c = HorizontalBarChart()
    c.x, c.y, c.width, c.height = 3.6 * cm, 0.7 * cm, w - 5.0 * cm, h - 1.8 * cm
    c.data = [list(reversed(nilai_js)), list(reversed(nilai_rs))]
    c.categoryAxis.categoryNames = list(reversed(label))
    c.categoryAxis.labels.fontName = "DV"; c.categoryAxis.labels.fontSize = 7.5
    c.valueAxis.labels.fontName = "DV"; c.valueAxis.labels.fontSize = 7
    c.valueAxis.valueMin = 0
    c.bars[0].fillColor = C_JS; c.bars[1].fillColor = C_RS
    c.bars.strokeColor = None; c.barSpacing = 1; c.groupSpacing = 5
    d.add(c)
    d.add(String(c.x, h - 0.35 * cm, judul, fontName="DVB", fontSize=8.5))
    lx = w - 5.2 * cm
    for i, (nm, col) in enumerate([("Web (JavaScript)", C_JS), ("Native (Rust)", C_RS)]):
        from reportlab.graphics.shapes import Rect
        d.add(Rect(lx + i * 2.7 * cm, h - 0.95 * cm, 0.3 * cm, 0.25 * cm, fillColor=col, strokeColor=None))
        d.add(String(lx + i * 2.7 * cm + 0.4 * cm, h - 0.92 * cm, nm, fontName="DV", fontSize=7))
    d.add(String(c.x + c.width, 0.05 * cm, satuan, fontName="DV", fontSize=7, textAnchor="end", fillColor=GREY))
    return d


def isi(en):
    T = (lambda e, i: e) if en else (lambda e, i: i)
    A = lambda v, d=1: angka(v, d, en)
    m = BENCH["meta"]
    s = []
    s += [Spacer(1, 0.8 * cm), P("Pit Shell Optimization", "title"),
          P(T("About the software: web (JavaScript) and native (Rust) builds", "Tentang perangkat lunak: versi web (JavaScript) dan native (Rust)"), "sub"),
          P(T(f"Web build {V_JS} · Native build {V_RS} · GC-Ex family · fully offline",
              f"Versi web {V_JS} · Versi native {V_RS} · keluarga GC-Ex · sepenuhnya offline"), "sub"), Spacer(1, 0.3 * cm)]
    s += [Image(str(HERE / f"js_{'en' if en else 'id'}.jpg"), width=13.2 * cm, height=13.2 * cm * 900 / 1480),
          P(T("Web build (Electron), synthetic demonstration model, 3D view after optimisation.",
              "Versi web (Electron), model peraga sintetis, tampilan 3D setelah optimasi."), "cap"),
          Image(str(HERE / f"rs_{'en' if en else 'id'}.jpg"), width=13.2 * cm, height=13.2 * cm * 900 / 1480),
          P(T("Native build (Rust), the same synthetic model: the shell table on the right is identical.",
              "Versi native (Rust), model sintetis yang sama: tabel shell di kanan identik."), "cap"),
          P(T("© 2026 Habil Abdillah. Pit Shell Optimization is a product name of the GC-Ex family. All example data in this document is synthetic (fictitious).",
              "© 2026 Habil Abdillah. Pit Shell Optimization adalah nama produk keluarga GC-Ex. Semua data contoh dalam dokumen ini sintetis (fiktif)."), "small"),
          PageBreak()]

    # 1 ringkasan
    s += [P(T("1. What Pit Shell Optimization does", "1. Apa yang dikerjakan Pit Shell Optimization"), "h1"),
          P(T("Pit Shell Optimization turns a block model into optimised open-pit shells. Each block receives an economic value "
              "(revenue from metal minus processing and mining cost); the software then finds the most valuable set of blocks that "
              "still respects the slope angle, by solving a maximum-closure problem with a minimum cut. Repeating this at several "
              "revenue factors gives a family of nested shells; a pushback mode finds the best next cut that keeps a minimum floor width "
              "and a maximum stripping ratio.",
              "Pit Shell Optimization mengubah block model menjadi pit shell terbuka yang optimal. Setiap blok diberi nilai ekonomi "
              "(pendapatan logam dikurangi biaya proses dan biaya tambang); perangkat lunak lalu mencari himpunan blok paling bernilai "
              "yang tetap mematuhi sudut lereng, dengan menyelesaikan masalah maximum closure melalui minimum cut. Diulang pada beberapa "
              "revenue factor, hasilnya keluarga shell bersarang; mode pushback mencari potongan berikutnya yang terbaik dengan lebar "
              "lantai minimum dan nisbah kupas maksimum.")),
          P(T("Main capabilities", "Kemampuan utama"), "h2")]
    for e, i in [
        ("Data sources: synthetic model for training, block model CSV or Surpac-style .mdl, or <b>project data</b>: GC and exploration drillholes (collar, survey, assay) plus geological wireframes (Surpac .str + .dtm).",
         "Sumber data: model sintetis untuk latihan, block model CSV atau .mdl gaya Surpac, atau <b>data proyek</b>: bor GC dan eksplorasi (collar, survey, assay) beserta wireframe geologi (Surpac .str + .dtm)."),
        ("Grade estimation inside each wireframe from its own samples (hard boundaries, inverse distance, sub-cells, top cut), plus a conceptual vein domain built from drillhole intercepts outside the wireframes.",
         "Estimasi kadar di dalam tiap wireframe dari sampelnya sendiri (batas keras, inverse distance, sub-sel, top cut), serta domain vein konseptual dari intercept bor di luar wireframe."),
        ("Topography and existing pit surfaces (blocks already mined are excluded), area limits by imported or digitised polygon.",
         "Permukaan topografi dan pit eksisting (blok yang sudah tertambang dikeluarkan), batas wilayah dengan poligon impor atau digitasi."),
        ("Optimisation modes: nested shells by revenue factor, ultimate pit, pushback with minimum floor width and maximum SR.",
         "Mode optimasi: shell bersarang per revenue factor, ultimate pit, pushback dengan lebar lantai minimum dan SR maksimum."),
        ("Results: shell table, schedule-based NPV and sensitivity, level plan with hillshaded topography, section, shell chart, 3D view with drillholes and wireframes.",
         "Hasil: tabel shell, NPV berbasis jadwal dan sensitivitas, peta level dengan hillshade topografi, penampang, grafik shell, tampilan 3D dengan bor dan wireframe."),
        ("Export: shell surface (Surpac .str + .dtm), crest and floor outline, mined blocks CSV, block model with shells (.mdl), shell summary CSV. Projects are saved in one <b>.owproj</b> file.",
         "Ekspor: permukaan shell (Surpac .str + .dtm), outline crest dan lantai, CSV blok tertambang, block model dengan shell (.mdl), ringkasan shell CSV. Proyek disimpan dalam satu berkas <b>.owproj</b>."),
        ("Interface in Indonesian and English (switch at any time), light and dark themes, guided demo.",
         "Antarmuka bahasa Indonesia dan Inggris (dapat diganti kapan saja), tema terang dan gelap, demo terpandu.")]:
        s.append(LI(T(e, i)))
    s.append(P(T("A shell is an optimisation result, not a pit design: benches, berms, haul roads and detailed geotechnical angles are not yet included.",
                 "Shell adalah hasil optimasi, bukan desain pit: bench, berm, jalan angkut dan sudut geoteknik rinci belum termasuk."), "small"))

    # 2 dua versi
    s += [P(T("2. Two builds of the same application", "2. Dua versi dari aplikasi yang sama"), "h1"),
          P(T("Pit Shell Optimization exists in two builds that share the same features, parameters, results and project file. "
              "The <b>web build</b> is the official application; the <b>native build</b> is a rewrite in Rust that is still labelled a prototype.",
              "Pit Shell Optimization tersedia dalam dua versi dengan fitur, parameter, hasil dan berkas proyek yang sama. "
              "<b>Versi web</b> adalah aplikasi resmi; <b>versi native</b> adalah penulisan ulang dalam Rust yang masih berlabel prototipe.")),
          tabel([[T("Aspect", "Aspek"), T("Web build (JavaScript)", "Versi web (JavaScript)"), T("Native build (Rust)", "Versi native (Rust)")],
                 [T("Version", "Versi"), V_JS, V_RS],
                 [T("Status", "Status"), T("Official application", "Aplikasi resmi"), T("Prototype (same features)", "Prototipe (fitur sama)")],
                 [T("Technology", "Teknologi"), T("HTML5 + JavaScript, WebGL 3D, runs inside Electron (Chromium engine)", "HTML5 + JavaScript, 3D WebGL, berjalan di dalam Electron (mesin Chromium)"),
                  T("Rust, egui interface, wgpu graphics (DirectX 12 / Vulkan), one executable", "Rust, antarmuka egui, grafis wgpu (DirectX 12 / Vulkan), satu berkas exe")],
                 [T("Optimisation engine", "Mesin optimasi"), T("Max-closure / min-cut in JavaScript", "Max-closure / min-cut dalam JavaScript"), T("Same algorithm, compiled Rust", "Algoritma sama, Rust terkompilasi")],
                 [T("Project file", "Berkas proyek"), T(".owproj (SQLite)", ".owproj (SQLite)"), T(".owproj, interchangeable both ways", ".owproj, dapat dipertukarkan dua arah")],
                 [T("Licence", "Lisensi"), T("GC-Ex licence key", "Kunci lisensi GC-Ex"), T("Same key; shared with all GC-Ex apps on the computer", "Kunci sama; dipakai bersama semua aplikasi GC-Ex di komputer itu")]],
                [3.3, 6.6, 6.6])]

    # 3 distribusi
    s += [KeepTogether([P(T("3. Installer and portable packages", "3. Paket installer dan portabel"), "h1"),
          P(T("Every GitHub Release of GC-Ex contains the packages below. None of them needs an internet connection or administrator rights; "
              "there is no automatic update, new versions are distributed by the administrator from the Release.",
              "Setiap GitHub Release GC-Ex memuat paket di bawah. Tidak ada yang memerlukan koneksi internet atau hak administrator; "
              "tidak ada pembaruan otomatis, versi baru dibagikan admin dari Release.")),
          tabel([[T("Package", "Paket"), T("Build", "Versi"), T("How to use", "Cara memakai"), T("Size*", "Ukuran*")],
                 [f"Pit-Shell-Optimization-Setup-&lt;v&gt;.exe", "Web", T("Installer (NSIS). Installs per user, the folder can be changed; Start-menu and desktop shortcuts; remove via Settings → Apps.",
                   "Installer (NSIS). Terpasang per pengguna, folder dapat diganti; pintasan menu Start dan desktop; hapus lewat Settings → Apps."), "≈ 121 MB"],
                 [f"Pit-Shell-Optimization-<br/>Native-Setup-&lt;v&gt;.exe", "Native", T("Installer. Installs per user to %LOCALAPPDATA%\\Programs\\Pit Shell Optimization Native; no administrator rights.",
                   "Installer. Terpasang per pengguna ke %LOCALAPPDATA%\\Programs\\Pit Shell Optimization Native; tanpa hak administrator."), "≈ 6.5 MB" if en else "≈ 6,5 MB"],
                 [f"Pit-Shell-Optimization-<br/>Native-Portabel-&lt;v&gt;.zip", "Native", T("Portable. Extract to any writable folder (also a USB drive) and double-click pso.exe. Nothing is installed.",
                   "Portabel. Ekstrak ke folder yang boleh ditulisi (juga flashdisk), klik dua kali pso.exe. Tidak ada yang dipasang."), "≈ 9.4 MB" if en else "≈ 9,4 MB"]],
                [6.6, 1.4, 6.4, 2.1])]),
          P(T("* Download size in Release v0.46.14 (web 0.1.10, native 0.1.4); later versions are of similar size. The web build has no portable package: "
              "it carries its own Chromium runtime and is installed with the setup program.",
              "* Ukuran unduhan di Release v0.46.14 (web 0.1.10, native 0.1.4); versi berikutnya berukuran serupa. Versi web tidak punya paket portabel: "
              "ia membawa runtime Chromium sendiri dan dipasang dengan program setup."), "small"),
          P(T("Requirements and first start", "Persyaratan dan pertama kali dibuka"), "h2")]
    for e, i in [
        ("Windows 10 or 11, 64-bit. The native build needs a graphics driver with DirectX 12 or Vulkan.", "Windows 10 atau 11, 64-bit. Versi native memerlukan driver grafis dengan DirectX 12 atau Vulkan."),
        ("Windows SmartScreen may warn that the program is unknown (the executables are not yet code-signed): choose More info → Run anyway.",
         "Windows SmartScreen dapat memperingatkan program tidak dikenal (exe belum ditandatangani): pilih More info → Run anyway."),
        ("On first start accept the Terms of Use, then activate: send the COMPUTER ID to the GC-Ex publisher and paste the GCEX1… key or open the .gcexlic file. "
         "If another GC-Ex application on the computer is already activated with a key that covers Pit Shell Optimization, activation is skipped.",
         "Saat pertama dibuka setujui Syarat Penggunaan, lalu aktivasi: kirim ID KOMPUTER ke penerbit GC-Ex dan tempel kunci GCEX1… atau buka berkas .gcexlic. "
         "Bila aplikasi GC-Ex lain di komputer itu sudah aktif dengan kunci yang mencakup Pit Shell Optimization, aktivasi terlewati."),
        ("Both builds can be installed side by side and open each other's .owproj projects.", "Kedua versi dapat dipasang berdampingan dan saling membuka proyek .owproj.")]:
        s.append(LI(T(e, i)))

    # 4 hasil sama
    s += [P(T("4. Same results in both builds", "4. Hasil yang sama di kedua versi"), "h1"),
          P(T("The native engine is a line-by-line port of the web engine. Automated tests run on every build (continuous integration) compare both builds on the same "
              "synthetic cases: shell masks, tonnages, values, NPV, exported Surpac files, .mdl and .owproj content must be identical, otherwise no package is published. "
              f"In the benchmark below every case gave identical shells in both builds (parity check “{'SAME' if en else 'SAMA'}” on all {len(K)} cases).",
              "Mesin native adalah port baris demi baris dari mesin web. Uji otomatis pada setiap build (continuous integration) membandingkan kedua versi pada kasus "
              "sintetis yang sama: mask shell, tonase, nilai, NPV, berkas Surpac yang diekspor, isi .mdl dan .owproj harus identik, bila tidak paket tidak diterbitkan. "
              f"Pada uji performa di bawah setiap kasus memberi shell identik di kedua versi (pemeriksaan paritas “SAMA” pada {len(K)} kasus)."))]

    # 5 performa
    ids = ["S", "M", "L", "XL", "M-ult", "M-pb"]
    nama = {"S": T("Small 30×24×14", "Kecil 30×24×14"), "M": T("Medium 60×50×28", "Sedang 60×50×28"), "L": T("Large 100×80×40", "Besar 100×80×40"),
            "XL": T("Production 100×240×54", "Produksi 100×240×54"), "M-ult": T("Medium, ultimate pit", "Sedang, ultimate pit"),
            "M-pb": T("Medium, pushback", "Sedang, pushback")}
    rows = [[T("Case (blocks X×Y×Z)", "Kasus (blok X×Y×Z)"), T("Blocks", "Blok"), T("Web s", "Web s"), T("Native s", "Native s"), T("Faster", "Lebih cepat"),
             T("Web peak MB", "Web puncak MB"), T("Native peak MB", "Native puncak MB")]]
    for i in ids:
        k = K[i]; j, r = k["js"], k["rs"]
        rows.append([nama[i], A(k["blok"], 0), A(j["alur"], 2), A(r["alur"], 2), f"× {A(j['alur'] / r['alur'], 1)}", A(j["mem_kb"] / 1024, 0), A(r["mem_kb"] / 1024, 0)])
    xl = K["XL"]
    s += [PageBreak(), P(T("5. Performance comparison", "5. Perbandingan performa"), "h1"),
          P(T("Method. Both builds solved the same synthetic block models with the same parameters (pso-rs/tools/bench_pso.py). Each case runs in a fresh process; "
              "the time shown is the median of three runs (one run for the production case) for building the economic values and running the optimisation. "
              "Memory is the peak resident memory of the process; for the web build it is the sum of all Chromium processes, i.e. what the Electron application uses.",
              "Metode. Kedua versi menyelesaikan block model sintetis yang sama dengan parameter yang sama (pso-rs/tools/bench_pso.py). Setiap kasus berjalan di proses baru; "
              "waktu yang ditampilkan adalah median tiga kali jalan (satu kali untuk kasus produksi) untuk membangun nilai ekonomi dan menjalankan optimasi. "
              "Memori adalah puncak memori proses; untuk versi web berupa jumlah semua proses Chromium, yaitu yang dipakai aplikasi Electron.")),
          tabel(rows, [4.3, 2.0, 1.7, 1.8, 1.9, 2.4, 2.4]),
          P(T(f"Measured {m['tanggal']} on {m['cpu']}, {m['inti']} cores, Linux; {m['chromium']} (the engine used by Electron), {m['rustc']}. "
              "Absolute times on a Windows workstation differ; the ratios are indicative.",
              f"Diukur {m['tanggal']} pada {m['cpu']}, {m['inti']} inti, Linux; {m['chromium']} (mesin yang dipakai Electron), {m['rustc']}. "
              "Waktu absolut pada workstation Windows berbeda; nisbahnya bersifat indikatif."), "small"),
          Spacer(1, 0.2 * cm),
          grafik([K[i]["js"]["alur"] / K[i]["rs"]["alur"] for i in ids], [1.0] * len(ids), [nama[i] for i in ids],
                 T("Relative optimisation time (native = 1.0; longer bar = slower)", "Waktu optimasi relatif (native = 1,0; batang lebih panjang = lebih lambat)"), T("× native time", "× waktu native"), en),
          Spacer(1, 0.3 * cm),
          grafik([K[i]["js"]["mem_kb"] / 1024 for i in ids], [K[i]["rs"]["mem_kb"] / 1024 for i in ids], [nama[i] for i in ids],
                 T("Peak memory", "Memori puncak"), "MB", en),
          P(T("Other operations, production case (1,296,000 blocks)", "Operasi lain, kasus produksi (1.296.000 blok)"), "h2"),
          tabel([[T("Operation", "Operasi"), T("Web s", "Web s"), T("Native s", "Native s")],
                 [T("Open project (.owproj)", "Buka proyek (.owproj)"), A(xl["js"]["buka"], 3), A(xl["rs"]["buka"], 3)],
                 [T("Save project (.owproj)", "Simpan proyek (.owproj)"), A(xl["js"]["simpan"], 3), A(xl["rs"]["simpan"], 3)],
                 [T("Export block model with shells (.mdl)", "Ekspor block model dengan shell (.mdl)"), A(xl["js"]["mdl"], 3), A(xl["rs"]["mdl"], 3)],
                 [T("Export shell surface (.str + .dtm)", "Ekspor permukaan shell (.str + .dtm)"), A(xl["js"]["strdtm"], 3), A(xl["rs"]["strdtm"], 3)],
                 [T("NPV and sensitivity", "NPV dan sensitivitas"), A(xl["js"]["npv"], 3), A(xl["rs"]["npv"], 3)]],
                [8.0, 3.0, 3.0])]

    s += [KeepTogether([P(T("A real project", "Proyek nyata"), "h2"),
          P(T("On a real vein-deposit project (about 6,300 drillholes, seven geological wireframes, 1,296,000 blocks; the data is not distributed) the complete nested-shell run, "
              "including grade estimation from the drillholes, took 1 min 52 s in the native build and 2 min 57 s in the web build, with identical shells. "
              "A pushback search over a 6.7 ha area on the same model took about an hour in both builds (39 to 57 min native, 65 min web, measured while screen recording, "
              "so these figures are less precise).",
              "Pada proyek endapan vein nyata (sekitar 6.300 lubang bor, tujuh wireframe geologi, 1.296.000 blok; datanya tidak dibagikan) satu kali jalan shell bersarang lengkap, "
              "termasuk estimasi kadar dari data bor, memakan 1 mnt 52 dtk di versi native dan 2 mnt 57 dtk di versi web, dengan shell identik. "
              "Pencarian pushback pada wilayah 6,7 ha di model yang sama memakan sekitar satu jam di kedua versi (native 39 sampai 57 mnt, web 65 mnt, diukur sambil merekam layar "
              "sehingga angka ini kurang presisi)."))]),
          P(T("What the numbers mean", "Arti angka-angka ini"), "h2")]
    sp = [K[i]["js"]["alur"] / K[i]["rs"]["alur"] for i in ids]
    mr = [K[i]["js"]["mem_kb"] / K[i]["rs"]["mem_kb"] for i in ids]
    for e, i in [
        (f"<b>Speed.</b> The native build optimises {A(min(sp), 1)} to {A(max(sp), 1)} times faster. The gain is largest on small models and on pushback; on large "
         "models it is about 1.2 to 1.6 times, because most of the time goes into the same max-flow algorithm and the JavaScript engine in Chromium compiles that "
         "code very efficiently.",
         f"<b>Kecepatan.</b> Versi native mengoptimasi {A(min(sp), 1)} sampai {A(max(sp), 1)} kali lebih cepat. Keuntungan terbesar pada model kecil dan pushback; pada model "
         "besar sekitar 1,2 sampai 1,6 kali, karena sebagian besar waktu habis di algoritma max-flow yang sama dan mesin JavaScript Chromium mengompilasi kode itu "
         "dengan sangat efisien."),
        (f"<b>Memory.</b> The native build needs {A(min(mr), 1)} to {A(max(mr), 0)} times less memory. The web build starts at about "
         f"{A(K['M']['js']['mem_dasar_kb'] / 1024, 0)} MB for the Chromium runtime alone; on a 1.3 million block model it peaks at about "
         f"{A(xl['js']['mem_kb'] / 1048576, 1)} GB against {A(xl['rs']['mem_kb'] / 1024, 0)} MB for the native build.",
         f"<b>Memori.</b> Versi native memerlukan memori {A(min(mr), 1)} sampai {A(max(mr), 0)} kali lebih sedikit. Versi web mulai dari sekitar "
         f"{A(K['M']['js']['mem_dasar_kb'] / 1024, 0)} MB untuk runtime Chromium saja; pada model 1,3 juta blok puncaknya sekitar "
         f"{A(xl['js']['mem_kb'] / 1048576, 1)} GB dibanding {A(xl['rs']['mem_kb'] / 1024, 0)} MB pada versi native."),
        (f"<b>Projects and files.</b> Opening a project is {A(xl['js']['buka'] / xl['rs']['buka'], 0)} times faster in the native build on the production model; "
         "saving and exporting take about the same time in both.",
         f"<b>Proyek dan berkas.</b> Membuka proyek {A(xl['js']['buka'] / xl['rs']['buka'], 0)} kali lebih cepat di versi native pada model produksi; "
         "menyimpan dan mengekspor memakan waktu kurang lebih sama di keduanya."),
        ("<b>Size.</b> The native package is about 13 to 19 times smaller to download (6.5 to 9.4 MB against 121 MB) and can run portably without installation.",
         "<b>Ukuran.</b> Paket native sekitar 13 sampai 19 kali lebih kecil untuk diunduh (6,5 sampai 9,4 MB dibanding 121 MB) dan dapat berjalan portabel tanpa pemasangan.")]:
        s.append(LI(T(e, i)))

    # 6 pilih
    s += [P(T("6. Which build to use", "6. Versi mana yang dipakai"), "h1"),
          tabel([[T("Situation", "Situasi"), T("Recommended", "Disarankan")],
                 [T("Daily work, the official and fully supported tool", "Pekerjaan harian, alat resmi dengan dukungan penuh"), T("Web build (installer)", "Versi web (installer)")],
                 [T("Large models, older or low-memory computers", "Model besar, komputer lama atau bermemori kecil"), T("Native build", "Versi native")],
                 [T("No installation allowed, running from a USB drive", "Tidak boleh memasang program, dijalankan dari flashdisk"), T("Native build, portable ZIP", "Versi native, ZIP portabel")],
                 [T("Computer without a DirectX 12 / Vulkan graphics driver", "Komputer tanpa driver grafis DirectX 12 / Vulkan"), T("Web build", "Versi web")],
                 [T("Moving a project between the two", "Memindahkan proyek di antara keduanya"), T("Either: .owproj opens in both", "Keduanya: .owproj terbuka di keduanya")]],
                [9.5, 7.0]),
          Spacer(1, 0.4 * cm),
          P(T("Pit Shell Optimization works completely offline. It does not send data anywhere and does not check for updates. "
              "Third-party open-source licences are listed in the Licences folder of the Release.",
              "Pit Shell Optimization bekerja sepenuhnya offline. Aplikasi tidak mengirim data ke mana pun dan tidak memeriksa pembaruan. "
              "Lisensi open source pihak ketiga tercantum di folder Lisensi pada Release."), "small")]
    return s


def halaman(en):
    def f(c, d):
        c.saveState(); c.setFont("DV", 7); c.setFillColor(GREY)
        c.drawString(2 * cm, 1.2 * cm, ("About Pit Shell Optimization" if en else "Tentang Pit Shell Optimization") + f" · web {V_JS} · native {V_RS}")
        c.drawRightString(A4[0] - 2 * cm, 1.2 * cm, str(d.page)); c.restoreState()
    return f


for en, nama in [(False, "Tentang_Pit_Shell_Optimization.pdf"), (True, "About_Pit_Shell_Optimization.pdf")]:
    out = ROOT / "docs" / "tutorial-pso" / nama
    doc = SimpleDocTemplate(str(out), pagesize=A4, leftMargin=2 * cm, rightMargin=2 * cm, topMargin=1.8 * cm, bottomMargin=1.8 * cm,
                            title=("About" if en else "Tentang") + " Pit Shell Optimization", author="Habil Abdillah")
    doc.build(isi(en), onFirstPage=halaman(en), onLaterPages=halaman(en))
    print(out.relative_to(ROOT), out.stat().st_size, "byte")
