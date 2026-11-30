/* Uji: kotak "Batas sampel" (hard / soft boundary) tampil di parameter domain Model Estimation (0.24.121).
   Akar: panel memanggil meParHtml(objek domain), sedangkan pembungkus sumber_dh.js mengharapkan id dan
   memanggil gmDom(objek) = null, sehingga kotak tidak pernah dirender dan domain diam-diam soft boundary.
   Jalankan: node tools/uji/uji_batas_sampel_panel_dh.js   (A/B: kode lama -> gagal) */
const fs = require('fs'), path = require('path'), vm = require('vm');
const src = fs.readFileSync(path.join(__dirname, '..', '..', 'web-src-dh', 'sumber_dh.js'), 'utf8');
const D = { id: 'dm1', name: 'V1', est: { el: 'Au', hard: true } };
const win = { meComps: function () { return []; }, gmDom: function (id) { return id === 'dm1' ? D : null; },
  meParHtml: function () { return '<div>model</div><div class="g3 f"><div><label>Unsur</label>...</div>'; } };
win.window = win; vm.createContext(win); vm.runInContext(src, win);
let gagal = 0; const cek = (ok, t) => { console.log((ok ? 'LULUS ' : 'GAGAL ') + t); if (!ok) gagal++; };
const hObj = win.meParHtml(D), hId = win.meParHtml('dm1');
cek(/Batas sampel/.test(hObj), 'dipanggil dengan objek domain (cara panel): kotak Batas sampel tampil');
cek(/Batas sampel/.test(hId), 'dipanggil dengan id domain: kotak tetap tampil');
cek(/SUMBER\.set\('dm1'/.test(hObj), 'pilihan memakai id domain, bukan [object Object]');
cek(/value="hard" selected/.test(hObj), 'domain hard boundary tampil terpilih "Hard boundary"');
cek(hObj.indexOf('Batas sampel') < hObj.indexOf('<label>Unsur</label>'), 'kotak disisipkan sebelum baris Unsur');
console.log(gagal ? gagal + ' GAGAL' : 'SEMUA LULUS'); process.exit(gagal ? 1 : 0);
