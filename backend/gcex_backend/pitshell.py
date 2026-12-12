"""Optimasi pit shell (Pit Studio, Edit Otomatis -> 7) — mesin backend.

Agregasi blok .mdl -> voxel kubus B (titik tengah blok), lalu optimasi memakai paket ``tools/pitshell`` (logika kajian
pushback Z4 / opt3): pola lereng multi-level, Pemecah min-cut dengan paksa / larang / larang tepi, pencarian lantai pushback
(``cari_lantai``). Mesin JS ``web-src-ps/a99b_shellcore.js`` adalah port-nya (paritas diuji di tests/test_pitshell.py).
Larik voxel Pit Studio berbentuk (nz, ny, nx), indeks datar c = (k*ny + j)*nx + i; Model pitshell [i, j, k].
Shell = batas ekonomi, bukan desain.
"""
from __future__ import annotations

import sys
from pathlib import Path
from typing import Optional

import numpy as np

try:  # build PyInstaller: --paths tools/pitshell
    from pitshell.blockmodel import Model
    from pitshell.floor_search import ParamLantai, cakram_lantai, cari_lantai
    from pitshell.mincut import siapkan
    from pitshell.precedence import pola_lereng
    from pitshell.value import Ekonomi
except ImportError:  # dari kode sumber
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools" / "pitshell"))
    from pitshell.blockmodel import Model
    from pitshell.floor_search import ParamLantai, cakram_lantai, cari_lantai
    from pitshell.mincut import siapkan
    from pitshell.precedence import pola_lereng
    from pitshell.value import Ekonomi


def model_dari_voxel(V: dict, g: dict, sgc: float) -> Model:
    """Voxel Pit Studio -> Model pitshell. frac = ore / (B^3 * SG), grade = logam / ore (konvensi kajian: tonase blok
    = B^3 * SG konstan). Kolom tanpa topografi = NaN (udara)."""
    B = float(g["B"]); nx, ny, nz = g["nx"], g["ny"], g["nz"]
    T = lambda a: np.ascontiguousarray(np.asarray(a).reshape(nz, ny, nx).transpose(2, 1, 0))
    ore, met = T(V["ore"]), T(V["met"])
    tc = B ** 3 * sgc
    with np.errstate(invalid="ignore", divide="ignore"):
        frac = ore / tc
        grade = np.where(ore > 0, met / np.where(ore > 0, ore, 1), 0.0)
    C = lambda a: np.ascontiguousarray(np.asarray(a, float).reshape(ny, nx).T)
    topo = C(g["topo"]); topo[topo < -1e29] = np.nan
    pit = C(g["pit"]); pit[~np.isfinite(pit)] = np.nan
    xc = g["x0"] + (np.arange(nx) + 0.5) * B; yc = g["y0"] + (np.arange(ny) + 0.5) * B; zc = g["zb"] + (np.arange(nz) + 0.5) * B
    return Model(xc=xc, yc=yc, zc=zc, B=B, frac=frac, grade=grade, topo=topo, pit=pit)


def run(V: dict, g: dict, econ: dict, W: float, sr: float, ang: float, level: int, top: int = 10) -> dict:
    m = model_dari_voxel(V, g, econ["sgc"])
    nx, ny, nz = g["nx"], g["ny"], g["nz"]
    e = Ekonomi(harga=econ["price"], recovery=econ["rec"], cutoff=econ["cut"], proses=econ["proc"], tambang=econ["mine"], sg=econ["sgc"])
    pola = pola_lereng(ang, m.B, level)
    skala = 10.0
    while True:  # kapasitas int32: perbesar skala bila nilai blok terlalu besar
        try:
            air, inpit, terbuka, nb, pm = siapkan(m, e, pola, True, skala)
            break
        except ValueError:
            skala *= 10
            if skala > 1e9:
                raise
    wil = np.ascontiguousarray(np.asarray(g["wil"]).reshape(ny, nx).T.astype(bool))
    param = ParamLantai(cakram=cakram_lantai(W, m.B), sr_maks=sr, satuan_sr="bcmt", simpan_mask=True)
    best, kand = cari_lantai(m, e, nb, pm, wil, param)
    flat = lambda M: np.flatnonzero(M.transpose(2, 1, 0).ravel())
    out = []
    for kd in kand[:top]:
        s = kd.st
        out.append({"rl": kd.rl, "komp": kd.komp, "sel": kd.sel, "ton": s["tot"], "ore": s["ore"], "g": s["kadar"],
                    "wv": s["limbah"] / e.sg, "sr": s["sr"], "val": s["nilai"], "cells": flat(kd.mask)})
    bi = next((k for k, kd in enumerate(kand[:top]) if best is not None and kd is best), -1)
    st = (~terbuka & ~air).transpose(2, 1, 0).ravel().astype(np.uint8)
    return {"kand": out, "best": bi, "nKand": len(kand), "nodes": int(pm.n), "skala": skala, "st": st}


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
    zc = g["zb"] + (np.arange(nz) + 0.5) * H
    st = (zc[:, None] <= np.minimum(g["topo"], g["pit"])[None, :]).ravel()  # di bawah topografi & pit eksisting
    emp[~st] = 0.0  # voxel terbuka / udara: tidak dihitung
    ton = ton + emp * sgc; wv = wv + emp
    rv = rec * price / 31.1035
    V = {k_: a.reshape(nz, ny, nx) for k_, a in (("ton", ton), ("ore", ore), ("met", met), ("wv", wv))}
    V["rev"] = V["met"] * rv
    V["cost"] = V["ore"] * proc + V["ton"] * mine
    V.update({"B": B, "H": H})
    return V


def from_mdl(path: str, g: dict, attr: str, sg_col: Optional[str], econ: dict, W: float, sr: float, ang: float, level: int) -> dict:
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
    R = run(V, g, econ, W, sr, ang, level)
    R["blocks"] = int(len(idx))
    R["V"] = V
    return R
