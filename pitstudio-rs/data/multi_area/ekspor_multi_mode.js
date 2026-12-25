// Kunci jawaban multi-area mode Puncak pit / Batas topo / lantai bertingkat, pit final & staging (Pit Studio HTML).
// Tiap skenario = {pj: potongan project yang ditimpakan, ter?} supaya uji Rust meniru persis. 4 halaman sekaligus.
// Pakai: node ekspor_multi_mode.js <ps_html_dengan___T> <k.pit.json> <stg.pit.json> <keluaran.json.gz>  (ONLY=nama,nama → sebagian)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const ling=(x,y,a,b,n)=>Array.from({length:n},(_,i)=>[x+a*Math.cos(2*Math.PI*i/n),y+b*Math.sin(2*Math.PI*i/n)]);
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const BS=[[500700,9100480],[501060,9100500],[501080,9100720],[500720,9100700]];
const poli=(src,z)=>Object.assign({kind:'poly',src},z?{z}:{}),B=(mode,z,src,extra,x)=>Object.assign({kind:'poly',src,z,mode,extra},x||{});
const EX=[poli(ling(500740,9100600,60,45,9))],EXD=[poli(ling(500905,9100620,25,18,8))];
const TER={line:[[500890,9100710],[500890,9100490]],z0:null,land:20};
const SK={
 top_dua:{base:B('top',330,PL,EX),rOn:false},
 top_dua_jalan:{base:B('top',330,PL,EX),rOn:true},
 top_atas:{base:B('top',330,PL,EX.map(a=>Object.assign({zTop:320},a))),rOn:false},
 topo_dua:{base:B('topo',240,PL,EX),rOn:false},
 topo_dua_jalan:{base:B('topo',240,PL,EX),rOn:true},
 topo_ter:{base:B('topo',240,BS,EXD),rOn:false,ter:TER},
 bot_ter:{base:B('bot',250,ling(500900,9100620,60,40,9),EX),rOn:false,ter:TER},
 bot_poli:{base:B('bot',250,ling(500900,9100620,60,40,9),EX),rOn:false},
 bot_ter1:{base:B('bot',250,ling(500900,9100620,60,40,9),[]),rOn:false,ter:TER},
 stg_top:{stg:B('top',300,ling(500850,9100570,55,40,9),EXD),rOn:false},
 stg_topo:{stg:B('topo',240,ling(500850,9100570,70,55,9),EXD),rOn:false},
};
(async()=>{const [html,kp,sp,out]=process.argv.slice(2);const b=await chromium.launch(),R={},Q=Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=JSON.parse(fs.readFileSync(sk.stg?sp:kp,'utf8'));j.rOn=sk.rOn;if(sk.stg)j.stg.base=sk.stg;else j.base=sk.base;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(2500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(5000);fs.unlinkSync(f);
  const t=sk.ter;R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(()=>{$('rOn').checked=${sk.rOn};${t?`__PS3.ter.set(${JSON.stringify(t.line)},"",${t.land});__PS3.ter.on(true);`:''}
   try{runNew();}catch(e){return {err:e.message};}const X=curR();return {mode:MODE+'/'+BASE.mode,n:BASE.extra.length,S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),vol:volOf(X).tot,cap:window.__PS3.cap&&__PS3.cap(),warn:(X.warn||[]).slice()};})()`));
  const r=R[nm];console.log(nm,r.err||[r.mode,r.n,'string',r.S.length,'vol',Math.round(r.vol)].join(' '),dlg.join(' | '));await p.close();};
 await Promise.all([0,1,2,3].map(async()=>{while(Q.length)await satu(Q.shift());}));
 await b.close();fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));})();
