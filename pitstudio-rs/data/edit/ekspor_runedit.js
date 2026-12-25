// Kunci jawaban Edit pit → bentuk ulang bench terpilih (a6 runEdit) Pit Studio HTML 0.1.39: demo K Buat pit tanpa / dengan jalan →
// edLoad → pilih string datar tertutup (aturan edClick: toe bila ada string RL sama yang lebih kecil) → titik digeser
// (skala dari pusat) → runEdit dengan / tanpa "bench di atas ikut" (eup). Disimpan: L, sel, pts baru, keluaran ED.out.
// Pakai: node ekspor_runedit.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
// argumen ke-4 `bawah` = skenario edRoadBelow: string jalan dipotong di atas RL string terpilih − bw m (jalan mulai di bawahnya).
(async()=>{const [html,pj,out,bawah]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 const SK0=[['k5_104',5,1.04,false,false],['k5_104_up',5,1.04,true,false],['k3_097',3,0.97,false,false],['k8_106_up',8,1.06,true,false],['k2_103',2,1.03,false,false],['j5_104',5,1.04,false,true],['j3_097',3,0.97,false,true],['j8_105_up',8,1.05,true,true],['j12_103',12,1.03,false,true],['j1_102',1,1.02,false,true]];
 const SK1=[['b5_104',5,1.04,false,true,3],['b8_103_up',8,1.03,true,true,6],['b12_097',12,0.97,false,true,12],['b20_102',20,1.02,false,true,1]];
 for(const [nm,ki,sk,eup,ron,bw] of bawah?SK1:SK0)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  let L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);let S=ED.base.S;
  if(${bw||0}){const q=S.filter(s=>s.flat&&s.closed).sort((a,b)=>a.z-b.z||a.area-b.area);const zc=q[Math.min(${ki},q.length-1)].z-${bw||0};
   L=S.map(s=>(s.flat||s.pure)?s.pts:s.pts.filter(p=>p[2]<=zc)).filter(p=>p.length>1).map(q=>q.map(p=>p.slice()));edLoad(L,'uji',r);S=ED.base.S;$('ekeep').checked=true;}
  const fl=S.map((s,i)=>i).filter(i=>S[i].flat&&S[i].closed).sort((a,b)=>S[a].z-S[b].z||S[a].area-S[b].area);const i=fl[Math.min(${ki},fl.length-1)];const s=S[i];
  ED.sel=i;ED.orig=s.pts.map(p=>p.slice());const same=S.filter((q,j)=>j!==i&&q.flat&&q.closed&&Math.abs(q.z-s.z)<0.2);
  ED.type=same.some(q=>q.area<s.area-20)?'toe':'crest';$('ety').value=ED.type;ED.auto=autoRamp(s);ED.rpt=null;$('erOn').checked=!!ED.auto;$('eup').checked=${eup};
  let cx=0,cy=0;const n=s.pts.length-1;for(let k=0;k<n;k++){cx+=s.pts[k][0];cy+=s.pts[k][1];}cx/=n;cy/=n;
  s.pts=s.pts.map(p=>[cx+(p[0]-cx)*${sk},cy+(p[1]-cy)*${sk},p[2]]);
  let galat=null;try{runEdit();}catch(e){galat=e.message;}
  const o=ED.out;return {nm:'${nm}',ron:${ron},eadp:$('eadp').checked,au:ED.auto,L,sel:i,type:ED.type,auto:!!ED.auto,ekeep:!!($('ekeep')&&$('ekeep').checked),eup:${eup},pts:s.pts,orig:ED.orig,zref:ED.zref,zmin:ED.zmin,fromRes:ED.fromRes?String(ED.fromRes):null,
   galat,out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot},low:ED.lowRoad||null,res:$('eres').innerText};})()`));
 for(const r of R)console.log(r.nm,JSON.stringify(r.au),r.sel,r.type,'low',JSON.stringify(r.low),'auto',r.auto,'ekeep',r.ekeep,'zref',r.zref,'zmin',r.zmin,r.fromRes,'out',r.out&&r.out.S.length,r.galat||'',r.res.slice(0,200).replace(/\n/g,' | '));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
