// Kunci ringkasan grade × tonnage desain otomatis (a46 agTick / agSum lewat a36 gtDesign) untuk Pit final hasil Buat pit, Pit Studio HTML 0.1.45.
// Pakai: node ekspor_gt_desain.js <ps_T.html> <k.pit.json> <berkas.mdl> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib'),path=require('path');
(async()=>{const [html,kp,mdl,out]=process.argv.slice(2);const b=await chromium.launch(),p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',kp);await p.waitForTimeout(6000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await T(`AG.on=true;$('rOn').checked=false;runNew()`);
 await T(`(async()=>{const s=atob('${fs.readFileSync(mdl).toString('base64')}'),u=new Uint8Array(s.length);for(let i=0;i<s.length;i++)u[i]=s.charCodeAt(i);await gtLoad(new File([u],'${path.basename(mdl)}'));})()`);const R={};
 // yang kedua: aturan proporsional, SG konstanta, bench 5 m → otomatis dihitung ulang
 for(const [nm,o] of Object.entries({pusat:{rule:'pusat'},prop:{rule:'prop',sg:'',sgc:2.4,hb:5}})){
  await T(`(()=>{gtWin();const o=${JSON.stringify(o)};if(o.hb)$('gdhb').value=o.hb;GT.rule=o.rule;if('sg' in o)GT.sg=o.sg;if(o.sgc)GT.sgc=o.sgc;AG.env='';AG.res={};})()`);
  while(!await T(`!!AG.res.res&&!AG.dirty.res&&!AG.run&&!GT.busy`))await p.waitForTimeout(300);
  R[nm]=await T(`({res:AG.res.res,hb:+$('gdhb').value,rule:GT.rule,attr:GT.attr,sg:GT.sg,sgc:GT.sgc,rules:GT.rules,desain:schDes().map(d=>[d.id,d.nm])})`);console.log(nm,JSON.stringify(R[nm]));}
 // pemberitahuan perubahan
 R.beda=await T(`[[{ot:1000,g:1.2,w:5000,wv:2000,sr:2},{ot:1500,g:1.204,w:4000,wv:1500,sr:1}],[{ot:0,g:0,w:1,wv:1,sr:null},{ot:2500000,g:2.5,w:3,wv:12345,sr:0.5}],[{ot:10,g:1,w:1,wv:7,sr:.7},{ot:10,g:1.5,w:1,wv:7,sr:.703}]].map(q=>[q[0],q[1],agDelta(q[0],q[1]).replace(/<[^>]+>/g,'')])`);console.log(JSON.stringify(R.beda.map(q=>q[2])));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(dlg.join(' | '),'SELESAI');await b.close();})();
