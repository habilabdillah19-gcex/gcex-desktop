# -*- coding: utf-8 -*-
"""Kunci jawaban block model -> data/blok/{impor,pilih,sayatan}_k.json.gz. Masukan CSV / .mdl / string dibuat di sini (fiktif)."""
import base64, itertools, json, math, random, struct
from bm_html import buka, js, tulis

# ---------------------------------------------------------------- CSV
def csv_kisi(kepala, pisah=',', nx=6, ny=5, nz=3, baris=None):
    r = random.Random(7)
    o = [pisah.join(kepala)]
    for i, j, k in itertools.product(range(nx), range(ny), range(nz)):
        v = {'X': 1000 + 5 * i + 2.5, 'Y': 2000 + 5 * j + 2.5, 'Z': 100 + 2.5 * k + 1.25, 'AU': round(r.lognormvariate(-1, 1), 3),
             'DOM': r.choice(['VEIN', 'waste', 'Ébene', '-', '']), 'SG': 2.6}
        o.append(baris(v, i + j + k) if baris else pisah.join(str(v[k2]) for k2 in ('X', 'Y', 'Z', 'AU', 'DOM', 'SG')))
    return '\n'.join(o) + '\n'

CSV = {
    'biasa': csv_kisi(['EASTING', 'NORTHING', 'RL', 'AU_GC', 'DOMAIN', 'SG']),
    'crlf_bom': '\ufeff' + csv_kisi(['x_centre', 'y centre', 'Z-CENTRE', 'au', 'Material', 'sg']).replace('\n', '\r\n'),
    'titik_koma': csv_kisi(['XC', 'YC', 'ZC', 'XINC', 'YINC', 'ZINC', 'AU', 'KODE'], ';', baris=lambda v, n: ';'.join(
        [str(v['X']).replace('.', ','), str(v['Y']).replace('.', ','), str(v['Z']), '5' if n % 2 else '2,5', '5', '2.5', '<0,01' if n % 5 == 0 else ('>10' if n % 7 == 0 else str(v['AU'])), v['DOM']])),
    'petik': csv_kisi(['"X"', '"Y"', '"Z"', 'AU', '"NAMA, ""A"""', 'ID'], baris=lambda v, n: '%s,%s,%s,%s,"%s, ""b""",%d' % (v['X'], v['Y'], v['Z'], v['AU'], v['DOM'], n)),
    'tanpa_nama': 'keterangan\n\n' + csv_kisi(['a', 'b', 'c', '', 'kode', 'INDEX']),
    'tab': csv_kisi(['a', 'b', 'c', '', 'kode', 'INDEX'], '\t'), 'pipa': csv_kisi(['midx', 'midy', 'midz', 'Au', 'kode', 'n'], '|'),
    'judul_lain_pemisah': 'keterangan\n' + csv_kisi(['a', 'b', 'c'], '\t'), 'hanya_kepala': 'X,Y,Z,AU\n', 'dua_kolom': 'X,Y\n1,2\n',
    'koordinat_kosong': 'X,Y,Z,AU\n' + '-,1,2,3\n' * 6 + '1,2,3,4\n' * 5,
    'baris_rusak': csv_kisi(['X', 'Y', 'Z', 'DX', 'DY', 'DZ', 'AU'], baris=lambda v, n: ('' if n == 4 else str(v['X'])) + ',%s,%s,%s,5,2.5%s' % (v['Y'], v['Z'], 'x' if n == 3 else 5, '' if n == 2 else ',' + str(v['AU']))),
}
PUTAR = [None, {'b': 90, 'mode': 'dunia', 'px': None, 'py': None}, {'b': 37.5, 'mode': 'dunia', 'px': None, 'py': None},
         {'b': 120, 'mode': 'lokal', 'px': None, 'py': None}, {'b': -30, 'mode': 'lokal', 'px': 1010, 'py': 1990}]
