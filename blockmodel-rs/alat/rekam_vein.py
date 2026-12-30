# -*- coding: utf-8 -*-
"""Kunci jawaban Solid Vein Aktual: pembaca titik, garis luar, gabungan poligon, loft, satukan pulau, ekspor, report blok, dan
rekonsiliasi -> data/vein/*.json.gz. Block model dan wireframe dari rekam_reporting.py; poligon dan titik atap dibuat di sini (fiktif)."""
import math, random
import rekam_reporting as rr
from bm_html import buka, js, tulis

O, OFF = rr.O, rr.OFF
R = random.Random(20261225)


def cincin(cx, cy, rx, ry, n, goyang=0.18, putar=0.0):
    """poligon tertutup tak beraturan, koordinat lokal (dunia - OFF), dibulatkan 3 desimal seperti hasil digitasi"""
    q = []
    for k in range(n):
        a, r = 2 * math.pi * k / n, 1 + R.uniform(-goyang, goyang)
        x, y = rx * r * math.cos(a), ry * r * math.sin(a)
        q.append([round(O[0] + cx + x * math.cos(putar) - y * math.sin(putar) - OFF[0], 3), round(O[1] + cy + x * math.sin(putar) + y * math.cos(putar) - OFF[1], 3)])
    return q


def pol(i, top, p, bot=None, **k):
    return dict({'id': i, 'name': i.upper(), 'top': top, 'bot': top - 4 if bot is None else bot, 'pts': p, 'on': True, 'src': 'digit', 'key': i}, **k)


def titik(f, top, rx=34, ry=16, n=90, cx=60, cy=62):
    o = []
    for k in range(n):
        x, y = cx + R.uniform(-rx, rx), cy + R.uniform(-ry, ry)
        o.append({'x': round(O[0] + x, 3), 'y': round(O[1] + y, 3), 'z': round(top + 0.8 * math.sin(x / 7) + 0.4 * math.cos(y / 5) + R.uniform(-0.2, 0.2), 3), 'id': 'T%d' % k, 'c': 'OB', 'f': f})
    return o


FILE = ['ACT_FK01_236-0_232_Z1.csv', 'ACT_FK02_232_228_Z1.csv', 'tanpa_rl.csv']
PTS = titik(FILE[0], 236) + titik(FILE[1], 232, 40, 20, 120) + titik(FILE[2], 228, 30, 14, 60)
PTS += [dict(PTS[0], z=None), dict(PTS[3], z=PTS[3]['z'] + 0.6)]

