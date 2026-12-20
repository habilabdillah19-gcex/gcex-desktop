// Kunci jawaban jalan tambang (tahap 9) dari Pit Studio HTML 0.1.39: runNew() dengan rOn=true pada project demo K
// (+ skenario turunan). Direkam berurutan (satu daftar `log`) setiap panggilan benchStep, downRamp dan legsFor (masukan &
// keluaran, termasuk keadaan objek jalan `rm`), serta hasil genUp / genDown / rampInward (sesudah regrade & taji).
// Penanda global ikut direkam per panggilan: CORNER, RDTMP (a92: putaran jalan bulat), RDINW (jalan ke dalam).
// Path Clipper → [[X,Y]...]; bilangan tak hingga / NaN → string "NaN" / "Infinity" / "-Infinity"; undefined dibuang.
// Pakai: node ekspor_jalan.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]> [2|3]  (2 = set SKEN2 → jalan2_k.json.gz, 3 = SKEN3 → jalan3_k.json.gz)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
// [nama, kode sesudah project dibuka, pengubah project sebelum dibuka]. Pengubah yang sama ada di tests/jalan_paritas.rs.
const SKEN=[
 ['k_jalan',``],
 ['k_jalan_bulat',``,pj=>{pj.cor='round';return pj;}],
 ['k_jalan_balik',``,pj=>{pj.dir='-1';return pj;}],
 ['k_jalan_lebar',``,pj=>{pj.prm.rW='16';pj.prm.rG='8';pj.rR='20';pj.rL='0';return pj;}],
 ['k_jalan_poligon',``,pj=>{pj.ovr=[];const c=[500900,9100600];const s=[];for(let i=0;i<7;i++){const t=i/7*2*Math.PI;s.push([c[0]+90*Math.cos(t)+(i%2?15:0),c[1]+60*Math.sin(t)]);}pj.base={kind:'poly',src:s,z:250,mode:'bot',extra:[]};return pj;}],
 ['k_jalan_tanpa_topo',``,pj=>{pj.topo=[];pj.pss='0';return pj;}],
];
// set kedua (tahap 9e): arah tarikan rs/rv, jalan berikutnya rx (a85), pola spiral, jalan bertemu (a19)
const L=[[500650.77880928316,9100465.552480625],[501002.5268795705,9100662.271302931]];
const SKEN2=[
 ['k_tarik',``,pj=>{pj.base.rs=[500700,9100430];pj.base.rv=[30,-5];return pj;}],
 ['k_rx',``,pj=>{pj.base.rx=[{rs:[501040,9100690],rv:[-20,-12]}];return pj;}],
 ['k_rx_flip',``,pj=>{pj.base.rx=[{rs:[501040,9100690],rv:[-20,-12],flip:true}];return pj;}],
 ['k_rx2',``,pj=>{pj.base.rx=[{rs:[501040,9100690],rv:[-20,-12]},{rs:[500850,9100640],rv:[25,10]}];return pj;}],
 ['k_gabung',``,pj=>{const a=pj.base.src[0],b=pj.base.src[4];pj.base.rx=[{rs:a,rv:[b[0]-a[0],b[1]-a[1]]}];return pj;}],
 ['k_gabung_b',``,pj=>{const a=pj.base.src[0],b=pj.base.src[4];pj.base.rx=[{rs:a,rv:[a[0]-b[0],a[1]-b[1]]}];return pj;}],
 // rpat tidak tersimpan di .pit.json dan tidak dikembalikan saat project dibuka: spiral harus skenario TERAKHIR
 ['k_spiral',`$('rpat').querySelector('[data-v=spiral]').click();`],
];
// set ketiga (tahap 9f): pola jalan lurus bebas (rpat free) — tanpa / dengan arah tarikan
const FREE=`$('rpat').querySelector('[data-v=free]').click();`;
const SKEN3=[
 ['k_free',FREE],
 ['k_free_tarik',FREE,pj=>{pj.base.rs=[500700,9100430];pj.base.rv=[30,-5];return pj;}],
 ['k_free_rx',FREE,pj=>{pj.base.rs=[500700,9100430];pj.base.rv=[30,-5];pj.base.rx=[{rs:[501040,9100690],rv:[-20,-12]}];return pj;}],
];
(async()=>{const [html,pj,out,set]=process.argv.slice(2);const SK=set==='3'?SKEN3:set==='2'?SKEN2:SKEN;const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SK){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(2600);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{$('rOn').checked=true;${mod}
   const ser=(v,d)=>{d=d||0;if(d>12)return '…';if(typeof v==='number')return isFinite(v)?v:String(v);if(v===null||typeof v!=='object')return v;
    if(Array.isArray(v)){if(v.length&&v[0]&&typeof v[0]==='object'&&'X' in v[0])return v.map(q=>[q.X,q.Y]);return v.map(x=>ser(x,d+1));}
    if('X' in v&&'Y' in v)return [v.X,v.Y];const o={};for(const k of Object.keys(v)){if(v[k]===undefined||typeof v[k]==='function')continue;o[k]=ser(v[k],d+1);}return o;};
   const C=P=>P?P.map(r=>r.map(q=>[q.X,q.Y])):null;const flag=()=>({cor:CORNER,rdtmp:RDTMP,rdinw:RDINW});
   const roadsS=rs=>(rs||[]).map(r=>ser(r));const log=[];const W={};
   const _bs=benchStep,_dr=downRamp,_lf=legsFor,_gu=genUp,_gd=genDown,_ri=rampInward;
   benchStep=function(st,ramps,o){const e={k:'bs',f:flag(),st:{up:st.up,z:st.z,P:C(st.P),pend:(st.pend||[]).length,K:C(st.K)},ramps:ser(ramps),
     o:{zref:ser(o.zref),zmax:ser(o.zmax),zmin:ser(o.zmin),clamp:!!o.clamp,inward:!!o.inward,noK:!!o.noK,noAdopt:!!o.noAdopt}};log.push(e);
    const r=_bs.apply(this,arguments);e.r={stop:r.stop||null,warn:r.warn,ramps:r.ramps?ser(r.ramps):null,
     bench:r.bench?{zt:r.bench.zt,zc:r.bench.zc,toe:C(r.bench.toe),crest:C(r.bench.crest),berm:r.bench.berm,A:r.bench.A,roads:roadsS(r.bench.roads),join:ser(r.bench.join)}:null,
     next:r.next?{P:C(r.next.P),z:r.next.z,K:C(r.next.K)}:null};return r;};
   downRamp=function(st,rm,p,rp,mode,z,z0,up,oo){const e={k:'dr',f:flag(),P:C(st.P),rm:ser(rm),p:ser(p),mode,z,z0,up,oo:oo?{zref:ser(oo.zref),inward:!!oo.inward}:null};log.push(e);
    const r=_dr.apply(this,arguments);e.r={add:C(r.add),roads:roadsS(r.roads),warn:r.warn,rm:ser(r.rm)};return r;};
   legsFor=function(Rr,s0,dir,Lr0,ramp,mode,L0,okf){const r=_lf.apply(this,arguments);log.push({k:'lf',r:ser(Rr.r),s0,dir,Lr0,ramp:{sbs:ser(ramp.sbs),strike:ser(ramp.strike),win:ramp.win,minLeg:ramp.minLeg,minTail:ramp.minTail,run:ramp.run},mode,L0,okf:!!okf,out:ser(r)});return r;};
   const hasilB=B=>B.map(b=>({zt:b.zt,zc:b.zc,toe:C(b.toe),crest:C(b.crest),berm:b.berm,A:b.A,roads:roadsS(b.roads),join:ser(b.join)}));
   genUp=function(P0,z0,o){log.push({k:'gu0',f:flag(),nramps:(o.ramps||[]).length});const r=_gu.apply(this,arguments);log.push({k:'gu',f:flag(),B:hasilB(r.B),warn:r.warn,rg:ser(r.B._rg),shfb:ser(window.__SHFB)});return r;};
   genDown=function(C0,zc0,o){log.push({k:'gd0',f:flag()});let r;try{r=_gd.apply(this,arguments);}catch(e){log.push({k:'gd',err:e.message});throw e;}log.push({k:'gd',f:flag(),B:hasilB(r.B),warn:r.warn,floor:r.floor?{z:r.floor.z,P:C(r.floor.P)}:null});return r;};
   rampInward=function(ss,rOut,zmax){log.push({k:'ri0'});let r;try{r=_ri.apply(this,arguments);}catch(e){log.push({k:'ri',err:e.message});throw e;}log.push({k:'ri',ok:!!r,B:r?hasilB(r.B):null,warn:r?r.warn:null});return r;};
   try{runNew();}finally{benchStep=_bs;downRamp=_dr;legsFor=_lf;genUp=_gu;genDown=_gd;rampInward=_ri;}const X=curR();
   return {O,cor:CORNER,log,B:hasilB(X.B),S:X.S.map(s=>ser(s)),foot:X.foot,zmin:X.zmin,warn:X.warn};})()`);
  const r=R[nm];const n={};for(const e of r.log)n[e.k]=(n[e.k]||0)+1;console.log(nm,'B',r.B.length,'S',r.S.length,JSON.stringify(n),JSON.stringify(r.warn));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