JS_CSV = """async ([T,P])=>{var o={};for(const k in T){try{var R=await SA.readBMcsv0(new File([T[k]],'uji_'+k+'.csv')),M=R.map,d={h:R.h,n:R.n,info:R.info.map(function(c){return [c.num,c.cat,c.nu,!!c.use]}),
  map:[M.x,M.y,M.z,M.sx,M.sy,M.sz],jarak:R.h.map(function(_,i){return bxInfer(R,i)}),model:[]};
  ['c','m'].forEach(function(org){P.forEach(function(r){var c=SA.bmAuto(R,'uji_'+k);c.org=org;c.rot=r;var m=SA.buildBM(R,c);delete m.src;delete m.warn;d.model.push(JSON.stringify(m,encTA));})});o[k]=d;}catch(e){o[k]={galat:e.message};}}return o;}"""

# ---------------------------------------------------------------- .mdl
i32, f64 = (lambda v: struct.pack('>i', v)), (lambda v: struct.pack('>d', v))
O, RT = (5000.0, 7000.0, 200.0), (128.0, 128.0, 64.0)

def mdl():
    """Empat tingkat, atribut riil / bulat / teks / kalkulasi; sebagian teks baru muncul di tengah berkas."""
    H = [b'### Block Model ###\nVersion 4.0\n', b'\0', b'fiktif.mdl', b'\0', b'\0', bytes(12)] + [f64(v) for v in O + RT + RT]
    H += [i32(0), i32(6)]
    H += [b'au\0', i32(0), i32(2), i32(2), f64(-99.0), b'\0']
    H += [b'kode\0', i32(0), i32(2), i32(1), i32(0), b'\0']
    H += [b'alttype\0', i32(0), i32(2), i32(3), b'NONE\0', b'\0']
    H += [b'sg\0', i32(0), i32(2), i32(2), f64(2.6), b'\0']
    H += [b'auf\0', i32(1), i32(2), b"IIF(au>1 AND alttype = 'PRO',au*0.80,au)\0"]
    H += [b'kelas\0', i32(1), i32(2), b'IIF(au>=1,"HG",IIF(au<>0.5 AND NOT(kode=2),"LG","-"))\0']
    H.append(i32(0))
    out, r, teks = bytearray(b''.join(H)), random.Random(3), {}
    def rec(lv, ix, iy, iz):
        dg = ixb = 0
        for l in range(1, lv + 1):
            b = lv - l
            d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
            if l <= 3: dg |= d << (3 * (l - 1))
            else: ixb |= d << (3 * (l - 4))
        t = r.choice(['PRO', 'ARG', 'PHY', 'zz'] if len(teks) > 1 else ['PRO', 'ARG'])
        if t in teks: tb = i32(teks[t])
        else:
            teks[t] = len(teks) + 1
            tb = i32(-teks[t]) + t.encode() + b'\0'
        out.extend(struct.pack('>II', (ixb << 14) | (dg << 5) | lv, 0) + f64(r.choice([0.5, 1.0, round(r.uniform(0, 4), 3)])) + i32(r.randrange(4)) + tb + f64(r.choice([2.4, 2.75])))
    def pecah(lv, ix, iy, iz):
        if lv < 5 and (lv < 3 or r.random() < 0.18):
            for a, b, c in itertools.product((0, 1), repeat=3): pecah(lv + 1, 2 * ix + a, 2 * iy + b, 2 * iz + c)
        else: rec(lv, ix, iy, iz)
    pecah(0, 0, 0, 0)
    return bytes(out + b'\xff' * 8 + bytes(16))

def topo():
    """Kontur bergelombang + lubang data; sebagian area model di luar cakupan."""
    L = []
    for k in range(9):
        L += [[O[0] + 10 + 14 * k + 3 * math.sin(t / 2), O[1] - 5 + 6.0 * t, 238 + 8 * math.sin(k / 2.0) + t * 0.6] for t in range(18)] + [None]
    return L

