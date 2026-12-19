// Kunci jawaban jaring pengaman penghalusan smVerify (a16, pembungkus showResult) pada desain dengan jalan: setiap panggilan
// window.__PS3.conn() (a11 → a20 wvAll → a27 ketat) selama runNew direkam keluarannya (dang, crossDz, noReason, cross, ...,
// XZ, NR), plus ringkasan __PS3.smst (c0, c1, back) dan string akhir curR().S. Skenario sama dengan ekspor_jalan.js.
// Pakai: node ekspor_smv.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const SKEN=[
 ['k_jalan',``],
 ['k_jalan_bulat',``,pj=>{pj.cor='round';return pj;}],
 ['k_jalan_balik',``,pj=>{pj.dir='-1';return pj;}],
 ['k_jalan_lebar',``,pj=>{pj.prm.rW='16';pj.prm.rG='8';pj.rR='20';pj.rL='0';return pj;}],
 ['k_jalan_poligon',``,pj=>{pj.ovr=[];const c=[500900,9100600];const s=[];for(let i=0;i<7;i++){const t=i/7*2*Math.PI;s.push([c[0]+90*Math.cos(t)+(i%2?15:0),c[1]+60*Math.sin(t)]);}pj.base={kind:'poly',src:s,z:250,mode:'bot',extra:[]};return pj;}],
 ['k_jalan_tanpa_topo',``,pj=>{pj.topo=[];pj.pss='0';return pj;}],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(2600);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{$('rOn').checked=true;${mod}
   const ser=v=>JSON.parse(JSON.stringify(v,(k,x)=>typeof x==='number'&&!isFinite(x)?String(x):x));
   const log=[];const _c=window.__PS3.conn;
   window.__PS3.conn=function(){const c=_c.apply(this,arguments);if(c)log.push({ends:c.ends,lip:c.lip,sbe:c.sbe,pair:c.pair,twin:c.twin,twinEdge:c.twinEdge,
     dang:c.dang,cross:c.cross,crossTrue:c.crossTrue,crossDz:c.crossDz,self:c.self,noReason:c.noReason,seg:c.seg,XZ:ser(c.XZ),NR:ser(c.NR),list:ser(c.list),xStrict:c.xStrict});else log.push(null);return c;};
   try{runNew();}finally{window.__PS3.conn=_c;}
   const X=curR();return {log,smst:ser(window.__PS3.smst),S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts}))};})()`);
  const r=R[nm];console.log(nm,'conn',r.log.length,JSON.stringify(r.smst),r.log.map(c=>c&&[c.dang,c.crossDz,c.noReason].join('/')).join(' '));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
