// Kunci jawaban alat bantu digitasi a3 Pit Studio HTML 0.1.39 (demo K): angAt, chamferPts (dengan topoZ), dgaMin, dgaLock,
// topoSnap (indeks sel 10 m string topo), dgaSnap (segmen string desain). Titik uji acak berbenih tetap.
// Pakai: node ekspor_digit.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);
 const R=await T(`(()=>{let sd=12345;const rnd=()=>{sd=(sd*1103515245+12345)%2147483648;return sd/2147483648;};
  let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const s of TP)for(const l of s.L)for(const q of l){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1]);}
  const P=()=>[x0+(x1-x0)*rnd(),y0+(y1-y0)*rnd()];
  const ang=[];for(let i=0;i<40;i++){const a=P(),b=P(),c=i%7===0?b.slice():P();ang.push({a,b,c,r:angAt(a,b,c)});}
  const ch=[];for(let i=0;i<12;i++){const n=3+Math.floor(rnd()*6),c=P(),Q=[];for(let k=0;k<n;k++){const t=k/n*2*Math.PI+rnd()*0.9,r=30+rnd()*150;Q.push([c[0]+Math.cos(t)*r,c[1]+Math.sin(t)*r,250+rnd()*50]);}
   const mn=[60,75,90,100][i%4],cut=[10,25,5][i%3],cl=i%3!==2;ch.push({P:Q,mn,cut,cl,r:chamferPts(Q,mn,cut,cl)});}
  const mi=[],lk=[];const DG0=DG;for(let i=0;i<30;i++){const pts=[];const n=1+Math.floor(rnd()*3);for(let k=0;k<n;k++){const q=P();pts.push([q[0],q[1],300]);}const q=P(),pp=[q[0],q[1],300];
   DG={pts,kind:'poly'};DGA.min=[60,90,120][i%3];mi.push({pts,p:pp,min:DGA.min,r:dgaMin(pp)});DGA.lock=true;DGA.step=[90,45,30][i%3];lk.push({pts,p:pp,step:DGA.step,r:dgaLock(pp,null)});}
  DG=DG0;DGA.min=NaN;DGA.lock=false;
  const ts=[];for(let i=0;i<60;i++){const q=P(),tol=[3,8,15][i%3];ts.push({p:q,tol,r:topoSnap(q[0],q[1],tol)});}
  const L=[];for(let i=0;i<25;i++){const a=P(),b=P();L.push([a[0],a[1],b[0],b[1]]);}
  const ds=[];DG={pts:[],snapL:L};for(let i=0;i<60;i++){const q=i%2?P():[L[i%25][0]+rnd()*6-3,L[i%25][1]+rnd()*6-3],tol=[3,8,15][i%3];ds.push({p:q,tol,r:dgaSnap(q[0],q[1],tol)});}DG=DG0;
  const tz=[];for(let i=0;i<20;i++){const q=P();tz.push({p:q,z:topoZ(q[0],q[1])});}
  return {ang,ch,mi,lk,ts,L,ds,tz};})()`);
 console.log('ang',R.ang.length,'ch',R.ch.map(c=>c.P.length+'→'+c.r.length).join(' '),'ts kena',R.ts.filter(x=>x.r).length,'ds kena',R.ds.filter(x=>x.r).length);
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.join('\n')||'tanpa galat');await b.close();})();