def pit():
    L = []
    for r, z in ((50, 262.0), (38, 246.0), (22, 230.0), (10, 214.0)):
        L += [[O[0] + 60 + r * math.cos(a * math.pi / 18), O[1] + 66 + 0.8 * r * math.sin(a * math.pi / 18), z] for a in range(37)] + [None]
    return L

def dtm():
    """3DFACE: segitiga asli harus dipakai apa adanya"""
    z = lambda i, j: 210 + 3 * math.sin(i) + 2 * math.cos(j * 1.3)
    p = lambda i, j: [O[0] + 12.0 * i, O[1] + 11.0 * j, z(i, j)]
    return [q for i in range(6) for j in range(6) for q in ([p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1), p(i, j), None] if (i + j) % 2 else
            [p(i, j), p(i + 1, j), p(i, j + 1), p(i, j), None, p(i + 1, j), p(i + 1, j + 1), p(i, j + 1), p(i + 1, j), None])]

ST = [{}, {'lo': 215}, {'lo': 210.5, 'hi': 240}, {'pit': True}, {'topo': True}, {'pit': True, 'topo': True, 'hi': 250}, {'keep': ['auf']}, {'keep': ['kelas', 'sg']}, {'hi': 100}]
JS_MDL = """async ([B,topo,pit,ST])=>{var u=Uint8Array.from(atob(B),function(c){return c.charCodeAt(0)}),f=new File([u],'fiktif.mdl'),r=[];
  for(const s of ST){var H=await SA.mdlHead(f),st=Object.assign({lo:null,hi:null,pit:false,topo:false,keep:H.attrs.map(function(a){return a.name})},s);
    try{var m=await SA.mdlRun(f,H,st,topo,pit,function(){},null);m.mdl.ms=0;delete m.src.lm;r.push({st:st,m:JSON.stringify(m,encTA),ui:bxDefUI(m)});}catch(e){r.push({st:st,galat:e.message});}}return r;}"""
JS_GRID = """(L)=>L.map(function(x){var g=SA.surfGrid(x[0],x[1]);return g&&JSON.parse(JSON.stringify(g,encTA))})"""

# ---------------------------------------------------------------- pemilihan & sayatan pada data latihan
AWAL = """window.encTA=function(k,v){if(!ArrayBuffer.isView(v))return v;var u=new Uint8Array(v.buffer,v.byteOffset,v.byteLength),s='';for(var i=0;i<u.length;i+=32768)s+=String.fromCharCode.apply(null,u.subarray(i,i+32768));return {__ta:v.constructor.name,b:btoa(s)}};
window.__set=function(v){for(const k in v){var e=document.getElementById(k);if(e.type==='checkbox')e.checked=v[k];else e.value=v[k];}updRange(false);if('pos' in v){document.getElementById('pos').value=v.pos;updRange(false);}};
window.__fnv=function(a){var h=0xcbf29ce484222325n;for(var i=0;i<a.length;i++){h^=BigInt(a[i]);h=(h*0x100000001b3n)&0xffffffffffffffffn;}return h.toString();};
window.__stat=function(idx,cl){var el=document.getElementById('bxStat');bxStats(idx,cl);return [...el.querySelectorAll('tr')].slice(1).map(function(r){return [...r.children].map(function(c){return c.textContent})});};0"""
JS_PILIH = """([U0,S0])=>U0.map(function(u){BX.ui=bxDefUI(BX.m);Object.assign(BX.ui,u.ui);if(u.cut!=null){var p=window.prompt;window.prompt=function(){return u.cut};bxClsCut();window.prompt=p;}(u.op||[]).forEach(function(a){window[a[0]].apply(null,a.slice(1))});
  BX.ver++;BX.sc={};BX.scL=[];if(!BX.m.cat[BX.ui.attr])bxCls(BX.ui.attr);else BX.m.cat[BX.ui.attr].dict.forEach(function(d,k){bxCatCol(BX.ui.attr,d,k)});
  return {u:u,ui:JSON.parse(JSON.stringify(BX.ui)),k:S0.map(function(s){if(s)__set(s);BX.sc={};var S=bxSel(s?{clip:true,K:secK().K}:{clip:false});return {n:S.idx.length,idx:__fnv(S.idx),cl:__fnv(S.cl),st:__stat(S.idx,S.cl)}})}})"""
