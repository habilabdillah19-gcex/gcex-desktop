# -*- coding: utf-8 -*-
"""Kunci jawaban As-Mined: impor, komposit, lantai / atap, hitungan, register, ekspor, kunci laporan, PDF
-> data/asmined/*.json.gz. Semua data dibuat di sini (fiktif)."""
import base64, math, random
from bm_html import buka, js, tulis
from rekam_blok import mdl
from rekam_flitch import AWAL, MODEL, kotak

JAM = 1766545445000

SIAP = """window.enc=function(k,v){return typeof v==='number'&&!isFinite(v)?String(v):v};window.__c=function(o){return JSON.parse(JSON.stringify(o,enc))};
window.__b64=async function(b){if(typeof b==='string')b=new Blob([b]);var u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);return btoa(s)};
window.__tidur=function(n){return new Promise(function(r){setTimeout(r,n)})};window.__R=[];gxSimpan=window.gxSimpan=function(b,n){__R.push([n,b]);return null};
window.__ambil=async function(f){__R=[];await f();var o=[];for(var i=0;i<__R.length;i++)o.push([__R[i][0],await __b64(__R[i][1])]);return o};
window.updatePlot=updatePlot=function(){};
var _o={},_c=URL.createObjectURL;URL.createObjectURL=function(b){var u=_c.call(URL,b);_o[u]=b;return u};var _k=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){if(this.download&&_o[this.href])__R.push([this.download,_o[this.href]]);else _k.call(this)};0"""

MUAT = """async (k)=>{if(k.mdl){var u=Uint8Array.from(atob(k.mdl),function(c){return c.charCodeAt(0)}),f=new File([u],'fiktif.mdl'),H=await SA.mdlHead(f);
    BX.m=await SA.mdlRun(f,H,{lo:null,hi:null,pit:false,topo:false,keep:H.attrs.map(function(a){return a.name})},[],[],function(){},null);BX.ver++;}
  else await __pakai(k.nama,k.csv);return 0}"""

