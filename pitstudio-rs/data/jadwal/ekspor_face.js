// Kunci permukaan jadwal per periode & face position jadwal blok (a54 plFaceLines / plFaceStr / plFaceDxf, a105 plFaceHalus,
// a102 plSurfZ) dari Pit Studio HTML → data/jadwal/face45.json (kemas gzip).
// Pakai: SCH=data/laporan_bm/sch.js node data/jadwal/ekspor_face.js <file_uji.html (window.__T)> <keluar.json>
const {siap}=require(process.env.SCH||'../laporan_bm/sch.js');const fs=require('fs');
(async()=>{const [file,out]=process.argv.slice(2);const {b,p,errs}=await siap(file);
 const r=await p.evaluate(()=>window.__T(`(()=>{const c=plCfg();c.cal.t='minggu';const r=apRun(),R=MB.R,G=SCH.grid,nn=a=>Array.from(a,v=>isFinite(v)&&v>-1e8?v:null),np=r.P.length;
 const per=[2,Math.floor(np/2),np-1];let teks='';const dl0=dl;dl=(t,n)=>{teks=t;};
 const o={nx:G.nx,ny:G.ny,grid:{bx:G.bx,by:G.by,ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy,s0:G.s0,t0:G.t0,h:G.h},bh:R.bhE,ns:R.ns,nk:R.nk,z0:nn(G.z0),fl:nn(R.fl),
  strip:Array.from(R.cs,v=>v<-1e8?null:v-R.smin+1),blokx:Array.from(R.cb,v=>v<-1e8?null:v-R.bmin+1),blok:R.L.map(q=>[q.k,q.s,q.b]),lab:r.P.map(q=>q.lab),n:r.P.map(q=>q.blocks.length),
  done:[...r.done].map(([k,v])=>[R.L.indexOf(R.M.get(k)),v]),nama:pjName(),
  uji:per.map(p=>{const f=plFaceLines(p),z=plSurfZ(p);PL.cur=p;return {p,garis:f,z:nn(z.Z),blok:z.K.map(q=>q?R.L.indexOf(q):null)};})};
 plFaceStr();o.str=teks;return o;})()`));
 // .dxf dibangun sebagai Blob: baca di halaman
 r.dxf=await p.evaluate(()=>window.__T(`(async()=>{let bl=null;dl=t=>{bl=t;};PL.cur=2;plFaceDxf();return await bl.text();})()`));
 fs.writeFileSync(out,JSON.stringify(r));console.log('grid',r.nx,r.ny,'periode',r.lab.length,'garis',r.uji.map(u=>u.garis.length),'str',r.str.length,'dxf',r.dxf.length,errs.join('\n')||'tanpa error');await b.close();})();