JS_LOD = """(L)=>{BX.ui=bxDefUI(BX.m);BX.ver++;BX.sc={};BX.scL=[];var f=bxLim3D,r=L.map(function(n){bxLim3D=function(){return n};BX.mc=null;var T=[];bxTraces(T,{clip:false});return {batas:n,lim:BX.lim3d&&{shown:BX.lim3d.shown,lod:BX.lim3d.lod,tot:BX.lim3d.tot},tr:T.map(function(t){return [t.name,t.x.length]})}});bxLim3D=f;BX.mc=null;return r;}"""
JS_SAYAT = """(S)=>S.map(function(s){__set(s.v);if(s.ulang)updRange(true);var g=secGeom(),K=secK(),e=document.getElementById('pos'),F=p2fn(g),c=null,_c=setCam;
  setCam=function(x,y,z,u){c=[x,y,z,u||null]};viewSection();setCam=_c;var a=+e.value;stepPos(1);var b=+e.value;stepPos(-1);
  return {v:s.v,ulang:!!s.ulang,g:g,K:K.K,lo:+e.min,hi:+e.max,pos:a,maju:b,cam:c,p2:[[12,-30,80],[0,0,0],[511.5,803.25,-7]].map(function(p){return F(p[0],p[1],p[2])}),label:secLabel0(K)}})"""
JS_BEBAS = """(R)=>{var c0=s3Cam,r0=s3Ray;s3Cam=function(){return {}};var o=R.map(function(r){var i=0;s3Ray=function(){return {a:r.r[i][0],b:r.r[i++][1]}};S3.vert=r.tegak;return {r:r.r,tegak:r.tegak,h:s3Plane([0,0],[1,1])}});s3Cam=c0;s3Ray=r0;S3.vert=true;return o;}"""


def sinar(mata, sasaran, geser):
    """tiga sinar dari kamera perspektif: ujung 1, ujung 2, tengah"""
    f = lambda q: [[mata[i] + (q[i] - mata[i]) * 0.01 for i in range(3)], [mata[i] + (q[i] - mata[i]) * 1.7 for i in range(3)]]
    a, b = [sasaran[i] - geser[i] for i in range(3)], [sasaran[i] + geser[i] for i in range(3)]
    return [f(a), f(b), f(sasaran)]


