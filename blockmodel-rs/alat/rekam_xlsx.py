"""Kunci jawaban kirim register ke workbook: `backend/gcex_backend/xlsx_patch.py` dijalankan pada workbook buatan (openpyxl).
Keluaran: data/asmined/xlsx_k.json.gz = [{n, file (b64), arg, galat | rencana, bagian {nama: xml hasil}}]"""
import base64, datetime, io, pathlib, sys, tempfile, types, zipfile
import openpyxl.packaging.core, openpyxl.writer.excel
from openpyxl import Workbook, load_workbook
from openpyxl.chart import BarChart
from openpyxl.styles import Font
from openpyxl.worksheet.table import Table
from bm_html import tulis

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "backend"))
from gcex_backend import xlsx_patch  # noqa: E402

# jam dibekukan: tanggal di properti dokumen dan di ZIP tidak boleh membuat kunci berganti tiap hari
JAM = datetime.datetime(2026, 12, 24, 3, 4, 5, tzinfo=datetime.timezone.utc)
_beku = types.SimpleNamespace(datetime=type("Beku", (datetime.datetime,), {"now": staticmethod(lambda tz=None: JAM)}), timezone=datetime.timezone)
openpyxl.packaging.core.datetime = openpyxl.writer.excel.datetime = _beku
zipfile.time = types.SimpleNamespace(time=JAM.timestamp, localtime=lambda *a: JAM.timetuple())

K = "Kode Poligon GC"
H = [K, "Volume As-mined (BCM)", "GC Au (g/t)", "Pit", "Shift", "Kolom Lain"]


def tabel():
    wb = Workbook(); ws = wb.active; ws.title = "Register"
    ws["A1"] = "REGISTER POLIGON GC - AS-MINED"
    for j, h in enumerate(["KODE  poligon gc", "Volume As-mined (BCM)", "Densitas Override", "GC Au (g/t)", "Pit", "Shift"], 1):
        ws.cell(4, j, h)
    ws.append(["P2_240_15_0101DS_LGSF_SPL", 383, None, 0.70, "P2", "Siang"])
    ws.append(["P2_240_13_0101DS_HGSF_ROM", 213, None, 1.17, "P2", "Siang"])
    ws["B6"].font = Font(bold=True); ws["B6"].number_format = "0.0"
    t = Table(displayName="tblRegister", ref="A4:F6"); ws.add_table(t)
    wb.create_sheet("Lain & <aneh>")["A1"] = K
    return wb


def rumus():
    wb = Workbook(); ws = wb.active; ws.title = "Ringkas"; ws["A1"] = "x"
    ws = wb.create_sheet("GC_Polygon")
    for j, h in enumerate([K, "Volume As-mined (BCM)", "GC Au (g/t)", "Pit"], 1):
        ws.cell(4, j, h)
    ws["A5"], ws["B5"], ws["C5"] = "P2_240_15_0101DS_LGSF_SPL", 383, 0.7
    ws["A6"], ws["B6"], ws["C6"] = "P2_240_13_0101DS_HGSF_ROM", 213, 1.17
    for r in range(5, 9):
        ws.cell(r, 4, f'=IF($A{r}="","",LEFT($A{r},2))')
    ws["B12"] = "catatan"
    ws.add_chart(BarChart(), "F2")
    return wb


B = [["P1_274_05_0101DS_HGSF_ROM", 412.5, 1.43, "P1", "Malam", "x"], ["p2_240_15_0101ds_lgsf_spl", 1, 1, "P2", "", " a<b & \"c\" "],
     ["P1_274_05_0101DS_HGSF_ROM", 2, 2, "P1", "", ""], ["", 3, 3, "P1", "", ""], ["P1_274_06_0101DS_LGOX_SPL", 1e-7, 123456789.125, "", " Siang ", None],
     ["P1_274_07_0101DS_LGOX_SPL", -0.5, 2.0, "P1", "", ""]]
KASUS = [("tabel", tabel, B, None, "skip"), ("tabel_perbarui", tabel, B, "Register", "update"), ("rumus", rumus, B, None, "skip"), ("rumus_perbarui", rumus, B[1:2], None, "update"),
         ("semua_ada", tabel, B[1:2], None, "skip"), ("sheet_salah", tabel, B, "Tidak ada", "skip"), ("header_kurang", tabel, B, "Lain & <aneh>", "skip")]
o = []
for n, f, b, s, m in KASUS:
    q = io.BytesIO(); f().save(q)
    with tempfile.TemporaryDirectory() as d:
        p = pathlib.Path(d) / "reg.xlsx"; p.write_bytes(q.getvalue())
        k = {"n": n, "file": base64.b64encode(q.getvalue()).decode(), "kepala": H, "baris": b, "sheet": s or "", "perbarui": m == "update"}
        try:
            xlsx_patch.write_register(p, H, b, s, K, m, True)
            k["rencana"] = {x: v for x, v in xlsx_patch.write_register(p, H, b, s, K, m).items() if x not in ("file", "backup")}
            load_workbook(p)
            z0, z = zipfile.ZipFile(q), zipfile.ZipFile(p)
            k["bagian"] = {x: z.read(x).decode() for x in z.namelist() if z.read(x) != z0.read(x)}
        except ValueError as e:
            k["galat"] = str(e)
        o.append(k)
tulis("asmined/xlsx_k.json", o)
