"""Optimasi pit shell (Pit Studio, Edit Otomatis -> 7) — mesin backend.

Aturan identik dengan mesin JS ``web-src-ps/a99b_shellcore.js`` (diuji paritasnya di tests/test_pitshell.py):
voxel B x B x H, status 0 = terbuka (udara / pit eksisting), 1 = calon, 2 = dilarang; precedence lereng keseluruhan;
max-closure lewat min-cut (scipy maximum_flow, bobot dibulatkan ke bilangan bulat dengan q = pangkat dua);
filter lebar lantai = opening(tergali U terbuka, cakram) per level dari atas. Shell = batas ekonomi, bukan desain.
Larik voxel berbentuk (nz, ny, nx); indeks datar c = (k*ny + j)*nx + i seperti di JS.
"""
from __future__ import annotations

import math
from typing import Optional

import numpy as np
from scipy.sparse import csr_matrix  # di tingkat modul: PyInstaller ikut mengemas scipy
from scipy.sparse.csgraph import breadth_first_order, maximum_flow


def prec(B: float, H: float, ang: float) -> list[tuple[int, int, int]]:
    t = math.tan(max(10.0, min(80.0, ang)) * math.pi / 180)
    rr = H / (B * t)
    L: list[tuple[int, int, int]] = []

    def disk(dk: int, r: float):
        R = math.floor(r + 1e-9)
        for di in range(-R, R + 1):
            for dj in range(-R, R + 1):
                if di * di + dj * dj <= r * r + 1e-6:
                    L.append((dk, di, dj))

    if rr >= 1:
        disk(1, rr)
    else:
        m = math.ceil(1 / rr - 1e-9)
        L.append((1, 0, 0))
        disk(m, m * rr)
    return L


def floor_disk(W: float, B: float) -> list[tuple[int, int]]:
    n = max(1, round(W / B))
    if n <= 1:
        return [(0, 0)]
    h = (n - 1) // 2
    r2 = h * h + 1 if n >= 4 else h * h * 2
    return [(i, j) for i in range(-h, h + 1) for j in range(-h, h + 1) if i * i + j * j <= r2]


def _shift(a: np.ndarray, di: int, dj: int, fill) -> np.ndarray:
    """out[j, i] = a[j + dj, i + di]; di sumbu x (i), dj sumbu y (j); di luar grid = fill."""
    ny, nx = a.shape
    out = np.full_like(a, fill)
    ys, ye = max(0, -dj), min(ny, ny - dj)
    xs, xe = max(0, -di), min(nx, nx - di)
    if ys < ye and xs < xe:
        out[ys:ye, xs:xe] = a[ys + dj:ye + dj, xs + di:xe + di]
    return out


def prep(st: np.ndarray, P) -> dict:
    nz, ny, nx = st.shape
    s = st.copy()
    for k in range(nz - 1, -1, -1):
        bad = np.zeros((ny, nx), bool)
        for dk, di, dj in P:
            kk = k + dk
            if kk >= nz:
                continue
            bad |= _shift(s[kk] == 2, di, dj, True)
        s[k][(s[k] == 1) & bad] = 2
    flat = s.ravel()
    cells = np.flatnonzero(flat == 1)
    node = np.full(flat.size, -1, np.int64)
    node[cells] = np.arange(len(cells))
    node3 = node.reshape(nz, ny, nx)
    av, au = [], []
    for dk, di, dj in P:
        if dk >= nz:
            continue
        src = node3[:nz - dk]
        dst = np.stack([_shift(node3[k + dk], di, dj, -1) for k in range(nz - dk)])
        ok = (src >= 0) & (dst >= 0)
        av.append(src[ok]); au.append(dst[ok])
    av = np.concatenate(av) if av else np.zeros(0, np.int64)
    au = np.concatenate(au) if au else np.zeros(0, np.int64)
    return {"s": s, "cells": cells, "av": av, "au": au}


def quant(val: np.ndarray, cells: np.ndarray) -> float:
    sa = float(np.abs(val.ravel()[cells]).sum())
    q = 1.0
    while sa / q > 1e9:
        q *= 2
    return q


