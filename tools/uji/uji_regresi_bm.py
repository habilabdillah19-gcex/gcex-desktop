# -*- coding: utf-8 -*-
"""Uji regresi GC-Ex Block Model (aturan pemilik 5 Des 2026: satu skrip per aplikasi, dijalankan CI sebelum installer dibangun).

Data sintetis dibuat skrip ini sendiri (model CSV 8 x 6 x 3 blok, 5 x 5 x 2,5 m); tidak ada data nyata.
Viewer (#vsrc) baru aktif sesudah impor, jadi data latihan bawaan aplikasi (fiktif, sudah ada di repo) dimuat dulu.
Kasus:
  1. Aplikasi kosong terbuka tanpa galat halaman, cap versi (GCEX_VER) = package.json; 1b data latihan dimuat tanpa galat.
  2. Impor model CSV sintetis (bearing 90 = tanpa rotasi): jumlah blok & volume total benar.
  3. Impor ulang dengan bearing 120: jumlah blok sama, pusat blok diputar benar, m.rot.b = 120.
  4. Titik-titik sudut kubus 3D jatuh di grid lokal (5 m), tanpa galat.
  5. Simpan project (.dh3d) -> buka di konteks browser BARU (IndexedDB kosong): block model identik
     (jumlah, pusat, ukuran blok, rotasi, kolom kadar) dan jumlah collar data latihan sama.
  6. Blok induk octree dipecah ke sub-blok minimum di Reporting BM dan ringkasan per RL.
  10. As-Mined dengan susunan pick-up lapangan (ACT / PROG beberapa hari dan flitch): volume, lantai, atap, kelas, tujuan, .mdl.
  9. (dijalankan pertama) Syarat penggunaan: teks yang diperbarui meminta persetujuan ulang, per aplikasi.
  7. CSV 200.000 blok tanpa kolom ukuran: ukuran blok tidak terbaca kelipatannya (7a impor, 7b buka folder proyek lama).
Pakai : python tools/uji/uji_regresi_bm.py [--html path/ke/index.html]   (keluar 0 bila semua LULUS, 1 bila ada GAGAL)
Tambahkan kasus setiap perbaikan bug / fitur baru Block Model.
"""
import json, math, random, re, shutil, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
HTML = Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else ROOT / 'app' / 'index.html').resolve()
VER = json.loads((ROOT / 'package.json').read_text(encoding='utf-8'))['version']


