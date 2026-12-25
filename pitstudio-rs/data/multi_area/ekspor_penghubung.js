// Kunci jawaban a26 "Jalan penghubung dua lantai" (LNK) Pit Studio HTML 0.1.45 pada pit demo K (area fiktif). 4 halaman sekaligus.
// Pakai: node ekspor_penghubung.js <ps_T.html> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const ling=(x,y,a,b,n)=>Array.from({length:n},(_,i)=>[x+a*Math.cos(2*Math.PI*i/n),y+b*Math.sin(2*Math.PI*i/n)]);
const poli=(src,x)=>Object.assign({kind:'poly',src},x||{}),B=(z,src,extra)=>({kind:'poly',src,z,mode:'bot',extra});
const A1=ling(500740,9100560,45,35,10),A2=ling(500960,9100620,45,35,9),LK={a:[500784,9100572],b:[500917,9100608],z:260,g:0};
const SK={
 dua:{base:B(260,A1,[poli(A2)]),rOn:false,lnk:LK},
 dua_g:{base:B(260,A1,[poli(A2)]),rOn:false,lnk:Object.assign({},LK,{g:7.255})},
 dua_curam:{base:B(260,A1,[poli(A2)]),rOn:false,lnk:Object.assign({},LK,{g:24})},
 dua_jalan:{base:B(260,A1,[poli(A2)]),rOn:true,lnk:LK},
 dua_jalan_satu:{base:B(260,A1,[poli(A2,{noRamp:true})]),rOn:true,lnk:Object.assign({},LK,{g:12})},
 satu_keluar:{base:B(260,A1,[]),rOn:false,lnk:{a:[500784,9100572],b:[500880,9100598],z:260,g:0}},
 satu_jalan:{base:B(255,A2,[]),rOn:true,lnk:{a:[500917,9100608],b:[500840,9100590],z:255,g:0}},
};
(async()=>{const [html,kp,out]=process.argv.slice(2);const b=await chromium.launch(),R={},Q=Object.keys(SK);
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=JSON.parse(fs.readFileSync(kp,'utf8'));j.rOn=sk.rOn;j.base=sk.base;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(3500);fs.unlinkSync(f);const u=sk.lnk;
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(()=>{$('rOn').checked=${sk.rOn};const v0=curR()?volOf(curR()).tot:0;__PS3.lnk.set(${JSON.stringify(u.a)},${JSON.stringify(u.b)},${u.z},${u.g});__PS3.lnk.on(true);
   try{runNew();}catch(e){return {err:e.message};}const X=curR();return {v0,S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),vol:volOf(X).tot,warn:(X.warn||[]).slice()};})()`));
  const r=R[nm];console.log(nm,r.err||['string',r.S.length,'vol',Math.round(r.v0),'→',Math.round(r.vol)].join(' '),dlg.join(' | '));await p.close();};
 await Promise.all([0,1,2,3].map(async()=>{while(Q.length)await satu(Q.shift());}));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
