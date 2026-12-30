# -*- coding: utf-8 -*-
"""Kunci jawaban flitch, dig block, tonase, flag, tujuan -> data/flitch/*.json.gz. Model & string dibuat di sini (fiktif)."""
import itertools, json, math, random
from bm_html import buka, js, tulis


def model(benih, nx, ny, nz, s=(2.0, 2.0, 1.0), pecah=0.0, sg=True):
    """Dua tubuh bijih miring + derau; sebagian blok dipecah 8 (sub-blok); SG sebagian 0 / kosong."""
    r = random.Random(benih)
    o = ['X,Y,Z,DX,DY,DZ,AU_GC,AG,CU_PPM,SXS,KODE' + (',SG' if sg else '')]
    def baris(x, y, z, a):
        d = math.hypot((x - 1000 - nx * s[0] * 0.35) + 0.4 * (z - 100), (y - 2000 - ny * s[1] * 0.5) * 0.6) / (nx * s[0] * 0.22)
        e = math.hypot(x - 1000 - nx * s[0] * 0.75, y - 2000 - ny * s[1] * 0.6) / (nx * s[0] * 0.12)
        au = 2.2 * math.exp(-d * d) + 1.1 * math.exp(-e * e) + r.uniform(0, 0.25)
        sx = 1.4 * math.exp(-e * e) + r.uniform(0, 0.3)
        v = ['%r' % x, '%r' % y, '%r' % z, *('%r' % q for q in a), '%.3f' % au if r.random() > 0.03 else '', '%.2f' % (au * 12), '%.1f' % (900 * sx), '%.3f' % sx,
             'SF' if sx > 1.0 else ('LGO' if au > 0.4 else 'WASTE')]
        if sg: v.append(r.choice(['2.4', '2.75', '2.6', '0' if r.random() < 0.2 else '2.5', '' if r.random() < 0.1 else '2.55']))
        o.append(','.join(v))
    for i, j, k in itertools.product(range(nx), range(ny), range(nz)):
        c = [1000 + s[0] * (i + 0.5), 2000 + s[1] * (j + 0.5), 100 + s[2] * (k + 0.5)]
        if r.random() < 0.02: continue
        if r.random() < pecah:
            for a, b, e in itertools.product((-1, 1), repeat=3): baris(c[0] + a * s[0] / 4, c[1] + b * s[1] / 4, c[2] + e * s[2] / 4, [q / 2 for q in s])
        else: baris(*c, s)
    return '\n'.join(o) + '\n'


MODEL = {'kasar': model(1, 24, 20, 6), 'pecah': model(2, 18, 16, 5, pecah=0.25), 'tanpa_sg': model(3, 20, 14, 4, s=(1.5, 1.5, 1.5), sg=False)}

# jam dibekukan (2025-12-24 03:04:05 UTC) supaya perekaman ulang identik
AWAL = """{var RD=Date;window.Date=class extends RD{constructor(...a){if(a.length)super(...a);else super(1766545445000);}};}window.alert=function(t){(window.__al=window.__al||[]).push(String(t))};window.confirm=function(){return true};var _n=0;Date.now=function(){return 1700000000000};
window.__sp=[ZONE,offX,offY];
window.__pakai=async function(k,csv){var R=await SA.readBMcsv0(new File([csv],k+'.csv')),c=SA.bmAuto(R,k);BX.m=SA.buildBM(R,c);BX.ver++;BX.ui=bxDefUI(BX.m);BX.sc={};LY.ix=LY.fc=null;LY.lay=null;DB.cn=null;DG.S=[];DB.pick={};DB.undo=null;};
window.__ui=function(u,l){BX.ui=bxDefUI(BX.m);LY.lay=null;LY.ix=LY.fc=null;BX.sc={};Object.assign(BX.ui,JSON.parse(JSON.stringify(u)));dbU();var L=lyU();L.date='261224';Object.assign(L,JSON.parse(JSON.stringify(l)));afRules();DBID=0;};
window.__r=function(P){return P&&P.map(function(q){return q.slice()})};
window.__t=function(t){return t&&{n:t.n,v:t.v,t:t.t,a:t.a,grade:t.grade,cov:t.cov,wA:t.wA,wT:t.wT,sulf:t.sulf,af:t.af,el:t.el,elw:t.elw,teks:elTxt(t)}};
window.__it=function(){return lyItems(true).map(function(o){return {id:o.s.id,name:o.name,dest:o.dest,area:o.area,nest:o.nest,ton:__t(o.ton)}})};
window.__s=function(){return DG.S.map(function(s){var o={};Object.keys(s).forEach(function(k){if(k!=='pl')o[k]=s[k]});return o})};
window.__f=function(a){var h=0xcbf29ce484222325n,u=new Uint8Array(a.buffer,a.byteOffset,a.byteLength);for(var i=0;i<u.length;i++){h^=BigInt(u[i]);h=(h*0x100000001b3n)&0xffffffffffffffffn;}return h.toString();};0"""

