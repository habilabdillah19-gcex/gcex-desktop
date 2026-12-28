// Kunci overall slope aktual (a5 slopeStat) dan jalan berikutnya (a85 `rx`) Pit Studio HTML 0.1.49 pada demo K.
// Pakai: node ekspor_lereng.js <ps_T.html> <k.pit.json> <out.json>
const {chromium}=require('playwright'),fs=require('fs');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});
 p.on('dialog',d=>d.accept());await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);const R=[];
 for(const [nm,ron,pss] of [['tanpa_jalan',false,'3'],['jalan',true,'3']])
  R.push(await p.evaluate(s=>window.__T(s),`(()=>{$('rOn').checked=${ron};$('pss').value='${pss}';runNew();const r=curR();const s=slopeStat(r);return {nm:'${nm}',ron:${ron},rata:s.mean,curam:s.max,landai:s.min,vol:volOf(r).tot,batas:PN().O};})()`));
 console.log(JSON.stringify(R));fs.writeFileSync(out,JSON.stringify(R));await b.close();})();
