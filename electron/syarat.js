// Versi syarat penggunaan yang wajib disetujui. Teks syarat berbeda per aplikasi (legal/, legal-gcex/, legal-ps/, legal-pso/),
// jadi versinya dibaca dari teks yang ikut terpasang: teks baru otomatis meminta persetujuan ulang, dan aplikasi yang
// teksnya tidak berubah tidak bertanya lagi. Uji: tools/uji/uji_regresi_bm.py kasus 9.
'use strict';
function versiTeks(teks) { const m = /terms version:\s*(\d{4}-\d{2}-\d{2})/i.exec(String(teks || '')); return m ? m[1] : null; }
// disetujui = isi settings.termsAccepted (tanggal ISO, jadi urutan huruf = urutan waktu)
function berlaku(disetujui, wajib) { return typeof disetujui === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(disetujui) && disetujui >= wajib; }
module.exports = { versiTeks, berlaku };
