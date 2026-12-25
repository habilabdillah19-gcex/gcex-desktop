// Kunci impor bentuk awal (#plf, Pit Studio HTML 0.1.44): batas_uji.str diimpor ke project demo K dengan isian RL kosong dan
// terisi. Pakai: node ekspor_batas.js <ps_html_dengan___T> <k.pit.json> <batas_uji.str> <keluaran.json>
const {chromium}=require('playwright'),fs=require('fs');
(async()=>{const [html,pj,str,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});
 p.on('dialog',d=>{console.log('DIALOG',d.message());d.accept();});await p.goto('file://'+html);await p.waitForTimeout(2000);const R={};
 for(const [nm,rl] of [['rl_kosong',''],['rl_200','200']]){await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2600);
  await p.evaluate(rl=>window.__T(`$('srl').value='${rl}';`),rl);await p.setInputFiles('#plf',str);await p.waitForTimeout(1500);
  R[nm]=await p.evaluate(()=>window.__T(`({kind:BASE.kind,src:BASE.src,z:BASE.z,srl:$('srl').value})`));console.log(nm,R[nm].kind,R[nm].src.length,R[nm].z);}
 fs.writeFileSync(out,JSON.stringify(R));await b.close();})();