def server(src):
    """Server statis di folder sementara: index.html + data latihan bawaan (fiktif, docs/tutorial-gcex/data).
    Symlink folder bila diizinkan; bila ditolak (Windows tanpa hak symlink) folder disalin."""
    d = Path(tempfile.mkdtemp(prefix='uji_bm_')); (d / 'index.html').write_bytes(Path(src).read_bytes())
    data = ROOT / 'docs' / 'tutorial-gcex' / 'data'
    try: (d / 'data-latihan').symlink_to(data, target_is_directory=True)
    except OSError: shutil.copytree(data, d / 'data-latihan')
    port = random.randint(9400, 9799)
    s = subprocess.Popen([sys.executable, '-m', 'http.server', str(port), '--bind', '127.0.0.1'], cwd=str(d),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = 'http://127.0.0.1:%d/index.html' % port
    for _ in range(75):
        try: urllib.request.urlopen(url, timeout=1); break
        except Exception: time.sleep(0.4)
    return s, url


def muat_latihan(pg):
    """Viewer (#vsrc) baru dievaluasi sesudah impor: muat data latihan bawaan lewat tombol aplikasi."""
    pg.evaluate("document.getElementById('dlatBtn').click()")
    pg.wait_for_function("window.BX && BX.m", timeout=600000); pg.wait_for_function("!DLAT.busy", timeout=600000)
    pg.wait_for_function("typeof bxDlg==='function' && typeof bxDlgGo==='function'", timeout=60000); pg.wait_for_timeout(3000)

gagal = []
def cek(nama, ok, info=''):
    print(('  ok   ' if ok else '  GAGAL ') + nama + ('  ' + str(info) if info else ''))
    if not ok: gagal.append(nama)

NX, NY, NZ, S, SZ, X0, Y0, Z0 = 8, 6, 3, 5.0, 2.5, 504700.0, 9011750.0, 200.0
rows = ['XC,YC,ZC,AU']
for k in range(NZ):
    for j in range(NY):
        for i in range(NX):
            rows.append('%.3f,%.3f,%.3f,%.3f' % (X0 + S / 2 + S * i, Y0 + S / 2 + S * j, Z0 + SZ / 2 + SZ * k, 0.1 * (i + j + k)))
CSV = '\n'.join(rows)
N = NX * NY * NZ

IMPOR = r"""async (a)=>{var csv=a[0],b=a[1],mode=a[2];var f=new File([csv],'regresi_uji.csv',{type:'text/csv'});bxDlg();await bxDlgFile(f);
  var set=function(id,v){var e=document.getElementById(id);e.value=v;e.dispatchEvent(new Event('change'));};
  set('bxsx','-1');set('bxsy','-1');set('bxsz','-1');set('bxrb',String(b));set('bxrm',mode);await bxDlgGo();
  var m=BX.m;return {n:m.n,rot:m.rot||null,x:Array.from(m.x),y:Array.from(m.y),sx:Array.from(m.sx),sy:Array.from(m.sy),sz:Array.from(m.sz)};}"""

SIDIK_BX = """()=>{var m=BX.m,o={};Object.keys(m).sort().forEach(function(k){
  o[k]=JSON.stringify(m[k],function(_,v){if(ArrayBuffer.isView(v))v=Array.from(v);return typeof v==='number'?Math.round(v*1e3)/1e3:v;});});
  o.__collar=collars.length;return o;}"""

IMPOR_MDL = r"""async (a)=>{var f=new File([new Uint8Array(a[0])],a[1]);bxDlg();await bxDlgFile(f);
  document.querySelectorAll('.dm_at').forEach(function(e){e.checked=true;});await bxDlgGo();
  var m=BX.m;return {n:m.n,ox:window.offX||0,oy:window.offY||0};}"""

LAPOR_BM = r"""(a)=>{var o=rpO(),U=BX.ui,O=a.O;U.sgCol='';U.sg=2.5;
  Object.assign(o,{gr:'au',atts:['au'],cuts:'0',grp:'bench',bh:5,bref:0,z0:'',z1:a.z1==null?'':String(a.z1),poly:'',polyOut:false,fA:'',
    dom:'all',surf:'none',sx:[],frac:false,sfrac:false,show:false});
  var dg=null;if(a.poly){window.DG=window.DG||{};DG.S=DG.S||[];dg={closed:true,inner:false,no:9901,
    pts:a.poly.map(function(p){return [p[0]-offX,p[1]-offY];})};DG.S.push(dg);o.poly='dg:*';}
  RP.ovr=a.tz?{tz:function(x,y){return O[2]+60+0.1*(x+offX-O[0]);}}:null;
  try{rpRun();}finally{RP.ovr=null;if(dg)DG.S.splice(DG.S.indexOf(dg),1);}
  var R=RP.res,T={v:0,t:0,n:0},B={};Object.keys(R.rows[0].G).forEach(function(k){var g=R.rows[0].G[k];B[k]=g.v;T.v+=g.v;T.t+=g.t;T.n+=g.n;});
  return {vol:T.v,ton:T.t,n:T.n,nb:R.nb,bench:B};}"""


RINGKAS_RL = r"""async (a)=>{var O=a.O,U=BX.ui;U.sgCol='';U.sg=2.5;var S={bench:5,ref:0,cut:'',cutA:''},A=['au'];
  var ubah=function(R){var B={};R.rows.forEach(function(r){B[Math.round(r.bot/5)]=r.vol;});return {vol:R.total.vol,n:R.total.n,bench:B};};
  var lok=ubah(bsLocal(S,A));
  SA.mdlFileLast=new File([new Uint8Array(a.bytes)],a.name);var z0=window.bsZf;
  window.bsZf=function(r){return r==='topo'?function(x,y){return O[2]+60+0.1*(x+offX-O[0]);}:null;};
  try{var arus=ubah(await bsStream(S,A,{topo:true}));}finally{window.bsZf=z0;}
  return {lok:lok,arus:arus};}"""


def kasus_blok_induk(pg):
    """Bug (umpan balik Mine Design Accuracy, 15 Des 2026): Reporting BM menguji PUSAT blok induk octree 48 x 48 x 24 m,
    sehingga blok induk yang terpotong RL / permukaan / poligon dihitung utuh atau hilang utuh. Harus dipecah ke sub-blok
    minimum (6 x 6 x 3 m) seperti Surpac; bench ditentukan pusat sub-blok. Harapan dihitung ulang per sub-blok di Python."""
    sys.path.insert(0, str(ROOT / 'tools' / 'uji'))
    import mdl_induk as MI
    oo = pg.evaluate('[window.offX||0, window.offY||0]')
    O = (round(oo[0]) - 96.0, round(oo[1]) - 96.0, 200.0)
    f = Path(tempfile.mkdtemp(prefix='uji_bm_mdl_')) / 'bm_induk_uji.mdl'
    B = MI.tulis(f, O)
    M = pg.evaluate(IMPOR_MDL, [list(f.read_bytes()), f.name])
    cek('6a impor .mdl octree sintetis: %d blok (harus %d)' % (M['n'], len(B)), M['n'] == len(B))
    dekat = lambda a, b: abs(a - b) <= 1e-6 * max(1.0, abs(b))
    # RL maksimum memotong blok induk + per bench 5 m
    z1 = O[2] + 30
    h = MI.harapan(B, z1=z1, bh=5, sg=2.5)
    r = pg.evaluate(LAPOR_BM, {'O': O, 'z1': z1})
    bb = {int(k): v for k, v in r['bench'].items()}
    ok_b = set(bb) == set(h['bench']) and all(dekat(bb[k], h['bench'][k]) for k in h['bench'])
    cek('6b RL maks memotong blok induk: volume %.1f m3 (harus %.1f), %d blok (harus %d), per bench %s'
        % (r['vol'], h['vol'], r['nb'], h['nb'], 'cocok' if ok_b else 'BEDA'),
        dekat(r['vol'], h['vol']) and dekat(r['ton'], h['ton']) and r['nb'] == h['nb'] == r['n'] and ok_b,
        '' if ok_b else {'app': dict(sorted(bb.items())), 'harap': dict(sorted(h['bench'].items()))})
    # topografi miring (permukaan atas) + poligon area
    EC, NC = O[0] + 96, O[1] + 96
    poly = [[EC - 50, NC - 70], [EC + 60, NC - 70], [EC + 60, NC + 40], [EC - 50, NC + 40]]
    h = MI.harapan(B, poly=poly, tz=lambda x, y: O[2] + 60 + 0.1 * (x - O[0]), sg=2.5)
    r = pg.evaluate(LAPOR_BM, {'O': O, 'poly': poly, 'tz': True})
    cek('6c permukaan miring + poligon: volume %.1f m3 (harus %.1f), %d blok (harus %d)' % (r['vol'], h['vol'], r['nb'], h['nb']),
        dekat(r['vol'], h['vol']) and dekat(r['ton'], h['ton']) and r['nb'] == h['nb'] == r['n'])
    # ringkasan seluruh model per RL: bsLocal (tanpa batas) dan bsStream (baca file, di bawah topografi miring)
    h = MI.harapan(B, bh=5, sg=2.5)
    ht = MI.harapan(B, tz=lambda x, y: O[2] + 60 + 0.1 * (x - O[0]), bh=5, sg=2.5)
    r = pg.evaluate(RINGKAS_RL, {'O': O, 'bytes': list(f.read_bytes()), 'name': f.name})
    for nama, got, hh in (('bsLocal', r['lok'], h), ('bsStream di bawah topografi', r['arus'], ht)):
        gb = {int(k): v for k, v in got['bench'].items()}
        ok = (set(gb) == set(hh['bench']) and all(dekat(gb[k], hh['bench'][k]) for k in hh['bench'])
              and dekat(got['vol'], hh['vol']) and got['n'] == hh['nb'])
        cek('6d ringkasan per RL (%s): volume %.1f m3 (harus %.1f), %d blok (harus %d), per bench %s'
            % (nama, got['vol'], hh['vol'], got['n'], hh['nb'], 'cocok' if ok else 'BEDA'), ok,
            '' if ok else {'app': dict(sorted(gb.items())), 'harap': dict(sorted(hh['bench'].items()))})


def kasus_ukuran_csv(pg):
    """Bug (24 Des 2026): ukuran blok CSV tanpa kolom ukuran ditebak dari cuplikan tiap n/50.000 baris. Pada kisi 100 x 100 x 20
    cuplikannya seirama dengan urutan baris: blok 10 m terbaca 40 m di X, sehingga volume dan tonase 4 kali."""
    r = pg.evaluate("""async ()=>{var L=['XC,YC,ZC,AU'],x0=Math.round(offX)+5,y0=Math.round(offY)+5;
      for(var i=0;i<200000;i++)L.push((x0+10*(i%100))+','+(y0+10*(Math.floor(i/100)%100))+','+(205+10*Math.floor(i/10000))+',1');
      var f=new File([L.join('\\n')],'kisi_uji.csv',{type:'text/csv'});bxDlg();await bxDlgFile(f);
      ['bxsx','bxsy','bxsz'].forEach(function(q){var e=document.getElementById(q);e.value='-1';e.dispatchEvent(new Event('change'));});await bxDlgGo();
      var v=function(m){var s=0;for(var i=0;i<m.n;i++)s+=m.sx[i]*m.sy[i]*m.sz[i];return {n:m.n,vol:s,uk:[m.sx[0],m.sy[0],m.sz[0]],warn:m.warn||''};},A=v(BX.m);
      var src=JSON.parse(JSON.stringify(BX.m.src));src.cfg.sxv=40;src.cfg.syv=src.cfg.szv=10;var ff=FP.findFile;FP.findFile=async function(){return {f:f,path:'sumber/kisi_uji.csv'};};
      try{var B=v((await FP.loadSrc(src,{},function(){})).m),C=v((await FP.loadSrc(BX.m.src,{},function(){})).m);}finally{FP.findFile=ff;}return {A:A,B:B,C:C};}""")
    benar = lambda m: m['n'] == 200000 and m['uk'] == [10, 10, 10] and abs(m['vol'] - 2e8) < 1
    cek('7a CSV %d blok tanpa kolom ukuran: ukuran %s (harus 10 x 10 x 10), volume %.0f m3' % (r['A']['n'], r['A']['uk'], r['A']['vol']), benar(r['A']))
    cek('7b folder proyek lama (ukuran tersimpan 40 m): terkoreksi %s dan diberitahukan; tanpa pemberitahuan bila sudah benar' % r['B']['uk'],
        benar(r['B']) and 'dikoreksi' in r['B']['warn'] and 'dikoreksi' not in r['C']['warn'], '' if benar(r['B']) else r['B'])


ASMINED = r"""async ()=>{
  var RUMUS='IIF(AU<0.3,"WASTE", IIF(AU>=0.3 AND AU<0.40,"MO", IIF(sxs>0.6 AND AU>=0.4 AND AU <0.6,"PO", IIF(AU>=0.40 AND AU<1,"LG",IIF(AU>=1 AND AU<3,"HG",IIF(AU>=3,"SG","material_type"))))))';
  var tidur=function(n){return new Promise(function(r){setTimeout(r,n)})},T=[[1009.5,2009.5],[1020.5,2009.5],[1020.5,2020.5],[1009.5,2020.5]],o={};
  /* 30 x 30 m, RL 90-99, blok 6 x 6 x 3 m; satu blok pojok dipecah 1,5 x 1,5 x 0,75 m */
  var model=function(au,stot,sxs,buang){var B=[];for(var i=0;i<5;i++)for(var j=0;j<5;j++)for(var k=0;k<3;k++){if(buang&&i===2&&j===2)continue;if(i+j+k)B.push([i*6+3,j*6+3,k*3+1.5,6,6,3]);
      else for(var q=0;q<64;q++)B.push([(q%4+.5)*1.5,((q>>2)%4+.5)*1.5,((q>>4)+.5)*.75,1.5,1.5,.75]);}
    var n=B.length,f=function(a,c,K){return K.from(B,function(b){return b[c]+a});},isi=function(v){return new Float32Array(n).fill(v)};
    return {name:'fiktif',n:n,x:f(1000,0,Float64Array),y:f(2000,1,Float64Array),z:f(90,2,Float64Array),sx:f(0,3,Float32Array),sy:f(0,4,Float32Array),sz:f(0,5,Float32Array),num:{AU:isi(au),SG:isi(2),stot:isi(stot),sxs:isi(sxs)},cat:{},mdl:{expr:{material_type:RUMUS,mat_ss:'IIF(AU<0.3,"BLANK", IIF(AU>=0.3 AND stot <0.6,"OX", IIF(AU>=0.3 AND stot>=0.6, "SF", "mat_ss")))'}},ext:[1000.75,1027,2000.75,2027,90.375,97.5]};};
  var csv=function(z){var s='',n=0;for(var a=0;a<4;a++)for(var t=0;t<3;t++){var p=T[a],q=T[(a+1)%4],f=t/3;s+=(++n)+','+(p[0]+(q[0]-p[0])*f).toFixed(3)+','+(p[1]+(q[1]-p[1])*f).toFixed(3)+','+z.toFixed(3)+',204\n';}return s;};
  var baru=function(m,am,data){BX.m=m;BX.ver++;BX.ui=bxDefUI(m);BX.ui.sgCol='SG';BX.ui.am=am||{attr:'AU'};if(data)BX.ui.amData=data;AM.D=null;AM.res={};AM.comps=[];AM.holes=[];LY.ix=LY.fc=null;amU().attr='AU';if(!am)amR().auto=false;return amR();};
  var tunggu=async function(f){for(var i=0;i<400&&!f();i++)await tidur(20);if(!f())throw new Error('berkas uji tidak terbaca');await tidur(20);};
  var act=async function(nm,z){amBndFile([new File([csv(z)],nm)]);await tunggu(function(){return amBndAll().length});},titik=async function(nm,z,k){k=k||'pts';amPtsFile([new File([csv(z)],nm)],k);await tunggu(function(){return (amD()[k]||[]).some(function(q){return q.f===nm})});};
  var hitung=function(b,cm){var L=lyU();L.fh=+(b[0]-b[1]).toFixed(4);L.top=b[0];L.bot=b[1];L.calcM=cm;LY.ix=LY.fc=null;amRun(true);var r=AM.res[lyFmt(b[0])+'_'+lyFmt(b[1])];return [r.sum.vol,r.cells.filter(function(c){return c.p<0}).length];};
  var kode=function(){return amAllInfo().map(function(I){return I.ore+'>'+I.dest});};
  for(var bg=0;bg<2;bg++){baru(model(.8,.3,0,bg));await act('ACT_SO261228OB_99_96_Z9.csv',99);await titik('PROG261229ORE_Z9.csv',96);o[bg?'luar':'dalam']=hitung([99,96],'surpac');}
  baru(model(.8,.3,0));await act('ACT_SO261229OB_96_94-5_Z9.csv',95.8);var P=[['28',95.2],['29',95.9],['30',94.3],['31',93]];for(var i=0;i<4;i++)await titik('PROG2612'+P[i][0]+'ORE_Z9.csv',P[i][1]);o.lantai=hitung([96,94.5],'clip')[0];
  baru(model(.8,.3,0));await act('ACT_SO261229OB_96_94-5_Z9.csv',96);await titik('PROG261220ORE_Z9.csv',95.2);await titik('PROG261227ORE_Z9.csv',94.6);o.lampau=hitung([96,94.5],'clip')[0];
  baru(model(.8,.3,0));await act('ACT_SO261229OB_96_94-5_Z9.csv',95.8);await titik('ACT_SO261229OB_97-5_96_Z9.csv',97,'ptsR');await titik('ACT_SO261227OB_96_94-5_Z9.csv',95.4,'ptsR');await titik('PROG261230ORE_Z9.csv',94.5);o.atap=hitung([96,94.5],'clip')[0];
  o.tumpuk=[];for(var tg of ['29','28']){baru(model(.8,.3,0));await act('ACT_SO261229OB_97-5_96_Z9.csv',97.5);amBndFile([new File([csv(95.8)],'ACT_SO2612'+tg+'OB_96_94-5_Z9.csv')]);await tunggu(function(){return amBndAll().length>1});await titik('PROG261229ORE_Z9.csv',95.5);await titik('PROG261230ORE_Z9.csv',94.5);o.tumpuk.push(hitung([97.5,96],'clip')[0]);}
  hitung([97.5,96],'surpac');amBndAll()[1].date='2026-12-29';o.basi=[amAllInfo()[0].stale];hitung([97.5,96],'surpac');o.basi.push(amAllInfo()[0].stale);amBndAll()[1].on=false;o.basi.push(amAllInfo()[0].stale);
  o.kode=[];var K=[[.5,.3,0],[.5,.3,.9],[1.5,.59,0],[1.5,.6,0],[1.5,.8,0],[1.5,.81,0]];for(i=0;i<K.length;i++){baru(model.apply(null,K[i]));await act('ACT_SO261228OB_96_94-5_Z9.csv',96);hitung([96,94.5],'clip');o.kode.push(kode()[0]);}
  baru(model(.5,.3,0));o.tuju=['WSOX','WSTR','SGOX','SGSF','HGOX','POSF','LGSF','LGTR','MOTR','POTR','POOX','LGOX'].map(function(k){return (amDst(k)||{}).d});o.kunci=amSGKey().slice(-3);
  var dst=[['SG*','ROM'],['HG*','ROM'],['LGSF','SPL'],['MOSF','SPL'],['*OX','SPO'],['WS*','WD']].map(function(q){return {o:q[0],d:q[1],l:q[1],j:''}}),cls=[['MO',.3,.4],['PO',.4,.6],['LG',.4,1],['HG',1,3],['SG',3,'']].map(function(q){return {m:q[0],lo:q[1],hi:q[2],n:1,c:'#111111'}});
  var pol=function(id,tgl,g,sx){return {id:id,name:id,top:96,bot:94.5,pts:T,on:true,date:tgl,shift:'DS',ore:'',dest:'',st:{n:9,ne:0,v:10,t:20,tu:0,cm:'surpac',key:'surpac|',sgM:2,gA:g,gO:g,ag:1,sx:sx,attr:'AU',sxA:'stot'}}};
  baru(model(.5,.7,0),{attr:'AU',reg:{auto:false,cls:cls,dst:dst,clsCek:2,clsSrc:'aturan kolom material_type di block model',sxs:'sxs',sxsThr:.8,sdef:'surpac',floor:'pickup',roof:'pickup'}},
    {sets:{},bnd:[pol('a','2026-12-20',.5,.7),pol('b','2026-12-20',.1,.3),pol('c','2026-12-21',.5,.7),pol('d','2026-12-21',.1,.3)],lock:{'2026-12-20|DS':{t:'2026-12-20T00:00:00Z',ids:['a','b'],n:2,ton:40,via:'CSV'}}});o.lama=kode();o.kolom=amR().sxs;AMN.pakaiKelas(true);o.lama2=kode();
  return o;}"""

ASMINED_MDL = r"""async (a)=>{BX.ui.am={attr:'au'};delete BX.ui.amData;AM.D=null;AM.res={};AM.comps=[];amR().auto=false;var O=a.O,L=lyU();L.fh=3;L.top=O[2]+13.5;L.bot=O[2]+10.5;L.calcM='surpac';LY.ix=LY.fc=null;
  amBndAdd([[10,10],[80,10],[80,80],[10,80]].map(function(p){return [O[0]+p[0],O[1]+p[1]]}),'P',{top:L.top,bot:L.bot});amRun(true);
  var bl=null,_c=URL.createObjectURL,_k=HTMLAnchorElement.prototype.click,_g=window.gxSimpan;URL.createObjectURL=function(b){bl=b;return _c.call(URL,b)};HTMLAnchorElement.prototype.click=function(){};try{amMdl();}finally{URL.createObjectURL=_c;HTMLAnchorElement.prototype.click=_k;}
  var u=new Uint8Array(await bl.arrayBuffer()),f=new File([u],'asmined.mdl'),H=await SA.mdlHead(f),dv=new DataView(u.buffer),kol=function(x,y,z){return [x,y,z].map(function(v){return Math.round(v*1e3)}).join()};
  var sel=[];Object.keys(AM.res).forEach(function(k){AM.res[k].cells.forEach(function(c){sel.push(kol(c.x,c.y,c.z))})});var dx=amGrid().dx;
  var m=await SA.mdlRun(f,H,{lo:null,hi:null,pit:false,topo:false,keep:H.attrs.map(function(q){return q.name})},[],[],function(){},null),b=[];for(var i=0;i<m.n;i++)b.push(kol(m.x[i],m.y[i],m.z[i]));
  return {L:[dv.getInt32(H.nmB+6),dv.getInt32(H.nmB+10)],root:H.root[0]/dx,n:sel.length,sama:sel.sort().join('|')===b.sort().join('|')};}"""


def kasus_asmined(pg):
    """Bug (uji As-Mined Zona 2, 30 Des 2026). Susunan pick-up meniru lapangan: satu tanggal ACT berisi beberapa flitch, dan PROG hari itu
    masih setinggi ATAP flitch yang baru digali keesokan harinya. Poligon 11 x 11 m memotong blok induk 6 x 6 x 3 m."""
    r = pg.evaluate(ASMINED)
    d = lambda a, b: abs(a - b) <= 1e-6 * b
    cek('10a cara Surpac: sel blok model yang tepinya terpotong bukan "di luar model": %s m3 (harus 108), %s sel luar (harus 0)' % tuple(r['dalam']), d(r['dalam'][0], 108) and r['dalam'][1] == 0)
    cek('10b lubang di sebaran model tetap dihitung: %s m3 (harus 108)' % r['luar'][0], d(r['luar'][0], 108) and r['luar'][1] == 64)
    cek('10c lantai = PROG pertama yang sudah di bawah atap: %.2f m3 (harus 181.50)' % r['lantai'], d(r['lantai'], 121 * 1.5))
    cek('10d tanpa PROG sesudahnya, lantai = PROG terbaru: %.2f m3 (harus 169.40)' % r['lampau'], d(r['lampau'], 121 * 1.4))
    cek('10e atap tidak tercampur flitch / hari lain: %.2f m3 (harus 157.30)' % r['atap'], d(r['atap'], 121 * 1.3))
    cek('10j lantai flitch atas = atap flitch di bawahnya yang digali di hari yang sama; berubah = kedaluwarsa', d(r['tumpuk'][0], 121 * 1.7) and d(r['tumpuk'][1], 121 * 2.0) and r['basi'] == [True, False, True], [r['tumpuk'], r['basi']])
    cek('10f kelas bersyarat dan OX / TR / SF (0,6 dan 0,8)', r['kode'] == ['LGOX>SPO', 'POOX>SPO', 'HGOX>ROM', 'HGTR>ROM', 'HGTR>ROM', 'HGSF>ROM'], r['kode'])
    cek('10g tujuan waste, SG, PO', r['tuju'] == ['WD', 'WD', 'ROM', 'ROM', 'ROM', 'SPL', 'SPL', 'ROM', 'SPL', 'SPL', 'SPO', 'SPO'], r['tuju'])
    t = ['POOX>SPO', 'WSOX>SPO']
    cek('10h proyek lama: yang terkunci tetap, sisanya ikut aturan baru; hasil lama ditandai kedaluwarsa', r['lama'] == t + ['LGTR>ROM', 'WSOX>WD'] and r['lama2'][:2] == t and r['kunci'] == '|v2' and r['kolom'] == 'stot', [r['kolom'], r['lama'], r['lama2'], r['kunci']])
    import mdl_induk as MI
    oo = pg.evaluate('[window.offX||0, window.offY||0]'); O = (round(oo[0]) - 96.0, round(oo[1]) - 96.0, 200.0)
    f = Path(tempfile.mkdtemp(prefix='uji_bm_am_')) / 'bm_induk_uji.mdl'; MI.tulis(f, O)
    pg.evaluate(IMPOR_MDL, [list(f.read_bytes()), f.name])
    r = pg.evaluate(ASMINED_MDL, {'O': O})
    cek('10i .mdl as-mined dari induk 5 tingkat: tingkat %s (harus 10), %d sub-blok terbaca ulang di posisi sama' % (r['L'], r['n']), r['L'] == [10, 10] and r['root'] == 1024 and r['n'] > 0 and r['sama'], r)


def kasus_syarat():
    """Bug (24 Des 2026): electron/main.js memakai satu tanggal tetap, sehingga pengguna lama tidak diminta menyetujui teks syarat
    yang diperbarui 27 Nov 2026. Versi wajib dibaca dari teks syarat aplikasi itu sendiri."""
    main = (ROOT / 'electron' / 'main.js').read_text(encoding='utf-8')
    tetap = re.search(r"const TERMS_VERSION = '([^']+)'", main)[1]
    js = """const y=require(process.argv[1]),fs=require('fs');console.log(JSON.stringify(process.argv.slice(2).map(function(f){
      var v=y.versiTeks(fs.readFileSync(f,'utf8'));return [v,y.berlaku('2026-10-29',v),y.berlaku(v,v),y.berlaku(undefined,v)];})));"""
    d = ['legal', 'legal-gcex', 'legal-ps', 'legal-pso']
    try:
        o = json.loads(subprocess.run(['node', '-e', js, str(ROOT / 'electron' / 'syarat.js')] + [str(ROOT / x / 'SYARAT_PENGGUNAAN.txt') for x in d],
                                      capture_output=True, text=True, check=True).stdout)
    except Exception as e:
        return cek('9 syarat penggunaan', False, str(e)[:200])
    cek('9a versi syarat dibaca dari teks tiap aplikasi %s, cadangan %s tidak lebih lama' % ([x[0] for x in o], tetap),
        all(x[0] and x[0] <= tetap for x in o) and 'syarat.berlaku(s.termsAccepted, wajib)' in main)
    cek('9b persetujuan 2026-10-29: tetap berlaku untuk DB-Ex / Ore Works, diminta ulang di BM / Drillhole / Pit Studio / Pit Shell',
        [x[1] for x in o] == [True, False, False, False] and all(x[2] and not x[3] for x in o), o)


kasus_syarat()
with sync_playwright() as pw:
    br = pw.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    srv, P = server(HTML)
    def halaman():
        """Konteks baru (IndexedDB kosong); pemilih berkas sistem dimatikan -> simpan project jadi unduhan biasa."""
        c = br.new_context(viewport={'width': 1500, 'height': 860}, accept_downloads=True)
        c.add_init_script('window.showDirectoryPicker=undefined;window.showSaveFilePicker=undefined;')
        p_ = c.new_page(); e_ = []
        p_.on('dialog', lambda d: d.accept()); p_.on('pageerror', lambda e: e_.append(str(e)[:300]))
        return c, p_, e_
    ctx, pg, err = halaman()
    try:
        pg.goto(P); pg.wait_for_function("window.DLAT && DLAT.siap", timeout=60000); pg.wait_for_timeout(1500)
        # 1. halaman kosong terbuka tanpa galat + cap versi = package.json
        cap = pg.evaluate("window.GCEX_VER || null")
        cek('1 aplikasi kosong terbuka tanpa galat, GCEX_VER=%s (package.json %s)' % (cap, VER), not err and cap == VER, err[:2])
        muat_latihan(pg)
        cek('1b data latihan bawaan dimuat tanpa galat halaman', not err, err[:2])

        # 2. impor tanpa rotasi
        M = pg.evaluate(IMPOR, [CSV, 90.0, 'lokal'])
        vol = sum(M['sx'][q] * M['sy'][q] * M['sz'][q] for q in range(M['n']))
        cek('2 impor CSV sintetis: %d blok (harus %d), volume %.1f m3' % (M['n'], N, vol),
            M['n'] == N and abs(vol - N * S * S * SZ) < 1e-6)

        # 3. impor dengan bearing 120: pusat blok diputar
        M = pg.evaluate(IMPOR, [CSV, 120.0, 'lokal'])
        r = math.radians(120.0); ex = (math.sin(r), math.cos(r)); ey = (-math.cos(r), math.sin(r))
        e = 0.0
        for q in range(N):
            i, j = q % NX, (q // NX) % NY
            dx, dy = S / 2 + S * i, S / 2 + S * j
            wx, wy = X0 + dx * ex[0] + dy * ey[0], Y0 + dx * ex[1] + dy * ey[1]
            e = max(e, abs(M['x'][q] - wx), abs(M['y'][q] - wy))
        b_ok = M['rot'] is not None and abs(M['rot']['b'] - 120) < 1e-9
        cek('3 bearing 120: %d blok, galat pusat maks %.2e m, m.rot.b=%s' % (M['n'], e, M['rot'] and M['rot']['b']),
            M['n'] == N and e < 1e-6 and b_ok)

        # 4. sudut kubus 3D di grid lokal
        V = pg.evaluate("""()=>{var T=[];bxTraces(T,{});var o=[];T.forEach(function(t){if(t.type==='mesh3d')for(var i=0;i<t.x.length;i++)o.push([t.x[i]+offX,t.y[i]+offY]);});return o;}""")
        def lok(p):
            dx, dy = p[0] - X0, p[1] - Y0
            return dx * ex[0] + dy * ex[1], dx * ey[0] + dy * ey[1]
        eg = max((abs(c / S - round(c / S)) * S for p in V for c in lok(p)), default=1.0)
        cek('4 %d titik sudut kubus 3D di grid lokal 5 m (galat maks %.2e m)' % (len(V), eg), len(V) > 0 and eg < 1e-4)

        # 5. simpan project (.dh3d) -> buka di konteks browser baru: block model identik
        A = pg.evaluate(SIDIK_BX)
        with pg.expect_download(timeout=180000) as dl:
            pg.evaluate('SA.downloadProj()')
        f = Path(tempfile.mkdtemp(prefix='uji_bm_prj_')) / 'proyek_uji.dh3d'; dl.value.save_as(str(f))
        ctx2, pg2, err2 = halaman()
        pg2.goto(P); pg2.wait_for_function('window.SA && SA.openProjFile && window.Plotly', timeout=120000); pg2.wait_for_timeout(800)
        pg2.evaluate("(function(){var i=document.createElement('input');i.type='file';i.id='ujiBuka';i.style.display='none';"
                     "i.onchange=function(){SA.openProjFile(i.files[0]);};document.body.appendChild(i);})()")
        pg2.set_input_files('#ujiBuka', str(f))
        pg2.wait_for_function('window.BX && BX.m && BX.m.n > 0', timeout=600000); pg2.wait_for_timeout(2500)
        B = pg2.evaluate(SIDIK_BX)
        beda = [k for k in A if A[k] != B[k]]
        cek('5 simpan (%.1f MB) -> buka di konteks baru: block model identik (%d blok, rot.b=%s)' % (f.stat().st_size / 1e6, json.loads(B['n']), (json.loads(B['rot']) or {}).get('b')),
            not beda and not err2, 'berbeda: %s; galat: %s' % (beda, err2[:2]) if beda or err2 else '')
        ctx2.close()
        # 6. blok induk octree dipecah ke sub-blok minimum di Reporting BM (bug 15 Des 2026)
        kasus_blok_induk(pg)
        # 7. ukuran blok CSV tanpa kolom ukuran (bug 24 Des 2026)
        kasus_ukuran_csv(pg)
        # 10. As-Mined dengan pick-up beberapa hari (30 Des 2026)
        kasus_asmined(pg)
        cek('8 tidak ada galat halaman sepanjang uji', not err, err[:2])
    except Exception as ex_:
        cek('galat tak terduga: %s' % str(ex_)[:200], False)
    finally:
        srv.terminate(); br.close()

print('\nHASIL: ' + ('SEMUA LULUS' if not gagal else 'GAGAL %d kasus' % len(gagal)))
sys.exit(1 if gagal else 0)
