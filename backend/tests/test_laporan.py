# -*- coding: utf-8 -*-
"""Uji agregasi laporan Python: angka yang bisa dihitung tangan + paritas angka JS.

Laporan tonase dipakai untuk keputusan penambangan, jadi yang diuji bukan "programnya jalan"
melainkan angkanya: tonase dua blok yang diketahui ukuran dan SG-nya, kadar rata-rata yang harus
berbobot TONASE (bukan rata-rata biasa), pengaruh sb_frac, cut-off, pengelompokan per bench, dan
alasan blok terbuang.
"""
from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import pytest

from gcex_backend import laporan

FIX = Path(__file__).parent / "data" / "laporan_js.json"


def model(nz=2, kadar=(1.0, 3.0), sg=(2.0, 4.0), z=(100.0, 105.0), frac=None):
    """Dua blok 10 x 10 x 5 m. Angka dipilih supaya tonase & kadar berbobot mudah dihitung tangan."""
    n = len(kadar)
    B = {"x": [0.0, 20.0][:n], "y": [0.0, 0.0][:n], "z": list(z)[:n],
         "sx": [10.0] * n, "sy": [10.0] * n, "sz": [5.0] * n}
    num = {"AU": list(kadar), "SGK": list(sg)}
    if frac is not None:
        num["sb_frac"] = list(frac)
    return {"blocks": B, "off": [0.0, 0.0], "num": num}


def test_tonase_dan_kadar_berbobot_tonase():
    """Blok 500 m3: SG 2 -> 1.000 t kadar 1; SG 4 -> 2.000 t kadar 3.
    Kadar rata-rata berbobot tonase = (1000*1 + 2000*3) / 3000 = 2,3333 -- bukan 2,0."""
    d = model()
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sgCol": "SGK",
                                  "sg": 2.6, "grp": "none"}))
    r = o["rows"][0]["G"]["Total"]
    assert r["n"] == 2
    assert r["v"] == pytest.approx(1000.0)
    assert r["t"] == pytest.approx(3000.0)
    q = r["s"]["AU"]
    assert q["tw"] / q["w"] == pytest.approx(7000.0 / 3000.0, rel=1e-12)


def test_sg_tetap_dipakai_bila_tidak_ada_kolom():
    d = model(sg=(np.nan, np.nan))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.5,
                                  "grp": "none"}))
    assert o["rows"][0]["G"]["Total"]["t"] == pytest.approx(1000.0 * 2.5)


def test_sg_tidak_sah_diganti_nilai_pengganti():
    """Kolom SG berisi 0. 0.24.70 (pemilik 12 Nov 2026): bawaan seperti Surpac = nilai bawaan atribut .mdl
    (sgBawaan; tanpa header .mdl = 0) dan blok SG 0 TETAP dilaporkan (volume ada, tonase 0)."""
    d = model(sg=(0.0, 4.0))
    base = {"gr": "AU", "atts": ["AU"], "cuts": [0], "sgCol": "SGK", "sg": 2.6, "grp": "none"}
    # cara GC-Ex: SG pengganti 3,0
    o = laporan.run(dict(d, opsi=dict(base, sgZero="rep", sgRep=3.0)))
    assert o["rows"][0]["G"]["Total"]["t"] == pytest.approx(500 * 3.0 + 500 * 4.0)
    assert o["nOut"]["sg"] == 0
    # bawaan (tanpa sgZero), tanpa nilai bawaan .mdl -> 0: volume tetap, tonase 0
    o1 = laporan.run(dict(d, opsi=dict(base, sgRep=3.0)))
    r1 = o1["rows"][0]["G"]["Total"]
    assert r1["n"] == 2 and r1["v"] == pytest.approx(1000) and r1["t"] == pytest.approx(500 * 4.0)
    assert o1["nOut"]["sg"] == 0
    # bawaan dengan nilai bawaan atribut .mdl 2,5
    o3 = laporan.run(dict(d, opsi=dict(base, sgBawaan=2.5)))
    assert o3["rows"][0]["G"]["Total"]["t"] == pytest.approx(500 * 2.5 + 500 * 4.0)
    # sgZero='zero' -> SG 0, blok tetap dilaporkan dengan tonase 0
    o2 = laporan.run(dict(d, opsi=dict(base, sgZero="zero", sgBawaan=2.5)))
    assert o2["nOut"]["sg"] == 0
    assert o2["rows"][0]["G"]["Total"]["n"] == 2
    assert o2["rows"][0]["G"]["Total"]["t"] == pytest.approx(500 * 4.0)


