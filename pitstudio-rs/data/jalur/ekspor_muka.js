// Kunci jawaban a31 "Desain dari face position" (schFaceRing, schFaceFloor, schFaceDesign) Pit Studio HTML 0.1.45.
// Pakai: node ekspor_muka.js <ps_T.html> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const SK={
 area:{set:{schaz:90},t:[['poly',PL,{fm:'depth',fv:15}]]},
 miring:{set:{schaz:25,schh2:5,schlr:45},t:[['poly',[[500740,9100500],[500960,9100520],[500940,9100640],[500760,9100620]],{fm:'rl',fv:330}]]},
 // dinding curam: volume jadwal berada di antara dua geser batas (interpolasi)
 sedang:{prm:{pA:80,pB:1,rW:10},t:[['poly',[[500780,9100540],[500920,9100550],[500910,9100620],[500790,9100610]],{fm:'rl',fv:325}]]},
 // pit terlalu dangkal: HTML melaporkan gagal
 dangkal:{set:{schaz:90},t:[['poly',[[500700,9100480],[500980,9100500],[500990,9100680],[500720,9100660]],{fm:'depth',fv:5}]]},
};
(async()=>{const [html,kp,out]=process.argv.slice(2);const b=await chromium.launch(),R=process.env.ONLY?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{};
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',kp);await p.waitForTimeout(6000);const T=s=>p.evaluate(s=>window.__T(s),s);
  await T(`schOpen(true);caraSet('jalur');0`);await p.waitForTimeout(500);
  R[nm]=await T(`(()=>{const sk=${JSON.stringify(sk)};for(const k in sk.prm||{})$(k).value=sk.prm[k];SCH.tasks.length=0;SCH.sim=null;SCH.grid=null;MB.R=null;clearTimeout(MB._t);const f=schPh();f.bnd=null;f.base=null;
   const set=Object.assign({schbx:5,schby:5,schh2:2.5,schaz:90,schmg:10,schsd:2,schdt:'2026-12-01',schsg:2.5,schlr:0,schhb:10},sk.set);$('schauto').checked=false;
   for(const [ty,P,o] of sk.t){const t=schAdd(ty,P.map(q=>[q[0],q[1],topoZ(q[0],q[1])]),o);Object.assign(t,o);}clearTimeout(MB._t);for(const k in set)$(k).value=set[k];
   const strip=t=>{const o={};for(const k in t)if(!/^_/.test(k))o[k]=t[k];return o;},tugas=JSON.parse(JSON.stringify(SCH.tasks.map(strip)));schRun();clearTimeout(MB._t);
   /* tidak ada cache antar-simulasi: tiap auRunOne mulai segar */const _a=auRunOne;auRunOne=function(c){try{delete BASE._ta;TMK=null;}catch(_){}AU.b0=null;return _a.apply(this,arguments);};
   window.__semua=[];const _d=schFaceDesign;return {set,prm:sk.prm||{},tugas,vtot:SCH.sim.vtot,ring:schFaceRing(),zf:schFaceFloor()};})()`);
  const t0=Date.now();await T(`schFaceDesign();0`);while(await T(`SCHFD.busy`))await p.waitForTimeout(500);
  R[nm].res=await T(`SCHFD.res.map(r=>r.err?{nm:r.c.nm,err:r.err,o:r.o,zf:r.zf}:{nm:r.c.nm,o:r.o,zf:r.zf,floor:r.floorZ,vol:r.vol,dv:r.dv,sc:r.sc,noAcc:r.noAcc,sb:r.sb,brk:r.brk,off:r.off,len:r.q&&r.q.len,ring:r.ring.length,S:benchStrings(r.B,r.floor).map(s=>[s.t,s.z,s.pts.length,s.pts.reduce((a,q)=>a+q[0]-500000+(q[1]-9100000)+q[2],0)])})`);
  R[nm].galat=await T(`$('schfdr').innerText.slice(0,200)`);
  console.log(nm,'ring',R[nm].ring.length,'zf',R[nm].zf,'vol',R[nm].vtot.toFixed(0),((Date.now()-t0)/1000).toFixed(0)+' dtk',JSON.stringify(R[nm].res.map(r=>[r.nm,r.o,r.zf,Math.round(r.vol),+(+r.sc).toFixed(2),r.err])),dlg.join(' | '),R[nm].res.length?'':R[nm].galat);await p.close();};
 await Promise.all(Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY===n).map(satu));const Q={};for(const n in SK)Q[n]=R[n];fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(Q),{level:9}));console.log('SELESAI');await b.close();})();
