# -*- coding: utf-8 -*-
"""Perbaikan P11 (docs/PANDUAN_INSTALL.md bagian 414, butir B1-B14), disetujui pemilik 30 Des 2026. Data sintetis dibuat di sini.
Pakai: python tools/uji/uji_p11.py [index.html]   (bawaan app/index.html; 0 = semua LULUS, 1 = ada GAGAL)
Tiap butir punya kasus yang GAGAL pada aplikasi 0.24.129 dan LULUS sesudahnya. Kasus "tetap" menjaga perilaku yang tidak boleh berubah.
K1-K3 (bagian 416): tiga keputusan pemilik 26 Des 2026 yang sebelumnya hanya ada di native; GAGAL pada 0.24.132."""
import base64, csv, functools, http.server, math, re, shutil, sys, tempfile, threading
from pathlib import Path
from playwright.sync_api import sync_playwright

AKAR = Path(__file__).resolve().parents[2]
HTML = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else AKAR / 'app' / 'index.html'
gagal = []


def cek(nama, ok, info=''):
    print(('  LULUS ' if ok else '  GAGAL ') + nama + ('' if ok else '  -> ' + str(info)[:600]), flush=True)
    if not ok: gagal.append(nama)


def dekat(a, b, t=1e-6):
    return isinstance(a, (int, float)) and abs(a - b) <= t * max(1, abs(b))


