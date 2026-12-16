// Kunci jawaban generator pit (Desain baru, runNew) dari Pit Studio HTML 0.1.39.
// Tiap skenario = project .pit.json (dibuka lewat tombol Buka project, persis seperti pengguna) + pengubah kecil,
// lalu runNew(). Direkam: BASE.P, jejak benchStep (masukan & keluaran), B akhir (toe/crest = path Clipper bilangan bulat),
// string S, foot (cincin dunia [E,N] = footOf), volume. Pakai: node ekspor_desain.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const MENTAH=['__NOSMS','__NODW','__NODWF','__NODJ','__NOBERMFIX','__NOPOL','__NONEST3','__NONEST2','__NODESPIKE','__NODEDUP','__NOSTUB','__NOSTUB2','__NOHOOK'];
const SKEN=[
 ['k_tanpa_jalan',`$('rOn').checked=false;`],
 // semua perapian sesudah generator dimatikan (flag uji HTML) → lapis demi lapis bisa dicocokkan
 ['k_mentah',`$('rOn').checked=false;`+MENTAH.map(f=>'window.'+f+'=1;').join('')],
 ['k_bulat',`$('rOn').checked=false;$('pcor').querySelector('[data-v=round]').click();`],
 ['k_polos',`$('rOn').checked=false;OVR=[];ovrDraw();SECT.length=0;prmUpd();`],
 ['k_poligon',`$('rOn').checked=false;OVR=[];ovrDraw();prmUpd();const c=[500900,9100600];const s=[];for(let i=0;i<7;i++){const t=i/7*2*Math.PI;s.push([c[0]+90*Math.cos(t)+(i%2?15:0),c[1]+60*Math.sin(t)]);}BASE={kind:'poly',src:s,z:250,mode:'bot',extra:[]};baseApply();`],
 ['k_tanpa_topo',`$('rOn').checked=false;$('pss').value=0;`,pj=>{pj.topo=[];return pj;}],
 // satu tahap perapian string dinyalakan di atas k_mentah (pada skenario penuh tahap ini bisa tidak mengubah apa pun)
 ...['__NODW','__NODWF','__NODJ','__NOBERMFIX'].map(f=>['k_tahap_'+f.slice(4).toLowerCase(),`$('rOn').checked=false;`+MENTAH.filter(g=>g!==f).map(g=>'window.'+g+'=1;').join('')]),
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{${mod}
   const C=P=>P.map(r=>r.map(q=>[q.X,q.Y]));const jejak=[];const _bs=benchStep;benchStep=function(st,ramps,o){const r=_bs.apply(this,arguments);
    jejak.push({up:st.up,z:st.z,P:C(st.P),pend:(st.pend||[]).length,stop:r.stop||null,toe:r.bench?C(r.bench.toe):null,crest:r.bench?C(r.bench.crest):null,berm:r.bench?r.bench.berm:null,next:r.next?C(r.next.P):null,warn:r.warn});return r;};
   try{runNew();}finally{benchStep=_bs;for(const f of ${JSON.stringify(MENTAH)})delete window[f];}const X=curR();
   return {O,BASE:{kind:BASE.kind,src:BASE.src,z:BASE.z,mode:BASE.mode,P:C(BASE.P)},cor:CORNER,jejak,
    B:X.B.map(b=>({zt:b.zt,zc:b.zc,berm:b.berm,A:b.A,toe:C(b.toe),crest:C(b.crest)})),
    S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,zmin:X.zmin,warn:X.warn,vol:X.vol&&{tot:X.vol.tot,area:X.vol.area},
    tin:X.tin&&{n:X.tin.X.length,t:X.tin.T.length/3}};})()`);
  const r=R[nm];console.log(nm,'B',r.B.length,'S',r.S.length,'jejak',r.jejak.length,'vol',r.vol&&Math.round(r.vol.tot));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
