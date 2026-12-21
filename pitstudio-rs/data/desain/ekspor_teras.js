// Kunci a23 Lantai bertingkat + jalan tengah (TER) pada mode BATAS TOPO, Pit Studio HTML 0.1.39 (turunan ekspor_topo.js).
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
const TS=(line,z0,land)=>`__PS3.ter.set(${JSON.stringify(line)},${z0==null?'""':z0},${land});__PS3.ter.on(true);`;
const SKEN=[
 ['ter_bs_ns',TS([[500890,9100710],[500890,9100490]],null,20),topo(240,BS)],
 ['ter_bs_sn',TS([[500890,9100490],[500890,9100710]],null,20),topo(240,BS)],
 ['ter_bs_land0',TS([[500890,9100710],[500890,9100490]],null,0),topo(240,BS)],
 ['ter_bs_z0',TS([[500890,9100710],[500900,9100600],[500880,9100490]],330,25),topo(240,BS)],
 ['ter_pl',TS([[500900,9100690],[500910,9100550]],null,20),topo(240,PL)],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{${mod}
   const C=P=>P.map(r=>r.map(q=>[q.X,q.Y]));const jejak=[];const _bs=benchStep;benchStep=function(st,ramps,o){const r=_bs.apply(this,arguments);
    jejak.push({up:st.up,z:st.z,P:C(st.P),pend:(st.pend||[]).length,stop:r.stop||null,toe:r.bench?C(r.bench.toe):null,crest:r.bench?C(r.bench.crest):null,berm:r.bench?r.bench.berm:null,next:r.next?C(r.next.P):null,warn:r.warn});return r;};
   let TI='';try{runNew();TI=TER.info;}finally{benchStep=_bs;__PS3.ter.on(false);for(const f of ${JSON.stringify(MENTAH)})delete window[f];}const X=curR();
   return {TI,TZ0:TER.z0,O,BASE:{kind:BASE.kind,src:BASE.src,z:BASE.z,mode:BASE.mode,P:C(BASE.P)},cor:CORNER,jejak,
    B:X.B.map(b=>({zt:b.zt,zc:b.zc,berm:b.berm,A:b.A,toe:C(b.toe),crest:C(b.crest)})),
    S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,zmin:X.zmin,warn:X.warn,vol:X.vol&&{tot:X.vol.tot,area:X.vol.area},
    tin:X.tin&&{n:X.tin.X.length,t:X.tin.T.length/3},info:[...document.querySelectorAll('#res .info')].map(e=>e.textContent).filter(s=>/terlipat|melompat/.test(s))};})()`);
  const r=R[nm];console.log(nm,'B',r.B.length,'S',r.S.length,'jejak',r.jejak.length,'vol',r.vol&&Math.round(r.vol.tot));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