class Diam(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass


# model 24 x 16 x 3 blok @ 5 x 5 x 2,5 m, SG 2; AU = 2 di barat x < 60 dan 4 di timur; di utara y >= 40 separuh blok tanpa AU
def model():
    r = ['XC,YC,ZC,XINC,YINC,ZINC,AU,CU_PPM,SG']
    for k in range(3):
        for j in range(16):
            for i in range(24):
                au = 2 if i < 12 else 4
                if j >= 8 and i % 2: au = ''
                r.append('%.2f,%.2f,%.2f,5,5,2.5,%s,%g,2' % (504002.5 + 5 * i, 9011002.5 + 5 * j, 101.25 + 2.5 * k, au, 300 + 10 * i))
    return '\n'.join(r) + '\n'


SIAP = """async (csv)=>{window.alert=function(t){(window.__al=window.__al||[]).push(String(t))};window.confirm=function(){return true};
  window.__R=[];var _o={},_c=URL.createObjectURL;URL.createObjectURL=function(b){var u=_c.call(URL,b);_o[u]=b;return u};var _k=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){if(this.download&&_o[this.href])__R.push([this.download,_o[this.href]]);else _k.call(this)};gxSimpan=window.gxSimpan=function(b,n){__R.push([n,b]);return true};window.__isi=async function(){var q=__R.pop();if(!q)return '';return typeof q[1]==='string'?q[1]:await q[1].text()};
  window.__tidur=function(n){return new Promise(function(r){setTimeout(r,n)})};
  var R=await SA.readBMcsv0(new File([csv],'uji.csv')),c=SA.bmAuto(R,'uji');BX.m=SA.buildBM(R,c);BX.ver++;BX.ui=bxDefUI(BX.m);BX.sc={};LY.ix=LY.fc=null;LY.lay=null;DB.cn=null;DG.S=[];DB.pick={};DB.undo=null;BX.ui.sgCol='SG';
  window.__blok=function(L,o){DG.S=L.map(function(q,i){return Object.assign({no:q.no||17,id:'u'+i,d:q.d||'HG',closed:true,col:'#ff1a1a',vis:true,pts:q.p.map(function(p){return[p[0]+504000-offX,p[1]+9011000-offY,q.z||103.75]}),pl:{m:'H',pos:q.z||103.75,thick:2.5}},
     q.db===0?{}:{db:{top:q.top||105,bot:q.bot||102.5,zs:q.z||103.75}},q.x||{})});LY.ix=LY.fc=null;var L2=lyU();Object.assign(L2,{fh:2.5,top:105,bot:102.5,mode:'one',sum:true},o||{});lyApply();};
  window.__teks=function(P){return P.map(function(h){return h.ops.filter(function(o){return o.t==='text'}).map(function(o){return String(o.txt)})})};return [BX.m.n,Object.keys(BX.m.num)];}"""
K = lambda x0, y0, x1, y1: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def angka(s):
    return float(str(s).replace(',', ''))


def kolom(csv, nama):
    L = [q for q in csv.lstrip('\ufeff').splitlines() if q]; i = L[0].split(',').index(nama); return [q.split(',')[i] for q in L[1:]]


def dig_block(pg):
    # A: barat selatan, 40 blok berkadar 2 (5.000 t); B: utara, 40 blok, separuh berkadar: 20 kolom kadar -> ton berkadar 2.500
    A, B = dict(p=K(0, 0, 50, 20)), dict(p=K(60, 40, 110, 60), d='LG')
    pg.evaluate("(L)=>__blok(L)", [A, B])
    csv = pg.evaluate("async ()=>{lyCsv();return await __isi()}"); t = [angka(v) for v in kolom(csv, 'Ton')]; mt = [angka(v) for v in kolom(csv, 'Metal_AU_g')]
    cek('B1 metal CSV dig block: ton berkadar x kadar (5.000 t x 2; 2.500 dari 5.000 t x 4)', t == [5000, 5000] and dekat(mt[0], 10000) and dekat(mt[1], 10000), (t, mt))
    r = pg.evaluate("""()=>{var it=lyItems(),S=lyDestSum(it),c=flCalc(flGroups().filter(function(g){return Math.abs(g.top-105)<1e-6})[0]),T=[];Object.keys(S).forEach(function(k){T.push([S[k].m,S[k].w==null?S[k].t:S[k].w])});
      return {tuj:T.reduce(function(a,q){return[a[0]+q[0],a[1]+q[1]]},[0,0]),fl:[c.m,c.w==null?c.t:c.w],hal:__teks(lyBuild())}}""")
    cek('B2 kadar gabungan per tujuan = 20.000 / 7.500 = 2,667 (dulu 3,000)', dekat(r['tuj'][0] / r['tuj'][1], 20000 / 7500), r['tuj'])
    cek('B2 kadar gabungan per flitch = 2,667', dekat(r['fl'][0] / r['fl'][1], 20000 / 7500), r['fl'])
    peta = r['hal'][0]; cek('B2 baris TOTAL di halaman peta memuat 2.67', any('TOTAL' in q for q in peta) and '2.67' in ' '.join(peta) and '3.00' not in ' '.join(peta), [q for q in peta if '2.67' in q or '3.00' in q or 'TOTAL' in q])
    # B3: 72 dig block, ringkasan A4
    L = [dict(p=K(1 + 9 * (i % 12), 1 + 9 * (i // 12), 9 + 9 * (i % 12), 9 + 9 * (i // 12)), d=['LG', 'HG', 'MG'][i % 3]) for i in range(72)]
    H = pg.evaluate("(L)=>{__blok(L,{paper:'A4'});return [__teks(lyBuild()).slice(1),lyItems().map(function(o){return o.name})]}", L); sem = [x for h in H[0] for x in h]
    hil = [n for n in H[1] if n not in sem]
    cek('B3 ringkasan PDF A4 memuat ke-72 dig block dan TOTAL (%d halaman)' % len(H[0]), not hil and any(x.startswith('TOTAL') for x in sem) and len(H[0]) > 1, (len(hil), len(H[0]), sem[-12:]))
    H = pg.evaluate("(L)=>{__blok(L,{paper:'A4'});return __teks(lyBuild()).slice(1)}", L[:20])
    cek('B3 tetap: 20 dig block = satu halaman ringkasan, tanpa nomor halaman', len(H) == 1 and not any('Halaman ringkasan' in x for x in H[0]), len(H))
    # B4: satuan
    r = pg.evaluate("""(L)=>{__blok(L);BX.ui.attr='CU_PPM';BX.ui.rptEl=[];LY.ix=LY.fc=null;var a=__teks(lyBuild())[0].filter(function(x){return / Ton @ /.test(x)});BX.ui.attr='AU';LY.ix=LY.fc=null;var b=__teks(lyBuild())[0].filter(function(x){return / Ton @ /.test(x)});return [a,b]}""", [A])
    cek('B4 label dig block di PDF memakai satuan unsurnya (ppm)', len(r[0]) == 1 and ' ppm' in r[0][0] and 'g/t' not in r[0][0], r[0])
    cek('B4 tetap: AU memakai g/t', len(r[1]) == 1 and '2.00 g/t' in r[1][0], r[1])
    # B5
    r = pg.evaluate("""async (L)=>{__blok(L);flCsvAll();return await __isi()}""", [dict(p=K(0, 0, 20, 20), d='A,B "x"', x={'dest': 'ROM, utara'}), dict(p=K(30, 0, 50, 20), z=103.75), dict(p=K(60, 0, 80, 20), z=102.5, db=0, x={'pl': {'m': 'H', 'pos': 103.75, 'thick': 2.5}})])
    import csv as _c
    R = list(_c.reader(r.lstrip('\ufeff').splitlines()))
    cek('B5 rekap semua flitch: koma dan kutip tidak menggeser kolom', all(len(q) == len(R[0]) for q in R) and any('A,B "x"' in q and 'ROM, utara' in q for q in R), R)
    r = pg.evaluate("""async (L)=>{__blok(L);var g=flGroups();flCsvAll();return [await __isi(),g.map(function(q){return[q.top,q.bot,q.db.length,flCalc(q)?flCalc(q).it.length:0]})]}""",
                    [dict(p=K(0, 0, 20, 20)), dict(p=K(30, 0, 50, 20), top=106, bot=102, z=104, x={'pl': {'m': 'H', 'pos': 104, 'thick': 4}}), dict(p=K(60, 0, 80, 20), db=0)])
    R = list(_c.reader(r[0].lstrip('\ufeff').splitlines()))
    cek('B5 string tanpa tanda flitch dihitung sekali di rekap (3 string = 3 baris)', len(R) == 4 and sum(q[3] for q in r[1]) > 3, (r, len(R)))
    # B6
    r = pg.evaluate("async ()=>{var b=lyPdf([{W:297,H:210,scale:0,ops:[{t:'text',x:10,y:10,s:4,txt:'AU \\u2265 2 \\u2264 5',col:'#000000',font:'H'}]}]);return await new Blob([b]).text()}")
    cek('B6 tanda "lebih besar sama dengan" di PDF ditulis >=', 'AU >= 2 <= 5' in r, [q for q in r.splitlines() if 'AU' in q])


def spasial(pg):
    # permukaan z = 100 + 0,1 y; garisnya sejajar penampang yang dipakai
    str_ = 'topo_uji,30-Dec-26,,\n0, 0.000, 0.000, 0.000,\n' + ''.join(''.join('1, %.3f, %.3f, %.3f,\n' % (9011000 + 10 * j, 504000 + 10 * i, 100 + j) for i in range(13)) + '0, 0.000, 0.000, 0.000,\n' for j in range(9)) + '0, 0.000, 0.000, 0.000, END\n'
    r = pg.evaluate("""async (t)=>{await SA.spMasuk('topo','ganti',[new File([t],'topo uji.str')]);await SA.spMasuk('pit','ganti',[new File([t],'pit uji.str')]);__blok([{p:[[0,0],[50,0],[50,20],[0,20]]}]);
      var a=__teks(lyBuild())[0].filter(function(x){return /topo uji|Sumber data/.test(x)});return {a:a,D:FP.dataText().indexOf('topo uji.str')>=0}}""", str_)
    cek('B7 "Sumber data" di kop PDF memuat berkas topografi dan pit', 'topo uji.str' in ' '.join(r['a']) and 'pit uji.str' in ' '.join(r['a']), r)
    cek('B7 nama berkas ikut tersimpan di data project', r['D'], r)
    # B9: bidang y = 9011045 sejajar garis topografi; elevasinya 104,5 di seluruh lebar
    r = pg.evaluate("""()=>{var y=9011045-offY,g={m:'Y',n:[0,1,0],c:[0,0,0],u:[1,0,0],w:[0,0,1]},o=OV.topoF;if(typeof profilTin==='undefined')return {n:profile(o,g,y,null).x.length};
      var f=function(K2){var p=profilTin(o,g,y,K2),L=0,z=[],x=[];for(var i=0;i<p.x.length;i+=3){L+=Math.hypot(p.x[i+1]-p.x[i],p.y[i+1]-p.y[i]);z.push(p.z[i],p.z[i+1]);x.push(p.x[i]+offX,p.x[i+1]+offX);}return {n:p.x.length,L:L,z:[Math.min.apply(null,z),Math.max.apply(null,z)],x:[Math.min.apply(null,x),Math.max.apply(null,x)]}};return Object.assign(f(null),{k:f([504020-offX,504050-offX])});}""")
    cek('B9 profil topografi dari permukaan: 120 m, elevasi 104,5 (dulu tidak ada garis)', r['n'] > 0 and dekat(r.get('L'), 120, 1e-3) and all(dekat(v, 104.5, 1e-4) for v in r['z']), r)
    cek('B9 batas panjang penampang dipotong tepat (30 m)', r['n'] > 0 and dekat(r['k']['L'], 30, 1e-3) and dekat(r['k']['x'][0], 504020, 1e-6), r)
    r = pg.evaluate("""()=>{var S=document.getElementById('sMode');S.value='P';var I=function(k,v){document.getElementById(k).value=v};I('p1e',504000);I('p1n',9011045);I('p2e',504120);I('p2n',9011045);I('dipS',90);if(VIEW2D)toggle2D();modeChanged();var q=document.getElementById('pos');q.min=-1e5;q.max=1e5;I('pos',0);document.getElementById('showProf').checked=true;document.getElementById('ovCrop').checked=false;updatePlot();var t=document.getElementById('plotDiv').data.filter(function(q){return /Profil topo|Pit di sayatan/.test(q.name||'')});var g=secGeom();return [g.m,g.n,t.map(function(q){return[q.name,q.mode,q.x.length]})]}""")
    cek('B9 garis profil topografi dan pit tampil di penampang 3D', len(r[2]) == 2 and all(q[1] == 'lines' and q[2] > 3 for q in r[2]), r)


def kotak_lubang():
    luar, lub = K(10, 10, 50, 50), [[20, 20], [20, 40], [40, 40], [40, 20]]
    return [luar[0]] + lub + [lub[0]] + luar          # luar[0] -> lubang -> kembali lewat jembatan yang sama


def periksa(pg):
    qc = "(L)=>{__blok(L);GCO.qcRun(true);var T=GCO.qc.t.filter(function(x){return /memotong/i.test(x.apa)});GCO.qcClose();return T.length}"
    cek('B8 dig block berlubang (tersambung jembatan) tidak dilaporkan memotong dirinya', pg.evaluate(qc, [dict(p=kotak_lubang())]) == 0)
    cek('B8 tetap: angka delapan dilaporkan', pg.evaluate(qc, [dict(p=[[0, 0], [40, 40], [40, 0], [0, 40]])]) == 1)
    lub = [[20, 20], [20, 60], [40, 60], [40, 20]]; luar = K(10, 10, 50, 50)
    cek('B8 tetap: lubang yang menembus garis luar dilaporkan', pg.evaluate(qc, [dict(p=[luar[0]] + lub + [lub[0]] + luar)]) == 1)
    cek('B8 tetap: dua belah ketupat bersilang di satu titik (angka delapan bertitik) dilaporkan', pg.evaluate(qc, [dict(p=[[0, 0], [20, 20], [40, 40], [40, 0], [20, 20], [0, 40]])]) == 1)


AM = """async ()=>{await __tidur(0);AM.D=null;AM.res={};delete BX.ui.am;delete BX.ui.amData;AMK.f={shift:'',date:'',_init:1};__blok([]);amRSet('auto',false);amR().auto=false;
  var R=function(x,y){return [[x+504000,y+9011000,102.5],[x+504020,y+9011000,102.5],[x+504020,y+9011020,102.5],[x+504000,y+9011020,102.5]]},t=function(n,x,y,d){amBndAdd(R(x,y),n,{top:105,bot:102.5,date:d});var L=amBndAll();var q=L[L.length-1];q.shift='DS';q.pit='UJI';return q};
  window.__A=t('A',0,0,'2026-11-01');window.__B=t('B',25,0,'2026-11-02');amR().tpl='{PIT}-{ORE}-{DDMM}';amRun(true);await __tidur(50);
  window.__kode=function(){return amAllInfo().map(function(I){return [I.x.name,I.code,I.ore,I.dest]})};return {k:__kode(),st:amBndAll().map(function(x){return x.st&&x.st.t}),msg:AM.msg}}"""


def asmined(pg):
    a = pg.evaluate(AM); cek('as-mined: dua poligon terhitung', all(a['st']) and len(a['k']) == 2, a)
    r = pg.evaluate("""()=>{AMK.lock('2026-11-01','DS');var a=__kode();amR().tpl='BARU_{PIT}_{ORE}';var b=__kode();
      var P=JSON.parse(JSON.stringify(amBndAll()));__B.code=b[0][1];var c=__kode();__B.code='';AMK.unlock('2026-11-01','DS');return {a:a,b:b,c:c,d:__kode(),P:P.map(function(x){return x.bk||null})}}""")
    cek('B10 kode poligon terkunci tidak ikut berubah saat templat kode diganti', r['a'][0] == r['b'][0] and r['b'][1][1].startswith('BARU_'), (r['a'], r['b']))
    cek('B10 poligon lain yang berkode sama mengalah (diberi akhiran), poligon terkunci tetap', r['c'][0] == r['a'][0] and r['c'][1][1] == r['a'][0][1] + '_2', r['c'])
    cek('B10 sesudah kunci dibuka, kode mengikuti templat lagi', r['d'][0][1].startswith('BARU_'), r['d'])
    r = pg.evaluate("""()=>{__A.ore='LGTR';AMK.lock('2026-11-01','DS');amAllInfo();var I=amAllInfo().filter(function(q){return q.x===__A})[0],h=[I.ore,I.ox,I.cls,I.jenis,I.dest];AMK.unlock('2026-11-01','DS');__A.ore='';amAllInfo();return h}""")
    cek('B10 poligon terkunci berakhiran TR: kelas LG, oksidasi TR, tujuan ROM', r == ['LGTR', 'TR', 'LG', 'TR-LG', 'ROM'], r)
    # B11: workbook menolak kode poligon A
    r = pg.evaluate("""async ()=>{amR().tpl='{PIT}-{DDMM}-{BLOCK}';__A.blk='1';__B.blk='2';__B.date='2026-11-01';AMK.f={date:'2026-11-01',shift:'',_init:1};var K=__kode();
      var hasil={ok:true,mapping:[],sheet:'S',added:1,rows:[{code:K[1][1],row:9,action:'baru'}],skipped:[{code:K[0][1],reason:'sudah ada'}]};AM.xl={plan:{added:1,updated:0,sheet:'S',mapping:[],rows:[],skipped:[]}};amR().xlPath='C:/uji.xlsx';
      window.gcexDesktop={api:async function(){return hasil}};await amXlSend();await __tidur(20);delete window.gcexDesktop;return [AMK.isLk(__A),AMK.isLk(__B)]}""")
    cek('B11 kirim ke Excel: hanya baris yang ditulis yang terkunci (A dilewati, B ditulis)', r == [False, True], r)
    # B4 as-mined, B3 as-mined, B12
    r = pg.evaluate("""async ()=>{BX.ui.rptU={AU:'ppm'};amPanel();await __tidur(30);var e=document.querySelector('#amWrap,#amBody,#bxAM,#tabAM')||document.body,t=document.body.innerText;var p=[].slice.call(document.querySelectorAll('.amrs,.amt,.hint,.amfl,div')).map(function(x){return x.childNodes.length<14?x.textContent:''}).filter(function(x){return / t @ |t<\\/b> @|\\d t @/.test(x)&&x.length<200&&/ppm|g\\/t/.test(x)});delete BX.ui.rptU;amPanel();return p}""")
    cek('B4 panel as-mined memakai satuan unsurnya', len(r) > 0 and all('g/t' not in q for q in r), r[:6])
    r = pg.evaluate("""async ()=>{for(var i=0;i<60;i++){amBndAdd([[504001+1.9*(i%12)*4,9011030+9*Math.floor(i/12),102.5],[504007+1.9*(i%12)*4,9011030+9*Math.floor(i/12),102.5],[504007+1.9*(i%12)*4,9011037+9*Math.floor(i/12),102.5],[504001+1.9*(i%12)*4,9011037+9*Math.floor(i/12),102.5]],'P'+i,{top:105,bot:102.5,date:'2026-11-03'});var L=amBndAll(),q=L[L.length-1];q.shift='NS';q.pit='UJI';q.blk='P'+i;}
      amRun(true);await __tidur(50);var L2=lyU();L2.sum=true;L2.paper='A4';var P=amLyBuild(),T=__teks(P).slice(1);return {h:T,k:__kode().map(function(q){return q[1]})}}""")
    sem = [x for h in r['h'] for x in h]; hil = [k for k in r['k'] if k not in sem]
    cek('B3 register as-mined A4 memuat ke-62 poligon dan TOTAL (%d halaman)' % len(r['h']), not hil and any(x.startswith('TOTAL') for x in sem) and len(r['h']) > 1, (len(hil), hil[:3], sem[-14:]))
    # B12: model resmi dari .mdl fiktif; poligon sebagian di luar model sehingga ada sel tanpa kode kategori
    sys.path.insert(0, str(AKAR / 'blockmodel-rs' / 'alat')); from rekam_blok import mdl
    r = pg.evaluate("""async (q)=>{var u=Uint8Array.from(atob(q),function(c){return c.charCodeAt(0)}),f=new File([u],'fiktif.mdl'),H=await SA.mdlHead(f);
      BX.m=await SA.mdlRun(f,H,{lo:null,hi:null,pit:false,topo:false,keep:H.attrs.map(function(a){return a.name})},[],[],function(){},null);BX.ver++;BX.ui=bxDefUI(BX.m);BX.sc={};LY.lay=null;LY.ix=LY.fc=null;DG.S=[];AM.D=null;AM.res={};
      amR().auto=false;amU().attr='au';amBndAdd([[4990,6990,220],[5030,6990,220],[5030,7030,220],[4990,7030,220]],'L',{top:230,bot:220,date:'2026-11-01'});var L2=lyU();L2.fh=10;L2.top=230;L2.bot=220;lyApply();amRun(true);await __tidur(50);
      __R=[];await amMdl();await __tidur(200);var b=__R.pop();if(!b)return {msg:AM.msg,al:window.__al};b=b[1] instanceof Blob?b[1]:new Blob([b[1]]);var t=await b.text();return {uk:b.size,und:t.indexOf('undefined'),none:t.indexOf('NONE')}}""", base64.b64encode(mdl()).decode())
    cek('B12 .mdl as-mined tidak memuat teks "undefined", sel tanpa kode memakai nilai bawaan', r.get('uk', 0) > 500 and r['und'] < 0, r)


def titik(pg):
    r = pg.evaluate("""(T)=>T.map(function(t){return SV.bacaCsv(t).map(function(q){return [q.x,q.y,q.z,q.id,q.c]})})""", [
        'ID,X,Y,Z,KODE\n1,"504000,5","9011000,25","236,2",ATAP\n', '504000,5;9011000,25;236,2;ATAP\n504001,5;9011001,25;236,4;ATAP\n',
        'ID;X;Y;Z\n1;504000,5;9011000,25;236,2\n', '1,504000.5,9011000.25,236.2,OB\n', '1,504000.5,9011000.25,236.2,pipa 5" baja\n', '1,504000.5,9011000.25,236.2,"dinding, atas"\n'])
    cek('B13 titik atap CSV "236,2" (berkutip, dipisah koma) terbaca 236,2', r[0] == [[504000.5, 9011000.25, 236.2, '1', 'ATAP']], r[0])
    cek('B13 berkas titik koma tanpa judul dengan koma desimal terbaca benar', r[1] == [[504000.5, 9011000.25, 236.2, '', 'ATAP'], [504001.5, 9011001.25, 236.4, '', 'ATAP']], r[1])
    cek('B13 tetap: titik koma berjudul, koma biasa, tanda inci di keterangan', [q[0][:3] for q in r[2:5]] == [[504000.5, 9011000.25, 236.2]] * 3 and r[4][0][4] == 'pipa 5" baja', r[2:5])
    cek('B13 keterangan berkutip yang memuat koma utuh', r[5][0][4] == 'dinding, atas', r[5])
    survey(pg)


def survey(pg):
    baca = """async (a)=>{var p=SA.readSurvey(new File([a.t],'titik uji.csv')),d=null;for(var i=0;i<40&&!d;i++){await new Promise(function(r){setTimeout(r,25)});d=document.getElementById('gxKolom');if(i>12&&!d)break;}
      var h={dlg:!!d};if(d){var S=d.querySelectorAll('select');h.pil=[].map.call(S,function(s){return [].map.call(s.options,function(o){return o.textContent})});if(a.batal)d.querySelector('[data-x]').click();else{(a.pakai||[]).forEach(function(v,k){S[k].selectedIndex=v});d.querySelector('[data-ok]').click();}}
      try{var P=await p;h.x=Array.from(P.x);h.y=Array.from(P.y);h.z=Array.from(P.z);h.cats=P.cats;h.cv=P.cats.map(function(c){return P.cv[c]});h.note=P.note||'';}catch(e){h.galat=e.message}h.sisa=!!document.getElementById('gxKolom');return h}"""
    x0, y0 = pg.evaluate("()=>[offX,offY]"); b = lambda k, *q: ','.join([str(k), '%.1f' % (x0 + k), '%.1f' % (y0 + k)] + [str(v) for v in q])
    t = 'ID,X,Y,Z,KODE,KODE\n' + '\n'.join(b(k, 100 + k, 'TOE' if k % 2 else 'CREST', 'A' if k < 5 else 'B') for k in range(1, 9))
    r = pg.evaluate(baca, {'t': t})
    cek('B14 dua kolom KODE: keduanya bisa dipilih dan berisi datanya sendiri', r.get('cats') == ['KODE', 'KODE (2)'] and r['cv'][1] == ['A'] * 4 + ['B'] * 4 and r['cv'][0][0] == 'TOE' and not r['dlg'], r)
    t = 'ID,X,Y,Z,Z,KODE\n' + '\n'.join(b(k, 0, 100 + k, 'TOE') for k in range(1, 9))
    r = pg.evaluate(baca, {'t': t, 'pakai': [1]})
    cek('B14 dua kolom Z: pengguna diminta memilih, kolom pilihannya dipakai', r['dlg'] and r.get('z') == [100 + k for k in range(1, 9)] and not r['sisa'], r)
    r = pg.evaluate(baca, {'t': t, 'batal': 1}); cek('B14 dialog bisa dibatalkan, titik tidak masuk', 'dibatalkan' in r.get('galat', '') and not r['sisa'], r)
    t = 'ID,X,Y,Z,KODE\n' + '\n'.join(b(k, 100 + k, 'TOE') for k in range(1, 9)); r = pg.evaluate(baca, {'t': t})
    cek('B14 tetap: berkas biasa langsung terbaca tanpa dialog', not r['dlg'] and r.get('cats') == ['KODE'] and len(r['x']) == 8 and r['note'] == '', r)


# K1: model yang sama, sekali sejajar utara dan sekali diputar terhadap sudut minimumnya; poligonnya ikut diputar
ROT = """async (a)=>{var R=await SA.readBMcsv0(new File([a.csv],'rot.csv')),B=function(b){var c=SA.bmAuto(R,'rot');if(b!==null)c.rot={b:b,mode:'lokal'};return SA.buildBM(R,c)},O=[504000,9011000],al=window.__al=[],o={};
  var pasang=function(m,cara){BX.m=m;BX.ver++;BX.ui=bxDefUI(m);BX.sc={};LY.ix=LY.fc=null;LY.lay=null;DB.cn=null;DB.msg='';DG.S=[];BX.ui.sgCol='SG';Object.assign(lyU(),{fh:2.5,top:105,bot:102.5,calcM:cara});lyApply();Object.assign(dbU(),{wOn:false,dbMode:'cls'})};
  var pu=function(m){return function(p){var x=p[0]-O[0],y=p[1]-O[1],r=m.rot;return r?[O[0]+x*r.ex[0]+y*r.ey[0],O[1]+x*r.ex[1]+y*r.ey[1]]:p}};
  var hit=function(m,cara){pasang(m,cara);var P=pu(m),h={t:[]};a.pol.forEach(function(q){var p=q.p.map(P),ex=(q.x||[]).map(function(e){e=e.map(P);return {p:e,b:lyBB(e),a:lyArea(e)}}),t=lyTon(p,lyZs(),ex);h.t.push(t?[t.v,t.t,t.grade,t.cov]:null)});
    dbAuto();h.msg=DB.msg;h.s=DG.S.filter(function(s){return !s.inner}).map(function(s){return [s.no,s.d,s.pts.map(function(q){return [q[0]+offX,q[1]+offY]})]});var it=lyItems();h.it=it.map(function(q){return q.ton?[q.ton.t,q.ton.grade]:null});return h};
  var m0=B(null);for(const cara of ['clip','surpac']){var h0=hit(m0,cara),P0=h0.s;o[cara]=[h0];for(const b of a.bear){var m=B(b),h=hit(m,cara),P=pu(m);h.harap=P0.map(function(s){return [s[0],s[1],s[2].map(P)]});o[cara].push(h);}}
  /* berkas dari dig block pada model berotasi */
  var m=B(a.bear[0]);hit(m,'clip');__R=[];lyAuditCsv();await __tidur(20);o.audit=__R.length?await __isi():'';var pb=lyBuild();o.pdf=pb?__teks(pb)[0]:[];
  al.length=0;AM.D=null;AM.res={};amRSet('auto',false);amRun();o.am=[al.slice(),Object.keys(AM.res).length];
  /* satu blok 10 x 4 x 5 m, SG 2,5, sumbu X ke selatan */
  R=await SA.readBMcsv0(new File(['XC,YC,ZC,XINC,YINC,ZINC,AU,SG\\n1000,2000,102.5,10,4,5,2,2.5\\n'],'satu.csv'));var c=SA.bmAuto(R,'satu');c.rot={b:180,mode:'dunia'};pasang(SA.buildBM(R,c),'clip');Object.assign(lyU(),{fh:5,top:105,bot:100});LY.ix=LY.fc=null;
  var K=function(x,y){return [[1000-x,2000-y],[1000+x,2000-y],[1000+x,2000+y],[1000-x,2000+y]]};o.satu=[K(2,5),K(5,2)].map(function(p){var t=lyTon(p,lyZs(),[]);return t&&t.t});return o}"""


def rotasi(pg):
    r = ['XC,YC,ZC,XINC,YINC,ZINC,AU,SG']
    for k in range(3):
        for j in range(16):
            for i in range(24):
                au = 3 if 6 <= i < 14 and 5 <= j < 11 else 0.7 if 4 <= i < 18 and 3 <= j < 13 else 0.05
                r.append('%.2f,%.2f,%.2f,5,5,2.5,%s,%g' % (504002.5 + 5 * i, 9011002.5 + 5 * j, 101.25 + 2.5 * k, au, 2 + 0.1 * (i % 5)))
    g = lambda L: [[504000 + x, 9011000 + y] for x, y in L]
    pol = [dict(p=g([(11, 13), (71, 9), (83, 47), (32, 61)])), dict(p=g(K(21, 16, 79, 54)), x=[g(K(36, 26, 53, 39))]), dict(p=g([(-20, -20), (31, -4), (27, 33)]))]
    o = pg.evaluate(ROT, dict(csv='\n'.join(r) + '\n', pol=pol, bear=[120, 47.5, 180]))
    for cara, nama in (('clip', 'Presisi GC-Ex'), ('surpac', 'Seperti Surpac')):
        h0, *H = o[cara]; ok = lambda a, b: a is not None and b is not None and all(dekat(x, y) for x, y in zip(a, b))
        cek('K1 tonase %s pada model berotasi = model yang sama tanpa rotasi' % nama, h0['t'][0][1] > 1000 and all(ok(a, b) for h in H for a, b in zip(h['t'], h0['t'])), [h['t'] for h in H])
        cek('K1 dig block otomatis (%s) pada model berotasi: jumlah, kelas, dan bentuknya sama, ikut terputar' % nama, len(h0['s']) >= 2 and all(len(h['s']) == len(h0['s']) and all(
            a[:2] == b[:2] and len(a[2]) == len(b[2]) and all(math.hypot(p[0] - q[0], p[1] - q[1]) < 1e-6 for p, q in zip(a[2], b[2])) for a, b in zip(h['s'], h['harap'])) for h in H), [(len(h['s']), h['msg'][:120]) for h in H])
        cek('K1 tonase dan kadar tiap dig block otomatis (%s) sama' % nama, len(h0['it']) >= 2 and all(len(h['it']) == len(h0['it']) and all(ok(a, b) for a, b in zip(h['it'], h0['it'])) for h in H), [h['it'] for h in H])
    a = [q.split(';') for q in o['audit'].lstrip('\ufeff').splitlines()]; i = a[0].index('Ton presisi') if a and 'Ton presisi' in a[0] else -1
    jum = sum(float(q[i].replace(',', '.')) for q in a[1:a.index([''])]) if i >= 0 else 0; ton = sum(q[0] for q in o['clip'][1]['it'] if q)
    cek('K1 audit CSV pada model berotasi: jumlah ton presisi = tonase dig block', ton > 0 and abs(jum - ton) < 0.01 + 1e-5 * ton, (jum, ton))
    n = [('%.1f' % q[0]).rstrip('0').rstrip('.') + ' t @' for q in o['clip'][1]['it'] if q]; cek('K1 lembar PDF pada model berotasi memuat tonase tiap dig block', n and all(any(str(t).replace(',', '').startswith(q) for t in o['pdf']) for q in n), (n, o['pdf'][:20]))
    cek('K1 hitungan tangan: blok 10 x 4 m bearing 180, poligon 4 x 10 = 500 t, 10 x 4 = 200 t', o['satu'][0] and dekat(o['satu'][0], 500) and dekat(o['satu'][1], 200), o['satu'])
    cek('K1 tetap: as-mined pada model berotasi ditolak dengan pesan', any('terotasi' in t for t in o['am'][0]) and o['am'][1] == 0, o['am'])


def volnol(pg):
    r = pg.evaluate("""async (a)=>{%s;await (%s)();var I=function(x){return amAllInfo().filter(function(q){return q.x===x})[0]},h={awal:I(__A).ton};
      var s=JSON.parse(JSON.stringify(__A.st));__A.st=Object.assign({},s,{v:0,t:0,n:0});__A.open=true;amPanel();await __tidur(30);var q=I(__A);h.nol=[q.bcm,q.ton,q.tM];h.panel=document.querySelector('.amr.open').textContent.indexOf('Volume hasil hitung nol')>=0;
      var t=0;amAllInfo().forEach(function(z){t+=z.ton});h.total=[t,I(__B).ton];__A.dens='3';h.dens=I(__A).ton;__A.dens='';AMK.lock('2026-11-01','DS');h.kunci=I(__A).ton;AMK.unlock('2026-11-01','DS');
      __A.st=null;amPanel();await __tidur(30);q=I(__A);h.belum=[q.bcm,q.calc];h.panel2=document.querySelector('.amr.open').textContent.indexOf('Volume hasil hitung nol')>=0;__A.st=s;h.balik=I(__A).ton;return h}""" % ('window.__x=0', AM))
    cek('K2 poligon as-mined bervolume nol: 0 m3 dan 0 t (dulu luas x tebal flitch)', r['awal'] > 1000 and r['nol'] == [0, 0, 0], r)
    cek('K2 total register tidak memuat tonase bayangan; densitas isian dan poligon terkunci juga 0 t', dekat(r['total'][0], r['total'][1]) and r['dens'] == 0 and r['kunci'] == 0, r)
    cek('K2 register memberi tahu volumenya nol', r['panel'] and not r['panel2'], r)
    cek('K2 tetap: poligon yang belum dihitung masih perkiraan 20 x 20 x 2,5 = 1.000 m3; yang terhitung tidak berubah', dekat(r['belum'][0], 1000) and not r['belum'][1] and dekat(r['balik'], r['awal']), r)


def vein(pg):
    kot = lambda x, l: [[x, 10], [x + l, 10], [x + l, 20], [x, 20]]
    pol = [dict(top=236, bot=232, p=kot(x, l)) for x, l in ((0, 10), (12, 6), (20, 10), (35, 10))] + [dict(top=232, bot=228, p=kot(x, l)) for x, l in ((8, 14), (28, 14))]
    r = pg.evaluate("""async (a)=>{%s
      var D={per:[{id:'p0',name:'W1',from:'',to:'',polys:a.pol.map(function(q,i){return {id:'v'+i,name:'V'+i,top:q.top,bot:q.bot,pts:q.p.map(function(p){return [p[0]+504000-offX,p[1]+9011000-offY]}),on:true,src:'digit',key:'v'+i}}),par:{dmax:1,uni:false,reg:true,sg:2.5},res:null}],cur:'p0',filt:{},pts:[],lv:{top:236,bot:232}};
      var x=[],q=['XC,YC,ZC,XINC,YINC,ZINC,AU,SG'];for(var k=0;k<8;k++)for(var j=0;j<30;j++)for(var i=0;i<50;i++)q.push([504000.5+i,9011000.5+j,228.5+k,1,1,1,1,2.5].join(','));
      var R=await SA.readBMcsv0(new File([q.join('\\n')+'\\n'],'v.csv'));BX.m=SA.buildBM(R,SA.bmAuto(R,'v'));BX.ver++;BX.ui=bxDefUI(BX.m);BX.sc={};BX.ui.sgCol='SG';BX.ui.sv=D;SV._R=null;SV._Rid='';MD.models=[];
      SV.run();for(var n=0;n<200&&SV.busy;n++)await __tidur(20);await __tidur(60);var p=SV.per(),o={IS:p.res.IS.map(function(s){return [s.n,s.vol,s.closed]})};
      uiTab('SV');SV.focus('res');await __tidur(80);var e=document.querySelector('.svsec[data-sec="res"]');o.panel=e?e.innerText:'';__R=[];SV.expCsv();await __tidur(20);o.csv=await __isi();
      SV.rep={cuts:'0',gr:''};var H=SV.repHitung(p);o.rep=[H.volSolid,H.isl.map(function(g){return g.k}),H.all.v,H.open];SV.report('p0');await __tidur(50);o.teks=(document.getElementById('svRepMsg')||{}).innerText||'';
      window.__al=[];MD.models.push({name:'ore',jenis:'geo',v:new Float64Array([0,0,0,1,0,0,0,1,0,0,0,1]),t:new Uint32Array([0,2,1,0,1,3,1,2,3,0,3,2]),nv:4,nt:4,vis:true});p.rek={mods:['ore'],buf:3};
      SVK.hitung();for(n=0;n<400&&SVK.busy;n++)await __tidur(20);await __tidur(50);o.rek=[__al.join('|'),!!p.rekRes];SVK.busy=false;return o}""" % '', dict(pol=pol))
    tutup = sum(v for _, v, c in r['IS'] if c); buka = [n for n, _, c in r['IS'] if not c]
    cek('K3 kasus uji memuat pulau terbuka dan pulau tertutup', buka and tutup > 0, r['IS'])
    cek('K3 report block model: pulau tidak tertutup tidak ikut', dekat(r['rep'][0], tutup) and not set(r['rep'][1]) & set(buka) and r['rep'][2] > 0 and r['rep'][3] == len(buka), r['rep'])
    L = list(csv.reader(r['csv'].splitlines()))[1:]
    cek('K3 CSV volume: baris pulau terbuka tetap ada, volume dan tonasenya kosong', len(L) == len(r['IS']) and abs(sum(float(q[9] or 0) for q in L) - tutup) < 0.01 and all((q[9] == '' and q[11] == '') == (int(q[1]) in buka) for q in L), L)
    n = '{:,.1f}'.format(tutup); tot = [q for q in r['panel'].splitlines() if q.startswith('Total')]
    cek('K3 panel: total hanya pulau tertutup, dan pengguna diberi tahu', tot and re.sub(r'\D', '', n) in re.sub(r'[^\d\t]', '', tot[0]).split('\t') and 'tidak ikut dihitung' in r['panel'], (n, tot, r['panel'][:400]))
    cek('K3 pesan report menyebut pulau yang tidak ikut dihitung', 'tidak ikut dihitung' in r['teks'], r['teks'])
    cek('K3 rekonsiliasi berhenti sampai poligonnya dibetulkan', 'tidak tertutup' in r['rek'][0] and not r['rek'][1], r['rek'])


def utama():
    T = Path(tempfile.mkdtemp(prefix='uji_p11_')); (T / 'index.html').write_bytes(HTML.read_bytes()); shutil.copytree(AKAR / 'docs' / 'tutorial-gcex' / 'data', T / 'data-latihan')
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Diam, directory=str(T))); threading.Thread(target=srv.serve_forever, daemon=True).start()
    try:
        with sync_playwright() as pw:
            b = pw.chromium.launch(args=['--use-angle=swiftshader', '--enable-unsafe-swiftshader']); pg = b.new_page(viewport={'width': 1400, 'height': 850}, timezone_id='UTC'); err = []
            pg.on('pageerror', lambda e: err.append(str(e)[:200])); pg.on('dialog', lambda x: x.accept()); pg.goto('http://127.0.0.1:%d/index.html' % srv.server_address[1])
            print('Versi', pg.evaluate('window.GCEX_VER'), HTML)
            pg.wait_for_function('window.DLAT && DLAT.siap', timeout=60000); pg.evaluate("document.getElementById('dlatBtn').click()")
            pg.wait_for_function("window.BX && BX.m && !DLAT.busy && typeof bxDlgGo==='function' && window.AMK && window.SV && window.GCO", timeout=600000); pg.wait_for_timeout(1500)
            print(pg.evaluate(SIAP, model()))
            for f in (dig_block, spasial, periksa, titik, volnol, asmined, rotasi, vein):
                try: f(pg)
                except Exception as e: cek('bagian %s berjalan sampai selesai' % f.__name__, False, str(e)[:900])
            cek('tanpa galat halaman', not err, err[:3]); b.close()
    finally:
        srv.shutdown(); shutil.rmtree(T, ignore_errors=True)
    print('\n%s' % ('SEMUA LULUS' if not gagal else 'GAGAL %d: %s' % (len(gagal), '; '.join(gagal)))); return 1 if gagal else 0


if __name__ == '__main__':
    sys.exit(utama())