JS = """async (K)=>{var H=[];for(const k of K){
  __ui(k.u||{},k.l||{});OV.topoF={x:[],y:[]};OV.pitF={x:[],y:[]};window.collars=[];ORT=null;AM.D=null;AM.res={};AM.holes=[];AM.comps=[];delete BX.ui.am;delete BX.ui.amData;AMK.f={shift:''};
  MD.models=(k.dtm||[]).map(function(m){return {name:m.n,v:Float64Array.from(m.v),t:Uint32Array.from(m.t),nv:m.v.length/3,nt:m.t.length/3}});
  Object.assign(amU(),k.am||{});Object.assign(amR(),{auto:false},k.reg||{});amD();var h={awal:__c({am:BX.ui.am,amData:BX.ui.amData})},o=h.impor=[];
  for(const s of k.set||[]){if(s[4])amUpSet(s[0],s[4]);AM.msg='';AMUP={};amFile(s[0],s[1],new File([s[3]],s[2]));for(var t=0;t<400&&!AMUP[s[0]]&&!/kosong/.test(AM.msg);t++)await __tidur(2);await __tidur(2);o.push(__c(amD().sets[s[0]]));}
  if(k.set)h.sampel=__c({holes:AM.holes.map(function(q){return [q.id,q.path&&q.path.map(function(p){return [p.x,p.y,p.z]})]}),comps:AM.comps.map(function(q){return [q.x,q.y,q.z,q.g]}),msg:AM.msg});
  h.bnd=[];for(const s of k.bnd||[]){var n0=amBndAll().length;amBndFile([new File([s[1]],s[0])]);for(var t=0;t<400&&(t<12||/Membaca/.test(AM.bmsg));t++)await __tidur(2);h.bnd.push([amBndAll().length-n0,AM.bmsg]);}
  for(const s of k.pts||[]){amPtsFile([new File([s[1]],s[0])],s[2]);for(var t=0;t<400&&(t<12||/Membaca/.test(AM.pmsg));t++)await __tidur(2);}
  amBndAll().forEach(function(x,i){x.id='p'+i});(k.pol||[]).forEach(function(p,i){amBndAdd(p.p,p.n||('P'+i),p.o||undefined);amBndAll()[amBndAll().length-1].id='q'+i});
  (k.ed||[]).forEach(function(e){Object.assign(amBndAll()[e[0]],e[1])});if(k.kelas)h.kelas=[__c(AMN.kelasModel()),AMN.pakaiKelas(true)];
  h.sblm=__c({am:BX.ui.am,amData:BX.ui.amData});h.run=[];
  var run=function(b){var L=lyU();L.fh=+(b[0]-b[1]).toFixed(4);L.top=b[0];L.bot=b[1];LY.ix=LY.fc=null;AM.msg='';amRun(true);var r=AM.res[lyFmt(b[0])+'_'+lyFmt(b[1])];return {b:b,B:lyBench(),msg:AM.msg,jepit:__c(AM.jepit),luar:__c(AM.luarAtap),r:r&&__c({sum:r.sum,polys:r.polys,volP:r.volP,cells:r.cells.map(function(c){return [c.ix,c.iy,c.iz,c.p,c.pid,c.f,c.go,c.g,c.t,c.est,c.ns,c.kv,c.dmin,c.res]})}),st:__c(amBndAll().map(function(x){return x.st}))}};
  for(const b of k.run||[])h.run.push(run(b));
  (k.ed2||[]).forEach(function(e){Object.assign(amBndAll()[e[0]],e[1])});if(k.u2)Object.assign(BX.ui,k.u2);if(k.reg2)Object.assign(amR(),k.reg2);
  if(k.kunci){Object.assign(AMK.f,k.kunci.f);AMK.lockRows(amRegRows(),k.kunci.via);h.kunci=__c(amD().lock);if(k.kunci.reg)Object.assign(amR(),k.kunci.reg);if(k.kunci.pol){k.kunci.pol.forEach(function(p,i){amBndAdd(p,'T'+i);var A=amBndAll();A.forEach(function(x,j){if(!/^[pqt]\\d+$/.test(x.id))x.id='t'+j})});}
    h.kunci_pol=__c(amBndAll());h.run2=[];for(const b of k.kunci.run||[])h.run2.push(run(b));}
  h.sesudah=__c({am:BX.ui.am,amData:BX.ui.amData});h.info=__c(amAllInfo().map(function(I){var o=Object.assign({},I);delete o.x;delete o.st;delete o.elA;o.id=I.x.id;return o}));
  if(k.ek){h.ek={};var E={reg:amRegCsv,str:amStr,dxf:amDxf,audit:amAuditCsv,rekon:amCsv,sel:amCells,gab:am3Csv,pdf:amPdf,mdl:amMdl,lapor:AMK.csv};AMK.f=Object.assign({shift:''},k.f||{});
    for(const e of k.ek){if(e==='lay'){var P=amLyBuild();h.ek.lay=P?[[amLyName(),await __b64(lyPdf(P))]]:[];continue;}
      if(e==='tempel'){var t=null,_c=navigator.clipboard,cf=amCopyFb;amCopyFb=window.amCopyFb=function(x){t=x;return true};var w=[];try{Object.defineProperty(navigator,'clipboard',{value:{writeText:function(x){t=x;return Promise.resolve()}},configurable:true});}catch(q){}amRegCopy();await __tidur(2);amCopyFb=window.amCopyFb=cf;h.ek.tempel=t;continue;}
      h.ek[e]=await __ambil(async function(){await E[e]();await __tidur(e==='mdl'?150:e==='str'?600:15);});}}
  if(k.prd){h.prd=[];for(const p of k.prd){Object.assign(PRD.o,{kind:'bulan',from:'',to:'',grp:'tgl',prev:true,tgt:'',tgtG:'',tren:true},p);PRD.run();h.prd.push((await __ambil(PRD.csv))[0]);}}
  H.push(h);}return H;}"""

JS_GEO = """(G)=>({tampal:G.pas.map(function(q){return AMK.overlap(q[0],q[1])}),beda:G.pas.map(function(q){return AMK.diff(q[0],q[1])}),lokal:G.teks.map(function(a){return G.teks.map(function(b){return Math.sign(a.localeCompare(b))})}),nama:G.nama.map(function(n){return JSON.parse(JSON.stringify(AMN.nama(n),enc))}),
  rentang:G.rentang.map(function(f){AMK.f=f;return AMK.range()})})"""


