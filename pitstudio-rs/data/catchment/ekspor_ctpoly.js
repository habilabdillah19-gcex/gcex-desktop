// Kunci jawaban Catchment → poligon Pit Studio HTML 0.1.39 (a98 cpBuild, cpRings, cpArea, cpDxf, cpStr). r.fz diganti
// pencuplik sel-terdekat dari grid Z (agar uji Rust tidak bergantung pada interpolasi topografi); nama proyek & tanggal tetap.
// Pakai: node ekspor_ctpoly.js <ps_html_dengan___T> <k.pit.json> <ctpoly_k.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const R=await p.evaluate(()=>window.__T(`(()=>{try{runNew();}catch(_){}
  const b64=a=>{const u=new Uint8Array(a.buffer);let s='';for(let i=0;i<u.length;i+=8192)s+=String.fromCharCode.apply(null,u.subarray(i,i+8192));return btoa(s);};
  let x0=1e18,y0=1e18,x1=-1e18,y1=-1e18;for(const s of TP){if(!s.on)continue;const G=s.G;x0=Math.min(x0,G.x0);y0=Math.min(y0,G.y0);x1=Math.max(x1,G.x0+G.cell*(G.nx-1));y1=Math.max(y1,G.y0+G.cell*(G.ny-1));}
  const cx=(x0+x1)/2,cy=(y0+y1)/2,t0=topoZ;pjName=()=>'Latihan K';const _dt=Date.prototype.toLocaleDateString;Date.prototype.toLocaleDateString=function(){return '01/02/2026';};
  const run=(nm,o,pit)=>{Object.assign(CTM,{cell:0,fill:2,thr:0,rain:100,c:0.8,pts:[]},o);CTM.src='tp';
   if(pit)topoZ=(x,y)=>{const t=t0(x,y);let d=0;for(const [a,b,r,h] of pit)d+=h*Math.exp(-((x-a)**2+(y-b)**2)/(r*r));return t-d;};
   try{const S=ctSurf().find(s=>s.id==='tp');const r=ctCalc();const Z=new Float32Array(r.nx*r.ny);
    for(let j=0;j<r.ny;j++){const y=r.y1-(j+0.5)*r.cell;for(let i=0;i<r.nx;i++)Z[j*r.nx+i]=S.z(r.x0+(i+0.5)*r.cell,y);}
    r.fz=(x,y)=>{const i=Math.floor((x-r.x0)/r.cell),j=Math.floor((r.y1-y)/r.cell);return i<0||j<0||i>=r.nx||j>=r.ny?NaN:Z[j*r.nx+i];};
    const g=cpBuild();const ring=r.C.map((c,l)=>cpRings(l)),ar=r.C.map((c,l)=>cpArea(l));
    r.C.forEach((c,l)=>{c.area=Math.max(0,ar[l]);c.vol=c.area*(+CTM.rain||0)/1000*(+CTM.c||0);});
    return {nm,o:{...o},kotak:[x0,y0,x1,y1],Z:b64(Z),V:g.V,A:g.A,ring,ar,lay:r.C.map(cpLayer),dxf:cpDxf(),str:cpStr()};}
   finally{topoZ=t0;}};
  const o=[run('bawaan',{}),run('sel5_thr50_titik',{cell:5,thr:50,fill:0.5,rain:75,c:0.6,pts:[[cx,cy],[cx+80,cy-60]]}),
   run('cekungan',{cell:4,fill:1.5},[[cx-120,cy+90,40,12],[cx+150,cy-100,25,3],[cx+40,cy+160,15,1.2]])];
  Date.prototype.toLocaleDateString=_dt;return o;})()`));
 for(const r of R)console.log(r.nm,'V',r.V.length,'A',r.A.length,'dxf',r.dxf.length,'str',r.str.length);
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
