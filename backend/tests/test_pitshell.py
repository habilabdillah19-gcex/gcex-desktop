"""Optimasi pit shell (Pit Studio): mesin backend dan paritasnya dengan mesin JS a99b_shellcore.js. Data sintetis."""
import itertools
import json
import random
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from gcex_backend import pitshell as ps  # noqa: E402

REPO = Path(__file__).resolve().parents[2]


def contoh(seed, nx=26, ny=22, nz=14, B=5.0):
    """Model sintetis: topografi miring, pit mangkok, urat bijih miring; poligon area di tengah."""
    r = np.random.default_rng(seed); x0, y0, zb = 1000.0, 2000.0, 100.0
    ii, jj = np.meshgrid(np.arange(nx), np.arange(ny))
    topo = (zb + nz * B - 3 - 0.05 * jj).ravel().astype(float)
    d = np.hypot(ii - nx / 2, jj - ny / 2)
    pit = np.minimum(topo.reshape(ny, nx), zb + nz * B - 3 - np.maximum(0, 30 - d * 4)).ravel()
    wil = ((ii > 3) & (ii < nx - 4) & (jj > 2) & (jj < ny - 3)).ravel().astype(np.uint8)
    N = nx * ny * nz; ore = np.zeros(N); met = np.zeros(N); ton = np.full(N, B ** 3 * 2.7)
    for k in range(nz):
        for j in range(ny):
            for i in range(nx):
                c = (k * ny + j) * nx + i
                if abs(i - j * 0.6 - 6) < 2.2 and r.random() < 0.85:
                    g = 0.5 + 3 * r.random(); ore[c] = ton[c] * min(1, 0.3 + r.random()); met[c] = ore[c] * g
    V = {"ore": ore, "met": met, "ton": ton, "wv": ton - ore}
    g = {"x0": x0, "y0": y0, "zb": zb, "nx": nx, "ny": ny, "nz": nz, "B": B, "topo": topo, "pit": pit, "wil": wil}
    return V, g


E = {"price": 3000, "rec": 0.8, "cut": 0.5, "proc": 25, "mine": 3, "sgc": 2.7}


def test_kandidat_lantai_memenuhi_sr_dan_lebar():
    V, g = contoh(1)
    R = ps.run(V, g, E, W=25, sr=10, ang=45, level=1)
    assert R["best"] == 0 and R["nKand"] > 1
    b = R["kand"][0]
    assert b["sr"] < 10 and b["ore"] > 0 and all(b["val"] >= k["val"] for k in R["kand"] if k["sr"] < 10)
    # shell tidak memuat blok di atas topografi / di dalam pit eksisting
    nx, ny, nz = g["nx"], g["ny"], g["nz"]; zc = g["zb"] + (np.arange(nz) + 0.5) * g["B"]
    lim = np.minimum(g["topo"], g["pit"]).reshape(ny, nx)
    for c in b["cells"]:
        k, j, i = c // (nx * ny), (c // nx) % ny, c % nx
        assert zc[k] <= lim[j, i] + 1e-9


def test_area_rugi_tanpa_shell_terbaik():
    V, g = contoh(1)
    R = ps.run(V, g, {**E, "mine": 400}, W=25, sr=10, ang=45, level=1)
    assert R["best"] == -1


def test_paritas_pencarian_lantai_dengan_js():
    node = shutil.which("node")
    if not node:
        pytest.skip("node tidak ada")
    js = f"""const P=require({json.dumps(str(REPO / 'web-src-ps' / 'a99b_shellcore.js'))});const J=JSON.parse(require('fs').readFileSync(0,'utf8'));
const f=a=>Float64Array.from(a);const g=Object.assign({{}},J.g,{{topo:f(J.g.topo),pit:f(J.g.pit),wil:Uint8Array.from(J.g.wil)}});
const R=P.run({{ore:f(J.V.ore),met:f(J.V.met)}},g,J.e,J.o);process.stdout.write(JSON.stringify({{best:R.best,n:R.nKand,k:R.kand.map(k=>[k.rl,k.komp,k.sel,k.val,Array.from(k.cells)])}}));"""
    for seed, ang, lev, W, sr in ((2, 45, 6, 25, 10), (3, 35, 3, 15, 6), (4, 60, 2, 30, 10)):
        V, g = contoh(seed)
        R = ps.run(V, g, E, W, sr, ang, lev)
        inp = json.dumps({"V": {k: V[k].tolist() for k in ("ore", "met")}, "g": {k: (v.tolist() if hasattr(v, "tolist") else v) for k, v in g.items()},
                          "e": E, "o": {"W": W, "sr": sr, "ang": ang, "level": lev}})
        J = json.loads(subprocess.run([node, "-e", js], input=inp, capture_output=True, text=True, check=True).stdout)
        assert J["best"] == R["best"] and J["n"] == R["nKand"]
        for a, b in zip(J["k"], R["kand"]):
            assert a[:3] == [b["rl"], b["komp"], b["sel"]] and a[4] == b["cells"].tolist()
            assert abs(a[3] - b["val"]) <= 1e-6 * max(1, abs(b["val"]))


