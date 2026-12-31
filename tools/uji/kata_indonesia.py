# -*- coding: utf-8 -*-
"""Pengenal teks berbahasa Indonesia untuk uji kelengkapan terjemahan Inggris (HTML & native).

Hanya kata yang tidak dipakai di teks Inggris / istilah tambang (tidak memuat: data, interval, domain, string, label, dari nama berkas)."""
import re

KATA = set("""dan dari yang untuk dengan pada tidak belum sudah ada atau lubang kadar titik garis penampang bidang buka simpan tutup hapus pilih klik
tambah ubah tampilkan sembunyikan semua warna ukuran tebal lebar jarak kedalaman batas isi kosong berkas gambar peta tabel kolom baris muat impor ekspor
cari baru lama aktif permukaan lapisan jumlah hasil hitung bangun buat atur setelan bahasa tampilan tiap setiap bila jika agar supaya lalu juga bisa harus
perlu masih selesai gagal galat bukan satuan kemiringan sudut acuan urutan bagian kelompok jendela kiri kanan atas bawah tengah sisi muka dinding pemetaan
litologi alterasi usulan contoh tersimpan dihapus dipilih dibuat dimuat tarik geser putar skala segitiga panjang tinggi rendah lebih kurang nilai unsur wilayah
tertutup terbuka cabang induk kembali batal lanjut berikutnya sebelumnya mulai jangan tanpa hanya sebagai karena akan dalam luar dekat jauh ganti terapkan
urungkan ulangi penuh layar judul catatan keterangan tanggal lokasi sumber jenis tipe ujung sesar kekar lereng topografi desain memuat membaca menyimpan
dibaca ditulis ringkasan laporan kampanye saring lisensi bantuan tentang berisi otomatis detik batuan geologi menurut rata ke bebas""".split())


def indonesia(t):
    """kata Indonesia di `t`; nama berkas (a.csv, EN_topografi.str) tidak dihitung"""
    t = re.sub(r'\S*_\S*|\S+\.\w{2,5}\b', ' ', t.lower())
    return [w for w in re.findall(r'[a-z]+', t) if w in KATA]
