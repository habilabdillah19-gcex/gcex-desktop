// Kunci edit poligon catchment (a98 cpDel + penyatuan arc, cpLabPos), Pit Studio HTML 0.1.45. Poligon awal dari ctpoly_k.json.gz.
// Pakai: node ekspor_ctedit.js <ps_T.html> <ctpoly_k.json.gz> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,kin,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(kin)).toString());const b=await chromium.launch();const p=await b.newPage();p.on('pageerror',e=>console.log('PAGEERR',e.message));await p.goto('file://'+html);await p.waitForTimeout(2000);const R=[];
 for(const s of K){const d={V:s.V,A:s.A,n:s.ring.length};const r=await p.evaluate(d=>window.__T(`(()=>{const d=${JSON.stringify(d)},baru=()=>({V:d.V.map(q=>q.slice()),A:d.A.map(a=>({v:a.v.slice(),L:a.L,R:a.R}))});
   CTM.res={C:Array.from({length:d.n},(_,l)=>({xy:[-l-1,-l-2,0]}))};
   const pos=()=>CTM.res.C.map((c,l)=>cpLabPos(l)),luas=()=>CTM.res.C.map((c,l)=>cpArea(l)),A=()=>CTM.pg.A.map(a=>[a.L,a.R,a.v.slice()]);
   /* HTML: titik sambungan arc baru benar-benar hilang pada hapus kedua; native sekali tekan */
   const del=i=>{let r=cpDel(i);if(r&&CTM.pg.A.some(a=>a.v.includes(i)))r=cpDel(i);return r;};
   CTM.pg=baru();const lab=pos();
   /* tiap titik dihapus dari poligon utuh */
   const satu=d.V.map((_,i)=>{CTM.pg=baru();const ok=del(i);let h=0;const s=JSON.stringify(A());for(let k=0;k<s.length;k++)h=(Math.imul(h,31)+s.charCodeAt(k))|0;return [ok?1:0,h];});
   /* hapus beruntun: titik ke-3, 6, … lalu semua yang tersisa dari belakang */
   CTM.pg=baru();const urut=[];for(let i=0;i<d.V.length;i+=3)urut.push(del(i)?1:0);const a1=A(),l1=luas(),p1=pos();for(let i=d.V.length-1;i>=0;i--)urut.push(del(i)?1:0);
   const o={lab,satu,urut,a1,l1,p1,a2:A(),l2:luas()};CTM.res=null;CTM.pg=null;return o;})()`),d);R.push(Object.assign({nm:s.nm},r));console.log(s.nm,r.satu.filter(x=>x[0]).length+'/'+r.satu.length,r.a1.length,r.a2.length);}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
