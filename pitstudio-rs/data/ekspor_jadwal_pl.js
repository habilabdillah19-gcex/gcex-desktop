// Ekspor hasil plRun (a54: cara gali "Klik blok" dan Otomatis non-pintar, smart = false) dari Pit Studio HTML 0.1.39
// untuk beberapa variasi → kunci jawaban port Rust (data/jadwal/pl_*.json). Masukan blok = data/jadwal/input.json (sama
// dengan ekspor_jadwal.js). Antrean klik & kunci periode dibuat deterministik dari urutan blok.
// Pakai: SCH=data/laporan_bm/sch.js node ekspor_jadwal_pl.js <file_uji.html (window.__T)> <folder_keluar>
const {siap}=require(process.env.SCH||'./laporan_bm/sch.js');const fs=require('fs');
const VAR=[
 ['auto',{mode:'auto'}],
 ['auto_sr4',{mode:'auto',tg:{srmax:4}}],
 ['auto_ore_gmin',{mode:'auto',tg:{ore:'@ore',gmin:'@gmin',srmax:5}}],
 ['auto_bcm',{mode:'auto',tg:{bcm:3000}}],
 ['auto_strip',{mode:'auto',sq:{mode:'strip',ds:-1,db:1}}],
 ['auto_prec_acc',{mode:'auto',sq:{prec:true,slope:30,acc:true}}],
 ['klik',{mode:'man',q:'q1'}],
 ['klik_isi',{mode:'man',q:'q1',fill:true}],
 ['klik_isi_lastO',{mode:'man',q:'q2',fill:true,tg:{srmax:3}}],
 ['klik_kunci',{mode:'man',q:'q1',lock:true,fill:true}],
 ['klik_sebagian',{mode:'man',q:'q1',qN:5,fill:true,sq:{prec:true,slope:35}}],
 ['klik_acc',{mode:'man',q:'q2',sq:{acc:true}}],
 ['klik_dua_fleet',{mode:'man',q:'q1',fill:true,fl2:true}],
 ['auto_fleet_kembar',{mode:'auto',fl2:1,tg:{srmax:4}}],
 ['auto_acc_bcm',{mode:'auto',sq:{acc:true,ds:-1},tg:{bcm:2000}}],
 ['klik_isi_acc_bcm',{mode:'man',q:'q2',fill:true,sq:{acc:true,db:-1},tg:{bcm:2500}}],
 ['klik_kunci_jauh',{mode:'man',q:'q1',lock:'jauh'}],
 ['klik_kunci_prec',{mode:'man',q:'q1',lock:true,fill:true,sq:{prec:true,slope:30}}],
];
(async()=>{const [file,out]=process.argv.slice(2);const {b,p,errs}=await siap(file);
 const r=await p.evaluate(VAR=>window.__T(`(()=>{const VAR=${JSON.stringify(VAR)};
 const R=MB.R,X0=plBlocks(),B=X0.B;
 R.xn=['S'];for(const o of R.L){const h=((o.s*73856093)^(o.b*19349663)^(o.k*83492791))>>>0;o.xa={S:(h%1000)/400};}
 const c=plCfg(),base=JSON.parse(JSON.stringify({tg:c.tg,sq:c.sq,cal:c.cal,fl:c.fl,mode:c.mode,fillAuto:c.fillAuto}));
 const og=B.filter(o=>o.ore>0).map(o=>o.g).sort((a,b)=>a-b),gm=og[og.length>>1];let tO=0;for(const o of B)tO+=o.ore||0;
 const sub={'@gmin':+(gm*0.85).toFixed(3),'@ore':Math.round(tO/60)};
 const fix=o=>{for(const k in o)if(typeof o[k]==='string'&&o[k] in sub)o[k]=sub[o[k]];return o;};
 /* antrean klik: q1 = tiap blok ke-9 dari urutan B (campur bench), q2 = 40 blok dari belakang, tiap ke-3 */
 const Q={q1:B.filter((o,i)=>i%9===4).map(o=>o.key),q2:B.slice().reverse().filter((o,i)=>i%3===1).slice(0,40).map(o=>o.key)};
 const q0=PL.q,qN0=PL.qN,lk0=new Map(PL.lock),hasil=[];
 for(const [nm,v] of VAR){
  PL.cfg.tg=fix(Object.assign({},base.tg,v.tg||{}));PL.cfg.sq=Object.assign({},base.sq,{smart:false},v.sq||{});PL.cfg.cal=Object.assign({},base.cal);
  PL.cfg.mode=v.mode;PL.cfg.fillAuto=!!v.fill;PL.cfg.fl=JSON.parse(JSON.stringify(base.fl));
  if(v.fl2){PL.cfg.fl.push(Object.assign({},PL.cfg.fl[0],{nm:'Fleet B',n:v.fl2===1?PL.cfg.fl[0].n:2}));}
  const q=v.q?Q[v.q].slice():[];PL.q=q;PL.qN=v.qN!=null?v.qN:q.length;PL.lock=new Map();
  if(v.lock==='jauh'){PL.lock.set(B[300].key,49);}else if(v.lock){PL.lock.set(B[B.length-1].key,0);PL.lock.set(B[200].key,2);PL.lock.set(q[3],1);PL.lock.set(B[50].key,0);}
  const cfg=plCfg(),F=plFleets(),N=cfg.cal.t==='shift'?5000:cfg.cal.t==='hari'?3000:cfg.cal.t==='minggu'?600:150;
  const cal=plCal(N).map(x=>({lab:x.lab,shifts:x.shifts}));
  let res,err=null;try{res=plRun();}catch(e){err=e.message;}
  const o={nama:nm,tg:cfg.tg,sq:cfg.sq,man:cfg.mode!=='auto',fill:!!cfg.fillAuto,q,qN:PL.qN,lock:[...PL.lock.entries()],
   fleet:F.map(f=>({cap:plFcap(f),role:f.role||'any'})),cal,galat:err};
  if(res){o.periode=res.P.map(x=>({lab:x.lab,cap:x.cap,blok:x.blocks,vol:x.vol,ore:x.ore,met:x.met,wv:x.wv,wt:x.wt,viol:x.viol,fu:x.fu}));
   o.done=[...res.done.entries()];o.rem=[...res.rem.entries()];o.fleetOf=[...res.fleetOf.entries()];o.part=[...res.part.entries()];
   o.left=res.left.map(x=>x.key);o.fillK=[...res.fill];}
  hasil.push(o);}
 PL.q=q0;PL.qN=qN0;PL.lock=lk0;Object.assign(PL.cfg,base);
 return hasil;})()`),VAR);
 for(const h of r){fs.writeFileSync(out+'/pl_'+h.nama+'.json',JSON.stringify(h));
  console.log(h.nama.padEnd(18),h.galat?'GALAT '+h.galat:('periode '+h.periode.length+' selesai '+h.done.length+' sebagian '+h.rem.length+' sisa '+h.left.length+' isi '+h.fillK.length+' viol '+h.periode.reduce((a,x)=>a+x.viol,0)));}
 console.log(errs.join('\n')||'tanpa error');await b.close();})();
