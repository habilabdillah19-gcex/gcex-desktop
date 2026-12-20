// Kunci jawaban generator pit mode PUNCAK PIT (BASE.mode = "top", tahap 8e) dari Pit Studio HTML 0.1.39.
// Sama dengan ekspor_desain.js, tetapi tiap skenario = pengubah JSON pada k.pit.json (bisa ditiru persis di uji Rust)
// dan halaman dimuat ulang per skenario (cache topoMask / topoAbove HTML segar).
// Pakai: node ekspor_top.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const MENTAH=[];
const top=(z,f)=>pj=>{pj.base.mode='top';pj.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const TK=[[500820,9100560],[501010,9100550],[501020,9100700],[500920,9100700],[500920,9100610],[500910,9100610],[500910,9100700],[500810,9100690]];
const SKEN=[
 ['top_300',``,top(300)],
 ['top_300_zmin',``,top(300,pj=>{pj.prm.pZmin='265';})],
 ['top_285_psb0',``,top(285,pj=>{pj.psb='0';})],
 ['top_poli',``,top(290,pj=>{pj.base.kind='poly';pj.base.src=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];})],
 ['top_lebar',``,top(300,pj=>{pj.prm.vw='110';})],
 ['top_tanpa_topo',``,top(280,pj=>{pj.topo=[];pj.pss='0';pj.prm.pZmin='250';})],
 // takik sempit 10 m: penutupan smBelow mengisi takik -> pencarian biner offset ke dalam
 ['top_takik',``,top(300,pj=>{pj.base.kind='poly';pj.base.src=[[500820,9100560],[501010,9100550],[501020,9100700],[500920,9100700],[500920,9100610],[500910,9100610],[500910,9100700],[500810,9100690]];})],
 // topo maks di tepi dasar 362,8: need (topo > z+0,5) tepat di batas
 ['top_takik_360',``,top(360,pj=>{pj.base.kind='poly';pj.base.src=[[500820,9100560],[501010,9100550],[501020,9100700],[500920,9100700],[500920,9100610],[500910,9100610],[500910,9100700],[500810,9100690]];})],
 // dasar di atas topo (maks 362,8): tanpa bench naik
 ['top_takik_380',``,top(380,pj=>{pj.base.kind='poly';pj.base.src=[[500820,9100560],[501010,9100550],[501020,9100700],[500920,9100700],[500920,9100610],[500910,9100610],[500910,9100700],[500810,9100690]];})],
 // dengan jalan (rx dari k.pit.json): Cek jalan / akses lantai / roadAir di showResult
 ['top_300_jalan',``,top(300,pj=>{pj.rOn=true;})],
 ['top_takik_jalan',``,top(300,pj=>{pj.rOn=true;pj.base.kind='poly';pj.base.src=TK;})],
 ['top_lebar_jalan',``,top(320,pj=>{pj.rOn=true;pj.prm.vw='110';})],
 // sisir: gigi 14 m menguasai luas -> pembukaan smBelow menghapus > 40 % luas -> hasil ditolak
 ['top_sisir',``,top(300,pj=>{pj.base.kind='poly';pj.base.src=[[500800,9100600],[500900,9100600],[500900,9100640],[500894,9100640],[500894,9100740],[500880,9100740],[500880,9100640],[500874,9100640],[500874,9100740],[500860,9100740],[500860,9100640],[500854,9100640],[500854,9100740],[500840,9100740],[500840,9100640],[500834,9100640],[500834,9100740],[500820,9100740],[500820,9100640],[500814,9100640],[500814,9100740],[500800,9100740],[500800,9100640]];})],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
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
