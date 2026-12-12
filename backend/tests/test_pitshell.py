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


def V_dari(st, val, B=5.0, H=5.0):
    """Instance langsung dari nilai per voxel: rev = nilai positif, cost = nilai negatif."""
    val = np.asarray(val, float)
    one = np.ones_like(val)
    return {"st": np.asarray(st, np.uint8), "B": B, "H": H, "ton": one, "ore": (val > 0) * one, "met": (val > 0) * one,
            "wv": (val <= 0) * one, "rev": np.maximum(val, 0), "cost": np.maximum(-val, 0)}


def test_satu_blok_bijih_menghasilkan_kerucut_terbalik():
    nz, ny, nx = 4, 9, 9
    st = np.ones((nz, ny, nx), np.uint8)
    val = np.full((nz, ny, nx), -1.0)
    val[0, 4, 4] = 1000.0
    R = ps.run(V_dari(st, val), W=5, rf=[1.0], ang=45)
    M = R["shells"][0]["M"]
    # 45 derajat, blok kubus: tiap level ke atas melebar satu sel (pola silang) -> 1 + 5 + 13 + 25 sel
    assert [int(M[k].sum()) for k in range(nz)] == [1, 5, 13, 25]
    assert M[3, 4, 4] and not M[3, 0, 0]


def test_blok_negatif_tidak_digali_dan_dilarang_menular_ke_bawah():
    st = np.ones((3, 5, 5), np.uint8)
    val = np.full((3, 5, 5), -1.0)
    assert ps.run(V_dari(st, val), W=5, rf=[1.0], ang=45)["shells"][0]["n"] == 0
    val[0, 2, 2] = 1000.0
    st[2, 1, 2] = 2  # satu sel dilarang di kerucut atasnya
    assert ps.run(V_dari(st, val), W=5, rf=[1.0], ang=45)["shells"][0]["n"] == 0


def test_lantai_sempit_ditolak_lebar_lantai_cukup_diterima():
    nz, ny, nx = 3, 13, 13
    st = np.ones((nz, ny, nx), np.uint8)
    val = np.full((nz, ny, nx), -1.0)
    val[0, 6, 6] = 5000.0
    sempit = ps.run(V_dari(st, val), W=25, rf=[1.0], ang=45)["shells"][0]
    assert sempit["raw"] > 0 and int(sempit["M"][0].sum()) == 0  # lantai 1 sel < 25 m dibuang
    lebar = ps.run(V_dari(st, val), W=5, rf=[1.0], ang=45)["shells"][0]
    assert int(lebar["M"][0].sum()) == 1


def test_closure_sama_dengan_enumerasi_semua_himpunan():
    rnd = random.Random(4)
    for _ in range(25):
        n = 10
        w = np.array([rnd.randint(-60, 80) for _ in range(n)], np.int64)
        arcs = [(v, u) for v in range(n) for u in range(v + 1, n) if rnd.random() < 0.2]
        av = np.array([a for a, _ in arcs], np.int64); au = np.array([b for _, b in arcs], np.int64)
        x = ps.closure(w, av, au)
        best = max(sum(w[i] for i in range(n) if m >> i & 1) for m in range(1 << n)
                   if all(not (m >> v & 1) or (m >> u & 1) for v, u in arcs))
        assert all(not x[v] or x[u] for v, u in arcs)
        assert int(w[x].sum()) == best


def test_agregasi_titik_tengah_topografi_dan_ruang_kosong():
    g = {"x0": 0.0, "y0": 0.0, "zb": 0.0, "nx": 2, "ny": 1, "nz": 2, "B": 10.0, "H": 10.0,
         "st": np.array([1, 1, 1, 0], np.uint8), "topo": np.array([20.0, 12.0])}
    x = np.array([5.0, 5.0, 15.0, 15.0]); y = np.full(4, 5.0); z = np.array([5.0, 15.0, 5.0, 15.0])
    vol = np.array([1000.0, 500.0, 1000.0, 1000.0]); sg = np.array([2.5, np.nan, 2.5, 2.5]); gr = np.array([2.0, 0.1, 0.4, 3.0])
    V = ps.aggregate(g, x, y, z, vol, sg, gr, cut=0.5, rec=1.0, price=31.1035, proc=10, mine=1, sgc=2.0)
    assert V["ore"][0, 0, 0] == 2500 and V["met"][0, 0, 0] == 5000 and V["rev"][0, 0, 0] == 5000
    assert V["ton"][1, 0, 0] == 500 * 2.0 + 500 * 2.0  # SG kosong -> konstanta; separuh voxel kosong -> waste
    assert V["ton"][1, 0, 1] == 0  # titik tengah di atas topografi kolomnya & voxel terbuka