A = cincin(60, 62, 24, 9, 13, putar=0.3)
B = cincin(62, 63, 27, 10, 17, putar=0.35)
C = cincin(61, 60, 22, 8, 11, putar=0.2)
KECIL = [cincin(42, 55, 7, 5, 8), cincin(61, 62, 6, 5, 7), cincin(80, 70, 8, 5, 9)]
TAMPAL = cincin(78, 68, 12, 8, 12)
CEKUNG = [[round(x - OFF[0] + O[0], 3), round(y - OFF[1] + O[1], 3)] for x, y in [(30, 40), (50, 40), (50, 46), (37, 46), (37, 58), (50, 58), (50, 64), (30, 64)]]
# empat poligon atas, dua bawah: poligon ketiga menjembatani dua kelompok tetapi tidak mendapat pasangan
KOTAK = lambda x, l: [[round(q[0] + O[0] - OFF[0], 3), round(q[1] + O[1] - OFF[1], 3)] for q in [(30 + x, 50), (30 + x + l, 50), (30 + x + l, 60), (30 + x, 60)]]
KASUS = [
    ('satu', [[pol('a', 236, A)]], {}),
    ('cekung', [[pol('a', 236, CEKUNG), pol('b', 232, list(reversed(CEKUNG)))]], {}),
    ('tiga', [[pol('a', 236, A), pol('b', 232, B), pol('c', 228, C)]], {}),
    ('tiga_equi', [[pol('a', 236, A), pol('b', 232, B), pol('c', 228, C)]], {'method': 'equi', 'capPts': False}),
    ('tiga_prop', [[pol('a', 236, A), pol('b', 232, B), pol('c', 228, C)]], {'method': 'prop', 'zMode': 'idwr', 'rIdw': 4}),
    ('datar', [[pol('a', 236, A), pol('b', 232, B)]], {'zMode': 'flat'}),
    ('cabang_turun', [[pol('a', 236, B)] + [pol('k%d' % i, 232, k) for i, k in enumerate(KECIL)]], {}),
    ('cabang_naik', [[pol('k%d' % i, 236, k) for i, k in enumerate(KECIL)] + [pol('a', 232, B), pol('c', 228, C)]], {'dmax': 5}),
    ('n_m', [[pol('u1', 236, cincin(45, 60, 14, 8, 10)), pol('u2', 236, cincin(76, 64, 14, 8, 11)), pol('d1', 232, cincin(60, 62, 22, 7, 14)), pol('d2', 232, cincin(92, 66, 8, 7, 9)), pol('d3', 232, cincin(29, 58, 7, 6, 8))]], {}),
    ('tampal', [[pol('a', 236, A), pol('t', 236, TAMPAL), pol('b', 232, B)]], {}),
    ('tampal_pisah', [[pol('a', 236, A), pol('t', 236, TAMPAL), pol('b', 232, B)]], {'gab': False}),
    ('tampal_rantai', [[pol('a', 236, A), pol('t', 236, TAMPAL), pol('s', 236, cincin(92, 74, 9, 6, 9)), pol('b', 232, B)]], {}),
    ('putus', [[pol('a', 236, A), pol('c', 228, C), pol('j', 232, cincin(20, 110, 8, 6, 8))]], {'dmax': 0}),
    ('kumulatif', [[pol('l', 236, A), pol('m', 232, C)], [pol('a', 236, TAMPAL), pol('b', 232, B)]], {'kum': True}),
    ('kumulatif_sama', [[pol('l', 236, A)], [pol('a', 236, A), pol('b', 232, B)]], {'kum': True}),
    ('silang', [[pol('a', 236, [A[0], A[4], A[2], A[7], A[9]]), pol('b', 232, B)]], {}),
    ('mati', [[pol('a', 236, A, on=False), pol('b', 232, B)]], {}),
    ('kosong', [[pol('a', 236, A, on=False)]], {}),
    ('dobel', [[pol('a', 236, A), pol('t', 236, TAMPAL)]], {'gab': False}),
    ('dobel_bertingkat', [[pol('a', 236, A), pol('a2', 232, C), pol('t', 236, TAMPAL), pol('t2', 234, TAMPAL, bot=230), pol('jauh', 236, [[x + 200, y] for x, y in A])]], {'gab': False, 'dmax': 0}),
    ('jembatan', [[pol('u%d' % i, 236, KOTAK(x, l)) for i, (x, l) in enumerate([(0, 10), (12, 6), (20, 10), (35, 10)])] + [pol('d1', 232, KOTAK(8, 14)), pol('d2', 232, KOTAK(28, 14))]], {'dmax': 1}),
]
CSV = ['ID,X,Y,Z,CODE\nP1,305010.5,9107020.25,236.1,OB\nP2,305011,9107021,"236,2",OB\n', '204;305010.5;9107020.25;236.1;OB\n205;305011;9107021;236.2;OB\n', '1001,305010.5,9107020.2,236.1\n1002,305011.5,9107021.2,236.3\n',
       '305010.5,9107020.2,236.1\n305011.5,9107021.2,236.3\n', 'Point\tEasting\tNorthing\tRL\tKet\n1\t305010.5\t9107020.2\t236.1\tcrest\n2\t305012.5\t9107022.2\t\ttoe\n', '10,20,5\n11,21,6\n', 'a,1,2,3\nb,4,5,6\n', '\n\n', 'nama,utara\nx,y\n',
       '1001,2001.5,3001.5\n1002,2002.5,3002.5\n', '﻿X,Y\n1500.5,2500.5\n', 'x;y;z\r\n1,5;2,5;3,5\r\n',
       # P11: koma desimal berkutip, tanpa judul, dan kutip di tengah isian
       'X,Y,Z,KODE\n"305010,5","9107020,2","236,2","a, ""b"""\n', '305010,5;9107020,2;236,2\n305011,5;9107021,2;236,4\n', '305010,5\t9107020,2\t236,2\n', 'X,Y,Z,KODE\n1.5,2.5,3.5,pipa 4" baru\n']
NAMA = ['ACT_SO261108OB_235-5_234_Z4.csv', '235-5_234.str', 'x_1_2_3_4.csv', 'A_100_50.csv', 'tanpa.csv', 'P_12-25_10.75_x.csv', 'p_234_234.csv', '1234_1230_1226.csv', 'a_5_4', 'a_005_4_.txt']
AM = [{'id': 'b1', 'on': True, 'name': 'AM-1', 'top': 236, 'bot': 232, 'pts': [[x + OFF[0], y + OFF[1]] for x, y in A]}, {'id': 'b2', 'on': False, 'top': 236, 'bot': 232, 'pts': [[OFF[0], OFF[1]]] * 3}, {'id': 'b3', 'on': True, 'top': 232, 'bot': 228, 'pts': [[x + OFF[0], y + OFF[1]] for x, y in B]}]

