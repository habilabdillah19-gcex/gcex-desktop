// Kunci jawaban generator pit mode BATAS TOPO (BASE.mode = "topo", tahap 8e-2) dari Pit Studio HTML 0.1.39.
// Sama dengan ekspor_desain.js, tetapi tiap skenario = pengubah JSON pada k.pit.json (bisa ditiru persis di uji Rust)
// dan halaman dimuat ulang per skenario (cache topoMask / topoAbove HTML segar).
// Pakai: node ekspor_topo.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const MENTAH=[];
const top=(z,f)=>pj=>{pj.base.mode='top';pj.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const TK=[[500820,9100560],[501010,9100550],[501020,9100700],[500920,9100700],[500920,9100610],[500910,9100610],[500910,9100700],[500810,9100690]];
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const BS=[[500700,9100480],[501060,9100500],[501080,9100720],[500720,9100700]];
const topo=(z,src,f)=>pj=>{pj.base.mode='topo';pj.base.kind='poly';pj.base.src=src;pj.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const SKEN=[
 ['topo_poli',``,topo(240,PL)],
 ['topo_takik',``,topo(240,TK)],
 ['topo_besar',``,topo(240,BS)],
 ['topo_zmin',``,topo(240,PL,pj=>{pj.prm.pZmin='300';})],
 ['topo_zmax',``,topo(240,PL,pj=>{pj.prm.pZmax='340';})],
 ['topo_z243',``,topo(243,TK)],
 // sebagian batas di luar data topo (titik luar = setinggi titik tertinggi)
 ['topo_luar',``,topo(240,[[500850,9099960],[501000,9099960],[501000,9100080],[500850,9100080]])],
 // batas kecil di lereng curam: proyeksi RL teratas < 50 m2 -> topoStart turun per bench
 ['topo_kecil',``,topo(240,[[500890,9100630],[500920,9100630],[500920,9100660],[500890,9100660]])],
 // jalan: tanpa rs/rv -> bibir otomatis (autoLip)
 ['topo_poli_jalan',``,topo(240,PL,pj=>{pj.rOn=true;})],
 ['topo_besar_jalan',``,topo(240,BS,pj=>{pj.rOn=true;})],
 // bentuk U: lantai terbelah dua cincin -> bibir otomatis memakai cincin terluas
 ['topo_U_jalan',``,topo(240,[[500760,9100520],[501040,9100520],[501040,9100720],[500960,9100720],[500960,9100580],[500880,9100580],[500880,9100720],[500760,9100720]],pj=>{pj.rOn=true;})],
 // FOLD berhasil: dicoba ulang dengan lipatan ditolak, hasilnya dipakai
 ['topo_U2_jalan',``,topo(240,[[500760,9100520],[501040,9100520],[501040,9100720],[500980,9100720],[500980,9100580],[500860,9100580],[500860,9100720],[500760,9100720]],pj=>{pj.rOn=true;})],
 ['topo_U3_balik',``,topo(240,[[500760,9100520],[501040,9100520],[501040,9100720],[500990,9100720],[500990,9100590],[500830,9100590],[500830,9100720],[500760,9100720]],pj=>{pj.rOn=true;pj.dir=-1;})],
 ['topo_takik_jalan',``,topo(240,TK,pj=>{pj.rOn=true;})],
 // jalan tarikan rs/rv
 ['topo_besar_tarik',``,topo(240,BS,pj=>{pj.rOn=true;pj.base.rs=[501060,9100600];pj.base.rv=[-1,0];})],
 ['topo_besar_tarik2',``,topo(240,BS,pj=>{pj.rOn=true;pj.base.rs=[500710,9100600];pj.base.rv=[1,0];})],
 // dinding runcing (Desain dari face position, front bulanan): semua dinding dari satu RL acuan
 ['topo_kotak',`window.__BOXY=1;`,topo(240,PL)],
 ['topo_kotak_jalan',`window.__BOXY=1;`,topo(240,PL,pj=>{pj.rOn=true;})],
 ['topo_besar_kotak_jalan',`window.__BOXY=1;`,topo(240,BS,pj=>{pj.rOn=true;})],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN.filter((_,i)=>{const [a,n]=(process.env.BAGIAN||"0/1").split("/");return i%n==a;})){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{${mod}
   const C=P=>P.map(r=>r.map(q=>[q.X,q.Y]));const jejak=[];const _bs=benchStep;benchStep=function(st,ramps,o){const r=_bs.apply(this,arguments);
    jejak.push({up:st.up,z:st.z,P:C(st.P),pend:(st.pend||[]).length,stop:r.stop||null,toe:r.bench?C(r.bench.toe):null,crest:r.bench?C(r.bench.crest):null,berm:r.bench?r.bench.berm:null,next:r.next?C(r.next.P):null,warn:r.warn});return r;};
   try{runNew();}finally{benchStep=_bs;for(const f of ${JSON.stringify(MENTAH)})delete window[f];}const X=curR();
   return {O,BASE:{kind:BASE.kind,src:BASE.src,z:BASE.z,mode:BASE.mode,P:C(BASE.P)},cor:CORNER,jejak,
    B:X.B.map(b=>({zt:b.zt,zc:b.zc,berm:b.berm,A:b.A,toe:C(b.toe),crest:C(b.crest)})),
    S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,zmin:X.zmin,warn:X.warn,vol:X.vol&&{tot:X.vol.tot,area:X.vol.area},
    tin:X.tin&&{n:X.tin.X.length,t:X.tin.T.length/3},info:[...document.querySelectorAll('#res .info')].map(e=>e.textContent).filter(s=>/terlipat|melompat/.test(s))};})()`);
  const r=R[nm];console.log(nm,'B',r.B.length,'S',r.S.length,'jejak',r.jejak.length,'vol',r.vol&&Math.round(r.vol.tot));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
