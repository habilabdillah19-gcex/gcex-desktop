// Kunci jawaban blok tambang dari pit yang didesain (a40 mbAuto / mbFloor / mbCalc, a31 schGridFit, a41 uxBndDesign), kalender plCal
// (a54 + a67) dan kapasitas pustaka unit (a53) Pit Studio HTML 0.1.45.
// Pakai: node ekspor_blok.js <ps_T.html> <k.pit.json> <demo_k.mdl> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib'),path=require('path');
const SK=[
 {nm:'bawaan'},
 {nm:'miring',u:{bench:5,strip:25,blok:50,az:37.5}},
 {nm:'manual',u:{bench:7.5,strip:30,blok:45,az:120,otomatis:false,kotak:7,lapis:3,tepi:0}},
 {nm:'poligon',u:{bench:10,strip:16,blok:24,az:0},bnd:[[500760,9100500],[500930,9100520],[500900,9100680],[500770,9100640]]},
 {nm:'kadar',u:{bench:5,strip:20,blok:20,az:90},bm:true},
];
(async()=>{const [html,kp,mdl,out]=process.argv.slice(2);const b=await chromium.launch(),p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',kp);await p.waitForTimeout(6000);const T=s=>p.evaluate(s=>window.__T(s),s);
 const R={blok:{}};R.vol=await T(`$('rOn').checked=false;runNew();RES.vol=volOf(RES);RES.vol.tot`);
 await T(`schOpen(true)`);await p.waitForTimeout(600);R.batas=await T(`uxBndDesign();schPh().bnd.map(q=>[q[0],q[1]])`);
 for(const sk of SK){if(sk.bm){const buf=fs.readFileSync(mdl);await p.evaluate(([s,nm])=>{window.__MB64=s;window.__MNM=nm;},[buf.toString('base64'),path.basename(mdl)]);
   await T(`(async()=>{const s=atob(window.__MB64),a=new Uint8Array(s.length);for(let i=0;i<s.length;i++)a[i]=s.charCodeAt(i);await gtLoad(new File([a],window.__MNM));})()`);await p.waitForTimeout(2500);}
  R.blok[sk.nm]=Object.assign({},sk,await T(`(async()=>{const u=${JSON.stringify(Object.assign({bench:10,strip:20,blok:40,az:90,otomatis:true,kotak:5,lapis:2.5,tepi:10},sk.u))};clearTimeout(MB._t);
   $('mbbh').value=u.bench;$('mbsw').value=u.strip;$('mbbl').value=u.blok;$('schaz').value=u.az;$('schauto').checked=u.otomatis;$('schbx').value=$('schby').value=u.kotak;$('schh2').value=u.lapis;$('schmg').value=u.tepi;
   const b=${JSON.stringify(sk.bnd||null)};if(b)schPh().bnd=b.map(q=>[q[0],q[1],0]);else uxBndDesign();clearTimeout(MB._t);SCH.grid=null;const r=await mbCalc(true),G=SCH.grid,nn=v=>v===v?v:null,A=(a,f)=>Array.from(a,f||nn);
   const fnv=a=>{let h=0x811c9dc5;const w=new Uint8Array(a.buffer,a.byteOffset,a.byteLength);for(let i=0;i<w.length;i++){h^=w[i];h=Math.imul(h,0x01000193)>>>0;}return h;};
   return {ukur:{bench:r.bhE,strip:r.ns*G.by,blok:r.nk*G.bx,kotak:G.bx,lapis:G.h},grid:{nx:G.nx,ny:G.ny,s0:G.s0,t0:G.t0,ux:G.ux,uy:G.uy},z0:fnv(G.z0),fl:fnv(r.fl),z0s:A(G.z0).reduce((s,v)=>s+(v||0),0),fls:A(r.fl).reduce((s,v)=>s+(v||0),0),
    cs:fnv(Int32Array.from(r.cs,v=>v<-1e8?-1:v-r.smin+1)),cb:fnv(Int32Array.from(r.cb,v=>v<-1e8?-1:v-r.bmin+1)),aturan:{attr:GT.attr,sg:GT.sg||'',sgc:GT.sgc,prop:GT.rule==='prop',sg_vol:+$('schsg').value||2.5,kelas:GT.rules.map(q=>({nama:q.m,lo:+q.lo,hi:q.hi===''||q.hi==null?null:+q.hi}))},
    blok:r.L.map(o=>[o.key,o.vol,o.ore,o.met,o.waste,o.wv,o.nb,o.i0,o.i1,o.j0,o.j1])};})()`));const x=R.blok[sk.nm];console.log(sk.nm,JSON.stringify(x.ukur),x.grid.nx,x.grid.ny,'blok',x.blok.length,'vol',x.blok.reduce((s,q)=>s+q[1],0).toFixed(0),'ore',x.blok.reduce((s,q)=>s+q[2],0).toFixed(0));}
 R.klik=await T(`(()=>{PL.q=[];PL.qN=0;const o=[],B=MB.R.L.filter(q=>q.vol>1||q.nb>0),top=(s,b)=>B.filter(q=>q.s===s&&q.b===b).sort((x,y)=>y.k-x.k)[0];const ko=[];for(const q of B)if(!ko.some(z=>z[0]===q.s&&z[1]===q.b))ko.push([q.s,q.b]);const K=ko.sort((x,y)=>B.filter(q=>q.s===x[0]&&q.b===x[1]).length-B.filter(q=>q.s===y[0]&&q.b===y[1]).length),ps=[K[0],K[K.length>>1],K[K.length-1]];
  const urut=[[0],[1],[1],[2],[2,1],[2],'!',[0],[1],[1,1],[1,1],[2],'!',[2],[0],'!',[0],[0],'!',[0],[2,1],[2,1]];for(const u of urut){if(u==='!'){PL.qN=PL.q.length;o.push(['!']);continue;}const c=ps[u[0]],t=top(c[0],c[1]);plQClick(t,!!u[1]);o.push([t.key,u[1]||0,PL.q.slice()]);}return o;})()`);
 R.unit=await T(`ulDef().concat([Object.assign({},ulDef()[0],{id:'m',alat:'man',prod:321.5}),Object.assign({},ulDef()[3],{ff:0.9,cyc:33,eff:0.75,sw:35,sch:10,pa:85,ua:72})]).map(u=>Object.assign({},u,{kap:ulCap(u)}))`);
 R.kal=await T(`(()=>{const o=[];for(const c of [{t:'shift',start:'2026-12-30',sh:2,off:[0],lib:'2027-01-01'},{t:'shift',start:'2028-02-28',sh:3},{t:'hari',start:'2026-12-24',sh:2,off:[0,6],lib:'2026-12-25, 2027-01-01'},{t:'minggu',start:'2027-02-20',sh:3,off:[0],lib:'2027-03-11'},{t:'bulan',start:'2026-11-17',sh:2,off:[0]}]){plCfg().cal=c;const iso=d=>d.getFullYear()+'-'+(d.getMonth()+1)+'-'+d.getDate();o.push({c,P:plCal(40).map(q=>[q.lab,q.shifts,iso(q.d0),iso(q.d1)])});}return o;})()`);
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log('batas',R.batas.length,'unit',R.unit.length,dlg.join(' | '),'SELESAI');await b.close();})();
