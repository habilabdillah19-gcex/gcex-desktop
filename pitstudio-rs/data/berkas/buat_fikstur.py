"""Fikstur paritas pembaca berkas (semua data rekaan)."""
import sys, struct, random, shutil, pathlib, importlib.util
R = pathlib.Path(__file__).resolve().parents[3]  # akar repo gcex-desktop
 OUT = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location('u', R/'tools/uji/uji_regresi_ps.py'); u = importlib.util.module_from_spec(spec)
sys.argv_bak = sys.argv; sys.argv = ['x']; spec.loader.exec_module(u); sys.argv = sys.argv_bak
p, B, mn = u.tulis_mdl_induk('induk'); shutil.copy(p, OUT/'induk.mdl')
teks, biner, _ = u.tulis_str_rinci(); (OUT/'desain.str').write_bytes(teks); (OUT/'desain_biner.str').write_bytes(biner)
(OUT/'topo.str').write_bytes(open(u.tulis_str('topo_k', lambda e, n: 290 + 0.04*(e-u.E0-200)), 'rb').read())
for f in ('PS_blockmodel_fiktif_dua_lantai.mdl', 'PS_topo_latihan_dua_lantai.str'):
    shutil.copy(R/'docs/tutorial-ps/data'/f, OUT/f.replace('PS_', 'latihan_'))
# DXF sederhana: POLYLINE 3D + LINE + LWPOLYLINE
dxf = ['0','SECTION','2','ENTITIES','0','POLYLINE','8','A','66','1','70','8','0','VERTEX','10','500010.5','20','9100020.25','30','251','0','VERTEX','10','500030','20','9100020','30','252.5','0','VERTEX','10','500030','20','9100050','30','253','0','SEQEND',
       '0','LINE','8','B','10','500000','20','9100000','30','240','11','500100','21','9100000','31','241',
       '0','LWPOLYLINE','8','C','90','3','38','260','10','500000','20','9100100','10','500050','20','9100100','10','500050','20','9100150','0','ENDSEC','0','EOF']
(OUT/'garis.dxf').write_bytes(('\r\n'.join(dxf)+'\r\n').encode())
# .mdl kategori + kalkulasi beragam (turunan make_mdl backend/tests/test_mdl_io.py)
O, RT = (500000.0, 9000000.0, 100.0), (80.0, 80.0, 80.0)
ATTR = [("au", 2, -99.0), ("rock", 3, "WASTE"), ("pass", 1, 0), ("ox", 3, "")]
CALC = [("kelas", 'IIF(au>=1,"HG","LG")'), ("au2", "IIF(rock='BX' AND au>1, au*2, au/3)"), ("lbl", 'rock+"_"+ox+pass'),
        ("c3", "IIF(NOT pass=0 OR au<0.5, 1.5e0, -au)"), ("c4", "zz + 1"), ("c5", 'IIF(ox<>"OX", kelas, "x")'), ("c6", "au > 1"),
        ("c7", 'IIF(pass=1, 0.1+0.2, IIF(pass=2, au*1e-7, "n"))'), ("c8", "IIF(Au >= .5 and rock <= 'BX', (au - 1)*-2, 2/0)"), ("zz", "au*1")]
cs = lambda s: s.encode('latin1') + b'\0'
h = b"### Block Model ###\nVersion 4.0\n" + cs("kategori.mdl") + b"\0" + b"\0"*12
h += struct.pack(">9d", *O, *RT, 80.0, 80.0, 80.0) + struct.pack(">ii", 0, len(ATTR) + len(CALC))
for name, ty, d in ATTR:
    h += cs(name) + struct.pack(">i", 0) + b"\0"*4 + struct.pack(">i", ty)
    h += struct.pack(">d", d) + b"\0" if ty == 2 else (cs(d) + b"\0" if ty == 3 else struct.pack(">i", d) + b"\0")
for name, ex in CALC:
    h += cs(name) + struct.pack(">i", 1) + b"\0"*4 + cs(ex)
h += b"\0"*4
rnd = random.Random(7); rocks, oxs = ["BX", "AND", "QV", "DAC"], ["OX", "TR", "SF"]; seen = [{}, {}]; recs = []
for _ in range(3000):
    lv = rnd.randint(1, 3); dg = 0
    for l in range(1, lv+1): dg |= rnd.randint(0, 7) << (3*(l-1))
    b = struct.pack(">IId", (dg << 5) | lv, 0, rnd.random()*3)
    for k, lst in ((0, rocks), (None, None), (1, oxs)):
        if k is None: b += struct.pack(">i", rnd.randint(0, 3)); continue
        c = rnd.randrange(len(lst)) + 1
        if rnd.random() < .03: b += struct.pack(">i", 9); continue  # kode tanpa kamus -> kosong
        if c not in seen[k]: seen[k][c] = 1; b += struct.pack(">i", -c) + cs(lst[c-1])
        else: b += struct.pack(">i", c)
    recs.append(b)
(OUT/'kategori.mdl').write_bytes(h + b"".join(recs) + bytes([255,255,255,224,255,255,255,255]) + b"\xce\r\n!AA!\r\n")
print(sorted(x.name for x in OUT.iterdir()))
