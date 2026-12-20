// Kunci jawaban Sayatan Pit Studio HTML 0.1.39 (a30_sayatan: sayGeo, sayProfiles, sayX, sayCsv) — demo K tanpa/dengan jalan,
// beberapa garis A→B (termasuk offset). Pakai: node ekspor_sayatan.js <ps_html_dengan___T> <k.pit.json> <sayatan_k.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,ron] of [['tanpa_jalan',false],['jalan',true]])R[nm]=await T(`(async()=>{$('rOn').checked=${ron};runNew();const r=curR();
  let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const s of r.S)for(const q of s.pts){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1]);}
  const cx=(x0+x1)/2,cy=(y0+y1)/2,w=(x1-x0)*0.7,h=(y1-y0)*0.7;
  const G=[[[x0-20,cy],[x1+20,cy],0],[[cx,y1+20],[cx,y0-20],0],[[cx-w,cy-h],[cx+w,cy+h],0],[[cx-w,cy-h],[cx+w,cy+h],37.5],[[cx+3,cy],[cx+3.5,cy],0],[[x0+5,y0+5],[x0+5.3,y0+9000],-12]];
  const o=[];for(const [a,bb,off] of G){SAY.a=a;SAY.b=bb;SAY.off=off;const g=sayGeo();const D=sayProfiles();
   let csv=null;const _d=dl;dl=(d)=>{csv=d;};try{sayCsv();}finally{dl=_d;}
   o.push({a,b:bb,off,geo:g,prof:D&&{out:D.out.map(s=>({id:s.id,nm:s.nm,topo:!!s.topo,P:s.P.map(q=>q[1])})),X:D.X},csv});}
  return {S:r.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),G:o};})()`);
 for(const [k,o] of Object.entries(R))console.log(k,o.G.map(g=>g.prof?g.prof.out.map(s=>s.id+':'+s.P.length).join(' ')+' X'+g.prof.X.length:'null').join(' | '));
 const s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
