// Kunci jawaban uji lisensi: menjalankan electron/license.js ASLI (PUBKEY diganti kunci UJI) atas kasus sintetis.
// Kunci privat di sini HANYA kunci uji (dibuat dari 32 byte tetap), BUKAN kunci penerbit GC-Ex.
// Pakai: node pso-rs/tools/ekspor_lisensi.js  -> pso-rs/data/mesin/lisensi_k.json
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto'), Module = require('module');
const ROOT = path.resolve(__dirname, '..', '..');
const seed = Buffer.alloc(32, 7);
const priv = crypto.createPrivateKey({ key: Buffer.concat([Buffer.from('302e020100300506032b657004220420', 'hex'), seed]), format: 'der', type: 'pkcs8' });
const pubDer = crypto.createPublicKey(priv).export({ format: 'der', type: 'spki' });
const pubPem = crypto.createPublicKey(priv).export({ format: 'pem', type: 'spki' });
let src = fs.readFileSync(path.join(ROOT, 'electron', 'license.js'), 'utf8');
src = src.replace(/const PUBKEY = '[^']+';/, 'const PUBKEY = ' + JSON.stringify(pubPem) + ';');
const m = new Module('lic'); m.paths = Module._nodeModulePaths(ROOT); m._compile(src, 'license_uji.js');
const L = m.exports;
const b64u = b => Buffer.from(b).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const buat = d => { const p = 'GCEX1.' + b64u(JSON.stringify(d)); return p + '.' + b64u(crypto.sign(null, Buffer.from(p), priv)); };
const MID = L.machineId(); // ID komputer kontainer ini (uji memakai nilai yang sama di Rust)
const mentah = ['guid:00000000-1111-2222-3333-444455556666', 'guid:abcdef01-2345-6789-abcd-ef0123456789', 'host:pc-fiktif|cpu x|aa:bb:cc:dd:ee:ff'];
const crypt = s => { const h = crypto.createHash('sha256').update('GC-Ex|' + s).digest(); const B = '0123456789ABCDEFGHJKMNPQRSTVWXYZ'; let bits = 0, val = 0, o = ''; for (let i = 0; i < h.length && o.length < 16; i++) { val = (val << 8) | h[i]; bits += 8; while (bits >= 5 && o.length < 16) { o += B[(val >>> (bits - 5)) & 31]; bits -= 5; } } return o.match(/.{4}/g).join('-'); };
const dasar = { v: 1, id: 'L-UJI-1', m: MID, a: ['pso'], n: 'Pengguna Fiktif', o: 'Organisasi Fiktif', i: '2026-01-01', e: '' };
const kunci = {
  sah: buat(dasar), semua: buat({ ...dasar, a: ['*'] }), lain_app: buat({ ...dasar, a: ['bm', 'dh'] }), lain_pc: buat({ ...dasar, m: 'AAAA-BBBB-CCCC-DDDD' }),
  exp: buat({ ...dasar, e: '2026-06-30' }), exp_jauh: buat({ ...dasar, e: '2099-12-31' }),
};
kunci.ubah = kunci.sah.slice(0, 20) + (kunci.sah[20] === 'A' ? 'B' : 'A') + kunci.sah.slice(21);
kunci.format = 'GCEX2.' + kunci.sah.split('.').slice(1).join('.');
kunci.rusak = 'GCEX1.!!!.' + kunci.sah.split('.')[2];
kunci.spasi = kunci.sah.slice(0, 30) + '\n  ' + kunci.sah.slice(30);
// verify() memakai tanggal hari ini; kasus kedaluwarsa dinilai relatif terhadap hari ini (2026-06-30 sudah lewat)
const kasus = [];
for (const [nama, k] of Object.entries(kunci)) for (const app of ['pso', 'ow']) for (const last of [null, '2026-07-15', '2999-01-01']) {
  const r = L.verify(k, app, last);
  kasus.push({ nama, app, last, ok: !!r.ok, reason: r.reason || '', expired: !!r.expired, days: r.daysLeft == null ? null : r.daysLeft, info: r.info ? { id: r.info.id, n: r.info.n, o: r.info.o, e: r.info.e, i: r.info.i, a: r.info.a, m: r.info.m } : null });
}
const out = { pub_spki: pubDer.toString('base64'), mid: MID, hari: new Date().toISOString().slice(0, 10), id_mentah: mentah.map(s => [s, crypt(s)]), kunci, kasus };
fs.writeFileSync(path.join(__dirname, '..', 'data', 'mesin', 'lisensi_k.json'), JSON.stringify(out, null, 1));
console.log('kasus', kasus.length, 'ok', kasus.filter(k => k.ok).length, 'MID', MID);