def closure(w: np.ndarray, av: np.ndarray, au: np.ndarray) -> np.ndarray:
    """Max-closure (bobot bilangan bulat); kembali bool per simpul = terjangkau dari source di graf residual."""
    n = len(w)
    S, T = n, n + 1
    INF = np.int32(2 ** 31 - 1)
    pos = np.flatnonzero(w > 0)
    neg = np.flatnonzero(w < 0)
    r = np.concatenate([av, np.full(len(pos), S), neg]).astype(np.int32)
    c = np.concatenate([au, pos, np.full(len(neg), T)]).astype(np.int32)
    cap = np.concatenate([np.full(len(av), INF, np.int32), w[pos].astype(np.int32), (-w[neg]).astype(np.int32)])
    A = csr_matrix((cap, (r, c)), shape=(n + 2, n + 2))
    res = maximum_flow(A, S, T, method="dinic")
    F = res.flow.tocsr()
    R = (A - F).tocsr()  # aliran scipy antisimetris: A - F = kapasitas residual maju + balik
    R.data = (R.data > 0).astype(np.int8)
    R.eliminate_zeros()
    order = breadth_first_order(R, S, directed=True, return_predecessors=False)
    out = np.zeros(n + 2, bool)
    out[order] = True
    return out[:n]


def solve(shape, G: dict, val: np.ndarray) -> np.ndarray:
    q = quant(val, G["cells"])
    w = np.floor(val.ravel()[G["cells"]] / q + 0.5).astype(np.int64)
    x = closure(w, G["av"], G["au"])
    M = np.zeros(int(np.prod(shape)), np.uint8)
    M[G["cells"][x]] = 1
    return M.reshape(shape)


def floor_filter(st: np.ndarray, M: np.ndarray, P, D) -> np.ndarray:
    nz, ny, nx = st.shape
    R = M.copy()
    for k in range(nz - 1, -1, -1):
        ok = R[k] == 1
        for dk, di, dj in P:
            kk = k + dk
            if kk >= nz:
                continue
            good = (st[kk] == 0) | (R[kk] == 1)
            ok &= _shift(good, di, dj, False)
        R[k] = ok
        a = ok | (st[k] == 0)
        e = np.ones((ny, nx), bool)
        for di, dj in D:
            e &= _shift(a, di, dj, False)
        d = np.zeros((ny, nx), bool)
        for di, dj in D:
            d |= _shift(e, -di, -dj, False)
        R[k] = R[k] & d
    return R


def stats(V: dict, M: np.ndarray) -> dict:
    m = M.ravel() == 1
    ton = float(V["ton"].ravel()[m].sum()); ore = float(V["ore"].ravel()[m].sum()); met = float(V["met"].ravel()[m].sum())
    wv = float(V["wv"].ravel()[m].sum()); val = float((V["rev"].ravel()[m] - V["cost"].ravel()[m]).sum())
    return {"n": int(m.sum()), "ton": ton, "ore": ore, "g": met / ore if ore > 0 else 0.0, "met": met, "wv": wv,
            "sr": wv / ore if ore > 0 else None, "val": val}


def run(V: dict, W: float, rf: list[float], ang: float) -> dict:
    st = V["st"]
    P = prec(V["B"], V["H"], ang)
    D = floor_disk(W, V["B"])
    G = prep(st, P)
    out = []
    for f in rf:
        val = f * V["rev"] - V["cost"]
        M0 = solve(st.shape, G, val)
        M = floor_filter(st, M0, P, D)
        s = stats(V, M)
        s["rf"] = f
        s["raw"] = int(M0.sum())
        s["M"] = M
        out.append(s)
    return {"shells": out, "nodes": int(len(G["cells"])), "arcs": int(len(G["av"]))}