def csv(b):
    return '\n'.join(','.join(str(v) for v in r) for r in b) + '\n'


def ling(x, y, r, n, z=None, e=0.0):
    return [[x + r * math.cos(2 * math.pi * i / n) * (1 + e * math.sin(5 * i)), y + r * math.sin(2 * math.pi * i / n) * (1 + e * math.cos(3 * i))] + ([] if z is None else [z]) for i in range(n)]


def data_kasus():
    r = random.Random(11)
    # channel: collar + assay, sebagian miring dengan survey; satu lubang tanpa assay, satu berkadar tinggi
    kol = [['HoleID', 'X', 'Y', 'Z', 'Azimuth', 'Dip']]
    asy = [['HoleID', 'From', 'To', 'AU', 'AG']]
    sur = [['HoleID', 'Depth', 'Azimuth', 'Dip']]
    for i in range(12):
        n = 'CH%02d' % i
        kol.append([n, round(1004 + 3.1 * (i % 6) + r.uniform(-1, 1), 3), round(2008 + 8.3 * (i // 6) + r.uniform(-1, 1), 3), round(103.4 + r.uniform(-0.3, 0.4), 3), 90 if i % 2 else 40, -5 if i % 3 else -60])
        if i % 4 == 0:
            sur += [[n, 0, 40, -60], [n, 2.5, 55, -50]]
        if i == 7: continue
        d = 0
        while d < 5:
            t = round(d + r.choice([0.5, 0.8, 1.0, 1.3]), 2)
            asy.append([n, d, t, '' if r.random() < 0.05 else round(max(0, r.gauss(1.4, 1.0)), 3) if i != 3 else 14.5, round(r.uniform(2, 20), 1)])
            d = t
    kol2 = [['bhid', 'East', 'North', 'RL'], ['BH1', 1010.2, 2015.1, 108], ['BH2', 1020.4, 2022.7, 108], ['CH01', 1006, 2009, 103.6]]
    asy2 = [['bhid', 'from', 'to', 'Au_ppm'], ['BH1', 0, 2, 0.4], ['BH1', 2, 4, 1.9], ['BH1', 4, 8, 0.7], ['BH2', 0, 6, 0.2], ['BH2', 6, 7.5, 2.2], ['XX', 0, 1, 9]]
    koreksi = [['HoleID', 'From', 'To', 'AU', 'Lab'], ['CH00', 0, 1.0, 3.3, 'L1'], ['CH20', 0, 1, 0.9, 'L1'], ['CH02', 0, asy[1][2], 0.5, 'L2']]
    A, B, C = kotak(1003.3, 2006.2, 1016.9, 2019.4), ling(1024, 2019, 6.3, 17, e=0.1), kotak(1030, 2004, 1044, 2016)
    z = lambda p, f: [[q[0], q[1], round(f(q[0], q[1]), 3)] for q in p]
    lantai = [['ID', 'X', 'Y', 'Z', 'Kode']] + [[i + 1, round(1001 + r.uniform(0, 30), 3), round(2004 + r.uniform(0, 24), 3), round(102 + r.uniform(-0.6, 0.5), 3), 'TOE' if i % 3 else 'CREST'] for i in range(120)]
    atap = [[i + 1, round(1001 + r.uniform(0, 30), 3), round(2004 + r.uniform(0, 24), 3), round(103.5 + r.uniform(-0.7, 0.6), 3)] for i in range(110)]
    bujur = lambda p: '\n'.join('5, %.3f, %.3f, %.3f, d' % (q[1], q[0], q[2]) for q in p + p[:1]) + '\n0, 0.000, 0.000, 0.000,\n'
    strf = 'uji,01-Jan-25,,\n0, 0.000, 0.000, 0.000,\n' + bujur(z(A, lambda x, y: 102.1)) + bujur(z(B, lambda x, y: 100.4)) + bujur(z(C, lambda x, y: 0)) + '3, 2000, 1000, 102,\n3, 2001, 1001, 102,\n0, 0.000, 0.000, 0.000,\n0, 0.000, 0.000, 0.000, END\n'
    ob = [['ID', 'X', 'Y', 'Z', 'Kode']] + [[i, '%.3f' % q[0], '%.3f' % q[1], '%.3f' % (103.4 + 0.2 * math.sin(i)), 'OB'] for i, q in enumerate(ling(1012, 2014, 7.5, 24, e=0.05))]
    silang = [['X', 'Y', 'Z'], [1000, 2000, 103], [1010, 2010, 103.2], [1010, 2000, 103], [1000, 2010, 102.9]]
    # permukaan DTM: grid miring yang tidak menutup seluruh poligon C
    nx, ny = 9, 8
    dv = [v for j in range(ny) for i in range(nx) for v in (998 + 5 * i, 2000 + 4 * j, 103.3 + 0.05 * i - 0.09 * j)]
    dt = [v for j in range(ny - 1) for i in range(nx - 1) for v in (j * nx + i, j * nx + i + 1, (j + 1) * nx + i, j * nx + i + 1, (j + 1) * nx + i + 1, (j + 1) * nx + i)]
    ch = [['ch', 'col', 'collar.csv', csv(kol)], ['ch', 'asy', 'assay.csv', csv(asy)], ['ch', 'sur', 'survey.csv', csv(sur)]]
    F, F2 = [103.5, 102], [102, 100.5]
    P = [{'p': A, 'n': 'A'}, {'p': B, 'n': 'B'}, {'p': C, 'n': 'C'}]
    ED = [[0, {'pit': 'P1', 'blk': '15', 'date': '2025-12-22', 'shift': 'DS'}], [1, {'date': '2025-12-24', 'shift': 'NS', 'ore': 'HGSF', 'dest': 'SPL', 'ket': 'cek; "ulang"'}], [2, {'date': '2025-11-30', 'dens': 2.35, 'dest': 'LAIN', 'code': 'KHUSUS 1', 'sid': 77, 'col': '#abcdef'}]]
    polos = {'floor': 'flitch', 'roof': 'flitch', 'bndZ': 'active'}
    TR = {'comp': 1, 'R': 15}
    EK = ['reg', 'tempel', 'str', 'dxf', 'audit', 'rekon', 'sel', 'gab', 'pdf', 'lay', 'lapor']
    PR = [{}, {'kind': 'minggu', 'grp': 'shift'}, {'kind': 'minggu_lalu', 'grp': 'dest', 'tgt': '1000', 'tgtG': '0,8'}, {'kind': 'bulan_lalu', 'grp': 'ore'}, {'kind': 'kustom', 'from': '2025-11-01', 'to': '2026-01-31', 'grp': 'fl', 'tgt': 900.5}, {'kind': 'kustom', 'from': '2025-11-01', 'to': '2025-12-31', 'grp': 'minggu', 'prev': False}, {'kind': 'kustom', 'grp': 'pit'}, {'kind': 'bulan', 'grp': 'none'}]
    def Q(n, l={}, **q): return dict({'n': n, 'm': 'kasar', 'l': dict({'fh': 1.5, 'top': 103.5, 'calcM': 'clip'}, **l)}, **q)
    return [
        Q('tanpa_sampel', pol=P, ed=ED, reg=dict(polos, lyAll=True), run=[F, F2], ek=EK, prd=PR),
        Q('bawaan', pol=P, ed=ED, set=ch, reg=dict(polos, pit='P1'), am=dict(period='2025-12', tc='8'), run=[F], ek=EK, prd=PR[:2]),
        Q('surpac', pol=P, set=ch, reg=polos, l={'calcM': 'surpac'}, u={'sgCol': 'SG'}, run=[F], ek=['reg', 'str', 'audit', 'pdf', 'lay']),
        Q('penuh', pol=P, ed=ED[:2], set=ch, reg=dict(polos, sep='en', sxs='', ag=''), am={'mode': 'full', 'comp': 0.7, 'R': 9, 'minS': 3, 'maxS': 6, 'nd': 3, 'c0': 0.1, 'c1': 0.9, 'a': 12}, u={'sgCol': 'SG', 'rptEl': ['CU_PPM'], 'rptElM': ''}, run=[F], ek=['reg', 'tempel', 'audit', 'rekon', 'sel', 'gab', 'pdf']),
        Q('penuh_kosong', pol=P, reg=polos, am={'mode': 'full'}, run=[F]),
        Q('kolam', set=ch + [['gc', 'col', 'bor.csv', csv(kol2)], ['gc', 'asy', 'bor_assay.csv', csv(asy2)], ['ch', 'asy', 'koreksi.csv', csv(koreksi)], ['ch', 'col', 'collar2.csv', csv(kol2), 'append'], ['ch', 'asy', 'assay.csv', csv(koreksi), 'append'], ['gc', 'asy', 'ganti.csv', csv(asy2[:4]), 'ganti'], ['gc', 'sur', 'kosong.csv', '']],
          am={'comp': 0.5, 'tc': '5', 'dipNeg': False}, pol=P[:1], reg=polos, run=[F], ek=['rekon']),
        Q('lantai', set=ch, bnd=[['batas.str', strf]], pts=[['toe.csv', csv(lantai), 'pts'], ['tanpa_judul.txt', csv(atap), 'ptsR']], reg={'floor': 'pickup', 'roof': 'pickup', 'bndZ': 'auto'}, run=[F, F2], ek=['reg', 'audit', 'rekon', 'sel', 'pdf', 'lapor'], f={'date': '2025-12-24', 'mode': 'bulan'}),
        Q('rata', bnd=[['batas.str', strf]], pts=[['toe.csv', csv(lantai), 'pts'], ['atap.csv', csv(atap), 'ptsR']], reg={'floor': 'pickup', 'flDn': 0.4, 'flUp': '0.3', 'flBuf': 0, 'flCode': 'toe', 'roof': 'flat', 'rfStat': 'mean', 'rfUp': 0.2, 'rfBuf': 1, 'bndZ': 'active'}, l={'calcM': 'surpac'}, run=[F]),
        Q('ob', bnd=[['ACT_SO251221OB_103-5_102_Z3.csv', csv(ob)], ['ACT_SO251221OB_103-5_102_Z3.csv', csv(ob)], ['silang.csv', csv(silang)], ['dua.csv', csv(silang[:3])]], pts=[['toe.csv', csv(lantai), 'pts']], run=[F], ek=['reg', 'lapor', 'str'], f={'date': '2025-12-21'}),
        Q('dtm', pol=P, reg={'floor': 'flitch', 'roof': 'dtm', 'rfModel': 'atap fiktif', 'bndZ': 'active'}, dtm=[{'n': 'atap fiktif', 'v': dv, 't': dt}], run=[F], ek=['reg']),
        Q('basi', pol=P, ed=ED, reg=polos, run=[F], ed2=[[0, {'on': False}], [1, {'print': False}]], u2={'sg': 2.9}, reg2={'lyAll': True, 'lyPit': True, 'tpl': '{PIT}-{TOP}/{BOT} {DATE}{SHIFT}_{SID}_{ORE}{ORE}', 'cls': [{'m': 'HG', 'lo': '0.9', 'hi': '', 'n': 17, 'c': '#ff1a1a'}], 'dst': [{'o': 'HG?F', 'd': 'ROM', 'l': '', 'j': ''}, {'o': '*', 'd': 'X', 'l': 'Lain', 'j': 'Z'}]}, ek=['reg', 'str', 'dxf', 'audit', 'lay']),
        Q('kunci_surpac', pol=P[:1], ed=[[0, {'date': '2025-12-24'}]], reg=dict(polos, floor='pickup'), l={'calcM': 'surpac'}, run=[F], kunci={'f': {'date': '2025-12-24', 'mode': 'hari', 'shift': 'DS'}, 'via': 'x', 'pol': [kotak(1003, 2006, 1017, 2019.5)], 'run': [F]}, ek=['lapor'], f={'date': '2025-12-24', 'mode': 'rentang', 'date2': '2025-12-25'}),
        Q('kunci', pol=P[:2], set=ch, ed=[[0, {'date': '2025-12-24', 'shift': 'DS'}], [1, {'date': '2025-12-24', 'shift': 'NS'}]], reg=polos, run=[F], kunci={'f': {'date': '2025-12-24', 'mode': 'hari', 'shift': ''}, 'via': 'disalin ke Excel', 'reg': {'date': '2025-12-24', 'shift': 'DS', 'tpl': '{ORE}-{RL}'}, 'pol': [kotak(1012, 2010, 1030, 2017), kotak(1005, 2008, 1010, 2012), kotak(1000, 2000, 1040, 2030)], 'run': [F]}, u2={'sg': 2.9}, ek=['reg', 'lapor', 'rekon', 'sel'], f={'date': '2025-12-24', 'mode': 'minggu', 'shift': 'DS'}),
        Q('tanpa_sg', m='tanpa_sg', pol=[{'p': kotak(1002, 2003, 1015, 2012)}, {'p': kotak(995, 1995, 1003, 2004), 'n': 'tepi'}], set=ch, reg=polos, run=[F], ek=['reg', 'audit', 'rekon', 'pdf', 'lay'], l={'mode': 'one', 'calcM': 'surpac'}),
        Q('pecah', m='pecah', pol=P, ed=ED, set=ch, reg=dict(polos, lyTopo=True), run=[F], ek=['reg', 'sel', 'gab', 'lay'], l={'mode': 'each', 'paper': 'A3'}),
        Q('mdl', m='mdl', l={'fh': 10, 'top': 240}, pol=[{'p': kotak(5020.5, 7030.25, 5071, 7078)}, {'p': ling(5080, 7060, 14, 9)}, {'p': kotak(4990, 6990, 5010, 7012), 'n': 'luar'}], reg=polos, kelas=True, am={'attr': 'au'}, run=[[230, 220], [240, 230]], ek=['mdl', 'gab', 'reg', 'audit', 'lay']),
    ]


if __name__ == '__main__':
    K = data_kasus()
    b = base64.b64encode(mdl()).decode()
    H = []
    with buka() as pg:
        pg.evaluate(AWAL)
        pg.evaluate(SIAP)
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        for m in dict.fromkeys(k['m'] for k in K):
            ev(MUAT, {'mdl': b} if m == 'mdl' else {'nama': m, 'csv': MODEL[m]})
            L = [k for k in K if k['m'] == m]
            H += [dict(k, k=h) for k, h in zip(L, ev(JS, L))]
        r = random.Random(5)
        acak = lambda: ling(r.uniform(0, 12), r.uniform(0, 12), r.uniform(2, 9), r.randrange(3, 14), e=0.15)
        pas = [[acak(), acak()] for _ in range(40)] + [[kotak(0, 0, 10, 10), q] for q in (kotak(10, 0, 20, 10), kotak(5, 0, 15, 10), kotak(2, 2, 4, 4), kotak(0, 0, 10, 10), kotak(-1, 4, 11, 6), kotak(-5, -5, 15, 15), kotak(3, 0, 5, 4)[::-1])]
        G = {'pas': pas, 'teks': ['P1_103.5_15', 'P1_103.5_2', 'p1_103.5_15', 'P1-103', 'P1 103', 'KHUSUS 1', 'khusus 1', '', 'P10', 'P1', 'a.b', 'a_b', 'aB', 'Ab', '9', '10', 'z/1', '(tanpa)', 'P1_103.5_15_2'],
             'nama': ['ACT_SO261106OB_272-5_271_Z3.csv', 'batas_103-5_102.csv', 'x.csv', 'SO251301_1.csv', '12_10.csv', 'PIT_Z4_251224.str', 'ACT_SO261106_300_290_NORTH.csv'],
             'rentang': [{'date': d, 'date2': e, 'mode': m} for d, e in (('2025-12-24', ''), ('2025-12-31', '2026-02-02'), ('2025-12-28', '2025-12-01'), ('2024-02-29', ''), ('', '')) for m in ('hari', 'minggu', 'bulan', 'rentang')]}
        g = ev(JS_GEO, G)
        print([[k['n'], [len((q['r'] or {}).get('cells', [])) for q in k['k']['run']]] for k in H])
        tulis('asmined/asmined_k.json', {'jam': JAM, 'q': H})
        tulis('asmined/geo_k.json', dict(G, k=g))
