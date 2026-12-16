// Ekspor kunci jawaban laporan block model (jendela Block model: gtDesign / gtTopo) dari Pit Studio HTML 0.1.39.
// Pakai: node ekspor_laporan.js <ps_html_dengan___T> <keluaran.json> <berkas.mdl> [atribut kadar] [atribut sg]
// Varian: desain pusat / proporsional / raster (PX mati) / poligon dalam & luar; tanpa desain (di bawah topografi) pusat /
// proporsional / poligon dalam. Ringkasan raster topografi & desain (tp.G, d.G: parameter, jumlah, sel contoh) ikut diekspor.
const {siap}=require('./sch.js');const fs=require('fs'),path=require('path');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);const by=[...fs.readFileSync(process.argv[4])],attr=process.argv[5]||'au',sg=process.argv[6]||'sg';
await p.evaluate(async([by,nm,attr,sg])=>window.__T(`(async(by,nm,attr,sg)=>{await gtLoad(new File([Uint8Array.from(by)],nm));GT.attr=attr;GT.sg=sg;try{gtOpen(true);}catch(_){}})`)(by,nm,attr,sg),[by,path.basename(process.argv[4]),attr,sg]);
const d=await p.evaluate(()=>window.__T(`(async()=>{const A=a=>Array.from(a),nn=v=>v===v?v:null,tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G),D=schDes(),dd=D.find(x=>x.id===$('gdds').value)||D[0];
 /* raster: parameter + jumlah sel terisi + jumlah Z + 4000 sel contoh (Z Float32) */
 const G=g=>{let n=0,s=0;for(const z of g.Z)if(z===z){n++;s+=z;}const N=g.nx*g.ny,st=Math.max(1,Math.floor(N/4000)),c=[];for(let i=0;i<N;i+=st)c.push([i,nn(g.Z[i])]);return {x0:g.x0,y0:g.y0,cell:g.cell,nx:g.nx,ny:g.ny,n,s,c};};
 /* poligon uji: persegi di tengah galian desain (sisi 40 % lebar kotak galian) */
 let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;const g=dd.G;for(let j=0;j<g.ny;j++)for(let i=0;i<g.nx;i++){const z=g.Z[j*g.nx+i];if(!(z===z))continue;const x=g.x0+i*g.cell,y=g.y0+j*g.cell,zt=gridZ(tp.G,x,y);if(!(zt===zt)||!(z<zt-0.05))continue;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);}
 const cx=(x0+x1)/2,cy=(y0+y1)/2,hx=(x1-x0)*0.2,hy=(y1-y0)*0.2,poly=[[[cx-hx,cy-hy],[cx+hx,cy-hy*0.6],[cx+hx*0.8,cy+hy],[cx-hx*1.1,cy+hy*0.9]]];
 /* rekaman (bi, kelas, ton, kadar) + volume; mentah = false → hanya agregat per bench × kelas (t, logam, BCM) */
 const hasil=mentah=>{const R=GT.dres,K=GT.rules.length,o=R.out,r={nm:R.nm,np:R.np,nIn:R.nIn,unc:R.unc||0,lab:R.B.map(q=>q.lab),mn:GT.m.n,nr:o.length/7};
  if(mentah){r.out=[];for(let i=0;i<o.length;i+=7)r.out.push(o[i],o[i+2],o[i+3],nn(o[i+4]));r.vol=A(R.vol);}
  const ag={};for(let i=0;i<o.length;i+=7){const k=o[i]+'|'+(o[i+2]<0?K:o[i+2]),a=ag[k]||(ag[k]=[0,0,0]),g=o[i+4];a[0]+=o[i+3];a[1]+=o[i+3]*(g===g?g:0);a[2]+=R.vol[i/7];}r.ag=ag;return r;};
 /* CSV laporan (gtCsvX) — unduhan ditangkap */
 const csv=()=>{const R=GT.dres;let s=null;const d0=dl;dl=(t)=>{s=t;};try{gtCsvX({out:R.out,B:R.B,np:R.np,fl:false,nm:R.nm,vol:R.vol},'x');}finally{dl=d0;}return s;};
 const run=async o=>{PX.on=o.px!==false;const r=await window.__PS3.bmTopo.run(o);if(r.err)throw new Error(JSON.stringify(o)+': '+r.err);const h=hasil(o.md==='des');if(o.csv)h.csv=csv();return h;};
 const V={};
 V.des_pusat=await run({md:'des',csv:1});V.des_prop=await run({md:'des',rule:'prop'});V.des_raster=await run({md:'des',px:false});
 V.des_poli=await run({md:'des',poly});V.des_poli_luar=await run({md:'des',poly,out:true});
 V.topo_pusat=await run({md:'topo',csv:1});V.topo_prop=await run({md:'topo',rule:'prop'});V.topo_poli=await run({md:'topo',poly});
 PX.on=true;GT.poly=null;GT.polyOut=false;GT.rule='pusat';
 return {o:[O[0],O[1]],hb:+$('gdhb').value||10,desain:dd.nm,topo_g:G(tp.G),des_g:G(dd.G),
  topo_nt:tp.tin.T.length/3,poly,
  gt:{attr:GT.attr,sg:GT.sg,sgc:GT.sgc,rules:GT.rules.map(r=>({m:r.m,lo:r.lo,hi:r.hi}))},v:V};})()`));
fs.writeFileSync(process.argv[3],JSON.stringify(d));
for(const [k,v] of Object.entries(d.v)){let t=0,vo=0;for(const a of Object.values(v.ag)){t+=a[0];vo+=a[2];}console.log(k.padEnd(14),'m.n',v.mn,'blok',v.nIn,'rek',v.nr,'bench',v.np,'ton',Math.round(t),'BCM',Math.round(vo),'unc',Math.round(v.unc));}
console.log('hb',d.hb,'desain',d.desain,'topo_g',d.topo_g.nx+'x'+d.topo_g.ny+'@'+d.topo_g.cell,'des_g',d.des_g.nx+'x'+d.des_g.ny+'@'+d.des_g.cell,'O',d.o);
console.log(errs.join('\n')||'tanpa error');await b.close();})();