AWAL = """async (D)=>{var n=1;Math.random=function(){n=(n*16807)%2147483647;return n/2147483647;};await MFB.load();
  window.__sv=function(k){var d={per:k[1].map(function(L,i){return {id:'p'+i,name:'W'+(i+1)+' uji',from:i?'2026-12-08':'',to:i?'2026-12-14':'',polys:JSON.parse(JSON.stringify(L)),par:Object.assign({snap:true},JSON.parse(JSON.stringify(k[2]))),res:null}}),cur:'',filt:{},pts:D.pts.map(function(q){return Object.assign({},q,{z:q.z===null?NaN:q.z})}),lv:{top:236,bot:232}};d.cur=d.per[d.per.length-1].id;
    BX.ui.sv=d;SV._R=null;SV._Rid='';MD.models=__md.slice();return SV.per();};
  window.__IS=function(L,t){return L.map(function(s){var o={n:s.n,vol:s.vol,area:s.area,closed:s.closed,open:s.open,dup:s.dup,top:s.top,bot:s.bot,nPoly:s.nPoly,nLv:s.nLv,polys:s.polys,nt:s.tri.length};if(t)o.tri=s.tri.flat();return o;});};
  window.__md=MD.models.slice();window.lyBench=lyBench=function(){return [236,232]};}"""
JS_BANGUN = """(K)=>K.map(function(k){var p=__sv(k);var par0=JSON.parse(JSON.stringify(SV.P(p)));SV.P(p).uni=false;var r=SV.build(p);if(r.err)return {galat:r.err};var o={par:par0,x:r.V.x.slice(),y:r.V.y.slice(),z:r.V.z.slice(),IS:__IS(r.IS,true),warn:r.warn,info:r.info,ovl:r.ovl.map(function(q){return {a:q.a,b:q.b,top:q.top,area:q.area,vol:q.vol}}),nTri:r.nTri};
  delete SV.P(p).uni;var u=SV.build(p);o.uni=u.uni;o.gab=__IS(u.IS,false);o.gabWarn=u.warn;return o;})"""
JS_HASIL = """async (K)=>{var o=[];for(const k of K){var p=__sv(k[0]);BX.ui.sgCol=k[2]||'';SV.rep={cuts:k[1],gr:k[3]||''};SV.run();while(!p.res&&!SV.msg)await new Promise(function(f){setTimeout(f,20)});await new Promise(function(f){setTimeout(f,40)});
  __out=[];SV.expDtm();await 0;await 0;await new Promise(function(f){setTimeout(f,5)});SV.expDxf();SV.expCsv();SV._repH=SV.repHitung(p);SV.repCsv();var H=SV._repH,b=__out;
  o.push({k:k,res:JSON.parse(JSON.stringify(p.res)),berkas:b,tsv:SV.repTsv(H),nB:H.nB,all:H.all,volSolid:H.volSolid,md:MD.models.slice(__md.length).map(function(m){return {name:m.name,nv:m.nv,nt:m.nt,col:m.col,svn:m.svn}})});}BX.ui.sgCol='';return o;}"""
JS_REK = """async (K)=>{var o=[];for(const k of K){var p=__sv(k.k);SV.rep={cuts:'0',gr:''};p.par.uni=k.uni;p.rek={mods:k.mods,buf:k.buf};SV.run();while(!p.res)await new Promise(function(f){setTimeout(f,20)});await new Promise(function(f){setTimeout(f,40)});
  __out=[];__al=[];SVK.hitung();while(SVK.busy)await new Promise(function(f){setTimeout(f,20)});await new Promise(function(f){setTimeout(f,20)});var R=SVK.R[p.id];if(!R||R.err){o.push({k:k,galat:R?R.err:__al[0]});continue;}SVK.csv();
  o.push({k:k,rek:JSON.parse(JSON.stringify(p.rekRes)),csv:__out[0],nama:['tg','dil','loss'].map(function(q){__out=[];SVK.ekspor(q);return __out.length?__out[0][0]:null})});}return o;}"""
