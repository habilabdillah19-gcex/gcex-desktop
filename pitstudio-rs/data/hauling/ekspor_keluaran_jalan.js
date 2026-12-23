// Kunci keluaran .str / .dxf / .dxf permukaan pit + Hauling Road (string JALAN_LUAR…, permukaan JALAN_LUAR_BADAN…).
// Pakai: node ekspor_keluaran_jalan.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch(),p=await b.newPage({viewport:{width:1600,height:900}});p.on('pageerror',e=>console.log('GALAT',e.message));p.on('dialog',d=>d.accept());
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);
 const r=await T(`(async()=>{$('rOn').checked=true;runNew();XR.mode='pit';XR.align='lurus';XR.start=null;XR.via=[];let x=0,y=0,n=0;for(const q of BASE.src){x+=q[0];y+=q[1];n++;}XR.target=[x/n-450,y/n+300];xrBuild();
  {const R=curR();R.day=dayOf(R);}/* garis potong HTML basi sesudah smVerify (MIGRASI.md) → hitung ulang dari permukaan akhir */
  const O={};let k='';dl=function(d,nm){O[k]=d;};const F=async(id,nm)=>{k=nm;$(id).onclick();if(O[nm] instanceof Blob)O[nm]=await O[nm].text();};
  const H=t=>{let h=7;for(let i=0;i<t.length;i++)h=(h*31+t.charCodeAt(i))%1000000007;return h;};const R={target:XR.target};
  for(const [c,o] of [[true,true],[false,true],[true,false]]){$('xcut').checked=c;$('xclose').checked=o;const a='v'+(+c)+(+o);await F('xstr','str');await F('xdxf','dxf');R[a]={str:O.str,dxf:[O.dxf.length,H(O.dxf)]};}
  await F('xsrf','srf');R.srf=[O.srf.length,H(O.srf),(O.srf.match(/JALAN_LUAR/g)||[]).length];R.tgl=new Date().toLocaleDateString('en-GB');return R;})()`);
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(r),{level:9}));console.log(Object.keys(r),r.srf,r.v11.dxf,r.v11.str.split('\r\n').filter(l=>/jalan_luar|_potong,|timbunan/.test(l)).length);await b.close();})();