JS_KOMP = """(K)=>K.map(function(k){__ui(k.u,k.l);var A=lyIdx(lyZs()),fc=lyComp(),R=lyFcRects(),ks=Object.keys(R.g);if(!BX.m.cat[BX.ui.attr])bxCls(BX.ui.attr);
  return {B:lyBench(),zs:lyZs(),idx:__f(A),ov:__f(A.ov),n:A.length,x0:fc.x0,y0:fc.y0,s:fc.s,W:fc.W,H:fc.H,CT:__f(fc.CT),CW:__f(fc.CW),num:Object.keys(BX.m.num).map(function(a){var V=lyFcNum(fc,a).slice();for(var i=0;i<V.length;i++)if(V[i]!==V[i])V[i]=-999;return __f(V)}),cat:Object.keys(BX.m.cat).map(function(a){return __f(lyFcCat(fc,a))}),
   K:__f(lyFcClass(fc)),g:R.g,nk:R.n,st:ks.map(function(q){var s=R.st[q];elFin(s);return {k:+q,n:s.n,v:s.v,t:s.t,el:s.el}}),diag:dbDiag(lyZs()),sig:lyGradeAttr(),el:elList(bxStatPrim())}})"""
JS_TON = """(K)=>K.map(function(k){__ui(k.u,k.l);return k.p.map(function(q){var ex=(q.x||[]).map(function(P){return {p:P,b:lyBB(P)}});return {t:__t(lyTon(q.p,lyZs(),ex)),area:lyArea(q.p)}})})"""
JS_GEO = """(G)=>({off:G.poly.map(function(P){return G.d.map(function(d){return __r(dbOffset(P,d))})}),dp:G.garis.map(function(P){return G.tol.map(function(t){return __r(dbDP(P,t))})}),cham:G.kisi.map(function(P){return G.lm.map(function(q){return __r(dbChamfer(P,q[0],q[1]))})}),
  clip:G.poly.map(function(P){return G.kotak.map(function(r){return lyClip(P,r)})}),dalam:G.poly.map(function(P){return G.titik.map(function(q){return [lyIn(P,q[0],q[1]),lyOnEdge(P,q[0],q[1])]})}),
  lebar:G.poly.map(GCO.lebarMin),silang:G.silang.map(GCO.potongSendiri),
  morf:G.grid.map(function(g){var M=Uint8Array.from(g.m),W=g.w,H=g.h,f=dbFillHoles(M,W,H),D=M.slice(),dr=dbDropSmall(D,W,H,4);return {dil:[2,3,4].map(function(k){return __f(dbDil(M,W,H,k))}),ero:[2,3,4].map(function(k){return __f(dbEro(M,W,H,k))}),isi:[f.n,__f(f.M)],kecil:[dr,__f(D)],
    lebar:[2,3].map(function(k){return ['grow','drop'].map(function(m){var r=dbMinWidth(M,W,H,k,m);return [r.thin,__f(r.M)]})}),
    topo:[0,3].map(function(Lm){var LAB=new Int32Array(W*H),LCL=[0],st={ch:0};dbLabel(M,W,H,LAB,LCL,1,1);return {lab:__f(LAB),n:LCL.length,r:dbTopo(LAB,LCL,W,H,1,Lm,st),st:st}}),
    cincin:dbRingsAll(M,W,H)}})})"""
