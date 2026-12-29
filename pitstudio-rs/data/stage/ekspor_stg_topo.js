// Kunci jawaban generator pit STAGING mode BATAS TOPO (stg.base.mode = "topo", tahap 10d) pada data/stage/stg.pit.json dari Pit Studio HTML 0.1.39.
// Sama dengan ekspor_desain.js, tetapi tiap skenario = pengubah JSON pada k.pit.json (bisa ditiru persis di uji Rust)
// dan halaman dimuat ulang per skenario (cache topoMask / topoAbove HTML segar).
// Pakai: node ekspor_stg_topo.js <ps_html_dengan___T> <stg.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const MENTAH=[];
const tp=(z,src,f)=>pj=>{pj.stg.base.mode='topo';pj.stg.base.kind='poly';pj.stg.base.src=src;pj.stg.base.z=z;pj.rOn=false;if(f)f(pj);return pj;};
const A=[[500700,9100470],[500900,9100540],[500880,9100640],[500690,9100560]];
const T=[[500860,9100500],[501030,9100580],[501030,9100650],[500850,9100590]];
const S=[[500730,9100410],[500900,9100500],[500880,9100580],[500700,9100500]];
const W=[[500600,9100420],[500760,9100480],[500740,9100600],[500590,9100560]];
const N=[[500760,9100600],[500960,9100620],[500950,9100740],[500750,9100720]];
// sepanjang jalan pit final (pintu masuk direncanakan stgRamps / planToFinRoad)
const SW=[[500620,9100340],[500820,9100380],[500860,9100500],[500640,9100480]];
const SE=[[500850,9100450],[501080,9100560],[501060,9100660],[500830,9100560]];
const C0=[[500794,9100402],[501014,9100441],[500992,9100571],[500772,9100532]];
const C2=[[500879,9100472],[501099,9100511],[501077,9100641],[500857,9100602]];
const C3=[[500924,9100502],[501144,9100541],[501122,9100671],[500902,9100632]];
const C5=[[500694,9100342],[500914,9100381],[500892,9100511],[500672,9100472]];
const J=pj=>{pj.rOn=true;};
const TSF=`$("sfroad").checked=false;`; // kotak "Pakai jalan pit final" dimatikan (Opsi::no_sfroad)
const SKEN=[
 ['stg_topo_a',``,tp(240,A)],
 ['stg_topo_t',``,tp(240,T)],
 ['stg_topo_s',``,tp(250,S)],
 ['stg_topo_w',``,tp(250,W)],
 ['stg_topo_n',``,tp(250,N)],
 ['stg_topo_a_jalan',``,tp(240,A,J)],
 ['stg_topo_t_jalan',``,tp(240,T,J)],
 ['stg_topo_s_jalan',``,tp(250,S,J)],
 ['stg_topo_w_jalan',``,tp(250,W,J)],
 ['stg_topo_n_jalan',``,tp(250,N,J)],
 ['stg_topo_sw_jalan',``,tp(260,SW,J)],
 ['stg_topo_se_jalan',``,tp(260,SE,J)],
 ['stg_topo_c0_jalan',``,tp(250,C0,J)],
 ['stg_topo_c2_jalan',``,tp(250,C2,J)],
 ['stg_topo_c3_jalan',``,tp(250,C3,J)],
 ['stg_topo_c5_jalan',``,tp(250,C5,J)],
 ['stg_topo_c2_balik',``,tp(250,C2,pj=>{pj.rOn=true;pj.dir=-1;})],
 ['stg_topo_se_tsf',TSF,tp(260,SE,J)],
 ['stg_topo_c0_tsf',TSF,tp(250,C0,J)],
 ['stg_topo_s_tsf',TSF,tp(250,S,J)],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});p.setDefaultTimeout(180000);const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN.filter((_,i)=>{const [a,n]=(process.env.BAGIAN||"0/1").split("/");return i%n==a;})){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(100);await p.waitForTimeout(2500);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{${mod}
   const C=P=>P.map(r=>r.map(q=>[q.X,q.Y]));const jejak=[];const _bs=benchStep;benchStep=function(st,ramps,o){const r=_bs.apply(this,arguments);
    jejak.push({up:st.up,z:st.z,P:C(st.P),pend:(st.pend||[]).length,stop:r.stop||null,toe:r.bench?C(r.bench.toe):null,crest:r.bench?C(r.bench.crest):null,berm:r.bench?r.bench.berm:null,next:r.next?C(r.next.P):null,warn:r.warn});return r;};
   try{runNew();}finally{benchStep=_bs;for(const f of ${JSON.stringify(MENTAH)})delete window[f];}const X=curR();
   return {O,BASE:{kind:BASE.kind,src:BASE.src,z:BASE.z,mode:BASE.mode,P:C(BASE.P)},cor:CORNER,jejak,
    B:X.B.map(b=>({zt:b.zt,zc:b.zc,berm:b.berm,A:b.A,toe:C(b.toe),crest:C(b.crest)})),
    S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,zmin:X.zmin,warn:X.warn,vol:X.vol&&{tot:X.vol.tot,area:X.vol.area},
    tin:X.tin&&{n:X.tin.X.length,t:X.tin.T.length/3},info:[...document.querySelectorAll('#res .info')].map(e=>e.textContent).filter(s=>/terlipat|melompat/.test(s))};})()`);
  const r=R[nm];console.log(nm,'B',r.B.length,'S',r.S.length,'jejak',r.jejak.length,'vol',r.vol&&Math.round(r.vol.tot),JSON.stringify(r.warn.map(w=>w.slice(0,60))));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
