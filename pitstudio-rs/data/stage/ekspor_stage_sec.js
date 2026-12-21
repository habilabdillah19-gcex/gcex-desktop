// Kunci jawaban a66 (staging menempel pit final per sektor) — sama dengan ekspor_stage_run.js ditambah FIN.sec; dijalankan pada stg_sec.pit.json
// Kunci jawaban run staging (tahap 10b/10c) dari Pit Studio HTML 0.1.39: buka data/stage/stg.pit.json (mode stage),
// Buat staging dengan rOn = false (sg_0) dan rOn = true (sg_1). Direkam berurutan: finRoadAdopt (fa), benchStep (bs),
// startSet (ss), genUp (gu), lalu hasil curR() (B, S, warn, foot) dan FIN.hits.
// Pakai: node ekspor_stage_run.js <ps_html_dengan___T> <stg.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,fp,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await p.setInputFiles('#pjo',fp);await p.waitForTimeout(4000);const R={};
 for(const ron of [false,true]){const nm='sg_'+(ron?1:0);
  R[nm]=await T(`(()=>{$('rOn').checked=${ron};
   const ser=(v,d)=>{d=d||0;if(d>12)return '…';if(typeof v==='number')return isFinite(v)?v:String(v);if(v===null||typeof v!=='object')return v;
    if(Array.isArray(v)){if(v.length&&v[0]&&typeof v[0]==='object'&&'X' in v[0])return v.map(q=>[q.X,q.Y]);return v.map(x=>ser(x,d+1));}
    if('X' in v&&'Y' in v)return [v.X,v.Y];const o={};for(const k of Object.keys(v)){if(v[k]===undefined||typeof v[k]==='function')continue;o[k]=ser(v[k],d+1);}return o;};
   const C=P=>P?P.map(r=>r.map(q=>[q.X,q.Y])):null;const log=[];
   const hasilB=B=>B.map(b=>({zt:b.zt,zc:b.zc,toe:C(b.toe),crest:C(b.crest),berm:b.berm,A:b.A,roads:(b.roads||[]).map(r=>ser(r)),join:ser(b.join)}));
   const _fa=finRoadAdopt,_bs=benchStep,_ss=startSet,_gu=genUp;
   const raw=[];finRoadAdopt=function(P,z0,z1,up,prevC){const r=_fa.apply(this,arguments);raw.push({P,z0,z1,r});log.push({k:'fa',P:C(P),z0,z1,up,prevC:C(prevC),r:r?{C:C(r.C),strs:ser(r.strs),lo:ser(r.lo),lo2:ser(r.lo2),dirv:ser(r.dirv),hi:ser(r.hi)}:null});return r;};
   benchStep=function(st,ramps,o){const e={k:'bs',st:{up:st.up,z:st.z,P:C(st.P),FC:C(st.FC),pend:(st.pend||[]).length},ramps:ser(ramps)};log.push(e);const r=_bs.apply(this,arguments);
    e.r={stop:r.stop||null,warn:r.warn,ramps:r.ramps?ser(r.ramps):null,bench:r.bench?hasilB([r.bench])[0]:null,next:r.next?{P:C(r.next.P),z:r.next.z,FC:C(r.next.FC)}:null};return r;};
   startSet=function(CL){const r=_ss.apply(this,arguments);log.push({k:'ss',z0:r.z0,P0:C(r.P0),floors:r.floors.map(f=>({z:f.z,P:C(f.P)})),flcw:ser(window.__FLCW)});return r;};
   genUp=function(P0,z0,o){log.push({k:'gu0',n:(o.ramps||[]).length});const r=_gu.apply(this,arguments);log.push({k:'gu',B:hasilB(r.B),warn:r.warn});return r;};
   try{runNew();}finally{finRoadAdopt=_fa;benchStep=_bs;startSet=_ss;genUp=_gu;}const X=curR();
   /* varian sintetis (hanya sg_0): area staging dikecilkan 6 / 14 m, tanpa dan dengan badan jalan bench sebelumnya (prevC) → cabang lanjutan */
   const fav=[];if(!${ron})for(let i=0;i<raw.length;i++){const q=raw[i],pc=i>0&&raw[i-1].r?raw[i-1].r.C:null;
    for(const d of [6,14]){const P2=cOff(q.P,-d);if(!P2.length)continue;for(const c of (pc?[null,pc]:[null])){const r=_fa(P2,q.z0,q.z1,true,c);
     fav.push({P:C(P2),z0:q.z0,z1:q.z1,prevC:C(c),r:r?{C:C(r.C),strs:ser(r.strs),lo:ser(r.lo),lo2:ser(r.lo2),dirv:ser(r.dirv),hi:ser(r.hi)}:null});}}}
   /* varian sintetis joinRoads (hanya sg_1): RL sambung 250/270/290, crest teratas dikecilkan 0/80/150 m */
   const jrv=[];if(${ron}){const B0=X.B,top=B0[B0.length-1];for(const zj of [250,270,290])for(const d of [0,80,150]){const cr=d?cOff(top.crest,-d):top.crest;
    const B1=B0.map((b,i)=>Object.assign({},b,{join:i===0?zj:undefined},i===B0.length-1?{crest:cr}:{}));const r=joinRoads(B1);window.__SMX=null;
    jrv.push({zj,crest:C(cr),zc:top.zc,r:r.map(s=>({z:s.z,pts:s.pts}))});}}
   return {MODE,log,jrv,B:hasilB(X.B),S:X.S.map(s=>ser(s)),foot:X.foot,warn:X.warn,hits:[...(FIN.hits||[])],fav,sec:FIN.sec?{n:FIN.sec.n,N:FIN.sec.N,Z:FIN.sec.Z.map(r=>r.map(q=>[q.X,q.Y]))}:null};})()`);
  const r=R[nm];const n={};for(const e of r.log)n[e.k]=(n[e.k]||0)+1;console.log(nm,r.MODE,'B',r.B.length,'S',r.S.length,JSON.stringify(n),'fav',r.fav.length,r.fav.filter(x=>x.r).length);}
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
