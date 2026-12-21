// Kunci paritas a100 pshLantaiShell (Pit Studio HTML 0.1.39): lantai shell = kolom terdalam permukaan (pit eksisting ∪ shell) →
// poligon (union sel + 0,01, closing B/2, Lighten 0,3 B) untuk "Pit final dari lantai shell". Data = kisi & shell dari pitshell_k (sintetis).
// Pakai: node ekspor_lantai_shell.js <ps_T.html> <pitshell_k.json.gz> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,kin,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(kin)).toString());
 const b=await chromium.launch();const p=await b.newPage();await p.goto('file://'+html);await p.waitForTimeout(2000);const R=[];
 for(const sk of K){for(const cor of ['round','miter']){const r=await p.evaluate(([sk,cor])=>window.__T(`(()=>{const sk=${JSON.stringify(sk)};
   const g=Object.assign({},sk.g,{topo:sk.g.topo.map(v=>v==null?NaN:v),pit:sk.g.pit.map(v=>v==null?Infinity:v)});const c0=CORNER;CORNER='${cor}';const o=[];
   try{for(const s of sk.r.kand.concat(sk.r.shell)){if(!s.cells||!s.cells.length)continue;const L=pshLantaiShell({g},{cells:s.cells});o.push({zf:L.zf,n:L.n,P:L.P.map(q=>({a:q.a,r:ringOf(q.r)}))});}}finally{CORNER=c0;}
   return {nm:sk.nm,cor:'${cor}',o};})()`),[{nm:sk.nm,g:sk.g,r:{kand:sk.r.kand.map(k=>({cells:k.cells})),shell:sk.r.shell.map(k=>({cells:k.cells}))}},cor]);R.push(r);console.log(r.nm,r.cor,r.o.length,r.o.map(x=>x.P.length+'/'+x.zf).join(' '));}}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
