// Cakupan blok V8 (Profiler precise coverage) untuk satu skenario Pit Studio HTML: menulis salinan berkas sumber yang
// dipilih dengan tanda per baris: '✗ ' = tidak dijalankan, '~ ' = sebagian. Paling berguna pada HTML yang dibangun dari
// sumber berformat prettier (semantik identik), <src> = folder sumber berformat itu. Dipakai untuk memetakan cabang JS
// yang harus diport (port tetap mengikuti sumber asli; cabang ✗ hanya ditandai).
// Pakai: NODE_PATH=$(npm root -g) node cakupan.js <ps_T.html> <k.pit.json> <web-src-ps> <folder_keluar> "<kode skenario>" a9_ramp.js a5_gen.js ...
// Kode skenario dijalankan lewat window.__T sesudah project dibuka; cakupan hanya mencatat kode itu (penghitung di-reset dulu).
const {chromium}=require('playwright'),fs=require('fs'),path=require('path');
(async()=>{const [html,pj,src,out,kode,...berkas]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
 const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const s=await p.context().newCDPSession(p);
 await s.send('Profiler.enable');await s.send('Debugger.enable');await s.send('Profiler.startPreciseCoverage',{callCount:true,detailed:true});
 const skrip=new Map();s.on('Debugger.scriptParsed',e=>skrip.set(e.scriptId,e));
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const awal=(await s.send('Profiler.takePreciseCoverage')).result;
 const hasil=await p.evaluate(k=>{try{return String(window.__T(k));}catch(e){return 'GALAT '+e.message;}},kode);console.log('skenario:',hasil.slice(0,300));
 const {result}=await s.send('Profiler.takePreciseCoverage');
 for(const sc of result){const info=skrip.get(sc.scriptId);if(!info||info.length<1e6)continue;const {scriptSource:t}=await s.send('Debugger.getScriptSource',{scriptId:sc.scriptId});
  const n=new Int32Array(t.length).fill(-1);// -1 = di luar fungsi yang tercatat
  // struktur fungsi dari cakupan saat buka (semua fungsi yang sudah dikompilasi, hitungan diabaikan = 0), lalu hitungan skenario
  const a0=awal.find(x=>x.scriptId===sc.scriptId);if(a0)for(const f of a0.functions)for(const r of f.ranges)n.fill(0,r.startOffset,r.endOffset);
  for(const f of sc.functions)for(const r of f.ranges)n.fill(r.count,r.startOffset,r.endOffset);
  for(const nm of berkas){const isi=fs.readFileSync(path.join(src,nm),'utf8');const i0=t.indexOf(isi);if(i0<0){console.log('tidak ketemu',nm);continue;}
   let hidup=0,mati=0;const L=isi.split('\n');let off=0,o=[];for(const ln of L){let h=0,m=0;for(let k=0;k<ln.length;k++){if(/\s/.test(ln[k]))continue;const c=n[i0+off+k];if(c===0)m++;else if(c>0)h++;}
    hidup+=h;mati+=m;o.push((m&&!h?'✗ ':m?'~ ':'  ')+ln);off+=ln.length+1;}
   fs.writeFileSync(path.join(out,nm),o.join('\n'));
   console.log(nm,'hidup',hidup,'mati',mati);}}
 await b.close();})();
