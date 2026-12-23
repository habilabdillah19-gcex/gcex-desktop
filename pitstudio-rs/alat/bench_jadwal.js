// Tolok ukur Pit Schedule: Pit Studio HTML vs mesin Rust, demo K (data fiktif), beberapa ukuran blok tambang × strategi.
//   node alat/bench_jadwal.js <file_uji.html> <folder_keluar> [ulang=7]   (file uji: alat/buat_html_uji.py)
//   cargo run --release -p ps-core --example bench_jadwal -- <folder_keluar> [ulang]
// JS menulis <ukuran>.json (input) + <ukuran>_<strategi>.json (setelan, hasil, waktu tiap ulangan) + js.json (ringkas + memori).
const { siap } = require('../data/laporan_bm/sch.js'), fs = require('fs'), os = require('os'), { execSync } = require('child_process');
const UKUR = [['A', null], ['B', [20, 20, 5]], ['C', [10, 10, 5]], ['D', [10, 10, 2.5]]]; // [strip, panjang blok, tinggi bench]; null = bawaan demo
const VAR = [
  ['tanpa', {}, { str: 'ore', ramp: false, lead2: 0 }],
  ['aturan', { srmax: 1.5, srpct: 90 }, { str: 'ore', ramp: true, lead2: 6 }],
  ['pusat', { srmax: 2, srpct: 90 }, { str: 'pusat', ramp: true, lead2: 6, slope: 35 }],
];
const rss = () => execSync("ps -eo rss,args | grep -i '[c]hrom' | awk '{s+=$1} END {print s}'").toString().trim() / 1024;
(async () => {
  const [file, out, ul] = process.argv.slice(2), U = +ul || 7;
  fs.mkdirSync(out, { recursive: true });
  const { b, p, errs } = await siap(file);
  p.setDefaultTimeout(0);
  const ring = { chromium: b.version(), cpu: os.cpus()[0].model, inti: os.cpus().length, os: os.type() + ' ' + os.release(), ulang: U, kasus: [] };
  for (const [u, sz] of UKUR) {
    const inp = await p.evaluate(sz => window.__T(`(async()=>{const sz=${JSON.stringify(sz)};
      if(sz){$('mbsw').value=sz[0];$('mbbl').value=sz[1];$('mbbh').value=sz[2];SCH.sim=null;SCH.grid=null;MB.R=null;}
      const t0=performance.now();await mbCalc(true);const cad=performance.now()-t0;
      const R=MB.R,G=SCH.grid,B=plBlocks().B,nf=v=>v==null||!isFinite(v)?null:v;
      return {cad,ukuran:[+$('mbsw').value,+$('mbbl').value,+$('mbbh').value],input:{blok:B.map(o=>({key:o.key,k:o.k,s:o.s,b:o.b,vol:o.vol,ore:o.ore||0,met:o.met||0,g:nf(o.g),waste:o.waste||0,wv:o.wv==null?null:o.wv,i0:o.i0,i1:o.i1,j0:o.j0,j1:o.j1,s_attr:null})),
       grid:{nx:G.nx,ny:G.ny,cx:Array.from(G.cx,nf),cy:Array.from(G.cy,nf),ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy,bx:G.bx||null,by:G.by||null},bh:apBh(),xn:R.xn||[],jalan:apRampPts()}};})()`), sz);
    fs.writeFileSync(`${out}/${u}.json`, JSON.stringify(inp.input));
    for (const [nm, tg, sq] of VAR) {
      const h = await p.evaluate(([tg, sq, U]) => window.__T(`(()=>{const c=plCfg();
        PL.cfg.tg=Object.assign({},c.tg,{srmax:0,srpct:90,lock:'sr'},${JSON.stringify(tg)});PL.cfg.sq=Object.assign({},c.sq,{prec:false,acc:false},${JSON.stringify(sq)});
        const cfg=plCfg(),N=cfg.cal.t==='shift'?5000:cfg.cal.t==='hari'?3000:cfg.cal.t==='minggu'?600:150,cal=plCal(N).map(q=>({lab:q.lab,shifts:q.shifts}));
        const ms=[];let r;for(let i=0;i<${U};i++){const t=performance.now();r=apRun();ms.push(performance.now()-t);if(ms[0]>8000&&i>=2)break;}
        return {tg:cfg.tg,sq:cfg.sq,fleet:plFleets().map(f=>({cap:plFcap(f),role:f.role||'any'})),cal,ms,sisa:r.left.length,ok_pct:r.okPct,
         periode:r.P.map(q=>({lab:q.lab,blok:q.blocks,ore:q.ore,wv:q.wv,miss:!!q.missL}))};})()`), [tg, sq, U]);
      fs.writeFileSync(`${out}/${u}_${nm}.json`, JSON.stringify(h));
      const k = { ukuran: u, dim: inp.ukuran, blok: inp.input.blok.length, strategi: nm, periode: h.periode.length, js_ms: h.ms, js_cadangan_ms: inp.cad, js_rss_mb: rss() };
      ring.kasus.push(k); console.log(u, inp.ukuran.join('x'), k.blok, nm, h.periode.length, 'per', h.ms.map(x => x.toFixed(0)).join(' '), 'ms', k.js_rss_mb.toFixed(0), 'MB');
    }
  }
  fs.writeFileSync(`${out}/js.json`, JSON.stringify(ring));
  console.log(errs.join('\n') || 'tanpa error'); await b.close();
})();
