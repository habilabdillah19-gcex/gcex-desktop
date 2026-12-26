"""Token backend (27 Des 2026): bila GCEX_TOKEN terpasang, permintaan tanpa token yang cocok ditolak 401 sebelum menyentuh berkas."""
import subprocess
import sys
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from gcex_backend.server import app  # noqa: E402

T = "token-uji-0123456789"
H = {"X-GCEX-Token": T}


@pytest.fixture()
def c(monkeypatch):
    monkeypatch.setenv("GCEX_TOKEN", T)
    return TestClient(app, raise_server_exceptions=False)


def _xlsx(p):
    from openpyxl import Workbook
    wb = Workbook(); wb.active["A1"] = "rahasia"; wb.save(p)
    return p


@pytest.mark.parametrize("h", [{}, {"X-GCEX-Token": ""}, {"X-GCEX-Token": T + "x"}, {"X-GCEX-Token": "é".encode("latin-1")}, {"Origin": "null"}])
def test_tanpa_token_yang_cocok_ditolak(c, h):
    r = c.get("/info", headers=h)
    assert r.status_code == 401 and r.json()["ok"] is False and "token" in r.json()["error"].lower()


def test_semua_rute_selain_health_terkunci(c):
    n = 0
    for path, ops in app.openapi()["paths"].items():
        for m in ops:
            r = c.request(m.upper(), path.replace("{", "").replace("}", ""))
            if path == "/health":
                assert r.status_code == 200
            else:
                assert r.status_code == 401, (m, path, r.status_code); n += 1
    assert n > 50
    assert c.get("/openapi.json").status_code == 401 and c.get("/docs").status_code == 401


def test_excel_tidak_terbaca_dan_tidak_berubah_tanpa_token(c, tmp_path):
    f = _xlsx(tmp_path / "a.xlsx"); asal = f.read_bytes()
    assert c.post("/excel/read", json={"path": str(f)}).status_code == 401
    assert c.post("/excel/append", json={"path": str(f), "headers": ["A"], "rows": [[1]]}).status_code == 401
    assert f.read_bytes() == asal


def test_dengan_token_jalan_dan_galat_401_terbaca_halaman(c):
    assert c.get("/info", headers=H).status_code == 200
    r = c.get("/info", headers={"Origin": "null"})
    assert r.headers.get("access-control-allow-origin") == "null"  # pesan galat tetap terbaca halaman aplikasi


def test_preflight_cors_tetap_dijawab(c):
    r = c.options("/excel/read", headers={"Origin": "null", "Access-Control-Request-Method": "POST", "Access-Control-Request-Headers": "content-type"})
    assert r.status_code == 200


def test_run_backend_tanpa_token_tetap_terkunci():
    """Dijalankan tanpa GCEX_TOKEN: run_backend membuat token acak sendiri, bukan terbuka."""
    kode = ("import os,sys;os.environ.pop('GCEX_TOKEN',None);sys.argv=['x','--port','1'];import uvicorn;"
            "uvicorn.run=lambda *a,**k:print('PANJANG',len(os.environ.get('GCEX_TOKEN','')));import run_backend;run_backend.main()")
    o = subprocess.run([sys.executable, "-c", kode], cwd=Path(__file__).resolve().parents[1], capture_output=True, text=True).stdout
    assert int(o.split("PANJANG")[1]) >= 32
