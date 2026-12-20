// Kunci jawaban generator pit STAGING mode PUNCAK PIT (stg.base.mode = "top", tahap 10d) pada data/stage/stg.pit.json dari Pit Studio HTML 0.1.39.
// Sama dengan ekspor_desain.js, tetapi tiap skenario = pengubah JSON pada k.pit.json (bisa ditiru persis di uji Rust)
// dan halaman dimuat ulang per skenario (cache topoMask / topoAbove HTML segar).
// Pakai: node ekspor_stg_top.js <ps_html_dengan___T> <stg.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const MENTAH=[];
const top=(z,f)=>pj=>{pj.base.mode='top';pj.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const PL=[[500700,9100470],[500860,9100540],[500850,9100600],[500690,9100530]];
const st=(z,f)=>pj=>{pj.stg.base.mode='top';pj.stg.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const poly=pj=>{pj.stg.base.kind='poly';pj.stg.base.src=PL;};
const SKEN=[
 ['stg_top_300',``,st(300)],
 ['stg_top_320',``,st(320)],
 ['stg_top_280',``,st(280)],
 ['stg_top_300_jalan',``,st(300,pj=>{pj.rOn=true;})],
 ['stg_top_320_jalan',``,st(320,pj=>{pj.rOn=true;})],
 ['stg_top_poli',``,st(310,poly)],
 ['stg_top_poli_jalan',``,st(310,pj=>{poly(pj);pj.rOn=true;})],
 ['stg_top_timur',``,st(300,pj=>{pj.stg.base.kind='poly';pj.stg.base.src=[[500860,9100500],[501030,9100580],[501030,9100650],[500850,9100590]];})],
 ['stg_top_timur_jalan',``,st(300,pj=>{pj.stg.base.kind='poly';pj.stg.base.src=[[500860,9100500],[501030,9100580],[501030,9100650],[500850,9100590]];pj.rOn=true;})],
 ['stg_top_selatan_jalan',``,st(315,pj=>{pj.stg.base.kind='poly';pj.stg.base.src=[[500730,9100410],[500900,9100500],[500880,9100580],[500700,9100500]];pj.rOn=true;})],
 ['stg_top_selatan',``,st(315,pj=>{pj.stg.base.kind='poly';pj.stg.base.src=[[500730,9100410],[500900,9100500],[500880,9100580],[500700,9100500]];})],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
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
