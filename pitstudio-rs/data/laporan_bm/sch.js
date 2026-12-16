// siapkan skenario Pit Schedule demo (prepK) lalu jalankan jadwal otomatis + diagnosa spasial
const {chromium}=require('playwright');
module.exports.siap=async function(file){const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push('CONSOLE '+m.text().slice(0,200))});
 await p.goto('file://'+file);await p.waitForTimeout(2500);
 await p.evaluate(()=>window.__T(`(async()=>{const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=80;dmCap=async()=>{};dmShot=async()=>{};try{await window.__PS3.demo.prepK();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}
  try{rsSchAll();}catch(_){}caraOpen();await new Promise(r=>setTimeout(r,500));await mbCalc(true);try{$('mbw').style.display='none';}catch(_){}caraSet('auto',true);})()`));
 return {b,p,errs};};
module.exports.diag=async function(p,o){return p.evaluate(o=>window.__T(`(()=>{const o=${JSON.stringify(o)};window.__PS3.ap.set(o);const r=apRun();const X=plBlocks(),B=X.B;
 // pusat ore (tertimbang ton ore) dalam koordinat strip/blok
 let so=0,ss=0,sb=0;for(const q of B){const w=q.ore||0;so+=w;ss+=w*q.s;sb+=w*q.b;}const cs=ss/so,cb=sb/so;let dmax=0;for(const q of B)dmax=Math.max(dmax,Math.hypot(q.s-cs,q.b-cb));
 const per=r.P.map(P0=>{let dw=0,nw=0,dO=0,nO=0;for(const k of P0.blocks){const q=X.byKey.get(k);const d=Math.hypot(q.s-cs,q.b-cb)/dmax;if((q.ore||0)>0){dO+=d;nO++;}else{dw+=d;nw++;}}
  return [P0.lab,Math.round(P0.ore/1e3),P0.ore>0?+(P0.wv/P0.ore).toFixed(2):null,nO?+(dO/nO).toFixed(2):null,nw?+(dw/nw).toFixed(2):null];});
 let tO=0,tW=0;for(const q of B){tO+=q.ore||0;tW+=(q.wv!=null?q.wv:q.vol);}
 return {nBlok:B.length,srAll:+(tW/tO).toFixed(2),cfg:{tg:plCfg().tg,sq:plCfg().sq},stop:r.stop&&{lab:r.stop.lab,srLeft:r.stop.srLeft},okPct:r.okPct,done:r.done.size,left:r.left.length,per};})()`),o);};
if(require.main===module)(async()=>{const {b,p,errs}=await module.exports.siap(process.argv[2]);
 const d=await module.exports.diag(p,{tg:{srmax:+process.argv[3]||0,lock:'sr'},sq:{}});
 console.log(JSON.stringify({nBlok:d.nBlok,srAll:d.srAll,stop:d.stop,okPct:d.okPct,done:d.done,left:d.left,tg:d.cfg.tg,sq:d.cfg.sq}));
 console.log('periode | ore kt | SR | jarak ore | jarak waste (0=pusat ore, 1=tepi)');for(const r of d.per)console.log(r.join(' | '));
 console.log(errs.join('\n')||'tanpa error');await b.close();})();