JS_AUTO = """(K)=>K.map(function(k){__ui(k.u,k.l);DG.S=JSON.parse(JSON.stringify(k.s||[]));DGM.dest='';lyApply();window.__al=[];dbAuto();
  var o={s:__s(),it:__it(),msg:DB.msg,al:window.__al};var q=dbStrings();o.str=q.map(function(s){return s.id});return o})"""
JS_WARNA = """(Q)=>{var o={pal:SWN.pal(),aci:Q.w.map(function(c){return SWN.aci(c)}),bawaan:SWN.BAWAAN,nomor:Q.w.map(function(c){return SWN.nomorWarna(c,Q.lain)}),warna:[1,5,9,10,14,17,33,99,100,250].map(function(n){return SWN.warnaNomor(n)}),parse:Q.ssi.map(function(t){var p=SWN.ssi.parse(t);if(p)delete p.lines;return p})};
  o.ubah=Q.ubah.map(function(q){__ui(q.u,{});DG.S=JSON.parse(JSON.stringify(q.s));q.f.forEach(function(c){window[c[0]].apply(null,c.slice(1))});return {rules:dbU().rules,sn:dbU().sn,af:afRules(),snc:BX.ui.snc||{},s:__s(),dig:SWN.dig()}});return o}"""
JS_EKS = """async (F)=>{var D={};var _d=window.gxSimpan,R=[];gxSimpan=window.gxSimpan=async function(b,fn){R.push([fn,b])};var _U=URL.createObjectURL;
  var RD=Date;for(const f of F){__ui(f.u,f.l);DG.S=JSON.parse(JSON.stringify(f.s||[]));lyApply();if(!f.s)dbAuto();BX.ui.strD=!!f.d;D[f.n]={awal:__s()};window.__al=[];
   var lama=setTimeout;window.setTimeout=function(f,t){if(t!==300)return lama(f,t)};for(const m of ['strt','dxf','strb']){R=[];var cap=null;URL.createObjectURL=function(b){cap=b;return 'blob:x'};var cl=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){R.push([this.download,cap])};dbExport(m);HTMLAnchorElement.prototype.click=cl;
     var b=R[0][1];if(typeof b==='string')b=new Blob([b]);var u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);(D[f.n]=D[f.n]||{})[m]=[R[0][0],btoa(s)];}
   window.setTimeout=lama;for(const m of [['strt',dbExport,'strt'],['dstr',dgExport,'str'],['ddxf',dgExport,'dxf']]){R=[];window.setTimeout=function(f,t){if(t===300)f();else return lama(f,t)};m[1](m[2]);window.setTimeout=lama;for(const q of R){var b=typeof q[1]==='string'?new Blob([q[1]]):q[1];var u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);D[f.n][m[0]+(/ssi$/.test(q[0])?'_ssi':'')]=[q[0],btoa(s)];}}
   for(const g of ['lyAuditCsv','flCsvAll','lyCsv']){R=[];var cap=null;URL.createObjectURL=function(b){cap=b;return 'blob:x'};var cl=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){R.push([this.download,cap])};window[g]();HTMLAnchorElement.prototype.click=cl;var b=R[0][1];if(typeof b==='string')b=new Blob([b]);var u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);D[f.n][g]=[R[0][0],btoa(s)];}
   GCO.qcRun(true);D[f.n].qc=JSON.parse(JSON.stringify(GCO.qc.t));R=[];GCO.qcCsv();{var b=R[0][1],u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);D[f.n].qcCsv=[R[0][0],btoa(s)];}D[f.n].s=__s();D[f.n].snc=BX.ui.snc||{};D[f.n].al=window.__al;}
  URL.createObjectURL=_U;gxSimpan=window.gxSimpan=_d;return D;}"""