def test_sb_frac_menimbang_volume_dan_tonase():
    """Blok perbatasan dengan proporsi 0,25 hanya dihitung seperempat."""
    d = model(frac=(0.25, 1.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sgCol": "SGK",
                                  "sg": 2.6, "grp": "none", "frac": True}))
    r = o["rows"][0]["G"]["Total"]
    assert r["v"] == pytest.approx(500 * 0.25 + 500 * 1.0)
    assert r["t"] == pytest.approx(500 * 0.25 * 2.0 + 500 * 4.0)
    assert o["nPart"] == 1
    # pembobotan dimatikan -> blok perbatasan dihitung utuh (cara Surpac)
    o2 = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sgCol": "SGK",
                                   "sg": 2.6, "grp": "none", "frac": False}))
    assert o2["rows"][0]["G"]["Total"]["v"] == pytest.approx(1000.0)


def test_sb_frac_nol_dibuang():
    d = model(frac=(0.0, 1.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none", "frac": True}))
    assert o["nOut"]["frac"] == 1 and o["nb"] == 1


def test_cut_off_menyaring_blok():
    d = model(kadar=(1.0, 3.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0, 2, 5], "sg": 2.6,
                                  "grp": "none"}))
    assert o["rows"][0]["G"]["Total"]["n"] == 2
    assert o["rows"][1]["G"]["Total"]["n"] == 1          # hanya kadar 3
    assert o["rows"][2]["G"] == {}                        # tidak ada yang >= 5


def test_kelompok_per_bench():
    """bh 5 m, bref 0: blok RL 100 dan RL 105 jatuh di bench berbeda."""
    d = model(z=(100.0, 107.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "bench", "bh": 5, "bref": 0}))
    G = o["rows"][0]["G"]
    assert sorted(G) == ["20", "21"]
    assert all(g["n"] == 1 for g in G.values())


def test_kadar_tidak_sah_dibuang():
    """Nilai <= -90 adalah penanda "tidak ada data" di GC-Ex, bukan kadar negatif."""
    d = model(kadar=(-99.0, 3.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none"}))
    assert o["nOut"]["nan"] == 1 and o["nb"] == 1


def test_rentang_rl_dan_filter_atribut():
    d = model(z=(100.0, 200.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none", "z0": 150, "z1": 250}))
    assert o["nOut"]["z"] == 1 and o["nb"] == 1
    o2 = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                   "grp": "none", "fA": "SGK", "fOp": "ge", "fV": 3.0}))
    assert o2["nOut"]["f"] == 1 and o2["nb"] == 1


def test_poligon_dalam_dan_luar():
    d = model()                                   # blok di x = 0 dan x = 20
    kotak = [[[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]]]
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none", "poly": kotak}))
    assert o["nb"] == 1 and o["nOut"]["poly"] == 1
    o2 = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                   "grp": "none", "poly": kotak, "polyOut": True}))
    assert o2["nb"] == 1 and o2["nOut"]["poly"] == 1      # yang terambil blok yang lain


