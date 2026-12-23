// Kunci jawaban edLoad (a6 oldS + ktRestore a92, footOf + ktFootRings) Pit Studio HTML 0.1.45: pit demo K dimuat sebagai pit impor
// — dinaikkan (cincin tertutup di udara), di-trim, dipotong overcut (bench terbuka), dan string terbalik urutan.
// Pakai: node ekspor_muat.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];p.on('pageerror',e=>errs.push(e.message));p.on('dialog',d=>d.accept());
 await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await T(`(()=>{window._B={};for(const ron of [true,false]){$('rOn').checked=ron;runNew();window._B[ron]=curR().S.map(s=>s.pts.map(p=>p.slice()));}
  window._kontur=(L,dz)=>{edLoad(L.map(s=>s.map(p=>[p[0],p[1],p[2]+dz])),'u');};
  // potong bagian cincin di udara lalu tutup lurus: bentuk pit impor yang dipotong di topo
  window._potong=(L,dz)=>L.map(s=>s.map(p=>[p[0],p[1],p[2]+dz])).map(s=>{const o=s.filter(p=>{const t=topoZ(p[0],p[1]);return !(p[2]>t+0.02);});return o.length>7&&s.length>3&&Math.hypot(s[0][0]-s[s.length-1][0],s[0][1]-s[s.length-1][1])<0.5&&o.length<s.length?densify(o,1.5).concat([o[0].slice()]):o;}).filter(s=>s.length>1);return 1;})()`);
 const SK=[['asli_jalan','_B[true]'],['asli_tanpa','_B[false]'],['naik_6','_B[true].map(s=>s.map(p=>[p[0],p[1],p[2]+6]))'],['naik_20_tanpa','_B[false].map(s=>s.map(p=>[p[0],p[1],p[2]+20]))'],
  ['potong_lurus_10','_potong(_B[false],10)'],['potong_lurus_25','_potong(_B[true],25)'],
  ['overcut_8',`(()=>{_kontur(_B[true],8);$('mwoct').value=0.3;$('mwocb').checked=true;MWOP.over();return mwL();})()`],['overcut_15_tanpa',`(()=>{_kontur(_B[false],15);$('mwoct').value=0.3;$('mwocb').checked=false;MWOP.over();return mwL();})()`],
  ['trim_setengah',`(()=>{_kontur(_B[true],0);let x=0,y=0,n=0;for(const s of mwS())for(const p of s.pts){x+=p[0];y+=p[1];n++;}x/=n;y/=n;TRM.pts=[[x,y-2000],[x+2000,y-2000],[x+2000,y+2000],[x+40,y+2000]];$('mwtrm').value='dalam';MWOP.trim();return mwL();})()`]];
 const R=[];for(const [nm,L] of SK){const r=await T(`(()=>{window.__KTR=0;window._L=${L};const L0=_L.map(s=>s.map(p=>p.slice()));let galat=null;window.__KTR=0;try{edLoad(_L,'u');}catch(e){galat=e.message;}
   const S=mwS(),L=L0.map(s=>s),ub=S.map((s,i)=>JSON.stringify(s.pts)===JSON.stringify(L[i])?null:s.pts);
   return {nm:'${nm}',L,galat,ktr:window.__KTR,S:galat?null:ub,meta:galat?null:S.map(s=>[s.z,s.flat,s.pure,s.closed,s.area]),foot:galat?null:ED.base.foot,rings:galat?[]:ktFootRings(S)};})()`);
  console.log(nm,'L',r.L.length,'dipulihkan',r.ktr,'string berubah',r.S&&r.S.filter(x=>x).length,'cincin terbuka',r.rings.length,'foot',r.foot&&r.foot.length,r.galat||'');R.push(r);}
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.join('\n')||'tanpa galat');await b.close();})();
