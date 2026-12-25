// Kunci permukaan pit shell berwarna nilai kolom (a100 pshSurf) dan garis crest shell bersarang (pshGarisRf), Pit Studio HTML 0.1.45.
// Pakai: node ekspor_shell_nilai.js <ps_T.html> <pitshell_k.json.gz> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,kin,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(kin)).toString());
 const b=await chromium.launch();const p=await b.newPage();p.on('pageerror',e=>console.log('PAGEERR',e.message));await p.goto('file://'+html);await p.waitForTimeout(2000);const R=[];
 for(const sk of K){const r=await p.evaluate(sk=>window.__T(`(()=>{const sk=${JSON.stringify(sk)};
   const g=Object.assign({},sk.g,{topo:sk.g.topo.map(v=>v==null?NaN:v),pit:sk.g.pit.map(v=>v==null?Infinity:v),zf:sk.g.zb}),pr={rec:sk.ec.rec,price:sk.ec.price,proc:sk.ec.proc,mo:1.25,mine:sk.ec.mine};
   const fnv=a=>{let h=0x811c9dc5;const w=new Uint8Array(a.buffer,a.byteOffset,a.byteLength);for(let i=0;i<w.length;i++){h^=w[i];h=Math.imul(h,0x01000193)>>>0;}return h;};
   if(!G.psh){G.psh=new THREE.Group();W.add(G.psh);}const o=[],kand=sk.r.kand.concat(sk.r.shell),X={g,p:pr,vox:sk.V,kand};X._mk=sk.ec.mineK?Float64Array.from(sk.ec.mineK):new Float64Array(g.nz).fill(pr.mine);
   for(const s of kand){if(!s.cells||!s.cells.length){o.push(null);continue;}while(G.psh.children.length)G.psh.remove(G.psh.children[0]);pshSurf(X,s);const m=G.psh.children.find(q=>q.name==='pshsurf').geometry,a=m.attributes;o.push({sk:X.sk.sk,n:a.position.array.length/3,pos:fnv(a.position.array),col:fnv(a.color.array),idx:fnv(Uint32Array.from(m.index.array)),c0:[...a.color.array.slice(0,6)]});}
   while(G.psh.children.length)G.psh.remove(G.psh.children[0]);pshGarisRf(X);const rf=pshRfList(X).map(s=>[s.rf,s._col]);
   return {nm:sk.nm,O:[...O],o,rf,nrf:G.psh.children.length};})()`),sk);R.push(r);console.log(r.nm,r.o.map(x=>x?x.n+'/'+x.sk.toFixed(1):'-').join(' '),r.nrf,JSON.stringify(r.rf));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
