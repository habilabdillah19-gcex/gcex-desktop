// Kunci laporan CSV rencana (a54 plCsv) → bagian "SISA CADANGAN" dan "BLOK TERJADWAL"; jadwal = variasi lama_sr4 (berhenti lebih awal,
// ada blok sebagian) dan dua_fleet dari ekspor_jadwal.js.
// Pakai: SCH=data/laporan_bm/sch.js node data/jadwal/ekspor_csv.js <file_uji.html (window.__T)> <keluar.json>
const {siap}=require(process.env.SCH||'../laporan_bm/sch.js');const fs=require('fs');
(async()=>{const [file,out]=process.argv.slice(2);const {b,p,errs}=await siap(file);
 const r=await p.evaluate(()=>window.__T(`(()=>{const c=plCfg(),o=[];let teks='';dl=t=>{teks=t;};const tg0=Object.assign({},c.tg),sq0=Object.assign({},c.sq),fl0=JSON.parse(JSON.stringify(c.fl));
 for(const [nm,tg,sq,fl2] of [['lama_sr4',{srmax:4},{str:'lama'},0],['dua_fleet',{srmax:5},{},1]]){PL.cfg.tg=Object.assign({},tg0,tg);PL.cfg.sq=Object.assign({},sq0,sq);PL.cfg.fl=JSON.parse(JSON.stringify(fl0));
  if(fl2){PL.cfg.fl[0].role='ore';PL.cfg.fl.push(Object.assign({},PL.cfg.fl[0],{nm:'Fleet B',role:'waste',n:2}));}
  apRun();plCsv();o.push({nama:nm,fleet:PL.cfg.fl.map(f=>f.nm),csv:teks.slice(teks.indexOf('"SISA CADANGAN'))});}return o;})()`));
 fs.writeFileSync(out,JSON.stringify(r));for(const q of r)console.log(q.nama,q.csv.length,'\n'+q.csv.slice(0,420),'\n…',q.csv.slice(q.csv.indexOf('"BLOK TERJADWAL'),q.csv.indexOf('"BLOK TERJADWAL')+420));console.log(errs.join('\n')||'tanpa error');await b.close();})();
