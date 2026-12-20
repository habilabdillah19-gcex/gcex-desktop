// Kunci jawaban Sayatan + block model Pit Studio HTML 0.1.39 (a48: sy2Blocks, ringkasan ore/waste SY2.sum) — skenario demo K
// (prepK, seperti data/laporan_bm/sch.js) + data/demo_k.mdl. Profil topo / desain direkam apa adanya (masukan ringkasan).
// Pakai: node ekspor_say2.js <ps_html_dengan___T> <berkas.mdl> <say2_k.json[.gz]> [atribut kadar] [atribut sg]
const {siap}=require('../laporan_bm/sch.js');const fs=require('fs'),path=require('path'),zlib=require('zlib');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);const by=[...fs.readFileSync(process.argv[3])],out=process.argv[4],attr=process.argv[5]||'au',sg=process.argv[6]||'sg';
await p.evaluate(async([by,nm,attr,sg])=>window.__T(`(async(by,nm,attr,sg)=>{await gtLoad(new File([Uint8Array.from(by)],nm));GT.attr=attr;GT.sg=sg;try{gtOpen(true);}catch(_){}})`)(by,nm,attr,sg),[by,path.basename(process.argv[3]),attr,sg]);
const d=await p.evaluate(()=>window.__T(`(async()=>{const nn=v=>v===v?v:null;const D0=schDes()[0],g=D0.G;
 let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(let j=0;j<g.ny;j++)for(let i=0;i<g.nx;i++){const z=g.Z[j*g.nx+i];if(z===z){const x=g.x0+i*g.cell,y=g.y0+j*g.cell;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);}}
 const cx=(x0+x1)/2,cy=(y0+y1)/2,w=(x1-x0)*0.45,h=(y1-y0)*0.45;
 const L=[[[cx-w,cy],[cx+w,cy],0],[[cx,cy+h],[cx,cy-h],0],[[cx-w,cy-h],[cx+w,cy+h*0.7],0],[[cx-w,cy-h],[cx+w,cy+h*0.7],-23.3]];
 const o=[];for(const [a,bb,off] of L){saySet(a,bb);SAY.off=off;SAY.view=null;SY2.key='';sayDraw();for(let t=0;t<600&&(SY2.load===1||GT.busy||!GT.m);t++)await new Promise(r=>setTimeout(r,100));SY2.key='';sayDraw();const M=GT.m;const G=sayGeo(),P=sayProfiles(),vis=P.out;
  const tp=vis.find(s=>s.topo&&s.on)||vis.find(s=>s.topo),ds=vis.find(s=>s.id==='edo')||vis.find(s=>s.id==='stg')||vis.find(s=>s.id==='res')||vis.find(s=>!s.topo);
  o.push({a,b:bb,off,geo:G,dbg:[!!GT.m,GT.attr,GT.m&&Object.keys(GT.m.num||{})],ids:vis.map(s=>s.id),tp:tp&&tp.P.map(q=>nn(q[1])),ds:ds&&ds.P.map(q=>nn(q[1])),m:{n:M.n,x:Array.from(M.x),y:Array.from(M.y),z:Array.from(M.z),sx:Array.from(M.sx),sy:Array.from(M.sy),sz:Array.from(M.sz),g:Array.from(M.num[GT.attr]).map(nn),sg:M.num[GT.sg]?Array.from(M.num[GT.sg]).map(nn):null},blk:(sy2Blocks(G)||[]).map(q=>[q[0],q[1],q[2],q[3],nn(q[4]),q[5]]),sum:SY2.sum});}
 const M0=o[0].m,same=o.every(q=>JSON.stringify(q.m)===JSON.stringify(M0));if(same)for(const q of o)delete q.m;
 return {M:same?M0:null,attr:GT.attr,sg:GT.sg,sgc:nn(+GT.sgc),rules:GT.rules.map(r=>({lo:r.lo,hi:r.hi})),G:o};})()`));
console.log('n',d.mn,'rules',JSON.stringify(d.rules),'sgc',d.sgc);for(const g of d.G)console.log(g.ids.join(','),'blk',g.blk.length,JSON.stringify(g.sum));
const s=JSON.stringify(d);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.join('\n')||'tanpa galat');await b.close();})();
