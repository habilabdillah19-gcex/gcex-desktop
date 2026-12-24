// Kunci saran terukur "badan jalan di atas topografi" (a14 airAdvice) Pit Studio HTML 0.1.45.
// Pakai: node ekspor_udara.js <ps_T.html> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const B=(mode,z,src,x)=>Object.assign({kind:'poly',src,z,mode,extra:[]},x||{});
const g=(dx,dy,k)=>PL.map(p=>[500900+(p[0]-500900)*k+dx,9100620+(p[1]-9100620)*k+dy]);
const SK={urat:{rOn:true},pl_topo:{rOn:true,base:B('topo',240,PL,{zBot:290})},pl_top:{rOn:true,base:B('top',330,PL,{zBot:290})},
 lereng:{rOn:true,base:B('bot',295,g(-360,-240,0.6))},lereng2:{rOn:true,base:B('bot',290,g(-350,-250,0.6))},lereng3:{rOn:true,base:B('bot',295,g(-380,-220,0.5))},lereng4:{rOn:true,base:B('bot',300,g(-370,-240,0.5))},
 lereng5:{rOn:true,base:B('bot',285,g(-370,-260,0.5))},geser:{rOn:true,base:B('bot',310,g(-260,60,0.6))}};
(async()=>{const [html,kp,out]=process.argv.slice(2),b=await chromium.launch(),R={},pj=JSON.parse(fs.readFileSync(kp,'utf8')),Q=Object.keys(SK);
 const satu=async nm=>{const p=await b.newPage(),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(Object.assign({},pj,SK[nm])));await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(3000);fs.unlinkSync(f);
  const r=await p.evaluate(()=>window.__T(`(()=>{try{runNew();}catch(e){return {err:e.message};}const s=airAdvice(true);return {warn:(curR().warn||[]).filter(w=>/badan jalan berada di atas/.test(w)),s:s.replace(/<[^>]+>/g,'').replace(/&nbsp;/g,' ').trim()};})()`));
  R[nm]={ubah:SK[nm],...r};console.log(nm,JSON.stringify(r).slice(0,600),dlg.join('|'));await p.close();};
 await Promise.all([0,1,2].map(async()=>{while(Q.length)await satu(Q.shift());}));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
