// Kunci jawaban simulasi "Tarik jalur alat" (a31 schRun, schBnd, schRows, schCsv, schStr, schToTopo; a40 lantai blok tambang) Pit Studio HTML 0.1.45.
// Pakai: node ekspor_jalur.js <ps_T.html> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const A=[500700,9100560],B=[500960,9100600],off=(p,dx,dy)=>[p[0]+dx,p[1]+dy];
const SK=[
 {nm:'satu',set:{schlr:0},t:[['line',[A,B],{nb:4,fl:4,fm:'des'}]]},
 {nm:'dua_fleet',bnd:[[500690,9100500],[500990,9100520],[500960,9100700],[500720,9100680]],off:50,set:{schlr:45,schsd:3,schdt:'2026-12-30',schbx:4,schby:4,schh2:2.5},t:[
  ['line',[A,B],{nb:3,fl:2,rep:3,fm:'des',hl:true,hr:[[500960,9100600,330],[501050,9100620,325],[501200,9100700,320]],hn:3}],
  ['line',[off(B,0,14),off(A,0,14)],{nb:3,fl:2,rep:2,fm:'depth',fv:9,grp:'A1',nm:'kedua'}],
  ['line',[off(A,20,60),[500820,9100640],off(B,-20,70)],{nb:4,fl:3,rep:2,fm:'des',rlmin:290,grp:'A2',alat:'ex80',bkt:3.4,cyc:24,nu:2,start:3,hl:true,hk:'adt40',hp:39,hv:24,hr:null}]]},
 {nm:'urut_jalur',set:{schaz:30,schlr:0,schh2:5,schmg:0,schsd:2,schdt:''},t:[
  ['line',[A,B],{nb:4,fl:2,rep:2,fm:'rl',fv:300,ord:'jalur'}],['line',[off(A,0,20),off(B,0,20)],{nb:4,fl:3,rep:1,fm:'none',ord:'jalur',mbz:310}],['line',[off(A,0,40),off(B,0,40)],{nb:2,fl:1,rep:4,fm:'des',ord:'jalur',on:true,pm2:'prod',prod:900,unit:'tonh'}]]},
 {nm:'area',set:{schaz:90,schh2:2.5,schlr:60},t:[
  ['poly',[[500760,9100520],[500880,9100530],[500870,9100620],[500770,9100610]],{fm:'depth',fv:8,bat:60}],
  ['path',[off(A,0,90),[500800,9100690],off(B,0,90)],{fm:'rl',fv:300,wm:'m',w:30,pm:'lantai',start:2}],
  ['path',[off(A,-10,-30),off(B,-10,-30)],{fm:'des',nb:3,pm:'lapis',nu:2}]]},
];
(async()=>{const [html,kp,out]=process.argv.slice(2);const b=await chromium.launch(),p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',kp);await p.waitForTimeout(6000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await T(`$('rOn').checked=false;runNew()`);await T(`schOpen(true);caraSet('jalur');0`);await p.waitForTimeout(500);const R={};
 for(const sk of SK){R[sk.nm]=await T(`(()=>{const sk=${JSON.stringify(sk)};SCH.tasks.length=0;SCH.sim=null;SCH.grid=null;MB.R=null;clearTimeout(MB._t);const f=schPh();f.bnd=sk.bnd?sk.bnd.map(q=>[q[0],q[1],0]):null;f.off=sk.off||0;f.base=null;
  const set=Object.assign({schbx:5,schby:5,schh2:2.5,schaz:90,schmg:10,schsd:2,schdt:'2026-12-01',schsg:2.5,schlr:0,schhb:10},sk.set);$('schauto').checked=false;for(const k in set)$(k).value=set[k];
  for(const [ty,P,o] of sk.t){const t=schAdd(ty,P.map(q=>[q[0],q[1],topoZ(q[0],q[1])]),o);Object.assign(t,o);}clearTimeout(MB._t);for(const k in set)$(k).value=set[k];
  const strip=t=>{const o={};for(const k in t)if(!/^_/.test(k))o[k]=t[k];return o;},tugas=JSON.parse(JSON.stringify(SCH.tasks.map(strip)));schRun();clearTimeout(MB._t);const S=SCH.sim,G=SCH.grid;
  const fnv=a=>{let h=0x811c9dc5;const w=new Uint8Array(a.buffer,a.byteOffset,a.byteLength);for(let i=0;i<w.length;i++){h^=w[i];h=Math.imul(h,0x01000193)>>>0;}return h;},fs=s=>fnv(new TextEncoder().encode(s)),jum=a=>{let s=0;for(const v of a)if(v===v)s+=v;return s;};
  const srf=p=>{SCH.cur=null;const s=Float32Array.from(schSurf(p));return [p,fnv(s),jum(s)];},np=S.np,un={};for(const u of ['h','s','d','w','m','f','b']){$('schun').value=u;schBnd();un[u]=SCH.bd.length>60?SCH.bd.slice(0,60).map(q=>[q.a,q.b,q.lab]).concat([SCH.bd.length]):SCH.bd.map(q=>[q.a,q.b,q.lab]);}
  const tek={};const _dl=dl;dl=(d,nm)=>{tek[nm]=d;};try{$('schun').value='s';schBnd();schSet(Math.min(2,SCH.bd.length-1));var pk=SCH.p;schCsv();schStr(false);$('schun').value='d';schBnd();schStr(true);}finally{dl=_dl;}
  $('schun').value='s';schBnd();const n0=TP.length;const tp=schToTopo(Math.min(4,SCH.bd.length-1),'uji'),pt=SCH.p,L=tp.L;TP.splice(TP.indexOf(tp),1);TP.forEach(s=>s.on=true);afterTopo();
  /* posisi excavator & DT (schPaint) dan DT di jalur angkut (schAnimStep) pada jam & detik tertentu */
  const alat=[],kontur=[],_pn=performance.now.bind(performance);try{$('schun').value='h';schBnd();SCH.play=false;schShow(true);const sy=()=>W.scale.y;for(const i of [0,np>>2,np>>1,np-1]){SCH.cur=null;schSet(i);const g=SCH.mk.map(m=>m.visible?{L:m.userData.L,ex:m.userData.ex.map(e=>[e.position.x+O[0],O[1]-e.position.z,e.position.y/sy()+O[2],e.rotation.y]),tr:m.userData.tr.filter(q=>q.visible).map(e=>[e.position.x+O[0],O[1]-e.position.z,e.position.y/sy()+O[2],e.rotation.y])}:null);
   const jl=[];for(const d of [0,3.7,12.25]){performance.now=()=>d*1000;schAnimStep();jl.push([d,(SCH.tk||[]).filter(m=>m.visible).map(m=>[m.position.x+O[0],O[1]-m.position.z,m.position.y/sy()+O[2],m.rotation.y,m.userData.ld.visible?1:0,m.userData.bd.rotation.z-0.05,m.userData.L])]);}performance.now=_pn;alat.push([SCH.p,g,jl]);
    /* kontur teras (schContour): garis flitch, garis bench, label RL */const lb=[],_sp=sprite;sprite=function(t,c,k,v){lb.push([t,v.x+O[0],O[1]-v.z]);return _sp.apply(this,arguments);};try{schContour(schSurf(SCH.p));}finally{sprite=_sp;}kontur.push([SCH.p,SCH.ctG.children.filter(o=>o.isLineSegments).map(o=>{const a=o.geometry.attributes.position.array;return [o.material.color.getHex(),a.length,fnv(a)];}),lb]);}}finally{performance.now=_pn;}
  const csv=tek['pit_schedule_volume.csv'],s1=Object.entries(tek).find(q=>/_P\\d+\\.str$/.test(q[0]))[1],s2=tek['pit_schedule_semua_periode.str'];
  return {set,off:f.off,bnd:sk.bnd||null,tugas,grid:[G.nx,G.ny,G.s0,G.t0],np,vtot:S.vtot,ts:S.TS.map(s=>[schWn(s),s.vol,s.cells,s.done,s.cap,s.line?s.lines.map(l=>[l._v,l._s,l._d]):null]),first:fnv(S.first),srf:[0,np>>2,np>>1,np-1].map(srf),vv:S.VV.map(r=>r.reduce((a,b)=>a+b,0)),ps:fnv(Int32Array.from(S.PS.flat())),
   hd:S.HD.map((r,j)=>r.map(h=>h?[h.d,h.ct,h.need,h.f]:null)).filter(r=>r.some(h=>h)).slice(0,300),un,csv,pk,s1:s1.split('\\r\\n').slice(1).join('\\r\\n').length+':'+fs(s1.split('\\r\\n').slice(1).join('\\r\\n')),s2:s2.split('\\r\\n').length+':'+fs(s2.split('\\r\\n').slice(1).join('\\r\\n')),pt,topo:[L.length,L.reduce((a,l)=>a+l.length,0),jum(L.flat().map(q=>q[2])),jum(L.flat().map(q=>q[0]))],alat,kontur,O:Array.from(O)};})()`);const x=R[sk.nm];console.log(sk.nm,x.grid.slice(0,2).join('x'),'jam',x.np,'vol',x.vtot.toFixed(0),x.ts.map(t=>t[0]+' '+t[1].toFixed(0)).join(' | '),'hd',x.hd.length,x.s2,x.topo.slice(0,2).join('/'));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(dlg.join(' | '),'SELESAI');await b.close();})();
