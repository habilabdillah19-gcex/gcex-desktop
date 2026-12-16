// Ekspor input & hasil mbCalc (blok tambang + cadangan) demo K Pit Studio HTML 0.1.39: cara pusat dengan TIN presisi,
// cara pusat raster (PX.on=false) dan cara proporsional TIN.
const {siap}=require('./sch.js');const fs=require('fs');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);if(process.argv[4]){const by=[...fs.readFileSync(process.argv[4])];await p.evaluate(async([by,nm])=>window.__T(`(async(by,nm)=>{await gtLoad(new File([Uint8Array.from(by)],nm));GT.attr='au';GT.sg='sg';MB.sig=null;await mbCalc(true);})`)(by,nm),[by,require('path').basename(process.argv[4])]);}
const d=await p.evaluate(()=>window.__T(`(async()=>{const G=SCH.grid,R=MB.R,m=GT.m,A=a=>Array.from(a);
 const hasil=R=>({fl:A(R.fl).map(v=>v===v?v:null),z0:A(SCH.grid.z0).map(v=>v===v?v:null),cs:A(R.cs),cb:A(R.cb),smin:R.smin,bmin:R.bmin,L:R.L.map(o=>({key:o.key,k:o.k,s:o.s,b:o.b,vol:o.vol,bw:o.bw,unc:o.unc,t:A(o.t),gt:A(o.gt),nb:o.nb,ore:o.ore,met:o.met,g:o.g,waste:o.waste,wv:o.wv,tot:o.tot,sr:isFinite(o.sr)?o.sr:null,dom:o.dom,zt:o.zt,top:o.top,nm:o.nm,i:[o.i0,o.i1,o.j0,o.j1],nc:o.nc,xa:o.xa}))});
 const out={grid:{bx:G.bx,by:G.by,az:G.az,ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy,s0:G.s0,t0:G.t0,nx:G.nx,ny:G.ny,h:G.h,cx:A(G.cx),cy:A(G.cy),z0:A(G.z0).map(v=>v===v?v:null)},
  fl:A(R.fl).map(v=>v===v?v:null),cs:A(R.cs),cb:A(R.cb),smin:R.smin,bmin:R.bmin,bhE:R.bhE,flnm:R.flnm,sgD:+$('schsg').value||2.5,
  gt:{attr:GT.attr,sg:GT.sg,sgc:GT.sgc,rule:GT.rule,rules:GT.rules.map(r=>({lo:r.lo,hi:r.hi,m:r.m}))},
  m:{n:m.n,x:A(m.x),y:A(m.y),z:A(m.z),sx:A(m.sx),sy:A(m.sy),sz:A(m.sz),num:Object.fromEntries(Object.entries(m.num).map(([k,v])=>[k,A(v).map(x=>x===x?x:null)]))},
  pusat_tin:hasil(R)};
 PX.on=false;MB.sig=null;await mbCalc(true);out.pusat_raster=hasil(MB.R);
 PX.on=true;GT.rule='prop';MB.sig=null;await mbCalc(true);out.prop_tin=hasil(MB.R);out.mdl=GT.H&&GT.H.name;GT.rule='pusat';
 return out;})()`));
fs.writeFileSync(process.argv[3],JSON.stringify(d));const s=X=>{const L=X.L;let o=0,w=0;for(const q of L){o+=q.ore;w+=q.wv;}return L.length+' blok, ore '+Math.round(o)+' t, waste '+Math.round(w)+' BCM';};
console.log('m.n',d.m.n,'grid',d.grid.nx,'x',d.grid.ny,'bhE',d.bhE,'lantai',d.flnm,'gt',JSON.stringify(d.gt));for(const k of ['pusat_tin','pusat_raster','prop_tin'])console.log(k,s(d[k]));console.log(errs.join('\n')||'tanpa error');await b.close();})();
