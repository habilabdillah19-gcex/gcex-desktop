// Perbarui hasil vgCheck (iss, rule, rows) di acuan validasi dari Ore Works HTML. Jalankan dari oreworks-rs/:
//   OW_UJI_TULIS=/tmp/owv cargo test --release --test validasi paritas   (menulis /tmp/owv/validasi_kasus.json)
//   node tests/alat/validasi_acuan.js ../app-ow/index.html /tmp/owv/validasi_kasus.json tests/acuan_validasi.json
// Peta kolom (map), err, hd0, gcat diambil apa adanya dari acuan lama; hanya hasil pemeriksaan yang dihitung ulang.
const fs = require('fs'), path = require('path'), { chromium } = require('playwright');
const [html, fKasus, fAcuan] = process.argv.slice(2);
(async () => {
  const kasus = JSON.parse(fs.readFileSync(fKasus, 'utf8')), acuan = JSON.parse(fs.readFileSync(fAcuan, 'utf8'));
  const b = await chromium.launch(), p = await b.newPage();
  await p.goto('file://' + path.resolve(html));
  await p.waitForFunction(() => typeof window.vgCheck === 'function');
  const hasil = await p.evaluate(([kasus, acuan]) => kasus.map((set, i) => {
    const T = {};
    for (const k in set) T[k] = { name: k, tb: set[k], map: acuan[i][k].map };
    const R = window.vgCheck(T), o = {};
    for (const k in R) o[k] = { iss: R[k].iss.map(q => [q.r, q.c, q.lv, q.rule, q.msg]), rule: [...R[k].rule].map(([n, q]) => [n, q.lv, q.n]), rows: [...R[k].rows].sort((a, b) => a[0] - b[0]) };
    return o;
  }), [kasus, acuan]);
  await b.close();
  hasil.forEach((o, i) => { for (const k in o) Object.assign(acuan[i][k], o[k]); });
  fs.writeFileSync(fAcuan, JSON.stringify(acuan));
  console.log(acuan.length + ' kasus → ' + fAcuan);
})();
