// Kunci tombol Ekspor untuk Staging (.str / .dxf / .csv) Pit Studio HTML 0.1.45. `day` & `vol` dihitung ulang dari permukaan
// akhir dulu (di HTML basi dari sebelum smVerify, MIGRASI.md). Teks disimpan sebagai panjang + sidik FNV-1a + jumlah baris.
// Pakai: node ekspor_staging.js <ps_T.html> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),path=require('path'),zlib=require('zlib'),os=require('os');
(async()=>{const [html,out]=process.argv.slice(2),b=await chromium.launch(),H={};
 await Promise.all(['stg','stg_sec'].map(async nm=>{const p=await b.newPage();p.on('dialog',d=>d.accept());await p.goto('file://'+path.resolve(html));await p.waitForFunction(()=>window.__T&&window.__PS3);
  const t=path.join(os.tmpdir(),'eks_'+process.pid+nm+'.pit.json');fs.writeFileSync(t,zlib.gunzipSync(fs.readFileSync(path.join(__dirname,'../stage',nm+'.pit.json.gz'))));await p.setInputFiles('#pjo',t);
  await p.waitForFunction(()=>window.__T("MODE==='stage'&&!!STG"),null,{timeout:300000});fs.unlinkSync(t);
  H[nm]=await p.evaluate(()=>window.__T(`(async()=>{STG.day=dayOf(STG);STG.vol=volOf(STG);
   const fnv=s=>{let h=0x811c9dc5;for(let i=0;i<s.length;i++){h^=s.charCodeAt(i);h=Math.imul(h,0x01000193)>>>0;}return h;};
   const T=async id=>{let g=null,n=null;const _d=dl;dl=(d,m)=>{g=d;n=m;};try{$(id).click();}finally{dl=_d;}if(g instanceof Blob)g=await g.text();return {nm:n,n:g.length,baris:g.split('\\\\n').length,fnv:fnv(g),awal:g.slice(0,300)};};
   const o={tgl:new Date().toLocaleDateString('en-GB'),vol:STG.vol.tot,day:STG.day.length};
   for(const [k,a,c] of [['biasa',true,true],['tanpa_potong',false,true],['tanpa_tutup',true,false]]){$('xcut').checked=a;$('xclose').checked=c;o[k]={str:await T('xstr'),dxf:await T('xdxf')};}
   $('xcut').checked=true;$('xclose').checked=true;o.csv=await T('xcsv');return o;})()`));
  console.log(nm,H[nm].vol,H[nm].day,JSON.stringify(H[nm].biasa),H[nm].csv.nm,H[nm].csv.awal.slice(0,120));await p.close();}));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(H),{level:9}));await b.close();})();
