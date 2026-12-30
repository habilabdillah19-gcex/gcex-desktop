# -*- coding: utf-8 -*-
"""Kunci jawaban data spasial -> data/spasial/{garis,mesh,titik,muka,orto}_k.json.gz. Semua masukan dibuat di sini (fiktif)."""
import base64, io, math, random, struct, sys, zlib
from PIL import Image
from bm_html import buka, js, sumber, tulis

E0, N0 = 500000.0, 9000000.0
b64 = lambda b: base64.b64encode(b if isinstance(b, bytes) else b.encode('utf-8')).decode()
f64 = lambda v: struct.pack('>d', v)


# ---------------------------------------------------------------- garis
def lereng(i, j):
    return 100 + 12 * math.sin(i / 3.0) + 7 * math.cos(j / 4.0) + 0.3 * i

def kontur(ny=9, nx=22):
    return [[[E0 + 4.0 * i + math.sin(j), N0 + 9.0 * j + 2 * math.cos(i / 5.0), lereng(i, j)] for i in range(nx)] for j in range(ny)]

def pit():
    o = []
    for k, (r, z) in enumerate(((60, 120.0), (52, 110.0), (48, 110.0), (40, 100.0), (22, 100.0))):
        o.append([[E0 + 60 + r * math.cos(a * math.pi / 14), N0 + 50 + 0.7 * r * math.sin(a * math.pi / 14), z] for a in range(29)])
    return o

