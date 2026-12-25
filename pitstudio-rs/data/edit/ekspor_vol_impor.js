// Kunci edLoad (a6): volume galian pit impor (ED.base.vol) dan parameter terbaca (estOld) untuk string di muat_k.json.gz.
// Halaman bersih (bukan demo): titik asal O harus milik project.  vol = permukaan tanpa batas sisi segitiga (seperti hasil edit & pjLoad); edLoad HTML memakai batas 40 m sehingga vol_edload terlalu kecil.
// Pakai: node data/edit/ekspor_vol_impor.js <ps_T.html> <k.pit.json>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const b=await chromium.launch(),p=await b.newPage();p.on('dialog',d=>d.accept());await p.goto('file://'+process.argv[2]);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',process.argv[3]);await p.waitForTimeout(2500);
 const K=JSON.parse(zlib.gunzipSync(fs.readFileSync('data/edit/muat_k.json.gz'))),R=[];
 for(const c of K){if(c.galat)continue;const r=await p.evaluate(L=>{window.__L=L;return window.__T(`(()=>{edLoad(window.__L,'u');const e=ED.est;const v=volOf(Object.assign({},ED.base,{tin:surfOf(ED.base.S,ED.base.foot)}));return {vol:v.tot,luas:v.area,vol_edload:ED.base.vol.tot,zmin:ED.zmin,H:e.H,A:e.A,B:e.B,N:e.N,berms:e.berms};})()`);},c.L);R.push({nm:c.nm,...r});console.log(JSON.stringify(R[R.length-1]).slice(0,220));}
 fs.writeFileSync('data/edit/vol_impor.json',JSON.stringify(R));await b.close();})();
