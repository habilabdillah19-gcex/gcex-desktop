// Kunci jawaban Rainbow Contour Pit Studio HTML (a93 rbCalc, sama sejak 0.1.39) — demo K: topografi bawaan (A) dan salinannya
// yang "digali" (cekungan Gauss sintetis) / "ditimbun" (B). Grid Z kedua topografi (Float32) ikut disimpan; Rust mencuplik dengan
// tin_pit::grid_z. Varian: interval 5 / 10, toleransi, tukar A–B, sel otomatis / 3 m, kelas sendiri + warna sendiri.
// Pakai: node ekspor_rainbow.js <ps_html_dengan___T> <k.pit.json> <rainbow_k.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const R=await p.evaluate(()=>window.__T(`(()=>{
  const b64=a=>{const u=new Uint8Array(a.buffer);let s='';for(let i=0;i<u.length;i+=8192)s+=String.fromCharCode.apply(null,u.subarray(i,i+8192));return btoa(s);};
  const G0=TP[0].G,cx=G0.x0+G0.cell*(G0.nx-1)/2,cy=G0.y0+G0.cell*(G0.ny-1)/2;
  const Z=new Float32Array(G0.Z.length);for(let j=0;j<G0.ny;j++)for(let i=0;i<G0.nx;i++){const q=j*G0.nx+i,x=G0.x0+i*G0.cell,y=G0.y0+j*G0.cell;let z=G0.Z[q];
   if(z===z){z-=60*Math.exp(-((x-cx)**2+(y-cy)**2)/(160*160))+8*Math.exp(-((x-cx-300)**2+(y-cy+150)**2)/(90*90));z+=6*Math.exp(-((x-cx+350)**2+(y-cy-120)**2)/(70*70));}Z[q]=z;}
  const G1={...G0,Z:Z};TP.push({nm:'aktual.str',G:G1,on:true});
  const A='tp:'+TP[0].nm,B='tp:aktual.str';
  const run=(nm,a,b,o)=>{Object.assign(RB,{mode:'fix',step:5,tol:0.1,cell:0,br:'',cc:{}},o);RB.a=a;RB.b=b;const r=rbCalc();
   return {nm,a:a===A?0:1,b:b===A?0:1,o:{mode:RB.mode,step:RB.step,tol:RB.tol,cell:RB.cell,br:RB.br,cc:RB.cc},res:{x0:r.x0,y0:r.y0,x1:r.x1,y1:r.y1,cell:r.cell,nx:r.nx,ny:r.ny,lo:r.lo,hi:r.hi,zt:r.zt,k0:r.k0,k1:r.k1,vp:r.vp,vn:r.vn,ap:r.ap,an:r.an,bb:r.bb,
    C:r.C.map(c=>({k:c.k,n:c.n,lo:isFinite(c.lo)?c.lo:(c.lo>0?'inf':'-inf'),hi:isFinite(c.hi)?c.hi:(c.hi>0?'inf':'-inf'),area:c.area,vol:c.vol,rgb:c.rgb}))}};};
  const o=[run('interval5',A,B,{}),run('tukar',B,A,{}),run('interval10_tol2',A,B,{step:10,tol:2}),run('sel7',A,B,{cell:7}),
   run('kelas_sendiri',A,B,{mode:'cus',br:'-5, 0; 10,25 50 75',cc:{2:'#123456'}}),run('step_pecahan',A,B,{step:2.5,tol:0})];
  return {G:{x0:G0.x0,y0:G0.y0,cell:G0.cell,nx:G0.nx,ny:G0.ny,za:b64(G0.Z),zb:b64(Z)},o};})()`));
 for(const r of R.o)console.log(r.nm,r.res.nx+'x'+r.res.ny,'kelas',r.res.C.length,'vp',Math.round(r.res.vp),'vn',Math.round(r.res.vn));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