def str_teks(g, pisah=', ', eol='\n', nol=True, d=','):
    o = ['fiktif,1-Jan-26,,', '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']
    for k, p in enumerate(g):
        o += [pisah.join([str(k // 2 + 1), '%.3f' % q[1], '%.3f' % q[0], '%.3f' % q[2]]) + d for q in p]
        if nol: o.append(pisah.join(['0', '0.000', '0.000', '0.000']) + d)
    return eol.join(o + [pisah.join(['0', '0.000', '0.000', '0.000']) + ',END']) + eol

def str_biner(g, d=lambda i: b'', awal=b'\0' * 4, tutup=b'\0' * 7 + b'END'):
    o = b'fiktif,1-Jan-26,,\n0, 0.000, 0.000\n' + awal
    n = 0
    for k, p in enumerate(g):
        for q in p:
            o += b'\0' + struct.pack('>i', k // 2 + 1) + f64(q[1]) + f64(q[0]) + f64(q[2]) + d(n)
            n += 1
        o += b'\0' * 29
    return o + tutup

def str_tetap(g, kol):
    """rekaman tetap dengan kolom deskripsi biner 8 byte"""
    r = random.Random(4)
    o = b''
    for k, p in enumerate(g):
        for q in p + [[0.0, 0.0, 0.0]]:
            o += b'\0' + struct.pack('>i', 0 if q[0] == 0 else k + 3) + f64(q[1]) + f64(q[0]) + f64(q[2]) + b''.join(f64(r.uniform(-5, 5)) for _ in range(kol))
    return b'fiktif,1-Jan-26,,\n0, 0.000, 0.000\n' + o + b'END'

def dxf(ent, eol='\n'):
    o = ['0', 'SECTION', '2', 'HEADER', '9', '$ACADVER', '1', 'AC1009', '0', 'ENDSEC', '0', 'SECTION', '2', 'BLOCKS', '0', 'LINE', '10', '1', '0', 'ENDSEC', '0', 'SECTION', '2', 'ENTITIES']
    for e in ent: o += [str(x) for x in e]
    return eol.join(o + ['0', 'ENDSEC', '0', 'EOF']) + eol

q3 = lambda k, p: [10 + k, '%.4f' % p[0], 20 + k, '%.4f' % p[1], 30 + k, '%.4f' % p[2]]

def muka3d(nx=7, ny=6, segi4=True):
    p = lambda i, j: [E0 + 11.0 * i, N0 + 10.0 * j + i, lereng(i, j)]
    o = []
    for i in range(nx):
        for j in range(ny):
            a, b, c, d = p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)
            for f in ([[a, b, c, d]] if segi4 and (i + j) % 3 == 0 else [[a, b, c, c], [a, c, d, d]]):
                o.append([0, '3DFACE', 8, 'TOPO'] + sum((q3(k, x) for k, x in enumerate(f)), []))
    return o

def dxf_campur():
    k, p = kontur(3, 6), pit()
    poli = lambda g, f: [[0, 'POLYLINE', 8, 'A', 66, 1, 70, f]] + [[0, 'VERTEX', 8, 'A'] + q3(0, q) + [70, 32] for q in g] + [[0, 'SEQEND']]
    jala = [[0, 'POLYLINE', 70, 64, 71, 4, 72, 2]] + [[0, 'VERTEX'] + q3(0, q) + [70, 192] for q in (k[0][0], k[0][1], k[1][1], k[1][0], k[2][0])] + \
        [[0, 'VERTEX', 10, 0, 20, 0, 30, 0, 70, 128, 71, 1, 72, 2, 73, 3, 74, -4], [0, 'VERTEX', 70, 128, 71, 3, 72, 4, 73, 5], [0, 'SEQEND']]
    lw = [[0, 'LWPOLYLINE', 90, 5, 70, f, 38, 77.5] + sum(([10, '%.3f' % q[0], 20, '%.3f' % q[1]] for q in p[1][:5]), []) for f in (0, 1)]
    return [[0, 'LINE', 8, 'X'] + q3(0, k[0][0]) + q3(1, k[0][3]), [0, 'POINT'] + q3(0, k[1][2]), [0, 'TEXT', 1, 'abaikan']] + poli(k[2], 8) + poli(p[0][:-1], 9) + jala + lw + muka3d(2, 2)

def xyz(kepala, pisah, f=str):
    return '\n'.join(([kepala] if kepala else []) + [pisah.join(f(round(v, 3)) for v in q) for p in kontur(4, 7) for q in p]) + '\n'

def rusak(n):
    g = [q for p in kontur(3, 8) for q in p]
    return str_teks([[[9e9, 1.0, 2.0] if i < n else q for i, q in enumerate(g)]])

GARIS = {
    'teks.str': str_teks(kontur()), 'spasi.STR': str_teks(kontur(3), '   ', '\r\n', False, ''), 'tab.str': str_teks(pit(), '\t', '\n', True, ''),
    'tiga.str': 'a\nb\n1 2 3\n4 5 6\n0 0 0\n7 8 9.5\nx y z\n-1.5e2 .5 +3\n', 'pendek.str': 'satu baris', 'kosong.str': 'a\nb\n',
    'biner.str': str_biner(pit()), 'biner_teks.str': str_biner(pit(), lambda i: [b',1', b',Lensa A', b'', b',x,y,99'][i % 4]), 'biner_geser.str': str_biner(kontur(4), lambda i: b',%d' % i, b''),
    'biner_tetap1.str': str_tetap(kontur(3), 1), 'biner_tetap3.str': str_tetap(pit(), 3),
    'campur.dxf': dxf(dxf_campur()), 'crlf.dxf': dxf(dxf_campur(), '\r\n'), 'muka.dxf': dxf(muka3d()), 'biner.dxf': 'AutoCAD Binary DXF\r\n\x1a\0', 'kosong.dxf': dxf([]),
    'judul.csv': xyz('NO_X,EAST,NORTH,RL'.replace('NO_X,', ''), ','), 'tanpa.xyz': xyz('', ','), 'titikkoma.txt': xyz('Y;X;ELEVASI', ';', lambda v: str(v).replace('.', ',')), 'tab.txt': xyz('a\tb\tc', '\t'),
    'petik.csv': '\ufeff"NAMA","Z","X","Y"\r\n"a, ""b""",10,500001,9000002\r\nc,<5,500003,9000004\r\nd,,1,2\r\n', 'dua.csv': 'X,Y\n1,2\n', 'spasi.xyz': '1 2 3\n4 5 6\n',
    'rusak3.str': rusak(3), 'rusak20.str': rusak(20),
}
JS_AWAL = """window.__f=function(n,b){return new File([Uint8Array.from(atob(b),function(c){return c.charCodeAt(0)})],n)};
window.__k=function(n){return n.toLowerCase().split('.').pop()};
window.__j=function(s){return s.map(function(P){return {sn:P.sn==null?null:P.sn,p:P}})};
window.encTA=function(k,v){if(!ArrayBuffer.isView(v))return v;var u=new Uint8Array(v.buffer,v.byteOffset,v.byteLength),s='';for(var i=0;i<u.length;i+=32768)s+=String.fromCharCode.apply(null,u.subarray(i,i+32768));return {__ta:v.constructor.name,b:btoa(s)};};0"""
JS_GARIS = """async (T)=>{var o={},el=document.getElementById('strOrd');for(const n in T){var r=o[n]={},f=__f(n,T[n]),x=__k(n),k=x==='str'||x==='dxf'?x:'xyz';
  for(const u of ['yx','xy']){if(k!=='str'&&u==='xy')continue;el.value=u;try{r[u]=__j(await SA.readLines({f:f,k:k}));}catch(e){r[u]=e.message;}}el.value='yx';
  for(const t of [0,0.25,2]){var out=[];try{var R=await SA.readLinesInto({f:f,k:k},out,t);r['t'+t]={out:out,nn:R.nn,buang:R.buang,k:[R.x0,R.x1,R.y0,R.y1,R.z0,R.z1]};}catch(e){r['t'+t]=e.message;}}}return o;}"""


# ---------------------------------------------------------------- wireframe
def kisi(nx=8, ny=7):
    v = [[E0 + 9.0 * i + 0.25 * j, N0 + 8.0 * j, lereng(i, j)] for j in range(ny) for i in range(nx)]
    t = [s for j in range(ny - 1) for i in range(nx - 1) for a in [j * nx + i] for s in ([a, a + 1, a + nx + 1], [a, a + nx + 1, a + nx])]
    return v, t

def msh(le=True, basis=0, jenis='Integer 3', tag=None):
    v, t = kisi()
    e = '<' if le else '>'
    kepala = '%%ARANZ-1.0\n\n[index]\nTri %s %d;\nLocation Double 3 %d;\nLain Float 2 3;\n\n[binary]' % (jenis, len(t), len(v))
    isi = b''.join(struct.pack(e + ('3i' if 'Integer' in jenis else '3d'), *[k + basis for k in s]) for s in t) + b''.join(struct.pack(e + '3d', *p) for p in v) + bytes(24)
    return kepala.encode() + (tag or (b'\0\x01\0\0' if le else b'\0\xf0\0\0')) + struct.pack(e + 'd', 1.23456789) + isi

def dtm(ref, urut, tambah=0):
    _, t = kisi()
    return '%s,1-Jan-26,;algorithm=standard;fields=x,y\n0, 0, 0, 0, END\nOBJECT, 1,\nTRISOLATION, 1, neighbours=no,validated=true\n' % ref + \
        ''.join('%d, %s, 0, 0, 0,\n' % (i + 1, ', '.join(str(urut(k)) for k in s)) for i, s in enumerate(t * (30 if tambah else 1))) + ''.join('9%d, 1, 2, %d,\n' % (i, 5000 + i) for i in range(tambah)) + 'END\n'

def dtm_biner(tetangga, panjang_batas=0, lebar=None):
    _, t = kisi()
    w = lebar or (33 if tetangga else 21)
    o = b'kisi.str,1-Jan-26\n' + b'\0' * 9 + (b'\0' * 7 + b'AEND' + b'\x09') * 2 + b'\0\1' * panjang_batas + b'\0END' + bytes(6)
    o += b'\1' + struct.pack('>2i', 1, 0) + b'\2' + struct.pack('>i', 1) + (b'neighbours=yes' if tetangga else b'neighbours=no') + b',edited=no\0\0'
    for i, s in enumerate(t):
        o += b'\3' + struct.pack('>i', i + 1) + struct.pack('>3i', *[k + 1 for k in s]) + bytes(w - 17)
    return o + b'\xff' * 5

def str_kisi(baris):
    """titik kisi sebagai string: satu string atau satu per baris"""
    v, _ = kisi()
    g = [v[i:i + 8] for i in range(0, len(v), 8)] if baris else [v]
    return str_teks(g)

POLOS, PISAH = (lambda k: k + 1), (lambda k: k + k // 8 + 1)
v0, t0 = kisi()
OBJ = '# fiktif\no a\n' + ''.join('v %r %r %r\n' % tuple(p) for p in v0) + 'vn 0 0 1\n' + ''.join('f %d/1/1 %d//1 %d\n' % tuple(k + 1 for k in s) for s in t0[:60]) + 'f 1 2 3 4 5\nf -1 -2 -3\n'
MESH = {
    'le': [('a.msh', msh())], 'be': [('b.msh', msh(False))], 'basis1': [('c.msh', msh(basis=1))], 'riil': [('d.msh', msh(jenis='Double 3'))],
    'msh_salah': [('e.msh', b'bukan')], 'msh_luar': [('f.msh', msh(basis=7))], 'msh_periksa': [('g.msh', msh().replace(struct.pack('<d', 1.23456789), bytes(8)))],
    'dtm_polos': [('kisi.dtm', dtm('kisi.str', POLOS)), ('kisi.str', str_kisi(False))], 'dtm_pisah': [('kisi.dtm', dtm('kisi.str', PISAH)), ('kisi.str', str_kisi(True))],
    'dtm_polos_baris': [('kisi.dtm', dtm('KISI', POLOS)), ('x_kisi.str', str_kisi(True))], 'dtm_cacat': [('kisi.dtm', dtm('kisi.str', PISAH, 9)), ('lain.str', str_teks(pit())), ('kisi.str', str_kisi(True))],
    'dtm_cacat_banyak': [('kisi.dtm', dtm('kisi.str', PISAH, 40)), ('kisi.str', str_kisi(True))], 'dtm_tanpa_str': [('kisi.dtm', dtm('kisi.str', POLOS))],
    'dtm_salah_str': [('kisi.dtm', dtm('kisi.str', POLOS)), ('lain.str', str_kisi(True))], 'dtm_kosong': [('kisi.dtm', 'kisi.str,\nx\n'), ('kisi.str', str_kisi(True))], 'dtm_tanpa_nama': [('k.dtm', dtm('', POLOS)), ('q.str', str_kisi(False))],
    'dtm_biner': [('kisi.dtm', dtm_biner(False)), ('kisi.str', str_biner([v0]))], 'dtm_biner_tetangga': [('kisi.dtm', dtm_biner(True, 6000)), ('kisi.str', str_kisi(False))], 'dtm_biner_29': [('kisi.dtm', dtm_biner(False, 0, 29)), ('kisi.str', str_kisi(False))],
    'dtm_pisah_jauh': [('kisi.dtm', dtm('kisi.str', POLOS).split('TRISOLATION')[0] + 'TRISOLATION, 1, neighbours=no\n' + ''.join('%d, 8, %d, 17, 0, 0, 0,\n' % (i + 1, 10 + i) for i in range(7)) + 'END\n'),
                       ('kisi.str', str_teks([[[E0 + i, N0 + i % 2, 100 + i] for i in range(8)], [[E0 + 107 - i, N0 + i % 3, 90 + i] for i in range(8)]]))],
    'obj': [('QV lensa.1.obj', OBJ)], 'obj_kosong': [('a.obj', 'v 1 2 3\n')], 'dxf': [('m.dxf', dxf(dxf_campur()))], 'dxf_garis': [('m.dxf', dxf([[0, 'POINT', 10, 1]]))],
    'gabung': [('m.dxf', dxf(muka3d(2, 2))), ('a.obj', OBJ), ('baca.txt', 'x')], 'str_saja': [('kisi.str', str_kisi(True))], 'lain': [('baca.txt', 'x')],
}
JS_MESH = """async (T)=>{var o={};for(const n in T){try{var L=await SA.readMeshes(T[n].map(function(x){return __f(x[0],x[1])}));o[n]={m:L.map(function(m){return {name:m.name,v:[...m.v],t:[...m.t],drop:m.drop||0}}),notes:L.notes};}catch(e){o[n]=e.message;}}return o;}"""


# ---------------------------------------------------------------- titik survey (area & topografi dipasang di JS)
def survey(kepala, baris, pisah=','):
    r = random.Random(9)
    return '\n'.join(([pisah.join(kepala)] if kepala else []) + [pisah.join(str(x) for x in baris(i, E0 + round(r.uniform(5, 75), 2), N0 + round(r.uniform(5, 65), 2), round(r.uniform(90, 120), 2))) for i in range(12)]) + '\n'

TITIK = {
    'judul.csv': survey(['PT', 'EAST', 'NORTH', 'RL', 'KODE', 'NILAI'], lambda i, x, y, z: ['P%d' % i, x, y, z, 'toe' if i % 3 else 'crest', i]),
    'tanpa_z.csv': survey(['ID', 'X', 'Y', 'KODE'], lambda i, x, y, z: [i, x + (300 if i == 5 else 0), y, 'a']), 'z_bolong.csv': survey(['X', 'Y', 'Z', 'KODE', 'KODE'], lambda i, x, y, z: [x, y, '' if i % 4 == 0 else z, i, 'k%d' % (i % 2)]),
    'tertukar.csv': survey(['NAMA', 'X', 'Y', 'Z'], lambda i, x, y, z: ['T%d' % i, y, x, z]), 'jauh.csv': survey(['X', 'Y', 'Z'], lambda i, x, y, z: [x + 9000, y, z]),
    'polos.txt': survey(None, lambda i, x, y, z: [x, y, z], ';'), 'polos_id.txt': survey(None, lambda i, x, y, z: ['T%d' % i, x, y, z, 'kode']), 'asing.csv': survey(['a', 'b', 'c', 'd'], lambda i, x, y, z: ['q%d' % i, x, y, z]),
    'kosong.csv': '\n,,\n', 'satu.csv': 'a,1\n', 'teks.csv': 'X,Y\na,b\nc,d\n',
}
JS_TITIK = """async ([T,topo])=>{var o0=OV.topoF,ox=offX,oy=offY,g0=Object.assign({},G),o={},sisa={};offX=500000;offY=9000000;Object.assign(G,{x0:0,x1:90,y0:0,y1:80,z0:90,z1:121});
  for(const m of ['ada','kosong']){OV.topoF=prep(m==='ada'?topo:[],false);TIDX=null;for(const n in T){try{var P=await SA.readSurvey(__f(n,T[n]));(o[n]=o[n]||{})[m]=P;}catch(e){(o[n]=o[n]||{})[m]=e.message;}}}
  OV.topoF=o0;TIDX=null;offX=ox;offY=oy;Object.assign(G,g0);return o;}"""


# ---------------------------------------------------------------- permukaan
def awan(n, seed=5):
    r = random.Random(seed)
    return [q for _ in range(n) for q in ([E0 + round(r.uniform(-40, 330), 2), N0 + round(r.uniform(-30, 260), 2), round(r.uniform(80, 130), 2)], None)]

datar = lambda g: [q for p in g for q in p + [None]]
def muka_titik():
    o = []
    for e in muka3d(9, 8):
        n = [float(x) for x in e[4:]]
        p = [[n[6 * k + 1], n[6 * k + 3], n[6 * k + 5]] for k in range(4)]
        if p[3] == p[2]: p.pop()
        o.append(p + [p[0]])
    return o

MUKA = {'kontur': datar(kontur(12, 40)), 'pit': datar(pit()), 'dtm': datar(muka_titik()), 'awan': awan(700), 'L': datar([[[E0 + 5.0 * i, N0 + (0 if j else 5.0 * i), 100 + i * j] for i in range(40)] for j in range(2)]), 'sedikit': [[E0, N0, 1.0], None, [E0 + 1, N0, 1.0], None]}
JS_MUKA = """([T,C,S,uji])=>{var ox=offX,oy=offY,g0=Object.assign({},G),o={};offX=500000;offY=9000000;Object.assign(G,{x0:0,x1:90,y0:0,y1:80,z0:90,z1:121});var topoF=OV.topoF;
  var mk=function(t){return t&&{x:[...t.x],y:[...t.y],z:[...t.z],i:[...t.i],j:[...t.j],k:[...t.k],buang:t.dibuang}};
  for(const n in T){var r=o[n]={};for(const c of [false,true]){var p=prep(T[n],c),q=TIN.rapat(p,2),d=r[c?'batas':'semua']={prep:[p.x,p.y,p.z],rapat:[q.x,q.y,q.z],tin:mk(TIN.build(p)),tinr:mk(TIN.build(q))};
      if(c)continue;OV.topoF=p;TIDX=null;r.z=C.map(function(a){return topoZ(a[0],a[1])});
      var t=TIN.build(p);if(t){r.warna={};[['kuat',0],['lembut',0],['kuat',1],['lembut',2]].forEach(function(w){var h={};TIN.hillshade(h,t,{color:'#a7b58a',grad:w[1]>0,colorscale:w[1]===2?[[0,'#6b4f33'],[0.5,'#b8936a'],[1,'#ecd9b8']]:'Earth'},w[0]);r.warna[w[0]+w[1]]=h.facecolor.map(function(s){return s.slice(4,-1).split(',').map(Number)});});
        var m={name:n,nv:t.n,nt:t.i.length,v:[],t:[],_x:t.x,_y:t.y,_z:t.z,_i:t.i,_j:t.j,_k:t.k};MD.sc={};
        r.iris=S.map(function(s){__set(s);var K=secK(),g=secGeom(),lim=K.K.length>1?[K.K[1].lo,K.K[1].hi]:null,a=mdSection(m,K.K),b=profile(p,g,K.pos,lim),d=profilTin(p,g,K.pos,lim),e=profilTin(p,g,K.pos,lim,1);MD.sc={};return {K:K.K,g:g,pos:K.pos,lim:lim,a:[a.x,a.y,a.z],b:[b.x,b.y,b.z],d:[d.x,d.y,d.z],e:[e.x,e.y,e.z]}});}}}
  OV.topoF=topoF;TIDX=null;offX=ox;offY=oy;Object.assign(G,g0);return o;}"""
JS_SET = "window.__set=function(v){for(const k in v){var e=document.getElementById(k);if(e.type==='checkbox')e.checked=v[k];else e.value=v[k];}updRange(false);if('pos' in v){document.getElementById('pos').value=v.pos;updRange(false);}};0"
SAYAT = [{'sMode': 'H', 'pos': 104, 'thick': 3}, {'sMode': 'P', 'p1e': E0 + 10, 'p1n': N0 + 5, 'p2e': E0 + 80, 'p2n': N0 + 66, 'dipS': 90, 'dipN': 90, 'ext': 5, 'limSeg': True, 'pos': 0, 'thick': 10},
         {'sMode': 'P', 'p1e': E0 + 10, 'p1n': N0 + 5, 'p2e': E0 + 80, 'p2n': N0 + 66, 'dipS': 60, 'dipN': 60, 'ext': 5, 'limSeg': False, 'pos': 4, 'thick': 10}]
JS_ATAP = """(L)=>{document.getElementById('ovBuka').checked=true;document.getElementById('bxShow').checked=true;var m0=BX.m,o=L.map(function(x){BX.m=x.b==null?m0:Object.assign({},m0,{rot:{b:x.b,ex:x.ex,ey:x.ey,mode:'dunia'}});BX.sc={key:'k'+Math.random(),v:{idx:Int32Array.from({length:x.n},function(_,i){return i*x.st})}};
  document.getElementById('ovBukaM').value=x.buf;TP._jj=null;var J=TP.jejak();return {x:x,x0:J.x0,y0:J.y0,cs:J.cs,gx:J.gx,gy:J.gy,G:JSON.parse(JSON.stringify(J.G,encTA)),off:[offX,offY]}});BX.m=m0;BX.sc={};document.getElementById('ovBuka').checked=false;return o;}"""


# ---------------------------------------------------------------- raster
def citra(w=60, h=44, s=3):
    return [[[(5 * x + 3 * y + 40 * c) % 256 if (x // 7 + y // 5) % 2 else (x * y + 90 * c) % 256 for c in range(s)] for x in range(w)] for y in range(h)]

def lzw(b):
    """penyandi LZW TIFF"""
    o, n, w, tbl, cur = 0, 0, 9, {bytes([i]): i for i in range(256)}, b''
    nx = 258
    keluar = lambda c: None
    bit = []
    def tulis_(c, w): bit.append(format(c, '0%db' % w))
    tulis_(256, 9)
    for x in b:
        c = cur + bytes([x])
        if c in tbl: cur = c; continue
        tulis_(tbl[cur], w); tbl[c] = nx; nx += 1
        if nx == 4094: tulis_(256, 12); tbl = {bytes([i]): i for i in range(256)}; nx = 258; w = 9
        elif nx + 1 > (1 << w): w += 1
        cur = bytes([x])
    tulis_(tbl[cur], w); nx += 1
    if nx + 1 > (1 << w) and w < 12: w += 1
    tulis_(257, w)
    s = ''.join(bit); s += '0' * (-len(s) % 8)
    return bytes(int(s[i:i + 8], 2) for i in range(0, len(s), 8))

def packbits(b):
    o, i = b'', 0
    while i < len(b):
        n = 1
        while i + n < len(b) and b[i + n] == b[i] and n < 128: n += 1
        if n > 2: o += bytes([257 - n, b[i]]); i += n; continue
        j = i
        while j < len(b) and j - i < 128 and not (j + 2 < len(b) and b[j] == b[j + 1] == b[j + 2]): j += 1
        o += bytes([j - i - 1]) + b[i:j]; i = j
    return o + b'\x80'

def tiff(gam, le=True, big=False, komp=1, ubin=None, baris=None, bps=8, pred=1, foto=None, geo='skala', peta=None, tabel_jpeg=False):
    """`gam`: daftar citra (yang kedua dan seterusnya overview)"""
    e = '<' if le else '>'
    buf = bytearray((b'II' if le else b'MM') + (struct.pack(e + '3HQ', 43, 8, 0, 0) if big else struct.pack(e + 'HI', 42, 0)))
    tunjuk = 8 if big else 4
    for ke, g in enumerate(gam):
        h, w, s = len(g), len(g[0]), len(g[0][0])
        cw, ch = ubin or (w, baris or h)
        pot, meja = [], None
        for y0 in range(0, h, ch):
            for x0 in range(0, w, cw):
                tinggi = ch if ubin else min(ch, h - y0)
                r = [[(g[y][x] if y < h and x < w else [0] * s) for x in range(x0, x0 + cw)] for y in range(y0, y0 + tinggi)]
                if komp in (7, 50001):
                    im = Image.frombytes('RGB' if s == 3 else 'L', (cw, tinggi), bytes(c for b in r for p in b for c in p)); q = io.BytesIO()
                    im.save(q, 'WEBP', lossless=True) if komp == 50001 else im.save(q, 'JPEG', quality=92, subsampling=0)
                    d = q.getvalue()
                    if tabel_jpeg:
                        i, seg, sisa = 2, b'', b''
                        while d[i + 1] != 0xDA:
                            n = 2 + struct.unpack('>H', d[i + 2:i + 4])[0]
                            if d[i + 1] in (0xDB, 0xC4): seg += d[i:i + n]
                            else: sisa += d[i:i + n]
                            i += n
                        meja, d = b'\xff\xd8' + seg + b'\xff\xd9', b'\xff\xd8' + sisa + d[i:]
                    pot.append(d); continue
                L = []
                for b in r:
                    f = [c * (257 if bps == 16 else 1) + (x % 200 if bps == 16 else 0) for x, p in enumerate(b) for c in p]
                    if bps == 16: f = [min(v, 65535) for v in f]
                    if pred == 2: f = f[:s] + [(f[i] - f[i - s]) % (1 << bps) for i in range(s, len(f))]
                    L += f
                d = struct.pack(e + '%d%s' % (len(L), 'H' if bps == 16 else 'B'), *L)
                pot.append({1: lambda d: d, 5: lzw, 8: zlib.compress, 32946: zlib.compress, 32773: packbits}[komp](d))
        off = []
        for d in pot: off.append(len(buf)); buf += d + b'\0' * (len(d) % 2)
        T = [(256, 3, [w]), (257, 4, [h]), (258, 3, [bps] * s), (259, 3, [komp]), (262, 3, [foto if foto is not None else 2 if s >= 3 else 1]), (277, 3, [s]), (284, 3, [1])]
        if ke: T.append((254, 4, [1]))
        if pred != 1: T.append((317, 3, [pred]))
        T += [(322, 3, [cw]), (323, 3, [ch]), (324, 4, off), (325, 4, [len(d) for d in pot])] if ubin else [(278, 4, [ch]), (273, 4, off), (279, 4, [len(d) for d in pot])]
        if peta: T.append((320, 3, peta))
        if meja: T.append((347, 7, list(meja)))
        if not ke and geo == 'skala': T += [(33550, 12, [2.0, 2.5, 0.0]), (33922, 12, [0.0, 0.0, 0.0, E0 - 10, N0 + 95, 0.0])]
        if not ke and geo == 'matriks': T.append((34264, 12, [2.0, 0, 0, E0 - 10, 0, -2.5, 0, N0 + 95, 0, 0, 0, 0, 0, 0, 0, 1]))
        T.sort(); isi = b''
        nT = len(T); awal = len(buf); kepala = 8 if big else 2; tiap = 20 if big else 12; muat = 8 if big else 4
        ekor = awal + kepala + nT * tiap + muat
        d = struct.pack(e + ('Q' if big else 'H'), nT)
        for k, ty, v in T:
            z = struct.pack(e + '%d%s' % (len(v), {3: 'H', 4: 'I', 12: 'd', 7: 'B'}[ty]), *v)
            d += struct.pack(e + ('HHQ' if big else 'HHI'), k, ty, len(v))
            if len(z) <= muat: d += z + bytes(muat - len(z))
            else: d += struct.pack(e + ('Q' if big else 'I'), ekor + len(isi)); isi += z + bytes(len(z) % 2)
        buf[tunjuk:tunjuk + muat] = struct.pack(e + ('Q' if big else 'I'), awal)
        tunjuk = awal + kepala + nT * tiap
        buf += d + bytes(muat) + isi
    return bytes(buf)

def png(g, f='PNG', **k):
    q = io.BytesIO(); Image.frombytes('RGB', (len(g[0]), len(g)), bytes(c for b in g for p in b for c in p)).save(q, f, **k); return q.getvalue()

G3, G1 = citra(), citra(s=1)
GK = [[p for p in b[::2]] for b in G3[::2]]
PETA = [(i * 257) % 65536 for i in range(256)] + [((255 - i) * 257) for i in range(256)] + [((i * 7) % 256) * 257 for i in range(256)]
TFW = '2.0\n0.0\n0.0\n-2.5\n%r\n%r\n' % (E0 - 9, N0 + 93.75)
ORTO = {
    'polos': [('a.tif', tiff([G3]))], 'mm': [('a.tif', tiff([G3], le=False, baris=7))], 'big': [('a.tiff', tiff([G3], big=True, komp=8, baris=10))], 'lzw': [('a.tif', tiff([G3], komp=5, baris=16))], 'lzw_pred': [('a.tif', tiff([G3], komp=5, pred=2))],
    'packbits': [('a.tif', tiff([G3], komp=32773, baris=11))], 'ubin': [('a.tif', tiff([G3], komp=8, ubin=(32, 16)))], 'ubin_pred': [('a.tif', tiff([G3], le=False, komp=32946, ubin=(16, 16), pred=2))], '16bit': [('a.tif', tiff([G3], bps=16, komp=8, pred=2, baris=9))], '16bit_mm': [('a.tif', tiff([G3], le=False, bps=16))],
    'abu': [('a.tif', tiff([G1]))], 'abu_balik': [('a.tif', tiff([G1], foto=0))], 'palet': [('a.tif', tiff([G1], foto=3, peta=PETA, komp=5))], 'rgba': [('a.tif', tiff([citra(s=4)], komp=8))], 'overview': [('a.tif', tiff([G3, GK], komp=8))], 'matriks': [('a.tif', tiff([G3], geo='matriks'))],
    'tfw': [('a.tif', tiff([G3], geo=None)), ('lain.tfw', '1\n0\n0\n-1\n5\n6\n'), ('A.TFW', TFW)], 'tanpa_geo': [('a.tif', tiff([G3], geo=None))], 'jpeg': [('a.tif', tiff([G3], komp=7, ubin=(32, 32), foto=2))], 'jpeg_tabel': [('a.tif', tiff([G3], komp=7, ubin=(32, 32), foto=2, tabel_jpeg=True))], 'webp': [('a.tif', tiff([G3], komp=50001, ubin=(32, 32)))],
    'cmyk': [('a.tif', tiff([citra(s=4)], foto=5))], 'jbig': [('a.tif', tiff([G3]).replace(struct.pack('<HHIHH', 259, 3, 1, 1, 0), struct.pack('<HHIHH', 259, 3, 1, 34661, 0)))], 'bukan': [('a.tif', b'halo')],
    'png': [('b.png', png(G3)), ('b.pgw', TFW.replace('.', ','))], 'jpg': [('b.jpg', png(G3, 'JPEG', quality=95, subsampling=0)), ('lain.wld', TFW)], 'png_putar': [('b.png', png(G3)), ('b.pgw', TFW.replace('0.0', '0.1', 1))], 'png_tanpa': [('b.png', png(G3))], 'world_saja': [('b.pgw', TFW)],
}
# area (E0 E1 N0 N1), m/piksel, batas piksel
ATUR = [[E0 - 50, E0 + 200, N0 - 50, N0 + 200, 0.5, 2500000], [E0 + 7, E0 + 61, N0 + 11, N0 + 70, 4, 2500000], [E0 - 50, E0 + 200, N0 - 50, N0 + 200, 1, 300], [E0 + 900, E0 + 950, N0, N0 + 9, 1, 100]]
JS_ORTO = """async ([T,A])=>{var o={},s0=SA.sp.ortho;for(const n in T){o[n]=[];for(const a of A){SA.sp.ortho=T[n].map(function(x){var e=__k(x[0]);return {f:__f(x[0],x[1]),k:['tif','tiff','jpg','jpeg','png'].indexOf(e)>=0?'raster':'world',role:'ortho'}});var r=SA.sp.ortho.filter(function(x){return x.k==='raster'})[0];
  try{if(!r)throw new Error('pilih file GeoTIFF / JPG / PNG (boleh bersama world file-nya)');var x=__k(r.f.name),O=(x==='tif'||x==='tiff')?await readGeoTiff(r,a.slice(0,4),a[4],a[5],function(){}):await readImgWorld(r,a.slice(0,4),a[4],a[5]);O.px=JSON.parse(JSON.stringify(O.px,encTA));o[n].push(O);}catch(e){o[n].push(e.message);}}}SA.sp.ortho=s0;return o;}"""


JS_RUJUK = """async ([M,P,S])=>{var f=function(L){return {files:L.map(function(x){return __f(x[0],x[1])}),value:''}};MD.models=[];MD.pts=[];MD.str=[];
  await mdImport(f(M[0]),'surf');await mdImport(f(M[1]),'geo');await mdPts(f(P));await mdStr(f(S));MD.models[1].vis=false;MD.models[1].op=0.8;MD.models[0].survei={tgl:'2026-01-02'};MD.pts[0].by='';MD.str[0].col='#112233';
  if(MD.models.length!==2||MD.pts.length!==2||MD.str.length!==2)throw new Error('data rujukan tidak masuk: '+$('mdMsg').textContent);MD.models.forEach(mdLocal);
  return JSON.stringify(SA.mdPack(),_fpH.encTA);}"""


if __name__ == '__main__':
    B = lambda T: {k: [[n, b64(x)] for n, x in v] if isinstance(v, list) else b64(v) for k, v in T.items()}
    pilih = sys.argv[1:] or ['garis', 'mesh', 'titik', 'muka', 'orto', 'rujukan']
    with sumber() as asal, buka(asal) as pg:
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        pg.evaluate(JS_AWAL); pg.evaluate(JS_SET)
        if 'garis' in pilih: tulis('spasial/garis_k.json', {'f': B(GARIS), 'k': ev(JS_GARIS, B(GARIS))})
        if 'mesh' in pilih: tulis('spasial/mesh_k.json', {'f': B(MESH), 'k': ev(JS_MESH, B(MESH))})
        if 'rujukan' in pilih:
            import json
            L = lambda *n: [[x, b64(dict(TITIK)[x])] for x in n]
            tulis('spasial/rujukan_k.json', json.loads(ev(JS_RUJUK, [[[[n, b64(x)] for n, x in MESH[k]] for k in ('dtm_pisah', 'le')], L('judul.csv', 'polos_id.txt'),
                  [['kontur.str', b64(str_teks(kontur()))], ['pit.str', b64(str_teks(pit()))]]])))
        T = datar(kontur(9, 22))
        if 'titik' in pilih: tulis('spasial/titik_k.json', {'f': B(TITIK), 'topo': T, 'k': ev(JS_TITIK, [B(TITIK), T])})
        if 'muka' in pilih:
            C = [[7.3 * i - 30, 11.9 * j - 40] for i in range(28) for j in range(18)] + [[4.0, 0.0]]
            sd = [dict(b=None, n=400, st=3, buf=2), dict(b=30, n=250, st=5, buf=0, ex=[0.5, 0.75 ** .5], ey=[-0.75 ** .5, 0.5])]
            tulis('spasial/muka_k.json', {'f': MUKA, 'titik': C, 'k': ev(JS_MUKA, [MUKA, C, SAYAT, 0]), 'atap': ev(JS_ATAP, sd)})
        if 'orto' in pilih:
            # pembaca raster ada di dalam penutup skrip: sumbernya dievaluasi ulang di luar
            t = (asal / 'web-src' / 'gcex_base.html').read_text('utf-8')
            a = t.index('/* ================= data spasial')
            i = t.index('async function inflate(')
            bagian = [t[a:t.index('SA.sp', t.index('function base(n)'))], t[i:t.index('\nasync function', i + 9)] if '\nasync function' in t[i + 9:i + 3000] else t[i:t.index('\nfunction', i + 9)],
                      t[t.index('/* --- raster: GeoTIFF'):t.index('/* ================= model vein')]]
            pg.evaluate('window.tick=function(){return Promise.resolve()};(0,eval)(%s);0' % js('\n'.join(bagian)))
            tulis('spasial/orto_k.json', {'f': B(ORTO), 'atur': ATUR, 'k': ev(JS_ORTO, [B(ORTO), ATUR])})
