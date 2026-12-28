// Kunci jawaban Push Back / Shrinkage pit TERBUKA (tanpa lantai tertutup; a6 runResize + tinSec) Pit Studio HTML 0.1.49.
// Demo K Buat pit → string bench dipotong garis E = cx (sisi timur dibuang, seperti staging yang disambung pit lain) → edLoad → runResize.
// Pakai: node ekspor_resize_buka.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 // [nama, jalan, jenis, jarak, zona, letak potong (bagian lebar pit), bench terbawah yang tetap tertutup? (0 = semua terbuka)]
 const SK=[['buka_push_10',true,'push',10,0,0.6],['buka_push_20',false,'push',20,0,0.6],['buka_shrink_5',false,'shrink',5,0,0.6],['buka_push_zona_12',true,'push',12,1,0.75]];
 for(const [nm,ron,kind,d,zn,fr] of SK)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  let x0=1e9,x1=-1e9;for(const s of r.S)for(const q of s.pts){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);}const cx=x0+(x1-x0)*${fr};
  const L=[];for(const s of r.S){const c=Math.hypot(s.pts[0][0]-s.pts[s.pts.length-1][0],s.pts[0][1]-s.pts[s.pts.length-1][1])<0.5;let P=c?s.pts.slice(0,-1):s.pts.slice();
   if(c){const k=P.findIndex((q,i)=>q[0]>cx&&P[(i+1)%P.length][0]<=cx);if(k>=0)P=P.slice(k+1).concat(P.slice(0,k+1));}
   let cur=[];const fl=()=>{if(cur.length>2)L.push(cur);cur=[];};for(const q of P){if(q[0]<=cx)cur.push(q.slice());else fl();}fl();}
  let galat=null,res=null;const inp=L.map(q=>q.map(p=>p.slice()));try{edLoad(L,'uji');ED.lastResize=null;ED.out=null;}catch(e){return {nm:'${nm}',ron:${ron},kind:'${kind}',d:${d},L:inp,muat:e.message};}
  let Z=null;if(${zn}){let y0=1e9,y1=-1e9;for(const s of L)for(const q of s){y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1]);}const cy=(y0+y1)/2;Z=[[[x0-50,cy-60],[cx+50,cy-60],[cx+50,y1+200],[x0-50,y1+200]]];ED.dzone=Z.map(r=>toC(r));}else ED.dzone=null;
  const lantai=edFloor(),v0=ED.base.vol.tot;try{res=runResize('${kind}',${d});}catch(e){galat=e.message;}
  const o=ED.out;
  return {nm:'${nm}',ron:${ron},kind:'${kind}',d:${d},L:inp,Z,galat,res,terbuka:!lantai,v0,
   out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts,closed:!!s.closed,flat:!!s.flat})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot}};})()`));
 for(const r of R)console.log(r.nm,'L',r.L.length,r.muat||'','terbuka',r.terbuka,'v0',r.v0,'out',r.out&&r.out.S.length,'n',r.out&&r.out.n,'vol',r.out&&r.out.vol,r.galat||'',JSON.stringify(r.res));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
