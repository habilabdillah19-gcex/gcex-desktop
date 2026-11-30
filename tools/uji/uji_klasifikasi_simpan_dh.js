/* Uji: klasifikasi keyakinan (cls_dh.js) ikut tersimpan ke proyek dan tersedia sebagai atribut block model
   (30 Nov 2026, laporan pemilik: setelah proyek .dh3d dibuka ulang atribut 'klasifikasi' kosong).
   Akar: SA.saveWork hanya menulis block model bila BX.ver berubah; clsBuild menulis m.cat.klasifikasi tanpa
   menaikkan BX.ver dan tanpa SA.dirty(), jadi hasilnya tidak pernah masuk IndexedDB / .dh3d.
   Data sintetis 6 blok. Jalankan: node tools/uji/uji_klasifikasi_simpan_dh.js   (A/B: kode lama -> gagal) */
const fs = require('fs'), path = require('path'), vm = require('vm');
const ROOT = path.resolve(__dirname, '..', '..');
const src = fs.readFileSync(path.join(ROOT, 'web-src-dh', 'cls_dh.js'), 'utf8');
let dirty = 0;
const F = a => Float32Array.from(a);
const m = { n: 6, num: {
  est_pass: F([1, 1, 2, 0, 1, 1]), est_nsamp: F([12, 12, 8, 0, 4, 12]), est_sor: F([0.8, 0.8, 0.5, -99, 0.2, 0.9]),
  est_nhole: F([3, 3, 3, 0, 1, 4]), est_spasi: F([20, 20, 40, -99, 80, 20]), est_type: F([1, 1, 1, 0, 1, 3]) },
  cat: {}, mdl: { add: [{ name: 'est_pass', type: 2, dec: 0, def: 0 }] } };
/* meApply tiruan: seperti aslinya, membangun ulang m.num / m.cat dari basis + hasil Model Estimation (dipanggil saat
   proyek dibuka ulang), sehingga atribut lain di luar keduanya ikut hilang */
const estNum = Object.assign({}, m.num);
const win = { BX: { m: m, ver: 5, sc: {} }, SA: { dirty: () => { dirty++; } }, RP: { o: { kls: { pI: 1, nI: 8, sI: 0.3, hI: 3, kI: 50 } } },
  rpPanel: function () {}, meApply: function () { m.num = Object.assign({}, estNum); m.cat = {}; return true; } };
win.window = win; win.setInterval = () => 0; win.clearInterval = () => {}; win.setTimeout = () => 0;
vm.createContext(win); vm.runInContext(src, win);
let gagal = 0; const cek = (ok, t) => { console.log((ok ? 'LULUS ' : 'GAGAL ') + t); if (!ok) gagal++; };
const cnt = win.clsBuild(true);
/* ambang Indicated dari RP.o.kls (pass <= 1): blok ke-3 (pass 2) jadi Inferred */
cek(JSON.stringify(cnt) === JSON.stringify([2, 0, 2, 1, 1]), 'kelas dengan ambang pengguna: 2 Measured, 0 Indicated, 2 Inferred, 1 belum, 1 waste -> ' + JSON.stringify(cnt));
cek(win.BX.ver === 6, 'BX.ver naik setelah klasifikasi (syarat SA.saveWork menulis block model) -> ' + win.BX.ver);
cek(dirty >= 1, 'SA.dirty() dipanggil sehingga proyek disimpan otomatis -> ' + dirty);
const K = m.num.klasifikasi_kode;
cek(!!K && Array.from(K).join(',') === '1,1,3,0,3,-99', 'atribut angka klasifikasi_kode (1 M, 2 I, 3 Inf, 0 belum, -99 waste) -> ' + (K && Array.from(K).join(',')));
const nm = (m.mdl.add || []).map(a => a.name);
cek(nm.indexOf('klasifikasi') >= 0 && nm.indexOf('klasifikasi_kode') >= 0, 'klasifikasi & klasifikasi_kode terdaftar di m.mdl.add (ikut export .mdl) -> ' + nm.join(','));
win.clsBuild(true);
const nm2 = (m.mdl.add || []).map(a => a.name);
cek(nm2.filter(x => x === 'klasifikasi').length === 1, 'hitung ulang tidak menggandakan daftar atribut');
/* pulih dari JSON seperti .dh3d (encTA/decTA menyimpan typed array apa adanya) */
/* buka ulang proyek: ambang di panel Reporting kosong (RP.o baru), meApply membangun ulang atribut */
win.RP.o = {}; const v0 = win.BX.ver; win.meApply();
const C2 = m.cat.klasifikasi;
cek(!!C2 && JSON.stringify(C2.cnt) === JSON.stringify([2, 0, 2, 1, 1]), 'setelah meApply (buka ulang) klasifikasi terbangun lagi dengan ambang yang sama -> ' + (C2 && JSON.stringify(C2.cnt)));
cek(!!m.num.klasifikasi_kode && m.num.klasifikasi_kode[2] === 3, 'klasifikasi_kode ikut terbangun lagi');
cek(win.RP.o.kls && win.RP.o.kls.pI === 1 && win.RP.o.kls.nI === 8, 'ambang klasifikasi dipulihkan ke panel Reporting -> ' + JSON.stringify(win.RP.o.kls));
cek(win.BX.ver > v0, 'BX.ver naik lagi setelah pemulihan');
/* panel Reporting baru dibuka sesudah proyek terbuka (RP.o belum ada saat meApply): ambang diambil dari block model */
win.RP.o = null; m.cat = {}; win.meApply(); win.RP.o = {};
cek(win.clsO().pI === 1 && win.clsO().nI === 8, 'panel Reporting yang dibuka belakangan memakai ambang tersimpan -> ' + JSON.stringify(win.RP.o.kls));
const back = JSON.parse(JSON.stringify({ c: Array.from(m.cat.klasifikasi.codes), k: Array.from(m.num.klasifikasi_kode) }));
cek(back.c.length === 6 && back.k[2] === 3, 'kode tersimpan utuh lewat JSON');
console.log(gagal ? gagal + ' GAGAL' : 'SEMUA LULUS'); process.exit(gagal ? 1 : 0);
