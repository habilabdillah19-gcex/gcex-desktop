// Kunci grade × tonnage per periode jadwal jalur alat (a36 gtNeed / gtPhase / gtAgg / gtCsvX) dan "Turun per bench" (a39 schElev), Pit Studio HTML 0.1.45.
// Pakai: node ekspor_gt_jalur.js <ps_T.html> <k.pit.json> <berkas.mdl> <keluaran.json.gz> <atribut kategori> <batas>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib'),path=require('path');
const A=[500700,9100560],B=[500960,9100600],off=(p,dx,dy)=>[p[0]+dx,p[1]+dy],BND=[[500690,9100500],[500990,9100520],[500960,9100700],[500720,9100680]];
const dua=[['line',[A,B],{nb:3,fl:2,rep:3,fm:'des'}],['line',[off(A,20,60),off(B,-20,70)],{nb:4,fl:3,rep:2,fm:'des',grp:'A2',nu:2,start:3}]];
const SK=[
 {nm:'dua_fleet',bnd:BND,set:{schlr:45,schsd:3,schbx:4,schby:4},t:dua,un:['d','b']},
 {nm:'dua_fleet_prop',bnd:BND,rule:'prop',set:{schlr:45,schsd:3,schbx:4,schby:4},t:dua,un:['d','b']},
 {nm:'dua_fleet_kat',kat:1,bnd:BND,set:{schlr:45,schsd:3,schbx:4,schby:4},t:dua,un:['d']},
 {nm:'miring_sg',set:{schaz:30,schlr:0,schh2:5,schmg:0},sg:'',sgc:2.4,t:[['line',[A,B],{nb:6,fl:2,rep:3,fm:'none'}]],un:['s','f']},
 {nm:'turun_bench',bnd:BND,elev:10,set:{schlr:0,schh2:5},t:[],un:['b']},
 {nm:'turun_jalur',bnd:BND,elev:5,set:{schlr:60},t:dua,un:['b']},
];
(async()=>{const [html,kp,mdl,out,KA,KB]=process.argv.slice(2);const b=await chromium.launch(),p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',kp);await p.waitForTimeout(6000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await T(`AG.on=false;$('rOn').checked=false;runNew()`);await T(`schOpen(true);caraSet('jalur');0`);await p.waitForTimeout(500);
 await T(`(async()=>{const s=atob('${fs.readFileSync(mdl).toString('base64')}'),u=new Uint8Array(s.length);for(let i=0;i<s.length;i++)u[i]=s.charCodeAt(i);SCH.sim=null;await gtLoad(new File([u],'${path.basename(mdl)}'));})()`);const R={};
 for(const sk of SK){R[sk.nm]=await T(`(async()=>{const sk=${JSON.stringify(sk)};const sg0=GT.sg,sgc0=GT.sgc;SCH.tasks.length=0;SCH.sim=null;SCH.grid=null;SCH.pi=0;SCH.p=0;SCH.cur=null;$('schun').value='d';MB.R=null;clearTimeout(MB._t);const f=schPh();f.bnd=sk.bnd?sk.bnd.map(q=>[q[0],q[1],0]):null;f.off=0;f.base=null;f.lock=false;
  const set=Object.assign({schbx:5,schby:5,schh2:2.5,schaz:90,schmg:10,schsd:2,schdt:'2026-12-01',schsg:2.5,schlr:0,schhb:10},sk.set);$('schauto').checked=false;for(const k in set)$(k).value=set[k];
  GT.rule=sk.rule||'pusat';GT.sfOn=!!sk.kat;GT.sx=sk.kat?'${KA}':'';GT.cats=[{nm:'Oxide',lo:'',hi:${KB}},{nm:'Sulfide',lo:${KB},hi:''}];GT.ex=sk.kat?['${KA}']:[];if('sg' in sk)GT.sg=sk.sg;if(sk.sgc)GT.sgc=sk.sgc;
  for(const [ty,P,o] of sk.t){const t=schAdd(ty,P.map(q=>[q[0],q[1],topoZ(q[0],q[1])]),o);Object.assign(t,o);}clearTimeout(MB._t);for(const k in set)$(k).value=set[k];
  if(sk.elev){$('mbbh').value=sk.elev;await schElev();}
  const strip=t=>{const o={};for(const k in t)if(!/^_/.test(k))o[k]=t[k];return o;},tugas=JSON.parse(JSON.stringify(SCH.tasks.map(strip)));if(!sk.elev)schRun();clearTimeout(MB._t);
  while(GT.busy)await new Promise(r=>setTimeout(r,50));GT.win=null;GT.m=null;await gtRun();while(GT.busy)await new Promise(r=>setTimeout(r,50));
  const o={set,bnd:sk.bnd||null,tugas,elev:sk.elev||0,rule:GT.rule,kat:GT.sfOn?GT.cats:null,sx:GT.sx,ex:GT.ex,attr:GT.attr,sg:GT.sg,sgc:GT.sgc,rules:GT.rules,np:SCH.sim.np,vtot:SCH.sim.vtot,mn:GT.m.n,win:[GT.win.zlo,GT.win.zhi],nIn:GT.res.nIn,unc:GT.res.unc,nrek:GT.res.out.length/7,un:{},kls:{}};
  /* warna 'kelas material' (a36 schPaint): kelas blok terakhir per kotak s/d jam p; -2 = belum */for(const p of [0,Math.floor(o.np/2),o.np-1]){const O=GT.res.out,n=SCH.grid.nx*SCH.grid.ny,best=new Int32Array(n).fill(-1),bk=new Int16Array(n).fill(-2);for(let i=0;i<O.length;i+=7){const pp=O[i],c=O[i+6];if(pp<=p&&pp>=best[c]){best[c]=pp;bk[c]=O[i+2];}}o.kls[p]=[...bk];}
  const hb=sk.elev?$('schhb').value:set.schhb;o.hb=+hb;
  for(const u of sk.un){$('schhb').value=hb;$('schun').value=u;schBnd();const X={out:GT.res.out,B:gtBand(),np:SCH.sim.np,TS:SCH.sim.TS,fl:true},a=gtAgg(X),ar=q=>[...q.t,...q.gt,...q.v,...q.xm,...q.xt,...(q.c?q.c.flatMap(ar):[])];const kel={};
   const _dl=dl;let csv={};dl=(d,nm)=>{csv[nm]=d;};try{GT.fleet=false;gtCsv();GT.fleet=true;gtCsv();}finally{dl=_dl;GT.fleet=false;}
   const h=[];{const _d=dl;const g=[];dl=(d)=>g.push(d);try{GT.fleet=false;gtCsv();GT.fleet=true;gtCsv();}finally{dl=_d;GT.fleet=false;}h.push(...g);}
   o.un[u]={lab:a.B.map(b=>b.lab),r:a.rows.map(r=>r.map(ar)),tot:ar(a.tot),dl:Object.entries(a.dl),csv:h.map(s=>s.split('\\r\\n\\r\\n')[0])};}
  GT.sg=sg0;GT.sgc=sgc0;return o;})()`);const x=R[sk.nm];console.log(sk.nm,x.tugas.length,'jam',x.np,'vol',x.vtot.toFixed(0),'blok',x.mn,x.nIn,'unc',x.unc.toFixed(1),Object.entries(x.un).map(([u,q])=>u+':'+q.lab.length+' '+q.tot.slice(0,3).map(v=>v.toFixed(0)).join('/')).join(' '));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(dlg.join(' | '),'SELESAI');await b.close();})();
