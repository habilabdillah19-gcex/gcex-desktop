// Kunci jawaban permukaan pit (HTML 0.1.39): TIN topografi (tinFrom(L,0) + gridOf), permukaan pit surfOf(S, foot)
// (tinFrom dengan garis patah + gridOf(tin,1)), pitMesh → splitTris terhadap topografi, dan volOf (volume per bench).
// Masukan surfOf diambil dari hasil generator (runNew, tanpa jalan) supaya uji native bisa memakai S/foot yang sama.
// Pakai: node ekspor_permukaan.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);
 const R=await T(`(()=>{const G=g=>({x0:g.x0,y0:g.y0,cell:g.cell,nx:g.nx,ny:g.ny,Z:Array.from(g.Z,v=>isNaN(v)?null:v)});const t0=TP[0].tin;
  return {O,H:PN().H,topo:{n:t0.X.length,T:Array.from(t0.T),z0:t0.z0,z1:t0.z1,G:G(TP[0].G)}};})()`);R.kasus={};
 // tanpa_jalan: hasil generator yang juga diuji desain_paritas; jalan: string jalan (tikungan, pita, garis tutup) → garis patah & titik kembar terpakai
 for(const [nm,ron] of [['tanpa_jalan',false],['jalan',true]])R.kasus[nm]=await T(`(()=>{$('rOn').checked=${ron};runNew();const X=curR();
  const G=g=>({x0:g.x0,y0:g.y0,cell:g.cell,nx:g.nx,ny:g.ny,Z:Array.from(g.Z,v=>isNaN(v)?null:v)});
  const tin=surfOf(X.S,X.foot,0,false);const sp=splitTris(tin.X,tin.Y,tin.Z,tin.T,i=>{const tz=topoZ(tin.X[i],tin.Y[i]);return isFinite(tz)?tin.Z[i]-tz-0.02:-1;});
  const V=volOf(X);const smp=[];for(let k=0;k<400;k++){const x=500500+(k*37.3)%700,y=9100200+(k*53.1)%600;smp.push([x,y,topoZ(x,y),gridZ(tin.G,x,y)]);}
  return {zmin:X.zmin,S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,
   surf:{X:Array.from(tin.X),Y:Array.from(tin.Y),Z:Array.from(tin.Z),T:Array.from(tin.T),z0:tin.z0,z1:tin.z1,G:G(tin.G)},
   samaRES:JSON.stringify(Array.from(tin.T))===JSON.stringify(Array.from(X.tin.T)),
   split:{n:sp.X.length,X:Array.from(sp.X).slice(tin.X.length),Y:Array.from(sp.Y).slice(tin.X.length),Z:Array.from(sp.Z).slice(tin.X.length),T:Array.from(sp.T)},
   vol:{tot:V.tot,area:V.area,cell:V.cell,rows:V.rows},smp};})()`);
 const s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);
 console.log('topo T',R.topo.T.length/3,Object.entries(R.kasus).map(([k,r])=>k+': S '+r.S.length+' surf T '+r.surf.T.length/3+' split T '+r.split.T.length/3+' samaRES '+r.samaRES+' vol '+r.vol.tot).join(' | '),'byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