def test_paritas_dengan_mesin_js():
    node = shutil.which("node")
    if not node:
        pytest.skip("node tidak ada")
    rnd = np.random.default_rng(7)
    nz, ny, nx = 12, 20, 24
    st = np.where(rnd.random((nz, ny, nx)) < 0.04, 2, 1).astype(np.uint8)
    st[-3:, 6:14, 8:16] = 0
    val = np.where(rnd.random((nz, ny, nx)) < 0.12, rnd.integers(0, 5000, (nz, ny, nx)), -rnd.integers(1, 300, (nz, ny, nx))).astype(float)
    V = V_dari(st, val)
    for ang, W in ((45, 25), (35, 15), (60, 20)):
        R = ps.run(V, W=W, rf=[0.7, 1.0], ang=ang)
        js = f"""const P=require({json.dumps(str(REPO / 'web-src-ps' / 'a99b_shellcore.js'))});const J=JSON.parse(require('fs').readFileSync(0,'utf8'));
const t=a=>Float64Array.from(a);const V={{nx:{nx},ny:{ny},nz:{nz},B:5,H:5,st:Uint8Array.from(J.st),ton:t(J.ton),ore:t(J.ore),met:t(J.met),wv:t(J.wv),rev:t(J.rev),cost:t(J.cost),prec:P.prec(5,5,{ang})}};
const R=P.run(V,{{W:{W},rf:[0.7,1.0]}});process.stdout.write(JSON.stringify(R.shells.map(s=>Array.from(s.M).reduce((a,v,i)=>(v&&a.push(i),a),[]))));"""
        inp = json.dumps({k: V[k].ravel().tolist() for k in ("st", "ton", "ore", "met", "wv", "rev", "cost")})
        out = json.loads(subprocess.run([node, "-e", js], input=inp, capture_output=True, text=True, check=True).stdout)
        for s, m_js in zip(R["shells"], out):
            assert np.flatnonzero(s["M"].ravel()).tolist() == m_js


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
    st = np.ones(nx * ny * nz, np.uint8); st[(nz - 1) * nx * ny:] = 0
    topo = np.full(nx * ny, 175.0)
    body = {"path": str(f), "grid": {"x0": 500000.0, "y0": 9000000.0, "zb": 100.0, "nx": nx, "ny": ny, "nz": nz, "B": B, "H": B},
            "st": base64.b64encode(st.tobytes()).decode(), "topo": base64.b64encode(topo.astype("<f8").tobytes()).decode(),
            "attr": "au", "econ": {"cut": 0.5, "rec": 0.8, "price": 3000, "proc": 25, "mine": 3, "sgc": 2.7}, "W": 20, "rf": [1.0], "ang": 45}
    r = TestClient(app).post("/pitshell/run", json=body).json()
    assert r["ok"] and r["blocks"] > 0 and r["shells"][0]["n"] > 0
    assert r["shells"][0]["ore"] > 0 and r["shells"][0]["val"] > 0
    cand = np.frombuffer(base64.b64decode(r["cand"]), "<i4")
    assert len(cand) == int((st == 1).sum())


def test_paritas_agregasi_blok_dengan_js():
    node = shutil.which("node")
    if not node:
        pytest.skip("node tidak ada")
    rnd = np.random.default_rng(3)
    nx, ny, nz, n = 14, 11, 9, 3000
    st = np.where(rnd.random(nx * ny * nz) < 0.1, 0, np.where(rnd.random(nx * ny * nz) < 0.1, 2, 1)).astype(np.uint8)
    topo = 30 + rnd.random(nx * ny) * 20
    L = rnd.choice([5.0, 2.5, 1.25], n)
    b = {"x": -5 + rnd.random(n) * 80, "y": -5 + rnd.random(n) * 65, "z": -3 + rnd.random(n) * 50, "vol": L ** 3,
         "sg": np.where(rnd.random(n) < 0.2, np.nan, np.where(rnd.random(n) < 0.1, 0, 2 + rnd.random(n))),
         "gr": np.where(rnd.random(n) < 0.1, np.nan, rnd.random(n) * 2)}
    e = {"cut": 0.5, "rec": 0.8, "price": 3000, "proc": 25, "mine": 3, "sgc": 2.7}
    g = {"x0": 0.0, "y0": 0.0, "zb": 0.0, "nx": nx, "ny": ny, "nz": nz, "B": 5.0, "H": 5.0, "st": st, "topo": topo}
    V = ps.aggregate(g, b["x"], b["y"], b["z"], b["vol"], b["sg"], b["gr"], **e)
    js = f"""const P=require({json.dumps(str(REPO / 'web-src-ps' / 'a99b_shellcore.js'))});const J=JSON.parse(require('fs').readFileSync(0,'utf8'));
const f=a=>Float64Array.from(a,v=>v===null?NaN:v);const b={{n:J.b.x.length,x:f(J.b.x),y:f(J.b.y),z:f(J.b.z),vol:f(J.b.vol),sg:f(J.b.sg),gr:f(J.b.gr)}};
const V=P.agg(Object.assign({{}},J.g,{{st:Uint8Array.from(J.st),topo:f(J.topo)}}),b,J.e);process.stdout.write(JSON.stringify(['ton','ore','met','wv','rev','cost'].map(k=>Array.from(V[k]))));"""
    nn = lambda a: [None if not np.isfinite(v) else float(v) for v in a]
    inp = json.dumps({"g": {k: g[k] for k in ("x0", "y0", "zb", "nx", "ny", "nz", "B", "H")}, "st": st.tolist(), "topo": topo.tolist(),
                      "b": {k: nn(v) for k, v in b.items()}, "e": e})
    out = json.loads(subprocess.run([node, "-e", js], input=inp, capture_output=True, text=True, check=True).stdout)
    for k, a in zip(("ton", "ore", "met", "wv", "rev", "cost"), out):
        assert np.allclose(np.array(a), V[k].ravel(), rtol=1e-12, atol=1e-9), k