def test_agregasi_titik_tengah_topografi_dan_ruang_kosong():
    g = {"x0": 0.0, "y0": 0.0, "zb": 0.0, "nx": 2, "ny": 1, "nz": 2, "B": 10.0, "H": 10.0,
         "topo": np.array([20.0, 12.0]), "pit": np.array([20.0, 12.0])}
    x = np.array([5.0, 5.0, 15.0, 15.0]); y = np.full(4, 5.0); z = np.array([5.0, 15.0, 5.0, 15.0])
    vol = np.array([1000.0, 500.0, 1000.0, 1000.0]); sg = np.array([2.5, np.nan, 2.5, 2.5]); gr = np.array([2.0, 0.1, 0.4, 3.0])
    V = ps.aggregate(g, x, y, z, vol, sg, gr, cut=0.5, rec=1.0, price=31.1035, proc=10, mine=1, sgc=2.0)
    assert V["ore"][0, 0, 0] == 2500 and V["met"][0, 0, 0] == 5000 and V["rev"][0, 0, 0] == 5000
    assert V["ton"][1, 0, 0] == 500 * 2.0 + 500 * 2.0  # SG kosong -> konstanta; separuh voxel kosong -> waste
    assert V["ton"][1, 0, 1] == 0  # titik tengah di atas topografi kolomnya, voxel di atas topografi (terbuka)


def test_endpoint_dari_cache_mdl(tmp_path, monkeypatch):
    from fastapi.testclient import TestClient
    import base64
    sys.path.insert(0, str(Path(__file__).parent))
    from test_mdl_io import make_mdl, M  # noqa: E402
    monkeypatch.setenv("GCEX_CACHE", str(tmp_path / "cache"))
    f = tmp_path / "uji.mdl"
    make_mdl(f, n=1500, seed=3)
    M.build_cache(f)
    from gcex_backend.server import app
    nx, ny, nz, B = 8, 8, 8, 10.0
    topo = np.full(nx * ny, 175.0); pit = topo.copy(); pit[27:29] = 165.0
    wil = np.ones(nx * ny, np.uint8)
    e64 = lambda a: base64.b64encode(a.tobytes()).decode()
    body = {"path": str(f), "grid": {"x0": 500000.0, "y0": 9000000.0, "zb": 100.0, "nx": nx, "ny": ny, "nz": nz, "B": B},
            "topo": e64(topo.astype("<f8")), "pit": e64(pit.astype("<f8")), "wil": e64(wil),
            "attr": "au", "econ": {"cut": 0.5, "rec": 0.8, "price": 3000, "proc": 25, "mine": 3, "sgc": 2.7}, "W": 20, "sr": 10, "ang": 45, "level": 1}
    r = TestClient(app).post("/pitshell/run", json=body).json()
    assert r["ok"] and r["blocks"] > 0 and r["nKand"] > 0 and r["best"] >= 0
    k = r["kand"][r["best"]]
    assert k["ore"] > 0 and k["val"] > 0 and k["sr"] < 10
    cells = np.frombuffer(base64.b64decode(k["cells"]), "<i4")
    cand = set(np.frombuffer(base64.b64decode(r["cand"]), "<i4").tolist())
    assert len(cells) > 0 and set(cells.tolist()) <= cand


def test_paritas_agregasi_blok_dengan_js():
    node = shutil.which("node")
    if not node:
        pytest.skip("node tidak ada")
    rnd = np.random.default_rng(3)
    nx, ny, nz, n = 14, 11, 9, 3000
    topo = 30 + rnd.random(nx * ny) * 20
    pit = topo - rnd.random(nx * ny) * 15
    L = rnd.choice([5.0, 2.5, 1.25], n)
    b = {"x": -5 + rnd.random(n) * 80, "y": -5 + rnd.random(n) * 65, "z": -3 + rnd.random(n) * 50, "vol": L ** 3,
         "sg": np.where(rnd.random(n) < 0.2, np.nan, np.where(rnd.random(n) < 0.1, 0, 2 + rnd.random(n))),
         "gr": np.where(rnd.random(n) < 0.1, np.nan, rnd.random(n) * 2)}
    e = {"cut": 0.5, "rec": 0.8, "price": 3000, "proc": 25, "mine": 3, "sgc": 2.7}
    g = {"x0": 0.0, "y0": 0.0, "zb": 0.0, "nx": nx, "ny": ny, "nz": nz, "B": 5.0, "H": 5.0, "topo": topo, "pit": pit}
    V = ps.aggregate(g, b["x"], b["y"], b["z"], b["vol"], b["sg"], b["gr"], **e)
    js = f"""const P=require({json.dumps(str(REPO / 'web-src-ps' / 'a99b_shellcore.js'))});const J=JSON.parse(require('fs').readFileSync(0,'utf8'));
const f=a=>Float64Array.from(a,v=>v===null?NaN:v);const b={{n:J.b.x.length,x:f(J.b.x),y:f(J.b.y),z:f(J.b.z),vol:f(J.b.vol),sg:f(J.b.sg),gr:f(J.b.gr)}};
const V=P.agg(Object.assign({{}},J.g,{{topo:f(J.topo),pit:f(J.pit)}}),b,J.e);process.stdout.write(JSON.stringify(['ton','ore','met','wv'].map(k=>Array.from(V[k]))));"""
    nn = lambda a: [None if not np.isfinite(v) else float(v) for v in a]
    inp = json.dumps({"g": {k: g[k] for k in ("x0", "y0", "zb", "nx", "ny", "nz", "B", "H")}, "topo": topo.tolist(), "pit": pit.tolist(),
                      "b": {k: nn(v) for k, v in b.items()}, "e": e})
    out = json.loads(subprocess.run([node, "-e", js], input=inp, capture_output=True, text=True, check=True).stdout)
    for k, a in zip(("ton", "ore", "met", "wv"), out):
        assert np.allclose(np.array(a), V[k].ravel(), rtol=1e-12, atol=1e-9), k