JS_BANTU = """(D)=>{var N=function(v){return JSON.parse(JSON.stringify(v,function(k,x){return typeof x==='number'&&!isFinite(x)?null:x}))},p=__sv(D.k),o={};
  o.csv=D.csv.map(function(t){return N(SV.bacaCsv(t))});o.fl=D.nama.map(function(n){return SV.flParse(n)});o.files=N(SV.files());
  o.union=D.union.map(function(q){return SV.polyUnion(q[0],q[1])});o.jarak=D.union.map(function(q){return SV.dPoly(q[0],q[1])});
  o.lv=[[236,2],[232,2],[228,0.5],[228,null]].map(function(q){return SV.ptsLv(q[0],q[1]===null?NaN:q[1]).length});
  o.on=[{},{z0:'231',z1:''},{z0:'',z1:'229.5'},{off:{[D.file[0]]:1}},{fl:{[D.file[2]]:{top:236,bot:232}}}].map(function(f){BX.ui.sv.filt=f;return SV.ptsOn().length});BX.ui.sv.filt={};
  o.garis=[6,9,12,30].map(function(L){return D.file.map(function(f){return SV.outline(SV.D().pts.filter(function(q){return q.f===f}).map(function(q){return {x:q.x-offX,y:q.y-offY}}),L)})});
  var ambil=function(){return {msg:SV.msg,polys:p.polys.map(function(x){return {top:x.top,bot:x.bot,pts:x.pts,key:x.key,src:x.src,name:x.name}})}};
  o.auto=(p.polys=[],SV.auto(),ambil());amD().ptsR=SV.D().pts.map(function(q){return Object.assign({},q)});amD().bnd=D.am;
  o.atap=[false,true].map(function(s){p.polys=[];SV.dariTitikAtap(s);return ambil()});o.am=[false,true,true].map(function(s,i){if(i<2)p.polys=[];SV.dariAM(s);return ambil()});return o;}"""

if __name__ == '__main__':
    import base64
    D = {'mdl': base64.b64encode(rr.rb.mdl()).decode(), 'topo': rr.rb.topo(), 'pit': rr.rb.pit(), 'muka': rr.MUKA, 'str': rr.STR, 'dg': [], 'am': [], 'off': OFF}
    # dua badan ore fiktif di sekitar poligon; yang kedua terbalik arah segitiganya
    ORE = [['ore_a', 'geo'] + list(rr.bola(O[0] + 62, O[1] + 64, 231, 14.0)), ['ore_b', 'geo'] + [f(x) for f, x in zip((list, lambda t: [q[::-1] for q in t]), rr.bola(O[0] + 84, O[1] + 70, 233, 9.0, 8))], ['terbuka', 'geo'] + [f(x) for f, x in zip((list, lambda t: t[3:]), rr.bola(O[0] + 50, O[1] + 60, 233, 9.0, 8))]]
    D['muka'] = D['muka'] + ORE
    per = {k[0]: k for k in KASUS}
    HASIL = [[per['tiga'], '0, 0.5;1'], [per['tampal_pisah'], '0.3', 'sg'], [per['cabang_turun'], 'x', '', 'cu_pct'], [per['kumulatif'], '0'], [per['dobel'], '0']]
    REK = [{'k': per['tiga'], 'mods': ['ore_a'], 'buf': 3}, {'k': per['tiga'], 'mods': ['ore_a', 'ore_b'], 'buf': 0}, {'k': per['tampal_pisah'], 'mods': ['ore_b'], 'buf': 1.5}, {'k': per['kumulatif'], 'mods': ['badan', 'ore_b'], 'buf': 6}, {'k': per['tiga'], 'mods': ['terbuka'], 'buf': 3}, {'k': per['putus'], 'mods': ['tidak_ada'], 'buf': 3}]
    kot = lambda x, y, a, b: [[x, y], [x + a, y], [x + a, y + b], [x, y + b]]
    UN = [[A, TAMPAL], [TAMPAL, A[::-1]], [kot(0, 0, 10, 10), kot(10, 2, 5, 5)], [kot(0, 0, 10, 10), kot(2, 2, 3, 3)], [kot(0, 0, 10, 10), kot(20, 0, 3, 3)], [kot(0, 0, 10, 10), kot(0, 0, 10, 10)], [kot(0, 0, 10, 10), kot(5, 0, 10, 10)], [CEKUNG, kot(CEKUNG[0][0] + 12, CEKUNG[0][1] - 2, 5, 30)], [B, C]]
    with buka() as pg:
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        pg.evaluate(rr.AWAL)
        ev('(D)=>__pasang(D)', D)
        ev(AWAL, {'pts': PTS})
        tulis('vein/bangun_k.json', {'pts': PTS, 'ore': ORE, 'kasus': [{'nama': k[0], 'per': k[1], 'par': k[2], 'r': r} for k, r in zip(KASUS, ev(JS_BANGUN, KASUS))]})
        tulis('vein/hasil_k.json', {'hasil': ev(JS_HASIL, HASIL), 'rek': ev(JS_REK, REK)})
        d = {'k': per['satu'], 'csv': CSV, 'nama': NAMA, 'union': UN, 'file': FILE, 'am': AM}
        tulis('vein/bantu_k.json', dict(ev(JS_BANTU, d), masuk=d))
