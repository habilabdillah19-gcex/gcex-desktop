// Kunci paritas a99c pshEkspor (Pit Studio HTML 0.1.39): permukaan shell → STR titik, DTM (Delaunay, sisi > 1,44 B dibuang),
// outline crest/lantai (pshKontur), cek volume. Data = kisi & kandidat dari pitshell_k (sintetis).
// Pakai: node ekspor_shell_str.js <ps_T.html> <pitshell_k.json.gz> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,kin,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(kin)).toString());
 const b=await chromium.launch();const p=await b.newPage();await p.goto('file://'+html);await p.waitForTimeout(2000);const R=[];
 for(const sk of K){const r=await p.evaluate(sk=>window.__T(`(()=>{const sk=${JSON.stringify(sk)};
   const g=Object.assign({},sk.g,{topo:sk.g.topo.map(v=>v==null?NaN:v),pit:sk.g.pit.map(v=>v==null?Infinity:v)});const o=[];
   const r0=PSH.res,s0=PSH.sel;PSH.res={g,kand:sk.kand};
   try{for(let i=0;i<sk.kand.length;i++){if(!sk.kand[i].cells||!sk.kand[i].cells.length)continue;PSH.sel=i;const e=pshEkspor();o.push({i,pj:pjName(),nm:e.nm,str:e.str,dtm:e.dtm,outline:e.outline,nPt:e.nPt,nTri:e.nTri,dv:e.dv,crest:e.crest,lantai:e.lantai});}}finally{PSH.res=r0;PSH.sel=s0;}
   return {nm:sk.nm,o};})()`),{nm:sk.nm,g:sk.g,kand:sk.r.kand.concat(sk.r.shell).map(k=>({rl:k.rl,cells:k.cells}))});R.push(r);console.log(r.nm,r.o.map(x=>x.nPt+'/'+x.nTri+'/'+x.crest+'/'+x.lantai).join(' '));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