def bintang(cx, cy, r1, r2, n, cw=False):
    p = [[cx + (r1 if i % 2 else r2) * math.cos(math.pi * i / n), cy + (r1 if i % 2 else r2) * math.sin(math.pi * i / n)] for i in range(2 * n)]
    return p[::-1] if cw else p


def kotak(x0, y0, x1, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def acak_grid(benih, w, h, p):
    r = random.Random(benih)
    m = [1 if r.random() < p else 0 for _ in range(w * h)]
    # dua kotak dan satu lubang supaya ada bentuk besar
    for y in range(3, 9):
        for x in range(3, 12): m[y * w + x] = 1
    m[5 * w + 6] = 0
    return {'w': w, 'h': h, 'm': m}


POLY = [kotak(0, 0, 10, 6), kotak(0, 0, 10, 6)[::-1], bintang(5, 5, 6, 3, 7), bintang(3, 2, 8, 6.5, 12, True), [[0, 0], [8, 0], [8, 3], [4, 3], [4, 8], [0, 8]],
        [[0, 0], [5, 0], [5, 0], [10, 0.3], [5, 0.6], [0, 0.5], [0, 0]], [[0, 0], [10, 10], [10, 0], [0, 10]], [[1000.5, 2000.25], [1012.125, 2003], [1007, 2011.75]], [[0, 0], [1, 1], [2, 2]]]
TANGGA = [[0, 0], [6, 0], [6, 1], [7, 1], [7, 2], [8, 2], [8, 3], [9, 3], [9, 9], [2, 9], [2, 8], [1, 8], [1, 7], [0, 7]]
KISI = [TANGGA, TANGGA[::-1], [[0, 0], [4, 0], [4, 4], [0, 4]], [[0, 0], [1, 0], [1, 1], [0, 1]], [[0, 0], [1, 0], [1, 1], [2, 1], [2, 2], [3, 2], [3, 3], [0, 3]], [[0, 0], [2, 0], [2, 5]]]


def geo():
    r = random.Random(5)
    # P11: potongan sendiri. Lubang tersambung jembatan selebar nol (0), dua lubang (0), angka delapan, lubang menembus garis luar,
    # lubang di luar, lubang berputar searah garis luar, dan segi empat menyilang
    L, D = [[0, 0], [40, 0], [40, 40], [0, 40]], [[10, 10], [10, 20], [20, 20], [20, 10]]
    sb = lambda a, d: a + [a[0]] + d + [d[0]]
    geser = lambda P, x, y: [[a + x, c + y] for a, c in P]
    silang = [L, sb(L, D), sb(sb(L, D), geser(D, 15, 15)), [[0, 0], [10, 10], [20, 0], [20, 20], [10, 10], [0, 20]], sb(L, geser(D, 25, 0)), sb(L, geser(D, 60, 0)), sb(L, D[::-1]), [[0, 0], [10, 10], [10, 0], [0, 10]], sb(L, geser(D, -10, 0)), sb(L[::-1], D[::-1])]
    return {'poly': POLY, 'silang': silang, 'd': [0.1, 0.5, 1.3, 4], 'garis': [[[i, math.sin(i) + r.random()] for i in range(20)], TANGGA, [[0, 0], [1, 1]], [[0, 0], [2, 0.1], [4, 0], [0, 0]]], 'tol': [0.05, 0.3, 0.8, 2],
            'kisi': KISI, 'lm': [[1, 0], [1, 3], [0.5, 3], [1, 2], [2, 3], [1, 50]], 'kotak': [[-1, 1, -1, 1], [2, 4.5, 1, 9], [-50, 50, -50, 50], [1004, 1008, 2002, 2006], [20, 21, 0, 1]],
            'titik': [[0, 0], [5, 0], [5, 3], [10, 6], [4, 3], [4, 5], [2, 2], [-1, 3], [1005, 2004], [5, 5], [10, 3], [1e-7, 3]],
            'grid': [acak_grid(i, 23, 17, p) for i, p in enumerate([0.02, 0.15, 0.4, 0.55, 0.7])] + [{'w': 6, 'h': 5, 'm': [0] * 30}, {'w': 4, 'h': 4, 'm': [1] * 16}]}


if __name__ == '__main__':
    fl = {'fh': 1.5, 'top': 103.5}
    AT = [{}, {'sgCol': 'SG', 'fAttr': 'AU_GC', 'fOp': 'ge', 'fVal': '0.4'}, {'attr': 'KODE'}, {'attr': 'KODE', 'catOn': {'KODE': {'WASTE': False}}, 'fAttr': 'AG', 'fVal': '5', 'fOp': 'lt'}, {'attr': 'CU_PPM', 'sgZero': 'rep', 'sgRep': 3.1, 'sgCol': 'SG'}, {'sgCol': '', 'sg': 2.9}, {'sgCol': 'SG', 'sgZero': 'zero', 'rptEl': ['AG'], 'rptElM': ''}]
    FL = [fl, {'fh': 2.5, 'top': 105}, {'fh': 1.25, 'bot': 101.1}, dict(fl, flMode='mid'), {'fh': 4, 'top': 99, 'bot': 104.2}, {'fh': 1, 'top': 500}]
    P = [{'p': kotak(1005.3, 2004.1, 1021.7, 2020.9)}, {'p': bintang(1016, 2018, 14, 9, 6)}, {'p': bintang(1016, 2018, 14, 9, 6), 'x': [kotak(1012, 2014, 1018, 2020), kotak(1019, 2016, 1021, 2019)]}, {'p': kotak(990, 1990, 1100, 2100)}, {'p': kotak(1010, 2010, 1014, 2014)}, {'p': kotak(1010.1, 2010.1, 1010.4, 2010.4)}, {'p': kotak(3000, 3000, 3010, 3010)}]
    AF = [{'n': 'Ore Sulfide', 'k': 'num', 'a': 'SXS', 'op': '>', 'c': 0.8, 'on': True}, {'n': 'Cu tinggi', 'k': 'num', 'a': 'CU_PPM', 'op': '>=', 'c': 500, 'on': True, 'col': '#1177ee', 'sn': 31}, {'n': 'Kode', 'k': 'cat', 'a': 'KODE', 'codes': 'sf, lgo', 'on': True}, {'n': 'Mati', 'k': 'num', 'a': 'AG', 'op': '>', 'c': 0, 'on': False}]
    AU = [{}, {'dbMode': 'cls', 'sgCol': 'SG'}, {'dbMode': 'cls', 'mmw': 4, 'mmwMode': 'drop', 'chamf': 0}, {'mmw': 6, 'chamf': 5, 'bodyGap': 0}, {'mmwMode': 'off', 'dbFill': False, 'dbClose': False, 'dbMode': 'cls', 'dbMin': 0}, {'af': AF, 'sfOff': 0.4}, {'af': AF[1:3], 'sfCol': 'kadar', 'dbMode': 'cls'}, {'sfOn': False}, {'rAttr': 'AG', 'rules': [{'lo': 3, 'hi': 9, 'n': 5, 'c': '#112233', 'm': 'Sedang'}, {'lo': 9, 'hi': '', 'n': 6, 'c': '#445566', 'm': 'tinggi'}, {'lo': '', 'hi': '', 'n': 1, 'c': '#ffd400', 'm': 'WS'}]},
          {'catHide': True, 'fAttr': 'AU_GC', 'fVal': '0.8'}, {'rules': [{'lo': 50, 'hi': '', 'n': 1, 'c': '#000000', 'm': 'X'}]}, {'dbMin': 1e5}]
    LA = [fl, {'fh': 2.5, 'top': 105, 'calcM': 'clip'}, dict(fl, flMode='mid', onlyPass=True, gAttr='AG', nameT='{ZONE}-{MAT}-{NOM}-{STR}-{SHIFT}-{TOP}', dest='', destR=[{'m': '*', 'sf': 'yes', 'd': 'SX'}, {'m': 'hg', 'sf': 'any', 'd': ' ROM '}], zone='Z 9'), {'fh': 1, 'top': 500}]
    with buka() as pg:
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        pg.evaluate(AWAL)
        o = {'zona': pg.evaluate('ZONE'), 'off': pg.evaluate('[offX,offY]'), 'model': {}}
        for k, csv in MODEL.items():
            ev('([k,c])=>__pakai(k,c)', [k, csv])
            SG = {'sgCol': ''} if k == 'tanpa_sg' else {}
            U = [dict(u, **SG) for u in AT]
            KK = [{'u': u, 'l': l} for u in U for l in FL[:5]]
            TT = [{'u': dict(u, **d), 'l': dict(l, **c), 'p': P} for u in U[:5] for l in FL[:4] for c, d in (({}, {}), ({'calcM': 'clip'}, {}), ({'calcM': 'clip', 'onlyPass': True}, {'wG': 0.2, 'wSG': 2.2}), ({'calcM': 'clip', 'gAttr': 'AG'}, {'wOn': False, 'af': AF}))]
            AA = [{'u': dict(u, **SG), 'l': l} for l in LA for u in (AU if k != 'tanpa_sg' else AU[:6])]
            o['model'][k] = {'csv': csv, 'komp': [dict(q, k=r) for q, r in zip(KK, ev(JS_KOMP, KK))]}
            tulis('flitch/ton_%s_k.json' % k, [dict(q, k=r) for q, r in zip(TT, ev(JS_TON, TT))])
            hs = ev(JS_AUTO, AA)
            tulis('flitch/auto_%s_k.json' % k, [dict(q, k=r) for q, r in zip(AA, hs)])
            if k == 'kasar':
                z = lambda i, no, col, p, **q: dict({'no': no, 'id': 's%d' % i, 'd': 'HG', 'closed': True, 'pts': [[x - OX, y - OY, 102] for x, y in p], 'col': col, 'vis': True, 'pl': {'m': 'H', 'pos': 102.75, 'thick': 1.5}, 'db': {'top': 103.5, 'bot': 102, 'zs': 102.75}}, **q)
                OX, OY = 504000, 9011000
                tangan = [z(1, 17, '#ff1a1a', kotak(1004, 2006, 1020, 2021)), z(2, 17, '#00aa00', kotak(1006, 2008, 1007, 2016), dest='ROM, A'), z(3, 17, '#ff1a1a', kotak(3000, 3000, 3001, 3009), d='LG'), z(4, 5, '#0011ff', [[1022, 2004], [1030, 2012], [1030, 2004], [1022, 2012]], d='A,B "x"'),
                          z(5, 17, '#ff1a1a', kotak(1005, 2007, 1019, 2020), inner=True, parent='s1', fl='Cu tinggi'), z(6, 5, '#0011ff', kotak(1030, 2020, 1040, 2030), d='', vis=False), z(7, 9, '#123456', [[1000, 2000], [1003, 2002], [1009, 2001]], closed=False, d='jalan', db=None),
                          z(8, 3, '#ffffff', kotak(1024, 2024, 1030, 2036), db={'top': 105, 'bot': 103.5, 'zs': 104.25}), z(9, 3, '#eeeeee', kotak(1002, 2022, 1010, 2030), db=None, pl={'m': 'H', 'pos': 102.6, 'thick': 0.5})]
                for t in tangan:
                    if t['db'] is None: del t['db']
                gaya = 'STRINGS:\r\ndefault=ssi_label=x,HGS_color=lines=text=edges=markers=yellow,Z=1\r\n5=ssi_label=l,HGS_color=lines=text=edges=markers=r=0.1 g=0.25 b=1.0,Z=1\r\n17=ssi_label=m,HGS_color=lines=text=edges=markers=Crimson,Z=1\r\n20, 60, 10=ssi_label=,HGS_color=lines=text=edges=markers=light green\r\nPOINTS:\r\n1=a\r\n'
                rentang = 'pink~default face colour\r\n0;0.4;1;3;999~range\r\ngrey~0.00 -> 0.40\r\nr=0.349 g=1.0 b=0.349~0.40 -> 1\r\nabc~1 -> 3\r\nred~3 -> 999\r\n'
                AFS = [dict(q, sn=31) if q['n'] == 'Kode' else q for q in AF]
                W = ['#ff0000', '#ffffff', '#000000', '#7ee04a', '#ff1a1a', '#123456', '#ffd400', '#e8590c', '#9c36b5', '#ebebeb', '#808080', '#00ff7f']
                ub = lambda *f, u={}: {'u': dict({'af': AFS}, **u), 's': tangan, 'f': list(f)}
                tulis('flitch/warna_k.json', {'q': (qw := {'w': W, 'lain': [{'n': 17, 'c': '#ff1a1a'}, {'n': 14, 'c': '#7ad17a'}, {'n': 16, 'c': '#000000'}], 'ssi': [gaya, rentang, 'abc', ''], 'ubah': [ub(['dbRSet', 0, 'c', '#ff8800']), ub(['dbRSet', 1, 'n', '18'], ['dbRSet', 1, 'hi', '5']), ub(['dbSNset', 'HG', 'c', '#0000ff']),
                      ub(['dbSNset', 'baru', 'n', 25]), ub(['afSet', 0, 'col', '#00cc00'], ['afSet', 2, 'sn', 12]), ub(['afSet', 1, 'sn', 44], u={'sfCol': 'kadar'}), ub(['dbStrSet', 0, 'col', '#abcdef']), ub(['dbStrSet', 0, 'no', 14]), ub(['dbStrSet', 0, 'no', 77]), ub(['dbStrSet', 3, 'col', '#00ff00'], ['dbStrSet', 3, 'no', 17])]}), 'k': ev(JS_WARNA, qw)})
                E = [{'n': 'biasa', 'u': {'af': AF}, 'l': fl}, {'n': 'kelas', 'u': {'dbMode': 'cls', 'sgZero': 'rep'}, 'l': LA[1], 'd': 1}, {'n': 'tangan', 'u': {'af': AF, 'sgCol': 'SG'}, 'l': fl, 's': tangan, 'd': 1}, {'n': 'potong', 'u': {'sgCol': 'SG', 'sgZero': 'rep', 'sgRep': 2.2, 'wG': 0.1, 'ssiTxt': gaya}, 'l': dict(fl, calcM='clip', dest='', destR=[], nameT='{MAT}-X'), 's': tangan}, {'n': 'polos', 'u': {'ssiOut': False, 'wOn': False}, 'l': dict(fl, calcM='clip'), 's': tangan[:1]},
                     # P11: string tanpa tanda flitch di batas dua flitch (hitung sekali) dan nama berisi koma serta tanda kutip
                     {'n': 'ganda', 'u': {}, 'l': dict(fl, nameT='{MAT}, "{STR}"'), 's': [z(1, 17, '#ff1a1a', kotak(1004, 2006, 1020, 2021), db=None, pl={'m': 'H', 'pos': 102, 'thick': 0.5}), z(2, 5, '#0011ff', kotak(1022, 2006, 1030, 2021))]}]
                for t in E[-1]['s']:
                    if t['db'] is None: del t['db']; t['pts'] = [q[:2] + [102] for q in t['pts']]
                ek = ev(JS_EKS, E)
                tulis('flitch/ekspor_k.json', [dict(q, k=ek[q['n']]) for q in E])
        tulis('flitch/komposit_k.json', o)
        g = geo()
        tulis('flitch/geometri_k.json', {'g': g, 'k': ev(JS_GEO, g)})
