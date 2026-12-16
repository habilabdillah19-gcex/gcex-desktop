// Kunci jawaban tombol Ekspor Pit Studio HTML 0.1.39 (a7_out + a51_xclose): .str Surpac, .dxf string, .dxf permukaan (3DFACE),
// .csv volume (r.vol apa adanya = volume yang dihitung showResult SEBELUM smVerify; lihat MIGRASI.md bug 4) — untuk demo K tanpa jalan dan dengan jalan, plus varian opsi "Potong string di topografi" / "Tutup string".
// Unduhan dicegat (fungsi dl); .dxf permukaan disimpan sebagai jumlah baris + sidik FNV-1a 32-bit (teksnya ±5 MB).
// Pakai: node ekspor_keluaran.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,ron] of [['tanpa_jalan',false],['jalan',true]])R[nm]=await T(`(async()=>{$('rOn').checked=${ron};runNew();const r=curR();
  const fnv=s=>{let h=0x811c9dc5;for(let i=0;i<s.length;i++){h^=s.charCodeAt(i);h=Math.imul(h,0x01000193)>>>0;}return h;};
  const tangkap=async id=>{let got=null,nm=null;const _d=dl;dl=(d,n)=>{got=d;nm=n;};try{$(id).click();}finally{dl=_d;}if(got instanceof Blob)got=await got.text();return {nm,txt:got};};
  const o={pjn:$('pjn').textContent,tgl:new Date().toLocaleDateString('en-GB'),today:today(),S:r.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),
   day:(r.day||[]).map(s=>({t:s.t,z:s.z,pts:s.pts}))};
  {const sv=$('pss').value;$('pss').value=0;o.dayMentah=dayOf(r).map(s=>s.pts);$('pss').value=sv;}
  o.xc=xcStrings(r).map(s=>({t:s.t,z:s.z,closed:s.closed,pts:s.pts}));
  for(const [k,cut,close] of [['biasa',true,true],['tanpa_potong',false,true],['tanpa_tutup',true,false]]){$('xcut').checked=cut;$('xclose').checked=close;
   o[k]={str:(await tangkap('xstr')),dxf:(await tangkap('xdxf'))};}
  $('xcut').checked=true;$('xclose').checked=true;
  const s=await tangkap('xsrf');o.srf={nm:s.nm,n:s.txt.length,baris:s.txt.split('\\n').length,fnv:fnv(s.txt),awal:s.txt.slice(0,2000),akhir:s.txt.slice(-500)};
  o.csv=await tangkap('xcsv');o.vol=r.vol&&r.vol.tot;o.volR=r.vol&&{tot:r.vol.tot,rows:r.vol.rows};o.volUlang=volOf(r).tot;o.dayUlang=dayOf(r).map(s=>s.pts);return o;})()`);
 for(const [k,o] of Object.entries(R))console.log(k,'S',o.S.length,'day',o.day.length,'xc',o.xc.length,'str',o.biasa.str.txt.length,'dxf',o.biasa.dxf.txt.length,'srf',o.srf.n,o.srf.nm,'csv',o.csv.txt.length);
 const s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
