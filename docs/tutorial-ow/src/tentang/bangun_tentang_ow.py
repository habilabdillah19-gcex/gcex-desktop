"""Bangun "Tentang Ore Works" (PDF + Word) dari isi_tentang_ow.py.

    python docs/tutorial-ow/src/tentang/bangun_tentang_ow.py

PDF dibuat dengan reportlab; Word (.docx) dibuat oleh bangun_tentang_ow_docx.js (docx-js, butuh Node + paket `docx`).
Gambar dibuat ulang oleh gambar_tentang_ow.py ke folder sementara.
"""
import json, os, runpy, subprocess, sys, tempfile
from pathlib import Path
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import cm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_JUSTIFY, TA_CENTER
from reportlab.platypus import (SimpleDocTemplate, Paragraph, Spacer, Image, Table, TableStyle,
                                PageBreak, KeepTogether, ListFlowable, ListItem)
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfbase.pdfmetrics import registerFontFamily

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from isi_tentang_ow import blok  # noqa: E402

FD = "/usr/share/fonts/truetype/dejavu/"
pdfmetrics.registerFont(TTFont("DV", FD + "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("DVB", FD + "DejaVuSans-Bold.ttf"))
registerFontFamily("DV", normal="DV", bold="DVB", italic="DV", boldItalic="DVB")

ROOT = HERE.parents[3]
VER = json.load(open(ROOT / "builder-ow.json", encoding="utf-8"))["extraMetadata"]["version"]
OUT = ROOT / "docs" / "tutorial-ow" / "Tentang_Ore_Works.pdf"
OUTW = OUT.with_suffix(".docx")
FIG = os.path.join(tempfile.gettempdir(), "tentang_ow")
runpy.run_path(str(HERE / "gambar_tentang_ow.py"))
BLUE = colors.HexColor("#185FA5"); GREY = colors.HexColor("#5F5E5A"); LIGHT = colors.HexColor("#E6F1FB")
B = blok(VER, FIG, str(HERE))

st = {
 "title": ParagraphStyle("t", fontName="DVB", fontSize=26, leading=32, textColor=BLUE, alignment=TA_CENTER, spaceAfter=10),
 "sub": ParagraphStyle("s", fontName="DV", fontSize=13, leading=18, textColor=GREY, alignment=TA_CENTER, spaceAfter=6),
 "h1": ParagraphStyle("h1", fontName="DVB", fontSize=15, leading=20, textColor=BLUE, spaceBefore=10, spaceAfter=6),
 "h2": ParagraphStyle("h2", fontName="DVB", fontSize=10.5, leading=14, spaceBefore=6, spaceAfter=3),
 "p": ParagraphStyle("b", fontName="DV", fontSize=9, leading=13.2, alignment=TA_JUSTIFY, spaceAfter=5),
 "small": ParagraphStyle("sm", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, spaceAfter=4),
 "cap": ParagraphStyle("cap", fontName="DV", fontSize=7.8, leading=10.5, textColor=GREY, alignment=TA_CENTER, spaceAfter=6),
 "cell": ParagraphStyle("c", fontName="DV", fontSize=8.2, leading=11),
 "cellb": ParagraphStyle("cb", fontName="DVB", fontSize=8.2, leading=11, textColor=colors.white),
}
P = lambda t, s="p": Paragraph(t, st[s])


def table(rows, widths):
    data = [[P(c, "cellb") for c in rows[0]]] + [[P(c, "cell") for c in r] for r in rows[1:]]
    t = Table(data, colWidths=[w * cm for w in widths], repeatRows=1)
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, 0), BLUE), ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("GRID", (0, 0), (-1, -1), 0.4, colors.HexColor("#B4B2A9")),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, LIGHT]),
        ("LEFTPADDING", (0, 0), (-1, -1), 4), ("RIGHTPADDING", (0, 0), (-1, -1), 4),
    ]))
    return t


def fig(path, w):
    from PIL import Image as PI
    iw, ih = PI.open(path).size
    return Image(path, width=w * cm, height=w * cm * ih / iw)


def footer(c, d):
    c.saveState(); c.setFont("DV", 7.5); c.setFillColor(GREY)
    c.drawString(2 * cm, 1.2 * cm, f"Tentang Ore Works · versi aplikasi {VER} · hak cipta Habil Abdillah 2026")
    c.drawRightString(A4[0] - 2 * cm, 1.2 * cm, f"Halaman {d.page}")
    c.restoreState()


story = []
for b in B:
    k = b[0]
    if k == "cover":
        story += [Spacer(1, 5 * cm), P("Tentang Ore Works", "title"),
                  P("Ore Works for Desktop: ringkasan produk untuk tim teknis dan investor", "sub"), Spacer(1, 1 * cm),
                  P(f"Versi aplikasi yang dijelaskan: {VER}<br/>Penyusun: Habil Abdillah", "sub"), Spacer(1, 1.2 * cm),
                  P("Dokumen ini meringkas produk. Teks lengkap ketentuan ada di legal/SYARAT_PENGGUNAAN.txt. "
                    "Semua contoh dalam dokumen bersifat umum; tidak memuat data proyek nyata.", "small"), PageBreak()]
    elif k in ("h1", "h2", "p", "small"):
        story.append(P(b[1], k))
    elif k == "ul":
        story.append(ListFlowable([ListItem(P(i), leftIndent=12, value="circle") for i in b[1]],
                                  bulletType="bullet", start="•", leftIndent=12, bulletFontName="DV", bulletFontSize=8))
    elif k == "table":
        story += [table(b[1], b[2]), Spacer(1, 6)]
    elif k == "fig":
        story += [fig(b[1], b[2])] + ([P(b[3], "cap")] if b[3] else [Spacer(1, 6)])
    elif k == "qa":
        story.append(KeepTogether([P(f"<b>T: {b[1]}</b>", "h2"), P(b[2])]))
    elif k == "pb":
        story.append(PageBreak())

doc = SimpleDocTemplate(str(OUT), pagesize=A4, leftMargin=2 * cm, rightMargin=2 * cm, topMargin=2 * cm, bottomMargin=2 * cm,
                        title="Tentang Ore Works", author="Habil Abdillah", subject="Ringkasan produk Ore Works for Desktop")
doc.build(story, onFirstPage=footer, onLaterPages=footer)
print("PDF  ", OUT)

# ---- Word ----
js = HERE / "bangun_tentang_ow_docx.js"
tmp = Path(tempfile.gettempdir()) / "tentang_ow_isi.json"
tmp.write_text(json.dumps({"ver": VER, "out": str(OUTW), "blok": B}, ensure_ascii=False), encoding="utf-8")
env = dict(os.environ)
try:  # paket npm global (mis. `npm i -g docx`) ikut dicari
    g = subprocess.run(["npm", "root", "-g"], capture_output=True, text=True, shell=os.name == "nt").stdout.strip()
    if g:
        env["NODE_PATH"] = os.pathsep.join(x for x in [env.get("NODE_PATH", ""), g] if x)
except Exception:
    pass
r = subprocess.run(["node", str(js), str(tmp)], capture_output=True, text=True, env=env)
if r.returncode != 0:
    print(r.stdout, r.stderr)
    sys.exit("Gagal membuat Word (butuh Node + paket npm 'docx').")
print("Word ", OUTW)
