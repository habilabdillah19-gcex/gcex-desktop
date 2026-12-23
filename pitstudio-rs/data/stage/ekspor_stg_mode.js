// Kunci jenis desain Staging (modeSave / modeLoad, stgInfo a8 + a66, berkas yang disimpan dari Staging) dari HTML.
// node ekspor_stg_mode.js <Pit_Studio_uji.html> <keluaran.json>   (HTML uji: window.__T(s) = eval di lingkup aplikasi)
const { chromium } = require('playwright'), fs = require('fs'), path = require('path'), zlib = require('zlib'), os = require('os');
const [, , html, out] = process.argv, D = __dirname;
(async () => {
  const br = await chromium.launch(), H = {};
  for (const nm of ['stg.pit.json', 'stg_sec.pit.json']) {
    const pg = await br.newPage(); pg.on('dialog', d => d.accept());
    await pg.goto('file://' + path.resolve(html)); await pg.waitForFunction(() => window.__T && window.__PS3);
    const tmp = path.join(os.tmpdir(), 'mode_' + process.pid + '_' + nm); fs.writeFileSync(tmp, zlib.gunzipSync(fs.readFileSync(path.join(D, nm + '.gz'))));
    await pg.setInputFiles('#pjo', tmp);
    const T = s => pg.evaluate(q => window.__T(q), s);
    await pg.waitForFunction(() => window.__T("MODE==='stage'&&!!STG"), null, { timeout: 300000 });
    const ambil = () => T(`(()=>{const h=FIN.hits?[...FIN.hits].sort((a,b)=>a-b):[],s=FIN.sec;return {kena:h,sektor:s&&s.n?[s.n,s.N]:null,tak_utuh:FIN.secOff||[],vol:STG.vol.tot,vol_akhir:volOf(STG).tot,nb:STG.B.length,ns:STG.S.length,teks:$('res').innerText.split('\\n').filter(x=>/Menempel|Staging seluruhnya|Ikut string/.test(x)),nama:pjName()};})()`);
    const k = { awal: await ambil() };
    for (const [n, set] of [['tangkap0', "$('sfsnap').value=0"], ['tangkap30', "$('sfsnap').value=30"], ['zmax', "$('sfsnap').value=12;$('pZmax').value=262"]]) {
      await T(set + ";STG=null;$('go').click();1"); await pg.waitForFunction(() => window.__T('!!STG'), null, { timeout: 300000 }); k[n] = await ambil();
    }
    // simpan dari Staging (RL atas staging 262), lalu buka lagi berkas itu dan lihat isian Pit final
    await T("window.__dl=null;dl=(t)=>{window.__dl=t;};$('pjs').click();1");
    const pj = JSON.parse(await pg.evaluate(() => window.__dl)); delete pj.topo; delete pj.fin; k.simpan = pj;
    await T(`$('mode').querySelector('[data-m="new"]').click();1`);
    k.pindah = await T("({zmax:$('pZmax').value,srl:$('srl').value,base:BASE&&BASE.src.length})");
    H[nm] = k; console.log(nm, JSON.stringify(k.awal), JSON.stringify(k.pindah), pj.mode, pj.prm.pZmax, JSON.stringify(pj.fbase).slice(-40), JSON.stringify(pj.stg).slice(-60));
    fs.unlinkSync(tmp); await pg.close();
  }
  await br.close(); fs.writeFileSync(out, JSON.stringify(H));
})().catch(e => { console.error(e); process.exit(1); });