if __name__ == '__main__':
    with buka() as pg:
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        pg.evaluate(AWAL)
        g = pg.evaluate('({off:[offX,offY],g:[G.x0,G.x1,G.y0,G.y1,G.z0,G.z1]})')
        L = [[topo(), 'hull'], [topo(), 'crest'], [pit(), 'crest'], [pit(), 'hull'], [dtm(), 'hull'], [[[1.0, 2.0, 3.0]], 'hull']]
        b = base64.b64encode(mdl()).decode()
        tulis('blok/impor_k.json', {'csv': {k: {'teks': CSV[k], 'k': v} for k, v in ev(JS_CSV, [CSV, PUTAR]).items()}, 'putar': PUTAR,
                                    'mdl': b, 'topo': topo(), 'pit': pit(), 'baca': ev(JS_MDL, [b, topo(), pit(), ST]),
                                    'grid': [{'l': l, 'mode': m, 'k': k} for (l, m), k in zip(L, ev(JS_GRID, L))]})
        # model data latihan yang dipakai pilih_k (dibuat aplikasi sendiri; fiktif)
        tulis('blok/latihan_bx.json', json.loads(pg.evaluate('(function(){var m=Object.assign({},BX.m);delete m.src;return JSON.stringify(m,encTA)})()')))
        cx, cy = g['off'][0] + (g['g'][0] + g['g'][1]) / 2, g['off'][1] + (g['g'][2] + g['g'][3]) / 2
        zc = (g['g'][4] + g['g'][5]) / 2
        garis = {'sMode': 'P', 'p1e': cx - 80, 'p1n': cy - 60, 'p2e': cx + 70, 'p2n': cy + 55, 'dipS': 90, 'dipN': 90, 'ext': 10, 'limSeg': True, 'pos': 0, 'thick': 10}
        slicer = {'sMode': 'S', 'slX': cx, 'slY': cy, 'slZ': zc, 'slStep': '', 'slDip': 0, 'slAz': 0, 'thick': 5}
        Sy = [None, dict(slicer, pos=zc), dict(slicer, slDip=90, slAz=0, pos=0), dict(slicer, slDip=55, slAz=217.5, pos=12), garis, dict(garis, dipS=60, dipN=60, limSeg=False, thick=3)]
        Ui = [{'ui': {}}, {'ui': {'fAttr': 'AU_GC', 'fOp': 'ge', 'fVal': '0.5'}}, {'ui': {'fAttr': 'S_PCT', 'fOp': 'lt', 'fVal': '0.6'}}, {'ui': {'attr': 'CU_PPM', 'sgCol': 'SG'}},
              {'ui': {'attr': 'DOMAIN', 'fAttr': 'AU_GC', 'fVal': '0.3'}}, {'ui': {'attr': 'DOMAIN', 'catOn': {'DOMAIN': {'WASTE': False}}, 'sg': 2.71}},
              {'ui': {}, 'cut': '1, 0.3;0.5 2'}, {'ui': {}, 'op': [['bxClsAdd'], ['bxClsDel', 0], ['bxClsSet', 1, 'lo', '0.7'], ['bxClsSet', 0, 'col', '#123456']]},
              {'ui': {}, 'op': [['bxClsDel', 1], ['bxClsDel', 3], ['bxClsSet', 0, 'hi', '0.05']]}]
        tulis('blok/pilih_k.json', {'area': g, 'say': Sy, 'pilih': ev(JS_PILIH, [Ui, Sy]), 'lod': ev(JS_LOD, [1000000, 20000, 3000, 200])})
        V = [{'v': dict({'pos': 0}, **v), 'ulang': r} for v in Sy[1:] + [dict(slicer, slDip=90, slAz=90), dict(slicer, slDip=0.4, slAz=33, slStep=2.5), dict(slicer, slDip=30, slAz=-45, slStep=7, slX='', slY='', slZ=''),
             dict(garis, p2e=cx - 80, p2n=cy - 60), dict(garis, p1e=''), {'sMode': 'H', 'thick': 0, 'pos': 99999}, dict(garis, dipS=0, dipN=0, ext='')] for r in (False, True)]
        m = [cx - g['off'][0], cy - g['off'][1], zc]
        R = [{'r': sinar(c, m, q), 'tegak': t} for t in (True, False) for c, q in (
            ([m[0], m[1] - 1, zc + 900], [60, 25, 0]), ([m[0] + 500, m[1] - 600, zc + 500], [40, 30, 0]), ([m[0] + 500, m[1] - 600, zc + 500], [0.2, 0.1, 40]),
            ([m[0], m[1] - 900, zc], [50, 0, 0]), ([m[0], m[1] - 900, zc + 60], [0, 0, 0]), ([m[0] - 700, m[1], zc + 200], [0, -45, 15]))]
        tulis('blok/sayatan_k.json', {'area': g, 'say': ev(JS_SAYAT, V), 'bebas': ev(JS_BEBAS, R)})