def test_permukaan_idw_membatasi_dari_atas():
    """Topografi datar RL 102: blok pusat RL 100 tersisa, blok RL 105 di atas topografi."""
    g = np.arange(-30.0, 51.0, 5.0)
    X, Y = np.meshgrid(g, g, indexing="ij")
    topo = {"x": X.ravel().tolist(), "y": Y.ravel().tolist(),
            "z": [102.0] * X.size}
    d = model(z=(100.0, 105.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none", "surf": {"atas": {"idw": topo}}}))
    assert o["nb"] == 1 and o["nOut"]["surf"] == 1


def test_dtm_tegas_membuang_blok_di_luar_jangkauan():
    """Permukaan DTM hanya menutupi satu blok; dengan batas tegas, blok di luarnya dibuang."""
    tin = {"v": [-5.0, -5.0, 102.0, 5.0, -5.0, 102.0, 5.0, 5.0, 102.0, -5.0, 5.0, 102.0],
           "t": [0, 1, 2, 0, 2, 3]}
    d = model(z=(100.0, 100.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6,
                                  "grp": "none", "surf": {"atas": {"tin": tin, "tegas": True}}}))
    assert o["nb"] == 1 and o["nOut"]["ext"] == 1


def test_masukan_salah_ditolak():
    with pytest.raises(ValueError):
        laporan.run({"blocks": {"x": [], "y": [], "z": [], "sx": [], "sy": [], "sz": []},
                     "num": {}, "opsi": {"gr": "AU"}})
    with pytest.raises(ValueError):
        laporan.run(dict(model(), opsi={"gr": "TIDAK_ADA", "cuts": [0]}))


def model_induk():
    """Blok induk 4 x 4 x 4 m (pusat 0,0,2) + satu blok minimum 2 x 2 x 2 m (pusat 5,1,1). Ukuran minimum 2 m ->
    blok induk dipecah 2 x 2 x 2 sub-sel 8 m3: x,y di -1 / 1, z di 1 / 3."""
    B = {"x": [0.0, 5.0], "y": [0.0, 1.0], "z": [2.0, 1.0], "sx": [4.0, 2.0], "sy": [4.0, 2.0], "sz": [4.0, 2.0]}
    return {"blocks": B, "off": [0.0, 0.0], "num": {"AU": [2.0, 0.5]}}


def test_blok_induk_dipecah_ke_sub_blok_minimum():
    """Bug 15 Des 2026 (umpan balik Mine Design Accuracy): blok induk octree dinilai dari PUSATNYA saja, sehingga blok
    yang terpotong batas dihitung utuh / hilang utuh. Sekarang dipecah ke sub-blok minimum (cara Surpac)."""
    base = {"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.0, "grp": "none"}
    # RL maks 2: separuh bawah blok induk (32 m3) + blok kecil (8 m3); cara lama: pusat z=2 -> induk utuh 64 m3
    o = laporan.run(dict(model_induk(), opsi=dict(base, z1=2)))
    r = o["rows"][0]["G"]["Total"]
    assert r["v"] == pytest.approx(40.0) and r["t"] == pytest.approx(80.0)
    assert r["n"] == 2 and o["nb"] == 2 and o["nPar"] == 1
    # per bench 2 m: bench dari pusat SUB-SEL; jumlah blok induk dihitung sekali (di sub-sel lolos pertama)
    o = laporan.run(dict(model_induk(), opsi=dict(base, grp="bench", bh=2, bref=0)))
    G = o["rows"][0]["G"]
    assert G["0"]["v"] == pytest.approx(40.0) and G["0"]["n"] == 2
    assert G["1"]["v"] == pytest.approx(32.0) and G["1"]["n"] == 0
    # poligon x < 0: separuh blok induk; blok kecil terbuang poligon
    kiri = [[[-10.0, -10.0], [0.0, -10.0], [0.0, 10.0], [-10.0, 10.0]]]
    o = laporan.run(dict(model_induk(), opsi=dict(base, poly=kiri)))
    assert o["rows"][0]["G"]["Total"]["v"] == pytest.approx(32.0)
    assert o["nb"] == 1 and o["nOut"]["poly"] == 1
    # semua sub-sel terbuang: blok dicatat sekali dengan alasan sub-sel pertamanya
    o = laporan.run(dict(model_induk(), opsi=dict(base, z1=0.5)))
    assert o["nb"] == 0 and o["nOut"]["z"] == 2 and o["rows"][0]["G"] == {}
    # tanpa batas yang bergantung posisi: blok utuh, tidak dipecah (hasil sama)
    o = laporan.run(dict(model_induk(), opsi=base))
    assert o["rows"][0]["G"]["Total"]["v"] == pytest.approx(72.0) and o["nPar"] == 0


def test_blok_minimum_identik_dengan_cara_lama():
    """Model yang semua bloknya berukuran minimum tidak dipecah: satu titik per blok (pusatnya)."""
    d = model(z=(100.0, 107.0))
    o = laporan.run(dict(d, opsi={"gr": "AU", "atts": ["AU"], "cuts": [0], "sg": 2.6, "grp": "bench",
                                  "bh": 5, "z1": 106}))
    assert o["nPar"] == 0 and o["nb"] == 1 and o["nOut"]["z"] == 1
    assert o["rows"][0]["G"]["20"]["v"] == pytest.approx(500.0)


@pytest.mark.skipif(not FIX.exists(), reason="berkas paritas JS belum dibuat")
def test_paritas_dengan_javascript():
    """Masukan & keluaran rpRun() asli: tonase, volume, jumlah blok, kadar berbobot, dan alasan
    blok terbuang harus sama di setiap susunan constraint yang diuji."""
    d0 = json.loads(FIX.read_text(encoding="utf-8"))
    # "induk": block model octree sintetis (blok induk dipecah ke sub-blok minimum, 0.24.125)
    for d, ks in [(dd, k) for dd in (d0, d0.get("induk")) if dd for k in dd["kasus"]]:
        se = ks["opsi"]
        o = {"cuts": [float(c) for c in str(se.get("cuts", "0")).replace(";", ",").split(",")
                      if c.strip()],
             "gr": d["gr"], "atts": d["atts"], "grp": se.get("grp") or "none",
             "bh": se.get("bh") or 5, "bref": se.get("bref") or 0,
             "z0": se.get("z0", ""), "z1": se.get("z1", ""),
             "sg": d["sg"], "sgCol": d["sgCol"], "sgZero": d["sgZero"], "sgRep": d["sgRep"],
             "frac": se.get("frac") is not False}
        if ks.get("ovr"):
            o["surf"] = {"atas": {"tin": ks["ovr"]["atas"], "tegas": True},
                         "bawah": {"tin": ks["ovr"]["bawah"], "tegas": True}}
        if ks.get("sxT"):
            o["sx"] = [{"tin": q["tin"], "side": q["side"]} for q in ks["sxT"]]
        r = laporan.run({"blocks": d["blocks"], "off": d["off"], "num": d["num"], "opsi": o})

        assert r["nb"] == ks["nb"], "%s: jumlah blok terhitung" % ks["nama"]
        for kunci, v in ks["nOut"].items():
            assert int(v) == int(r["nOut"].get(kunci, 0)), "%s: nOut.%s" % (ks["nama"], kunci)
        assert len(r["rows"]) == len(ks["rows"]), "%s: jumlah baris cut-off" % ks["nama"]
        for rj, rp in zip(ks["rows"], r["rows"]):
            assert set(rj["G"]) == set(rp["G"]), "%s cut-off %s: grup" % (ks["nama"], rj["c"])
            for g, aj in rj["G"].items():
                ap = rp["G"][g]
                assert aj["n"] == ap["n"], "%s/%s/%s: blok" % (ks["nama"], rj["c"], g)
                assert float(ap["v"]) == pytest.approx(float(aj["v"]), rel=1e-9, abs=1e-6)
                assert float(ap["t"]) == pytest.approx(float(aj["t"]), rel=1e-9, abs=1e-6)
                for at in d["atts"]:
                    qj, qp = aj["s"].get(at), ap["s"].get(at)
                    if not qj or not qj["w"]:
                        continue
                    assert qp and qp["w"], "%s/%s/%s: kadar %s hilang" % (ks["nama"], rj["c"], g, at)
                    assert qp["tw"] / qp["w"] == pytest.approx(qj["tw"] / qj["w"], rel=1e-9,
                                                               abs=1e-9), \
                        "%s/%s/%s: kadar %s" % (ks["nama"], rj["c"], g, at)


# ---------- P08: blok induk di batas permukaan ----------
def _induk(sub, sisi, tin, **o):
    """Satu blok induk 40 x 40 x 20 m di (300000, 9100000, 210), dibatasi satu DTM."""
    return laporan.run({"blocks": {"x": [300000.0], "y": [9100000.0], "z": [210.0], "sx": [40.0], "sy": [40.0], "sz": [20.0]},
                        "num": {"AU": [1.0], "SGK": [2.0]},
                        "opsi": {"gr": "AU", "atts": ["AU"], "cuts": [0], "sgCol": "SGK", "sub": sub, "sx": [{"tin": tin, "side": sisi}], **o}})


def _kasar(sub, sisi, z0, b, c):
    n = [int(round(s / d)) for s, d in zip((40.0, 40.0, 20.0), sub)]
    x, y, z = np.meshgrid(*[-s / 2 + (np.arange(k) + 0.5) * s / k for s, k in zip((40.0, 40.0, 20.0), n)], indexing="ij")
    zs = z0 + b * x + c * y
    return 32000.0 * np.count_nonzero((z + 210 > zs) if sisi == "above" else (z + 210 < zs)) / x.size


def _bidang(z0, b, c):
    q = [(-60, -60), (60, -60), (60, 60), (-60, 60)]
    return {"v": [v for x, y in q for v in (300000.0 + x, 9100000.0 + y, z0 + b * x + c * y)], "t": [0, 1, 2, 0, 2, 3]}


@pytest.mark.parametrize("sub", [[5.0, 5.0, 2.5], [0.25, 0.25, 0.25]])   # 0,25 m: > 65.536 sub-blok dan jarak kolom < 0,5 m
@pytest.mark.parametrize("sisi", ["above", "below"])
def test_blok_induk_per_kolom_sama_dengan_hitungan_kasar(sub, sisi):
    bid = (209.1371234, 0.317, -0.143)
    r = _induk(sub, sisi, _bidang(*bid))
    g = r["rows"][0]["G"]["Total"]
    assert g["v"] == pytest.approx(_kasar(sub, sisi, *bid), rel=1e-9)
    assert g["t"] == pytest.approx(2 * g["v"], rel=1e-12) and g["n"] == r["nb"] == 1


def test_tanpa_ukuran_dari_luar_dipakai_blok_terkecil():
    bid = _bidang(209.1371234, 0.317, -0.143)
    assert _induk(None, "below", bid)["rows"][0]["G"].get("Total", {"v": 0})["v"] in (0, 32000.0)


def test_ukuran_minimum_tidak_masuk_akal_ditolak():
    bid = _bidang(209.1371234, 0.317, -0.143)
    with pytest.raises(ValueError):
        _induk([0.0, 5.0, 5.0], "below", bid)
    with pytest.raises(ValueError, match="terlalu kecil"):
        _induk([0.001, 0.001, 1.0], "below", bid)
