// Ambil KAMUS + POLA (pilihan bahasa antarmuka) dari Ore Works HTML → aset/kamus.json.gz (dipakai src/bahasa.rs).
// Pakai: node alat/kamus_dari_html.js ../app-ow/index.html aset/kamus.json.gz
const fs = require('fs'), zlib = require('zlib');
const [html, keluar] = process.argv.slice(2);
const s = fs.readFileSync(html, 'utf8');
const a = s.indexOf('const KAMUS={"Ore Works"'), b = s.indexOf('function trPola', a);
if (a < 0 || b < 0) throw new Error('KAMUS tidak ditemukan');
global.localStorage = { getItem: () => null };
const r = new Function(s.slice(a, b) + '\n;return {KAMUS,POLA};')();
// ganti JS ($1, $&) → regex Rust (${1}, ${0})
const rr = v => v.replace(/\$&/g, '${0}').replace(/\$(\d+)/g, '${$1}');
const pola = r.POLA.map(([re, v]) => [re.source, re.flags, v.map(rr)]);
const j = Buffer.from(JSON.stringify({ kamus: r.KAMUS, pola }));
fs.writeFileSync(keluar, zlib.gzipSync(j, { level: 9 }));
console.log(Object.keys(r.KAMUS).length + ' entri, ' + pola.length + ' pola → ' + keluar);