def aggregate(g: dict, x, y, z, vol, sg, grade, cut: float, rec: float, price: float, proc: float, mine: float,
              sgc: float) -> dict:
    """Blok -> voxel menurut titik tengah. Blok dengan titik tengah di atas topografi kolomnya dibuang (sama dengan JS).
    Ruang voxel di bawah topografi yang tidak terisi blok = waste dengan SG konstanta."""
    nx, ny, nz, B, H = g["nx"], g["ny"], g["nz"], g["B"], g["H"]
    N = nx * ny * nz
    i = np.floor((x - g["x0"]) / B).astype(np.int64)
    j = np.floor((y - g["y0"]) / B).astype(np.int64)
    k = np.floor((z - g["zb"]) / H).astype(np.int64)
    ok = (i >= 0) & (j >= 0) & (k >= 0) & (i < nx) & (j < ny) & (k < nz)
    i, j, k, x, y, z, vol, sg, grade = (a[ok] for a in (i, j, k, x, y, z, vol, sg, grade))
    tz = g["topo"][j * nx + i]
    ok = ~(z > tz)
    i, j, k, vol, sg, grade = (a[ok] for a in (i, j, k, vol, sg, grade))
    c = (k * ny + j) * nx + i
    sg = np.where(np.isfinite(sg) & (sg > 0), sg, sgc)
    t = vol * sg
    isore = np.isfinite(grade) & (grade >= cut)
    ton = np.bincount(c, t, N); ore = np.bincount(c, np.where(isore, t, 0.0), N)
    met = np.bincount(c, np.where(isore, t * np.where(isore, grade, 0.0), 0.0), N)
    wv = np.bincount(c, np.where(isore, 0.0, vol), N); bv = np.bincount(c, vol, N)
    emp = np.maximum(0.0, B * B * H - bv)
    st = g["st"].ravel()
    emp[st == 0] = 0.0  # voxel terbuka: tidak dihitung
    ton = ton + emp * sgc; wv = wv + emp
    rv = rec * price / 31.1035
    V = {k_: a.reshape(nz, ny, nx) for k_, a in (("ton", ton), ("ore", ore), ("met", met), ("wv", wv))}
    V["rev"] = V["met"] * rv
    V["cost"] = V["ore"] * proc + V["ton"] * mine
    V.update({"st": g["st"].reshape(nz, ny, nx), "B": B, "H": H})
    return V


def from_mdl(path: str, g: dict, attr: str, sg_col: Optional[str], econ: dict, W: float, rf: list[float], ang: float) -> dict:
    from . import mdl_io
    c, m = mdl_io.open_cache(path)
    names = {a["name"]: k for k, a in enumerate(c.ST)}
    num = {a["name"] for a in c.ST if a["type"] in (1, 2, 4, 5)}
    for a in [attr] + ([sg_col] if sg_col else []):
        if a not in num:
            raise ValueError(f"Atribut '{a}' tidak ada / bukan angka tersimpan di .mdl.")
    x1 = g["x0"] + g["nx"] * g["B"]; y1 = g["y0"] + g["ny"] * g["B"]; z1 = g["zb"] + g["nz"] * g["H"]
    idx = mdl_io.select(c, g["zb"], z1, [g["x0"], x1, g["y0"], y1], center=True)
    RT = m["root"]
    lv = np.asarray(c.col("lv", "u1")[idx], dtype=np.int64)
    f = np.power(2.0, -lv)
    vol = RT[0] * RT[1] * RT[2] * f * f * f
    col = lambda nm: np.asarray(c.col(f"f{names[nm]}", "<f8" if c.ST[names[nm]]["type"] != 1 else "<i4")[idx], dtype=np.float64)
    x = np.asarray(c.col("x", "<f8")[idx]); y = np.asarray(c.col("y", "<f8")[idx]); z = np.asarray(c.col("z", "<f8")[idx])
    gr = col(attr); gr = np.where(gr > -1e20, gr, np.nan)
    sg = col(sg_col) if sg_col else np.full(len(idx), np.nan)
    V = aggregate(g, x, y, z, vol, sg, gr, econ["cut"], econ["rec"], econ["price"], econ["proc"], econ["mine"], econ["sgc"])
    R = run(V, W, rf, ang)
    R["blocks"] = int(len(idx))
    R["V"] = V
    return R
