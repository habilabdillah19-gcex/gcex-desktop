// Kunci jawaban tolok ukur kerapian __PS3.conn() (a11 + a20 + ketat a27) pada string yang diubah sengaja, agar cabang yang
// tidak tersentuh demo (ujung switchback sbe, mulut jalan LIP, ruas tanpa alasan di tepi / luar tapak) ikut teruji.
// Sesudah runNew (rOn) string akhir curR().S diubah secara deterministik (permukaan R.tin & tapak R.foot tetap), conn()
// dipanggil, lalu string dikembalikan. Pakai: node ekspor_conn.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const SKEN=[
 ['k_jalan',null],
 ['k_jalan_lebar',pj=>{pj.prm.rW='16';pj.prm.rG='8';pj.rR='20';pj.rL='0';return pj;}],
 ['k_jalan_poligon',pj=>{pj.ovr=[];const c=[500900,9100600];const s=[];for(let i=0;i<7;i++){const t=i/7*2*Math.PI;s.push([c[0]+90*Math.cos(t)+(i%2?15:0),c[1]+60*Math.sin(t)]);}pj.base={kind:'poly',src:s,z:250,mode:'bot',extra:[]};return pj;}],
];
// variasi: f(S,F) mengubah salinan dalam string S & tapak F di tempat (diulang persis di tests/jalan_paritas.rs)
const VAR=`[
 ['asli',S=>{}],
 ['potong_ujung',S=>{let n=0;for(const s of S)if(s.t==='road'&&!s.cap&&s.pts.length>4){if(n%2===0)s.pts=s.pts.slice(2);else s.pts=s.pts.slice(0,-2);n++;}}],
 ['potong_jauh',S=>{let n=0;for(const s of S)if(s.t==='road'&&!s.cap&&s.pts.length>12){if(n%3===0)s.pts=s.pts.slice(6);n++;}}],
 ['geser_crest',S=>{let n=0;for(const s of S)if(s.t==='crest'){if(n%2===0)s.pts=s.pts.map(p=>[p[0]+1.7,p[1]-0.9,p[2]]);n++;}}],
 ['naik_jalan',S=>{let n=0;for(const s of S)if(s.t==='road'&&!s.cap){if(n%3===1)s.pts=s.pts.map(p=>[p[0],p[1],p[2]+0.35]);n++;}}],
 ['jarang_crest',S=>{for(const s of S)if(s.t==='crest')s.pts=s.pts.filter((q,i)=>i%2===0);}],
 ['tapak_kecil',(S,F)=>{for(const s of S)if(s.t==='crest')s.pts=s.pts.filter((q,i)=>i%2===0);
   for(const r of F){let cx=0,cy=0;for(const q of r){cx+=q[0];cy+=q[1];}cx/=r.length;cy/=r.length;for(const q of r){q[0]=cx+(q[0]-cx)*0.45;q[1]=cy+(q[1]-cy)*0.45;}}}],
 ['geser_toe',S=>{let n=0;for(const s of S)if(s.t==='toe'){if(n%2===1)s.pts=s.pts.map(p=>[p[0]-2.3,p[1]+1.1,p[2]]);n++;}}],
]`;
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(2600);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{$('rOn').checked=true;runNew();
   const ser=v=>JSON.parse(JSON.stringify(v,(k,x)=>typeof x==='number'&&!isFinite(x)?String(x):x));
   const X=curR(),S0=X.S,F0=X.foot,o=[];
   for(const [vn,fn] of ${VAR}){
    const S=S0.map(s=>Object.assign(Object.create(Object.getPrototypeOf(s)),s,{pts:s.pts.map(q=>q.slice())}));const F=F0.map(r=>r.map(q=>q.slice()));fn(S,F);X.S=S;X.foot=F;
    let c;try{c=window.__PS3.conn();}finally{X.S=S0;X.foot=F0;}
    o.push({v:vn,c:{ends:c.ends,lip:c.lip,sbe:c.sbe,pair:c.pair,twin:c.twin,twinEdge:c.twinEdge,
     dang:c.dang,cross:c.cross,crossTrue:c.crossTrue,crossDz:c.crossDz,self:c.self,noReason:c.noReason,seg:c.seg,XZ:ser(c.XZ),NR:ser(c.NR),list:ser(c.list),xStrict:c.xStrict}});}
   return {S:S0.map(s=>({t:s.t,z:s.z,cap:!!s.cap,pts:s.pts})),foot:F0,var:o};})()`);
  console.log(nm,R[nm].var.map(q=>q.v+' '+['lip','sbe','pair','dang','crossDz','noReason','self'].map(k=>q.c[k]).join('/')+' NR:'+q.c.NR.map(n=>n[4]).join(',')).join('\n '));}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
