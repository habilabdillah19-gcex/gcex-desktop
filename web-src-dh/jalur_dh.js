/* ================= JALUR PROYEK (Drill Hole 0.24.73) — bagian VIEWER =================
   Pasangan jalur_imp_dh.js (halaman pembuka). Modul ini:
     1. menyimpan jalur di pekerjaan proyek (w.jalur = {mode, acuan, log, tebak});
     2. menyaring Project Tree, menu ⋯, ribbon dan panel menurut jalur & acuan:
          pintu acuan WIREFRAME   : node Import Wireframe Geologi, ribbon Wireframe Geologi, panel Wf;
          pintu acuan BLOCK MODEL : Import BM (panel Block Model, Data Spasial › Tambah versi, menu ⋯);
          pintu acuan PARAMETER   : Simpan parameter dari Geostatistik ke domain yang sudah berparameter
                                    meminta konfirmasi dan dicatat di jejak;
     3. menjaga pintu yang tertutup juga dari jalur lain (fungsi dipanggil dari guide.js, skrip lama):
        bxDlg / bmAdd / mdImport(…,'geo') / uiTab('Wf') menolak dengan penjelasan + jalan keluarnya;
     4. menandai objek di jalur Lanjutan: domain eksak (acuan), domain hasil serap, versi block model acuan;
     5. otomasi diperlakukan sesuai jalur:
          Autorun Wireframe  : domain yang TERKUNCI EKSAK ke wireframe acuan tidak ikut (batasnya milik acuan);
          Autorun Estimasi dari Nol / Autorun Estimation (update) / auto-fit variogram : mesinnya tetap satu,
          sudah tidak menimpa parameter yang ada; di jalur Lanjutan + acuan parameter penyimpanan parameter
          baru ke domain berparameter wajib dikonfirmasi & tercatat.
   Tidak ada algoritme estimasi / pemodelan yang diubah: modul ini hanya pintu, label dan pengaman.     */
(function () {
  var JLR = window.JLR; if (!JLR || JLR._viewer) return; JLR._viewer = 1;
  var $ = function (i) { return document.getElementById(i); };
  var fn = function (n) { return typeof window[n] === 'function'; };
  var E = function (s) { return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) { return '&#' + c.charCodeAt(0) + ';'; }); };
  var ok = function (f, d) { try { var r = f(); return r === undefined ? d : r; } catch (e) { return d; } };
  var BASE = function () { return { wf: false, bm: false, par: false }; };

  /* ---------- keadaan awal: pilihan halaman pembuka untuk proyek baru ---------- */
  if (JLR.pend && JLR.pend.mode && JLR.pend.go) {
    JLR.mode = JLR.pend.mode; JLR.acuan = Object.assign(BASE(), JLR.pend.acuan || {});
    JLR.tebak = !!JLR.pend.tebak; JLR.log = [];
    catat(JLR.pend.demo ? 'Proyek data latihan (Demo): jalur Lanjutan, acuan wireframe & block model'
      : JLR.pend.tebak ? 'Jalur ditebak dari isi import (tanpa pilihan di halaman pembuka): ' + JLR.label(JLR.mode)
      : 'Proyek dibuat dari halaman pembuka: ' + JLR.label(JLR.mode) + ringkasAcuan());
  }
  function ringkasAcuan(A) {
    A = A || JLR.acuan; var L = JLR.ACUAN.filter(function (k) { return A[k]; }).map(function (k) { return { wf: 'wireframe', bm: 'block model', par: 'parameter' }[k]; });
    return L.length ? ' (acuan: ' + L.join(', ') + ')' : '';
  }
  function catat(t) { JLR.log = JLR.log || []; JLR.log.push({ t: new Date().toISOString(), ket: t, user: ok(function () { return localStorage.getItem('gcex_user') || ''; }, '') }); if (JLR.log.length > 200) JLR.log.splice(0, JLR.log.length - 200); try { if (SA.dirty) SA.dirty(); } catch (e) {} }
  JLR.catat = catat;

  /* ---------- objek acuan yang ada di proyek ---------- */
  function srcAcuan(s) { if (!s) return false; if (s.kind === 'mdl' || s.kind === 'csv') return true; if (s.kind === 'aoi' || s.kind === 'sub') return srcAcuan(s.base); return false; }
  JLR.srcAcuan = srcAcuan;
  JLR.ada = function () {
    var wfN = ok(function () { return MD.models.filter(function (m) { return m.jenis !== 'surf'; }).length; }, 0),
        wfE = ok(function () { return GM.doms.filter(function (d) { return d.wfx; }).length; }, 0),
        wfS = ok(function () { return GM.doms.filter(function (d) { return !d.wfx && serap(d); }).length; }, 0), wf = wfN + wfE;
    var bmL = ok(function () { return BXV.filter(function (v) { return srcAcuan(v.src); }); }, []);
    if (!bmL.length && ok(function () { return BX.m && srcAcuan(BX.m.src); }, false)) bmL = [{ name: BX.m.name, src: BX.m.src }];
    return { wf: wf, wfN: wfN, wfE: wfE, wfS: wfS, bm: bmL.length, bmL: bmL };
  };
  /* domain hasil serap wireframe: punya string berasal 'wf:<nama>' */
  function serap(d) { return ok(function () { return GM.str.some(function (s) { return s.dom === d.id && /^wf:/.test(String(s.src || '')); }); }, false); }
  JLR.serap = serap;
  function ringWf(A) { var r = []; if (A.wfN) r.push(A.wfN + ' wireframe'); if (A.wfE) r.push(A.wfE + ' domain eksak'); if (A.wfS) r.push(A.wfS + ' domain diserap'); return r.join(' · '); }

  /* ---------- sinkron: jalur & acuan harus cocok dengan isi proyek ---------- */
  JLR.sinkron = function (diam) {
    var A = JLR.ada(), ubah = false;
    if (!JLR.mode) {
      JLR.mode = (A.wf || A.bm) ? 'lanjut' : 'nol'; JLR.acuan = { wf: !!A.wf, bm: !!A.bm, par: false }; JLR.tebak = true;
      catat('Proyek dibuat sebelum ada pilihan jalur; GC-Ex menebak dari isinya: ' + JLR.label(JLR.mode) + ringkasAcuan()); ubah = true;
    }
    if (JLR.mode === 'nol' && (A.wf || A.bm)) {
      JLR.mode = 'lanjut'; JLR.tebak = true;
      catat('Proyek jalur Mulai dari nol ternyata berisi objek dari software lain (' + (A.wf ? 'wireframe' : '') + (A.wf && A.bm ? ', ' : '') + (A.bm ? 'block model' : '') + ') — jalur diubah ke Lanjutan, perlu konfirmasi'); ubah = true;
    }
    if (JLR.mode === 'lanjut') {
      if (A.wf && !JLR.acuan.wf) { JLR.acuan.wf = true; catat('Acuan wireframe dinyalakan otomatis (ada wireframe di proyek)'); ubah = true; }
      if (A.bm && !JLR.acuan.bm) { JLR.acuan.bm = true; catat('Acuan block model dinyalakan otomatis (ada block model acuan di proyek)'); ubah = true; }
      if (!JLR.tebak && !JLR.acuan.wf) { JLR.acuan.wf = true; catat('Acuan wireframe dinyalakan: di jalur Lanjutan solid domain diterima sebagai wireframe (Ore Works / Leapfrog / Surpac)'); ubah = true; }
    }
    if (ubah || !diam) JLR.terapkan();
    return ubah;
  };

  /* ---------- simpan di pekerjaan proyek ---------- */
  if (window.SA && SA.collectWork && !SA.collectWork._jlr) {
    var _c = SA.collectWork;
    SA.collectWork = function () { var w = _c.apply(this, arguments); try { if (JLR.mode) w.jalur = { mode: JLR.mode, acuan: JLR.acuan, log: JLR.log || [], tebak: !!JLR.tebak }; } catch (e) {} return w; };
    SA.collectWork._jlr = 1;
    var _a = SA.applyWork;
    SA.applyWork = function (W) {
      try {
        if (W && W.jalur && W.jalur.mode) {
          JLR.mode = W.jalur.mode; JLR.acuan = Object.assign(BASE(), W.jalur.acuan || {}); JLR.log = (W.jalur.log || []).slice(); JLR.tebak = !!W.jalur.tebak;
        } else if (W && !(JLR.pend && JLR.pend.go && SA.reopenName !== SA.pname)) { JLR.mode = null; }
      } catch (e) {}
      var r = _a.apply(this, arguments);
      setTimeout(function () { try { JLR.sinkron(); } catch (e) {} }, 1500);
      return r;
    };
  }
  setTimeout(function () { try { JLR.sinkron(); } catch (e) {} }, 1800);

  /* ---------- tampilan: kelas body + pita di Properti ---------- */
  var css = document.createElement('style'); css.id = 'jlrCss';
  css.textContent =
    'body.jlr-nowf #rbWf,body.jlr-nowf #pWf{display:none!important}' +
    'body.jlr-nobm #pBM button[onclick="bxDlg()"],body.jlr-nobm button[onclick="bmAdd()"],body.jlr-nobm button[onclick^="bmAdd("]{display:none!important}' +
    'body.jlr-fokus #rbGM,body.jlr-fokus #rbMap,body.jlr-fokus #pGM,body.jlr-fokus #pMap,body.jlr-fokus #pSL,body.jlr-fokus #pFLT,body.jlr-fokus #pWf .g2.f,body.jlr-fokus #wfTools{display:none!important}' +
    'body.pt-card #side>#jlrPita:not(#ptPH):not(#ptCard):not(#ptNav){display:flex!important}' +
    '#jlrPita{display:flex;align-items:center;gap:6px;margin:-4px 0 8px;padding:3px 8px;border-radius:6px;font-size:11px;line-height:1.3;cursor:pointer}' +
    '#jlrPita.nol{background:color-mix(in srgb,#2e9e6b 14%,transparent);color:#1f6f4b}' +
    '#jlrPita.lanjut{background:color-mix(in srgb,#d99a1e 18%,transparent);color:#7a5408}' +
    '#jlrPita .tb{margin-left:auto;font-weight:700}' +
    '.jlrDlg .impBody{display:block}.jlrDlg .jac label{display:flex;gap:6px;align-items:flex-start;margin:3px 0}' +
    '.jlrDlg table{width:100%;border-collapse:collapse;font-size:11.5px}.jlrDlg td{border-top:1px solid var(--bd);padding:3px 4px;vertical-align:top}';
  document.head.appendChild(css);

  JLR.terapkan = function () {
    var b = document.body; if (!b) return;
    var lj = JLR.mode === 'lanjut';
    b.classList.toggle('jlr-nol', JLR.mode === 'nol'); b.classList.toggle('jlr-lanjut', lj);
    b.classList.toggle('jlr-nowf', !JLR.boleh('wf')); b.classList.toggle('jlr-nobm', !JLR.boleh('bm')); b.classList.toggle('jlr-nopar', !JLR.boleh('par')); b.classList.toggle('jlr-fokus', JLR.fokus());
    pita(); teks();
    try { if (!JLR.fokus() && b.classList.contains('studio')) JLR.studio(false); } catch (e) {}
    try { if (window.PT && PT.render) PT.render(true); } catch (e) {}
    try { if (JLR.boleh('wf') === false && window.PT && /^wf(\.|$)/.test(String(PT.sel || ''))) PT.select('gm'); } catch (e) {}
  };
  function pita() {
    var ph = $('ptPH'); if (!ph || !JLR.mode) return;
    var p = $('jlrPita');
    if (!p) { p = document.createElement('div'); p.id = 'jlrPita'; p.title = 'Jalur proyek — klik untuk detail, ubah acuan, atau jejak'; p.onclick = function () { JLR.dlg(); }; ph.parentNode.insertBefore(p, ph.nextSibling); }
    var lj = JLR.mode === 'lanjut';
    p.className = lj ? 'lanjut' : 'nol';
    p.innerHTML = (lj ? '&#128274; Jalur Lanjutan' + E(ringkasAcuan()) : '&#10022; Jalur Mulai dari nol &middot; semua model dibuat di GC-Ex') +
      (JLR.tebak ? '<span class=tb>perlu konfirmasi</span>' : '');
  }
  /* teks panel yang menyebut import block model: di jalur tanpa acuan BM diganti ke jalan GC-Ex */
  function teks() {
    var nb = !JLR.boleh('bm') && !!JLR.mode;
    var h = document.querySelector('#aoiBtn + .hint');
    if (h) { if (!h.dataset.jlr0) h.dataset.jlr0 = h.innerHTML; h.innerHTML = nb ? 'Kerangka blok dibuat di GC-Ex: grid persegi seluruh AOI (ore + waste), dipotong topografi / desain pit. Kadar diisi Model Estimation.' : h.dataset.jlr0; }
    var bb = $('bxBody');
    if (bb && !(window.BX && BX.m)) bb.innerHTML = nb ? '<div class=hint>Belum ada block model. Klik <b>Buat kerangka blok (AOI)</b>.</div>' : '<div class=hint>Belum ada block model. Klik <b>Import block model</b>' + (JLR.mode === 'lanjut' ? '' : '') + ', atau <b>Buat kerangka blok (AOI)</b>.</div>';
  }
  (function () {
    var f = window.bxPanel; if (typeof f !== 'function' || f._jlr) return;
    var g = function () { var r = f.apply(this, arguments); try { if (!(window.BX && BX.m)) teks(); } catch (e) {} return r; };
    g._jlr = 1; window.bxPanel = g; try { bxPanel = g; } catch (e) {}
  })();
  (function tunggu(n) { if ($('ptPH')) { pita(); return; } if (n < 80) setTimeout(function () { tunggu(n + 1); }, 250); })(0);
  /* dialog kerangka AOI: di jalur tanpa acuan block model, label snap tidak menyebut .mdl / Surpac */
  (function () {
    if (!window.AOI || typeof AOI.body !== 'function' || AOI.body._jlr) return;
    var f = AOI.body;
    AOI.body = function () {
      var r = f.apply(this, arguments);
      try {
        if (JLR.mode && !JLR.boleh('bm')) {
          var bd = $('aoiBody'); if (bd) bd.querySelectorAll('label.sw').forEach(function (l) {
            if (/origin block model \.mdl/.test(l.innerHTML)) l.innerHTML = l.innerHTML.replace(/\(bawaan: origin block model \.mdl aktif\) &mdash; blok sejajar dengan model Surpac|\(bawaan: origin block model \.mdl aktif\) — blok sejajar dengan model Surpac/, '&mdash; blok sejajar dengan kisi origin di atas');
          });
        }
      } catch (e) {}
      return r;
    };
    AOI.body._jlr = 1;
  })();

  /* ---------- dialog Jalur proyek (node Proyek › Jalur, pita) ---------- */
  JLR.dlg = function () {
    var d = $('jlrDlg');
    if (!d) { d = document.createElement('div'); d.id = 'jlrDlg'; d.className = 'bxdlg jlrDlg'; document.body.appendChild(d); }
    var A = JLR.ada(), lj = JLR.mode === 'lanjut';
    var h = '<div class=impBox style=width:min(720px,100%)><div class=impHead><div class=impBrand><div><b>Jalur proyek: ' + E(JLR.label(JLR.mode)) + '</b>' +
      '<small>' + (lj ? 'Model dari software lain dipakai sebagai acuan; tahap yang acuannya tidak dicentang dibuat baru di GC-Ex.' : 'Semua model dibuat di GC-Ex dari data bor. Pintu import wireframe dan block model dari software lain tersembunyi.') +
      '</small></div></div><button class="ib ghost" onclick="JLR.dlgTutup()">Tutup</button></div><div class=impBody>';
    if (JLR.tebak) h += '<div class=box style="margin-bottom:8px"><b>Perlu konfirmasi.</b> Jalur ini ditebak GC-Ex dari isi proyek, bukan dipilih di halaman pembuka. ' +
      '<button class=ib onclick="JLR.konfirmasi()">Benar, pakai jalur ini</button></div>';
    if (lj) {
      h += '<div class=cmh>Acuan yang dipakai</div><div class=jac>' + JLR.ACUAN.map(function (k) {
        var kunci = (k === 'wf' && (A.wf || JLR.fokus())) || (k === 'bm' && A.bm);
        var ket = k === 'wf' ? (A.wf ? ringWf(A) + ' di proyek' : 'belum ada wireframe') :
          k === 'bm' ? (A.bm ? A.bmL.map(function (v) { return E(v.name || (v.src && v.src.name)); }).join(', ') : 'belum ada block model acuan') :
          'parameter dari log Surpac / catatan pendahulu; diisi di Model Estimation';
        return '<label><input type=checkbox ' + (JLR.acuan[k] ? 'checked ' : '') + (kunci ? 'disabled ' : '') + 'onchange="JLR.setAcuan(\'' + k + '\',this.checked)"><span><b>' + E(JLR.NAMA[k]) + '</b><br><span class=hint>' + ket +
          (kunci ? (k === 'wf' && !A.wf ? ' &middot; selalu menyala di jalur Lanjutan: solid domain diterima sebagai wireframe' : ' &middot; tidak bisa dimatikan selama objeknya masih ada di proyek') : '') + '</span></span></label>';
      }).join('') + '</div>';
      var bisaNol = !A.wf && !A.bm;
      h += '<div class=cmh>Pindah jalur</div><button class=ib ' + (bisaNol ? '' : 'disabled ') + 'onclick="JLR.keNol()">Kembali ke Mulai dari nol</button>' +
        '<div class=hint>' + (bisaNol ? 'Tidak ada objek acuan di proyek: pindah ke jalur Mulai dari nol tidak mengubah data.' : 'Hanya bisa bila tidak ada wireframe / block model acuan di proyek (hapus atau lepaskan dulu).') + '</div>';
    } else {
      h += '<div class=cmh>Pindah jalur</div><button class=ib onclick="JLR.keLanjut()">Jadikan jalur Lanjutan&hellip;</button>' +
        '<div class=hint>Untuk proyek yang sekarang harus memakai wireframe / block model / parameter dari software lain (misalnya wireframe konsultan). ' +
        'Pindah jalur tidak mengubah data atau hasil apa pun; hanya membuka pintu acuan yang Anda centang, dan tercatat di jejak di bawah.</div>';
    }
    var L = (JLR.log || []).slice(-30).reverse();
    h += '<div class=cmh>Jejak jalur</div>' + (L.length ? '<table>' + L.map(function (r) {
      return '<tr><td style="white-space:nowrap">' + E(new Date(r.t).toLocaleString('id-ID')) + '</td><td>' + E(r.ket) + (r.user ? ' <span class=hint>(' + E(r.user) + ')</span>' : '') + '</td></tr>';
    }).join('') + '</table>' : '<div class=hint>Belum ada catatan.</div>');
    h += '</div></div>';
    d.innerHTML = h; d.style.display = 'flex';
  };
  JLR.dlgTutup = function () { var d = $('jlrDlg'); if (d) d.style.display = 'none'; };
  JLR.konfirmasi = function () { JLR.tebak = false; catat('Jalur dikonfirmasi pemakai: ' + JLR.label(JLR.mode) + ringkasAcuan()); JLR.terapkan(); JLR.dlg(); };
  JLR.setAcuan = function (k, v) {
    var A = JLR.ada();
    if (!v && ((k === 'wf' && (A.wf || JLR.fokus())) || (k === 'bm' && A.bm))) { JLR.dlg(); return; }
    JLR.acuan[k] = !!v; catat((v ? 'Acuan dinyalakan: ' : 'Acuan dimatikan: ') + JLR.NAMA[k]);
    if (!JLR.ACUAN.some(function (q) { return JLR.acuan[q]; })) catat('Jalur Lanjutan tanpa acuan: semua tahap dibuat baru di GC-Ex');
    JLR.terapkan(); JLR.dlg();
  };
  JLR.keLanjut = function () {
    var d = $('jlrDlg'); if (!d) return;
    var h = '<div class=impBox style=width:min(620px,100%)><div class=impHead><div class=impBrand><div><b>Jadikan jalur Lanjutan</b><small>Centang acuan dari software lain yang akan dipakai proyek ini.</small></div></div>' +
      '<button class="ib ghost" onclick="JLR.dlg()">Batal</button></div><div class=impBody><div class=jac>' +
      JLR.ACUAN.map(function (k) { return '<label><input type=checkbox id="jlrK_' + k + '"><b>' + E(JLR.NAMA[k]) + '</b></label>'; }).join('') +
      '</div><div class=hint>Data dan hasil yang sudah ada tidak diubah. Domain, solid dan block model buatan GC-Ex tetap milik GC-Ex; yang dibuka hanya pintu import acuan.</div>' +
      '<div class=impFoot style="padding:8px 0 0"><div></div><button class=ib onclick="JLR.keLanjutGo()">Pindah ke jalur Lanjutan &rarr;</button></div></div></div>';
    d.innerHTML = h; d.style.display = 'flex';
  };
  JLR.keLanjutGo = function () {
    var a = BASE(); JLR.ACUAN.forEach(function (k) { var c = $('jlrK_' + k); a[k] = !!(c && c.checked); });
    if (!JLR.ACUAN.some(function (k) { return a[k]; })) { alert('Centang minimal satu acuan.'); return; }
    var fp = window.FP && FP.dir && FP.flush ? FP.flush('sebelum pindah jalur') : null;
    Promise.resolve(fp).then(function () {
      JLR.mode = 'lanjut'; JLR.acuan = a; JLR.tebak = false;
      catat('Pindah jalur: Mulai dari nol → Lanjutan' + ringkasAcuan(a));
      JLR.terapkan(); JLR.dlg();
    });
  };
  JLR.keNol = function () {
    var A = JLR.ada(); if (A.wf || A.bm) { JLR.dlg(); return; }
    JLR.mode = 'nol'; JLR.acuan = BASE(); JLR.tebak = false; catat('Pindah jalur: Lanjutan → Mulai dari nol (tidak ada objek acuan)');
    JLR.terapkan(); JLR.dlg();
  };

  /* ---------- pengaman pintu yang tertutup ---------- */
  function tolak(apa, jalan) {
    var t = apa + ' hanya ada di jalur <b>Lanjutkan dari Surpac / Leapfrog</b> dengan acuan ' + jalan + ' dicentang. ' +
      (JLR.mode === 'nol' ? 'Proyek ini jalur <b>Mulai dari nol</b>.' : 'Acuan itu belum dicentang di proyek ini.') +
      ' Ubah lewat node Proyek &rsaquo; Jalur bila proyek memang harus memakai acuan.';
    try { if (window.FP && FP.toast) FP.toast(t, true, 9000); else alert(t.replace(/<[^>]+>/g, '')); } catch (e) { alert(t.replace(/<[^>]+>/g, '')); }
  }
  function bungkus(nama, syarat, apa, jalan, alt) {
    var f = window[nama]; if (typeof f !== 'function' || f._jlr) return;
    var g = function () { if (!syarat.apply(this, arguments)) { if (alt && alt()) return; tolak(apa, jalan); return; } return f.apply(this, arguments); };
    g._jlr = 1; window[nama] = g;
    try { if (nama === 'bxDlg') bxDlg = g; else if (nama === 'bmAdd') bmAdd = g; else if (nama === 'mdImport') mdImport = g; } catch (e) {}
  }
  /* jalan GC-Ex untuk block model = kerangka AOI: pintasan "Import BM…" (panduan pesan, skrip lama) dialihkan ke sana */
  var keAOI = function () {
    if (!(window.AOI && AOI.dlg)) return false;
    try { if (window.FP && FP.toast) FP.toast('Jalur ' + (JLR.mode === 'nol' ? 'Mulai dari nol' : 'Lanjutan tanpa acuan block model') + ': block model dibuat di GC-Ex sebagai <b>kerangka blok (AOI)</b>, bukan diimport.', false, 8000); } catch (e) {}
    AOI.dlg(); return true;
  };
  bungkus('bxDlg', function () { return JLR.boleh('bm') || !JLR.mode || JLR.tebak; }, 'Import block model dari file', 'block model', keAOI);
  bungkus('bmAdd', function () { return JLR.boleh('bm') || !JLR.mode || JLR.tebak; }, 'Tambah versi block model dari file', 'block model', keAOI);
  bungkus('mdImport', function (inp, jenis) { return jenis === 'surf' || JLR.boleh('wf') || !JLR.mode || JLR.tebak || !!(window.DLAT && DLAT.busy); }, 'Import wireframe geologi', 'wireframe');
  (function () {
    var u = window.uiTab; if (typeof u !== 'function' || u._jlr) return;
    var g = function (n) { if (n === 'Wf' && JLR.mode && !JLR.tebak && !JLR.boleh('wf')) { tolak('Panel Import Wireframe Geologi', 'wireframe'); return; } return u.apply(this, arguments); };
    Object.keys(u).forEach(function (k) { g[k] = u[k]; }); g._jlr = 1; window.uiTab = g; try { uiTab = g; } catch (e) {}
  })();

  /* ---------- parameter acuan: menyimpan hasil Geostatistik ke domain berparameter ---------- */
  (function () {
    var f = window.meFromGs; if (typeof f !== 'function' || f._jlr) return;
    var g = function (id) {
      var d = ok(function () { return gmDom(id); }, null), P = d && fn('meParOf') ? ok(function () { return meParOf(d); }, null) : null;
      if (d && P && JLR.boleh('par')) {
        if (!confirm('Domain "' + d.name + '" sudah memakai parameter (jalur Lanjutan, acuan parameter).\n\nGanti dengan parameter hasil Geostatistik GC-Ex?\nPerubahan dicatat di jejak jalur proyek, supaya selisih bulan ini vs bulan lalu bisa dijelaskan.')) return false;
        var r = f.apply(this, arguments); if (r !== false) catat('Parameter acuan domain ' + d.name + ' diganti dengan hasil Geostatistik GC-Ex');
        return r;
      }
      return f.apply(this, arguments);
    };
    g._jlr = 1; window.meFromGs = g; try { meFromGs = g; } catch (e) {}
  })();

  /* ---------- otomasi: Autorun Wireframe tidak menyentuh domain eksak (batasnya milik acuan) ---------- */
  (function () {
    var f = window.arWfDoms; if (typeof f !== 'function' || f._jlr) return;
    var g = function () { return JLR.fokus() ? [] : (f.apply(this, arguments) || []).filter(function (d) { return !d.wfx; }); };
    g._jlr = 1; window.arWfDoms = g;
  })();

  /* ================= FOKUS ESTIMASI di jalur Lanjutan (0.24.122, Studio Estimasi tahap A) =================
     Keputusan pemilik 1 Des 2026: pemodelan = Ore Works; di jalur Lanjutan Drillhole hanya mengestimasi.
     Yang tidak tampil: Geomodeller Vein (pembangun solid RBF, flag, string), Geomodeller Stratified-Laterite,
     Struktur Geologi, Peta (Mapping), Serap wireframe, Autorun Wireframe. Solid domain = wireframe impor (batas
     eksak): "Jadikan domain", dan "Ganti wireframe" untuk memperbaruinya tanpa kehilangan riwayat run.
     Tidak berlaku selagi jalur masih tebakan (perlu konfirmasi) dan selagi Demo tur berjalan. Jalur nol tidak berubah. */
  JLR.fokus = function () { return JLR.mode === 'lanjut' && !JLR.tebak && !ok(function () { return !!DM.on; }, false); };
  function tolakFokus() {
    var t = 'Di jalur <b>Lanjutan</b>, solid domain tidak dibangun di GC-Ex Drillhole. Buat / perbarui di <b>Ore Works</b> (atau Leapfrog / Surpac), ' +
      'lalu import di node <b>Import Wireframe Geologi</b> dan pilih <i>Jadikan domain</i> atau <i>Ganti wireframe</i>.';
    try { if (window.FP && FP.toast) FP.toast(t, true, 9000); else alert(t.replace(/<[^>]+>/g, '')); } catch (e) {}
  }
  (function () {
    var u = window.uiTab; if (typeof u !== 'function' || u._jlrF) return;
    var g = function (n) { if (/^(GM|Map|SL|FLT)$/.test(n) && JLR.fokus()) { tolakFokus(); return; } return u.apply(this, arguments); };
    Object.keys(u).forEach(function (k) { g[k] = u[k]; }); g._jlrF = 1; window.uiTab = g; try { uiTab = g; } catch (e) {}
  })();
  ['wfSerap', 'wfxDlg'].forEach(function (nm) {
    var f = window[nm]; if (typeof f !== 'function' || f._jlrF) return;
    window[nm] = function () { if (JLR.fokus()) { tolakFokus(); return; } return f.apply(this, arguments); }; window[nm]._jlrF = 1;
  });
  /* Demo tur memperagakan alat pemodelan: tampil selama tur, tersaring lagi sesudahnya */
  if (typeof dmStart === 'function' && !dmStart._jlrF) {
    var _dmS = dmStart, _dmP = dmStop;
    dmStart = window.dmStart = function () { var r = _dmS.apply(this, arguments); try { JLR.terapkan(); } catch (e) {} return r; }; dmStart._jlrF = 1;
    dmStop = window.dmStop = function () { var r = _dmP.apply(this, arguments); try { JLR.terapkan(); } catch (e) {} return r; };
  }
  var geoM = function () { return ok(function () { return MD.models; }, []); };
  var domWf = function (nm) { return ok(function () { return GM.doms.filter(function (d) { return d.wfx === nm; }); }, []); };
  /* flag interval bor domain eksak = interval di dalam wireframenya (dipakai hard boundary & statistik domain).
     Hanya untuk domain yang dibuat / diganti lewat jalur ini (d.wfxAuto); flag domain lama tidak disentuh. */
  JLR.wfFlag = function (d) {
    var mi = -1; geoM().forEach(function (m, i) { if (m.name === d.wfx) mi = i; });
    if (mi < 0 || !fn('gmWfFlag')) return;
    var sebelum = JSON.stringify(GM.flags), act = GM.act, nu = GM.und.length;
    Object.keys(GM.flags).forEach(function (h) { GM.flags[h] = GM.flags[h].filter(function (f) { return f[2] !== d.id; }); if (!GM.flags[h].length) delete GM.flags[h]; });
    window.WF = window.WF || {}; var sv = { mi: WF.mi, dom: WF.dom, sp: WF.sp, keep: WF.keep, msg: WF.msg };
    WF.mi = mi; WF.dom = d.id; WF.sp = 0; WF.keep = true;
    try { gmWfFlag(); } finally { WF.mi = sv.mi; WF.dom = sv.dom; WF.sp = sv.sp; WF.keep = sv.keep; WF.msg = sv.msg; GM.act = act; GM.und.length = Math.min(GM.und.length, nu); }
    return JSON.stringify(GM.flags) !== sebelum;
  };
  JLR.wfDomain = function (i) {
    var m = geoM()[i]; if (!m || !fn('gmAddDom') || !fn('wfxPakai')) return;
    if (domWf(m.name).length) return;
    var nm = String(m.name).replace(/\.[^.]+$/, '').replace(/[^A-Za-z0-9_-]+/g, '_').slice(0, 30) || 'Domain';
    var d = gmAddDom(nm); wfxPakai(d.id, m.name);
    if (d.wfx !== m.name) { GM.doms.splice(GM.doms.indexOf(d), 1); try { gmDirty(true); } catch (e) {} return; }   /* dibatalkan (wireframe bocor) */
    d.wfxAuto = 1; catat('Domain ' + d.name + ' dibuat dari wireframe "' + m.name + '" (batas eksak)');
    try { gmDirty(true); } catch (e) {}
    try { PT.open['me'] = 1; PT.open['dom'] = 1; PT.render(true); } catch (e) {}
    return d;
  };
  function ikutWf(nmLama, nmBaru) {
    var D = domWf(nmLama); try { WFX.c = {}; } catch (e) {}
    D.forEach(function (d) { d.wfx = nmBaru; d.wfxAuto = 1; try { JLR.wfFlag(d); } catch (e) { console.warn('flag wireframe', e); } });
    return D;
  }
  JLR.wfGanti = async function (i, inp) {
    var M = geoM(), lama = M[i]; if (!lama) return;
    var n0 = M.length, nmL = lama.name;
    JLR._ganti = 1; try { await mdImport(inp, 'geo'); } finally { JLR._ganti = 0; }
    if (M.length <= n0) return;
    var baru = M[n0]; baru.col = lama.col; baru.op = lama.op; baru.vis = lama.vis;
    M.splice(n0, 1); M[i] = baru;
    var D = ikutWf(nmL, baru.name);
    catat('Wireframe "' + nmL + '" diganti dengan "' + baru.name + '"' + (D.length ? ' — domain ' + D.map(function (d) { return d.name; }).join(', ') + ' mengikuti (riwayat run dipertahankan)' : ''));
    try { mdBump(); } catch (e) {} try { gmDirty(true); } catch (e) {} try { PT.render(true); } catch (e) {}
  };
  /* impor ulang wireframe BERNAMA SAMA = pembaruan solid: yang lama digantikan, domain & riwayat run tetap */
  (function () {
    var f = window.mdImport; if (typeof f !== 'function' || f._jlrF) return;
    var g = async function (inp, jenis) {
      var n0 = geoM().length, r = await f.apply(this, arguments);
      try {
        if (jenis === 'surf' || JLR._ganti || !JLR.fokus()) return r;
        var M = geoM(), ganti = [];
        for (var k = M.length - 1; k >= n0; k--) {
          var b = M[k]; if (b.jenis === 'surf') continue;
          var j = -1; for (var q = 0; q < n0; q++) if (M[q].jenis !== 'surf' && M[q].name === b.name) j = q;
          if (j < 0) continue;
          if (!confirm('Wireframe "' + b.name + '" sudah ada di proyek.\n\nGantikan yang lama dengan berkas ini? Domain yang terkunci padanya mengikuti bentuk baru; riwayat run dipertahankan, jadi estimasi berikutnya hanya menghitung blok yang terpengaruh.\n\n(Batal = simpan keduanya.)')) continue;
          b.col = M[j].col; b.op = M[j].op; b.vis = M[j].vis; M.splice(k, 1); M[j] = b; ganti.push(b.name);
        }
        ganti.forEach(function (nm) {
          var D = ikutWf(nm, nm);
          catat('Wireframe "' + nm + '" diganti (impor ulang bernama sama)' + (D.length ? ' — domain ' + D.map(function (d) { return d.name; }).join(', ') + ' mengikuti (riwayat run dipertahankan)' : ''));
        });
        if (ganti.length) { try { mdBump(); } catch (e) {} try { gmDirty(true); } catch (e) {} try { PT.render(true); } catch (e) {} }
      } catch (e) { console.error(e); }
      return r;
    };
    g._jlr = f._jlr; g._jlrF = 1; window.mdImport = g; try { mdImport = g; } catch (e) {}
  })();
  /* sebelum estimasi: flag domain eksak disegarkan, supaya lubang hasil upsert di dalam wireframe ikut terhitung */
  (function () {
    var f = window.meRun; if (typeof f !== 'function' || f._jlrF) return;
    var g = function () {
      try { if (JLR.fokus() && !ok(function () { return !!ME.job; }, false)) { var ub = false; GM.doms.forEach(function (d) { if (d.wfx && d.wfxAuto && JLR.wfFlag(d)) ub = true; }); if (ub) gmDirty(true); } } catch (e) { console.warn('segarkan flag', e); }
      return f.apply(this, arguments);
    };
    g._jlrF = 1; window.meRun = g; try { meRun = g; } catch (e) {}
  })();

  /* ---------- Project Tree ---------- */
  function saringMenu(L, buang) { return (L || []).filter(function (it) { return !(it && it.t && buang.test(it.t)); }); }
  /* ---------- kesiapan domain: SATU ukuran untuk panel Model Estimation, bilah Studio dan chip domain.
     Kotak centang "ikut run" (ME.sel) tidak dihitung: di Lanjutan tidak ada lagi. ---------- */
  JLR.siap = function (id) {
    var d = id && ok(function () { return gmDom(gmTopId(id)); }, null);
    return !!(d && ok(function () { return BX.m && meParOf(d) && imPar(d).on; }, false));
  };
  if (typeof mePanel === 'function' && !mePanel._jlrF) {
    var _meP = mePanel;
    mePanel = window.mePanel = function () {
      var r = _meP.apply(this, arguments);
      try { if (JLR.fokus()) { var a = document.getElementById('meBtnAct'), b = document.getElementById('meBtn'); if (a && b) { b.style.display = 'none'; a.disabled = !JLR.siap(GM.act); } } } catch (e) {}
      return r;
    }; mePanel._jlrF = 1;
  }
  /* ================= STUDIO ESTIMASI (tahap C): tampilan lebar di jalur Lanjutan =================
     Hanya tata letak dan pintu tambahan. Semua tombol memanggil fungsi inti yang sama dengan Project Tree / panel:
     gxDomAct (domain aktif), PT.select / gsToggle + gsTab (tahap), meRunAct (jalankan), JLR.wfGanti (ganti wireframe).
     Keadaan dibaca ulang dari sumbernya (GM.act, GS.open, PT.sel, ME.job) sehingga perubahan dari pintu lain ikut tampil. */
  var TAHAP = [['data', 'Data', 'db'], ['dom', 'Domain', 'wf'], ['kom', 'Komposit & top-cut', 'gs:S'], ['var', 'Variogram', 'gs:V'],
    ['par', 'Parameter', 'me.2'], ['run', 'Jalankan', 'me.3'], ['val', 'Validasi', 'val'], ['lap', 'Laporan', 'rep']];
  var escS = function (t) { return String(t).replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); };
  var stCss = document.createElement('style');
  stCss.textContent = '#stBar,#stNav{display:none}body:not(.jlr-fokus) #stBtn{display:none!important}body.jlr-fokus #meBody input[title="Ikut run"]{display:none}' +
    'body.studio #stBar{display:flex;flex-wrap:wrap;gap:6px;align-items:center;padding:6px 10px;border-bottom:1px solid var(--bd);background:var(--sf)}' +
    '#stBar button{min-height:30px;padding:0 10px;border:1px solid var(--bd);border-radius:6px;background:var(--sf);color:inherit;font:inherit;font-size:12px;cursor:pointer}' +
    '#stBar button.stChip{display:flex;flex-direction:column;align-items:flex-start;justify-content:center;min-height:36px;line-height:1.15}' +
    '#stBar button.stChip small{font-size:10.5px;color:var(--mu)}#stBar button.stChip.on{border:2px solid var(--pr);font-weight:700;background:var(--sf2)}' +
    '#stBar button:disabled{opacity:.5;cursor:not-allowed}#stBar .sp{flex:1}#stTbl{flex:0 0 100%;max-height:170px;overflow:auto}#stTbl table{border-collapse:collapse;width:100%;font-size:12px}#stTbl th{text-align:left;padding:3px 8px;font-size:10.5px;text-transform:uppercase;letter-spacing:.04em;color:var(--mu);font-weight:600;white-space:nowrap}#stTbl td{padding:0;border-top:1px solid var(--bd);white-space:nowrap}#stTbl tr.on td{background:var(--sf2)}#stTbl td button{width:100%;min-height:26px;border:0;border-radius:0;background:transparent;text-align:left;padding:0 8px}#stTbl td button.w{color:#b26a00}#stTbl td button.nm{font-weight:700}#jlrSalin label{display:flex;gap:8px;align-items:center;margin:6px 0;font-size:12.5px}#jlrSalin select{width:100%;min-height:30px}#stBar #stRun{background:var(--pr);color:#fff;border-color:var(--pr);font-weight:700}' +
    'body.studio #stNav{display:flex;flex-direction:column;gap:2px;flex:0 0 190px;order:0;padding:8px;background:var(--sf);border-right:1px solid var(--bd);overflow-y:auto}' +
    '#stNav button{display:flex;gap:8px;align-items:center;text-align:left;min-height:38px;border:0;border-radius:6px;padding:0 8px;background:transparent;color:inherit;font:inherit;font-size:12.5px;cursor:pointer}' +
    '#stNav button i{flex:none;width:20px;height:20px;border-radius:50%;border:1.5px solid var(--mu);font-style:normal;font-size:11px;font-weight:700;display:flex;align-items:center;justify-content:center}' +
    '#stNav button.on{background:var(--sf2);font-weight:700}#stNav button.on i{border-color:var(--pr);color:var(--pr)}' +
    'body.studio #ptCol{display:contents}body.studio #ptWrap,body.studio #ptSplit,body.studio #sideGrip{display:none!important}' +
    'body.studio #stage{order:1}body.studio #ptCol>#side{order:2;flex:0 0 480px!important;width:480px!important;max-width:42vw;height:auto!important;border-left:1px solid var(--bd)}' +
    'body.studio #gsPanel{order:3;width:min(760px,50vw)}body.studio.st-gs #ptCol>#side{display:none!important}';
  document.head.appendChild(stCss);
  /* ---------- tahap D1: tabel status per domain (isi dibaca dari d.est / ME.store; klik sel = domain aktif + tahap) ---------- */
  var ST_KOL = [['Siap', ''], ['Domain', ''], ['Wireframe', 'dom'], ['Komposit', 'kom'], ['Top-cut', 'kom'], ['Variogram', 'var'], ['Parameter', 'par'], ['Run terakhir', 'run']];
  function stBaris(d) {
    var P = ok(function () { return meParOf(d); }, null), bm = !!ok(function () { return BX.m; }, false), last = null;
    ok(function () { ME.store.runs.forEach(function (q) { if (q.domId === d.id) last = q; }); });
    var R = P ? Math.max.apply(null, P.m.A.map(Number)) : 0;
    return { id: d.id, c: [
      JLR.siap(d.id) ? 'siap' : 'belum: ' + [bm ? '' : 'block model', P ? '' : 'parameter'].filter(Boolean).join(', '),
      d.name,
      d.wfx ? d.wfx + (wfIdx(d.wfx) < 0 ? ' (hilang)' : '') : 'belum',
      P ? (+P.L ? (+P.L) + ' m' : 'sampel asli') : 'belum',
      P ? (+P.tc ? (+P.tc) + ' ' + P.el : 'tanpa') : 'belum',
      P ? 'nugget ' + (+P.m.c0).toFixed(2) + ' · ' + P.m.cs.length + ' struktur · ' + R.toFixed(0) + ' m' : 'belum',
      P ? P.el + ' · ' + P.P.length + ' pass · ' + (P.hard ? 'hard' : 'soft') + (/disalin dari/.test(P.src || '') ? ' · ' + String(P.src).replace(/^.*(disalin dari [^)]*).*$/, '$1') : '') + (d.skA ? ' · ' + d.skA : '') : 'belum',
      last ? '#' + last.id + ' · ' + (last.nEst || 0) + ' blok' : 'belum'] };
  }
  /* ---------- tahap D2: salin parameter dari domain lain. SATU fungsi inti; pintu: bilah Studio dan menu domain.
     Bagian: vario (nugget, sill, range, transformasi), ori (arah elipsoid), cari (pass, diskretisasi, elipsoid pencarian,
     batas pengaruh), tc (top-cut), hard (hard / soft boundary). Domain tujuan yang belum berparameter menerima semuanya. ---------- */
  var cp = function (x) { return x == null ? x : JSON.parse(JSON.stringify(x)); };
  JLR.salinPar = function (ke, dari, O) {
    var T = gmDom(ke), S = gmDom(dari), sp = S && meParOf(S); if (!T || !sp || T === S) return false;
    O = O || {};
    var isi = [];
    if (!meParOf(T)) { T.est = cp(sp); isi = ['semua (domain belum berparameter)']; }
    else {
      var e = T.est, set = function (k) { if (sp[k] === undefined) delete e[k]; else e[k] = cp(sp[k]); };
      if (O.vario) { ['c0', 'cs', 'A', 'B', 'Cn'].forEach(function (k) { e.m[k] = cp(sp.m[k]); }); set('tr'); isi.push('variogram'); }
      if (O.ori) { ['vM', 'vS', 'vN'].forEach(function (k) { e.m[k] = cp(sp.m[k]); }); isi.push('orientasi'); }
      if (O.cari) { ['P', 'nd', 'sr', 'lim'].forEach(set); isi.push('pencarian'); }
      if (O.tc) { ['tc', 'exTc'].forEach(set); isi.push('top-cut'); }
      if (O.hard) { set('hard'); isi.push('hard/soft'); }
      if (!isi.length) return false;
    }
    T.est.src = String(sp.src || '').replace(/ \(disalin dari [^)]*\)/g, '') + ' (disalin dari ' + S.name + ')';
    T.est.date = new Date().toISOString().slice(0, 16).replace('T', ' ');
    catat('Parameter domain ' + T.name + ' disalin dari ' + S.name + ': ' + isi.join(', '));
    try { gmDirty(true); } catch (er) {} try { mePanel(); } catch (er) {} try { PT.render(true); } catch (er) {} try { JLR.studioSync(); } catch (er) {}
    return true;
  };
  JLR.salinDlg = function (ke) {
    var T = gmDom(ke); if (!T) return;
    var S = ok(function () { return gmTops(); }, []).filter(function (d) { return d.id !== T.id && meParOf(d); });
    if (!S.length) { alert('Belum ada domain lain yang berparameter.'); return; }
    var d = $('jlrSalin'); if (!d) { d = document.createElement('div'); d.id = 'jlrSalin'; d.className = 'bxdlg jlrDlg'; document.body.appendChild(d); }
    var ck = function (v, t, on, ti) { return '<label title="' + E(ti || '') + '"><input type=checkbox value="' + v + '"' + (on ? ' checked' : '') + '>' + t + '</label>'; };
    d.innerHTML = '<div class=impBox style=width:min(420px,100%)><div class=impHead><div class=impBrand><div><b>Salin parameter ke ' + E(T.name) + '</b></div></div>' +
      '<button class="ib ghost" data-a=tutup>Tutup</button></div><div class=impBody><label style="display:block">Sumber<select>' + S.map(function (x) { return '<option value="' + E(x.id) + '">' + E(x.name) + '</option>'; }).join('') + '</select></label>' +
      ck('vario', 'Variogram (nugget, sill, range)', 1) + ck('cari', 'Pencarian dan jumlah sampel', 1) + ck('tc', 'Top-cut', 1) + ck('hard', 'Hard / soft boundary', 1) +
      ck('ori', 'Orientasi variogram', 0, 'Arah vein antar domain biasanya berbeda') +
      (meParOf(T) ? '' : '<div class=hint>' + E(T.name) + ' belum berparameter: seluruh parameter sumber disalin, termasuk orientasi.</div>') +
      '<div style="display:flex;gap:8px;margin-top:10px"><button class=ib data-a=tutup style="flex:1">Batal</button><button class="ib pri" data-a=salin style="flex:1">Salin</button></div></div></div>';
    d.style.display = 'flex';
    d.onclick = function (ev) {
      var b = ev.target.closest('[data-a]'); if (!b) return;
      if (b.dataset.a === 'salin') { var O = {}; [].forEach.call(d.querySelectorAll('input[type=checkbox]'), function (c) { if (c.checked) O[c.value] = 1; }); JLR.salinPar(T.id, d.querySelector('select').value, O); }
      d.style.display = 'none';
    };
  };
  function stTahapKini() {
    if (ok(function () { return GS.open; }, false)) return GS.tab === 'S' ? 'kom' : 'var';
    var x = String(ok(function () { return PT.sel; }, '') || '');
    return /^me\.3$/.test(x) ? 'run' : /^me(\.|$)/.test(x) ? 'par' : /^val/.test(x) ? 'val' : /^rep/.test(x) ? 'lap' : /^(wf|dom)(\.|$)/.test(x) ? 'dom' : /^(db|sp|proj)(\.|$)/.test(x) ? 'data' : '';
  }
  function stBangun() {
    var E = function (i) { return document.getElementById(i); }, app = E('app'), body = E('body'); if (!app || !body) return false;
    if (!E('stBtn')) {
      var tl = document.querySelector('#bmTb .tools') || document.querySelector('#top .tools'); if (!tl) return false;
      var bt = document.createElement('button'); bt.id = 'stBtn'; bt.className = 'tb'; bt.type = 'button'; bt.textContent = 'Studio Estimasi';
      bt.title = 'Tampilan lebar untuk estimasi: tahap di kiri, view di tengah, panel di kanan'; bt.onclick = function () { JLR.studio(!document.body.classList.contains('studio')); };
      tl.appendChild(bt);
    }
    if (!E('stBar')) {
      var br = document.createElement('div'); br.id = 'stBar'; app.insertBefore(br, body);
      br.addEventListener('click', function (e) {
        var b = e.target.closest('button'); if (!b || b.disabled) return;
        if (b.dataset.dom) { gxDomAct(b.dataset.dom); if (b.dataset.st) JLR.tahap(b.dataset.st); }
        else if (b.id === 'stTblBtn') JLR._stTblOff = !JLR._stTblOff;
        else if (b.id === 'stSalin') JLR.salinDlg(gmTopId(GM.act));
        else if (b.id === 'stSk') SK.dlg(gmTopId(GM.act));
        else if (b.id === 'stRun') meRunAct();
        else if (b.id === 'stExit') JLR.studio(false);
        else if (b.id === 'stGanti') { var d = gmDom(gmTopId(GM.act)), i = d && d.wfx ? wfIdx(d.wfx) : -1; if (i >= 0) PT.pick('.msh,.obj,.dxf,.dtm,.str', true, function (inp) { JLR.wfGanti(i, inp); }); }
        JLR.studioSync();
      });
      var nv = document.createElement('nav'); nv.id = 'stNav'; nv.setAttribute('aria-label', 'Tahap estimasi');
      nv.innerHTML = TAHAP.map(function (t, i) { return '<button type="button" data-st="' + t[0] + '"><i>' + (i + 1) + '</i>' + escS(t[1]) + '</button>'; }).join('');
      nv.addEventListener('click', function (e) { var b = e.target.closest('button[data-st]'); if (b) JLR.tahap(b.dataset.st); });
      body.insertBefore(nv, body.firstChild);
    }
    return true;
  }
  JLR.tahap = function (k) {
    var t = TAHAP.filter(function (x) { return x[0] === k; })[0]; if (!t) return;
    var g = /^gs:(.)$/.exec(t[2]);
    if (g) { if (!GS.open) gsToggle(); gsTab(g[1]); }
    else { if (GS.open) gsToggle(); PT.select(t[2]); }
    JLR.studioSync();
  };
  JLR.studioSync = function () {
    var b = document.body; if (!b.classList.contains('studio')) return;
    var gs = !!ok(function () { return GS.open; }, false), ubahGs = b.classList.contains('st-gs') !== gs; b.classList.toggle('st-gs', gs);
    var tops = ok(function () { return gmTops(); }, []), act = ok(function () { return gmTopId(GM.act); }, null), job = !!ok(function () { return ME.job; }, false), th = stTahapKini();
    var dA = act && gmDom(act), B = tops.map(stBaris), sig = JSON.stringify([B, act, job, th, !!(dA && dA.wfx && wfIdx(dA.wfx) >= 0), !!JLR._stTblOff]);
    if (sig !== JLR._stSig) {
      JLR._stSig = sig;
      document.getElementById('stBar').innerHTML = tops.map(function (d) {
        var s = JLR.siap(d.id);
        return '<button type="button" data-dom="' + escS(d.id) + '" class="stChip' + (d.id === act ? ' on" aria-pressed="true"' : '"') + ' title=""' + (s ? 'Siap dijalankan' : 'Belum siap: perlu block model dan parameter estimasi') + '">' + escS(d.name) + '<small>' + (s ? 'siap' : 'belum siap') + '</small></button>';
      }).join('') + '<span class="sp"></span>' +
        '<button type="button" id="stTblBtn" aria-expanded="' + (JLR._stTblOff ? 'false' : 'true') + '" title="Tampilkan / lipat tabel status per domain">Status ' + (JLR._stTblOff ? '\u25b8' : '\u25be') + '</button>' +
        '<button type="button" id="stSalin"' + (dA && tops.some(function (d) { return d.id !== act && meParOf(d); }) ? '' : ' disabled') + ' title="Salin parameter estimasi dari domain lain ke domain aktif">Salin parameter\u2026</button>' +
        '<button type="button" id="stSk"' + (dA && meParOf(dA) ? '' : ' disabled') + ' title="Simpan, uji dan bandingkan skenario parameter domain aktif; block model tidak berubah">Skenario\u2026</button>' +
        '<button type="button" id="stGanti"' + (dA && dA.wfx && wfIdx(dA.wfx) >= 0 ? '' : ' disabled') + ' title="Ganti wireframe domain aktif dengan berkas terbaru; riwayat run dipertahankan">Ganti wireframe…</button>' +
        '<button type="button" id="stRun"' + (job || JLR.siap(act) ? '' : ' disabled') + ' title="' + (JLR.siap(act) ? 'Hanya domain aktif' : 'Domain aktif belum siap (perlu block model dan parameter estimasi)') + '">' + (job ? 'Batalkan' : 'Jalankan domain aktif') + '</button>' +
        '<button type="button" id="stExit" title="Kembali ke Project Tree dan panel">Tampilan panel</button>' +
        (JLR._stTblOff ? '' : '<div id="stTbl"><table><thead><tr>' + ST_KOL.map(function (k) { return '<th>' + k[0] + '</th>'; }).join('') + '</tr></thead><tbody>' +
          B.map(function (r) {
            return '<tr' + (r.id === act ? ' class="on"' : '') + '>' + ST_KOL.map(function (k, q) {
              return '<td><button type="button" data-dom="' + escS(r.id) + '"' + (k[1] ? ' data-st="' + k[1] + '"' : '') + ' class="' + (q === 1 ? 'nm' : '') + (/^belum/.test(r.c[q]) ? ' w' : '') + '">' + escS(r.c[q]) + '</button></td>';
            }).join('') + '</tr>';
          }).join('') + '</tbody></table></div>');
      [].forEach.call(document.querySelectorAll('#stNav button[data-st]'), function (x) { x.classList.toggle('on', x.dataset.st === th); });
    }
    if (ubahGs) try { uiResize(); } catch (e) {}
  };
  JLR.studio = function (on) {
    var b = document.body; if (on && (!JLR.fokus() || !stBangun())) return;
    b.classList.toggle('studio', !!on); if (!on) b.classList.remove('st-gs');
    clearInterval(JLR._stT); JLR._stSig = null;
    if (on) { JLR.studioSync(); JLR._stT = setInterval(JLR.studioSync, 400); }
    try { uiResize(); } catch (e) {}
  };
  /* pintu utama domain aktif: segarkan bilah Studio seketika (penyegaran berkala 0,4 dtk menangani pintu lain) */
  if (typeof gxDomAct === 'function' && !gxDomAct._jlrS) {
    var _gxA = gxDomAct;
    window.gxDomAct = function () { var r = _gxA.apply(this, arguments); try { JLR.studioSync(); } catch (e) {} return r; }; window.gxDomAct._jlrS = 1;
  }
  (function tungguTombol(n) { if (!stBangun() && n < 60) setTimeout(function () { tungguTombol(n + 1); }, 500); })(0);
  var wfIdx = function (nm) { var r = -1; geoM().forEach(function (m, i) { if (m.name === nm) r = i; }); return r; };
  /* menu domain: SATU daftar untuk node Domain Estimasi dan node domain di Model Estimation */
  function menuDom(id) {
    var d = gmDom(id), i = d && d.wfx ? wfIdx(d.wfx) : -1;
    return [{ t: 'Ganti nama domain\u2026', fn: function () { var d = gmDom(id); if (!d) return; var r = PT.u.ask('Nama domain:', d.name); if (r != null && String(r).trim()) gmRename(id, String(r).trim()); } }]
      .concat(i >= 0 ? [{ t: 'Ganti wireframe domain ini dengan berkas terbaru\u2026', fn: function () { PT.pick('.msh,.obj,.dxf,.dtm,.str', true, function (inp) { JLR.wfGanti(i, inp); }); } }] : [])
      .concat([{ t: 'Salin parameter dari domain lain\u2026', fn: function () { JLR.salinDlg(id); } }, { t: 'Skenario parameter\u2026', fn: function () { SK.dlg(id); } }, { t: 'Hapus domain\u2026', danger: 1, fn: function () { gmDelDom(id); } }]);
  }
  JLR.tree = function (L) {
    if (!JLR.mode) return L;
    var lj = JLR.mode === 'lanjut', out = [], fk = JLR.fokus();
    L.forEach(function (n) {
      if (!n) return;
      if (fk && /^(gm|sl|st|mp)$/.test(n.id)) return;
      if (fk && n.id === 'wf') {
        n.hint = 'Solid domain dari Ore Works / Leapfrog (.msh / .obj), Surpac (.dtm + .str) atau DXF. Tombol \u22ef berkasnya: jadikan domain estimasi, atau ganti dengan solid terbaru.';
        if (typeof n.menu === 'function') { var mw = n.menu; n.menu = function () { return saringMenu(mw.apply(this, arguments), /[Ss]erap|penyerapan/).filter(function (it, q, A) { return !(it && it.sep && (q === 0 || (A[q - 1] && A[q - 1].sep))); }); }; }
        (n.kids || []).forEach(function (k) {
          var mm = /^wf\.(\d+)\./.exec(k.id);
          if (!mm) { if (/^wf\.hilang\./.test(k.id)) { k.menu = null; k.hint = 'Wireframe "' + String(k.b || '').replace(/^eksak: | \(hilang\)$/g, '') + '" tidak ada di proyek: import ulang berkas bernama sama supaya domain ini punya batas lagi'; } return; }
          var i = +mm[1], m = geoM()[i], m0 = k.menu; if (!m) return;
          k.hint = 'Tombol \u22ef: jadikan domain estimasi (batas eksak), ganti dengan solid terbaru, atau hapus.';
          k.menu = function () {
            var D = domWf(m.name), sisa = (typeof m0 === 'function' ? m0.apply(this, arguments) : []).filter(function (it) {
              return it && !/Serap|Iris|Lepaskan|Belum ada domain/.test(it.t || '') && !/^(Jadikan domain|Mode A)/.test(it.h || '');
            });
            while (sisa.length && sisa[0].sep) sisa.shift();
            return [{ h: 'Domain estimasi' },
              D.length ? { t: 'Sudah menjadi domain: ' + D.map(function (d) { return d.name; }).join(', '), dis: 1 } : { t: 'Jadikan domain (batas eksak)', fn: function () { JLR.wfDomain(i); } },
              { t: 'Ganti wireframe ini dengan berkas terbaru\u2026', fn: function () { PT.pick('.msh,.obj,.dxf,.dtm,.str', true, function (inp) { JLR.wfGanti(i, inp); }); } },
              { sep: 1 }].concat(sisa);
          };
        });
      }
      if (fk && n.id === 'me') {
        /* pemilik 1 Des 2026: tidak ada "Jalankan semua domain" / kotak centang domain di Lanjutan; domain dijalankan satu per satu */
        var mM = n.menu; if (typeof mM === 'function') n.menu = function () { return saringMenu(mM.apply(this, arguments), /Jalankan semua/); };
        (n.kids || []).forEach(function (k) {
          var md = /^me\.d\.(.+)$/.exec(k.id); if (!md) return; var id = md[1], m1 = k.menu;
          delete k.chk; delete k.onChk; k.hint = 'Klik = domain aktif (parameter & jalankan)';
          k.menu = function () { return saringMenu(typeof m1 === 'function' ? m1.apply(this, arguments) : [], /Jalankan semua/).concat([{ sep: 1 }], menuDom(id)); };
        });
      }
      if (n.id === 'wf' && !JLR.boleh('wf') && !(JLR.tebak && JLR.ada().wf)) return;
      if (n.id === 'bm' && !JLR.boleh('bm') && typeof n.menu === 'function') {
        var m0 = n.menu; n.menu = function () { return saringMenu(m0.apply(this, arguments), /^Import block model dari file/); };
      }
      if (n.id === 'bm' && lj && n.kids) n.kids.forEach(function (k) {
        if (!/^bm\.v\./.test(k.id)) return;
        var v = ok(function () { return BXV.filter(function (x) { return 'bm.v.' + x.id === k.id; })[0]; }, null);
        if (v && srcAcuan(v.src)) { k.b = (k.b ? k.b + ' · ' : '') + 'acuan'; k.hint = (k.hint ? k.hint + ' · ' : '') + 'Block model dari software lain (acuan)'; }
      });
      if (n.id === 'gm' && lj) {
        var tandai = function (k) {
          var d = ok(function () { return GM.doms.filter(function (x) { return 'gm.' + x.id === k.id; })[0]; }, null);
          if (d && d.wfx) { k.b = (k.b ? k.b + ' · ' : '') + 'acuan eksak'; k.hint = 'Batas domain = wireframe acuan "' + d.wfx + '" (terkunci, tidak diedit di GC-Ex)'; }
          else if (d && serap(d)) { k.b = (k.b ? k.b + ' · ' : '') + 'diserap'; k.hint = 'Diserap dari wireframe acuan: string bisa diedit, solid ikut bor baru'; }
          (k.kids || []).forEach(tandai);
        };
        (n.kids || []).forEach(tandai);
      }
      if (n.id === 'proj') {
        var A = JLR.ada();
        var info = function (id, t, b) { return { id: id, t: t, ic: 'ref', info: 1, b: b || '' }; };
        var kids = lj ? JLR.ACUAN.map(function (k) {
          var on = JLR.acuan[k];
          return info('proj.jalur.' + k, { wf: 'Acuan wireframe', bm: 'Acuan block model', par: 'Acuan parameter estimasi' }[k],
            !on ? 'dibuat baru di GC-Ex' : k === 'wf' ? (A.wf ? ringWf(A) : 'belum diimport') : k === 'bm' ? (A.bm ? A.bm + ' versi' : 'belum diimport') : 'dari log / catatan');
        }) : [];
        n.kids = [{
          id: 'proj.jalur', t: 'Jalur: ' + JLR.label(JLR.mode), ic: 'gear', fold: lj ? 1 : 0, kids: kids,
          b: JLR.tebak ? 'perlu konfirmasi' : '', mark: lj ? 'lanjutan' : 'nol',
          hint: lj ? 'Model dari software lain dipakai sebagai acuan. Detail, ubah acuan dan jejak di kartu / menu \u22ef.' : 'Semua model dibuat di GC-Ex. Detail, pindah jalur dan jejak di kartu / menu \u22ef.',
          /* tanpa go: memilih node menampilkan kartu aksi (dialog dibuka dari tombolnya, tidak meloncat sendiri) */
          card: { acts: [{ t: 'Buka detail jalur & jejak…', fn: function () { JLR.dlg(); }, pri: 1 }]
            .concat(JLR.tebak ? [{ t: 'Konfirmasi jalur ini', fn: function () { JLR.konfirmasi(); } }] : [])
            .concat(lj ? [] : [{ t: 'Jadikan jalur Lanjutan…', fn: function () { JLR.dlg(); JLR.keLanjut(); } }]) },
          menu: function () {
            return [{ t: 'Buka detail jalur & jejak…', fn: function () { JLR.dlg(); } },
              JLR.tebak ? { t: 'Konfirmasi jalur ini', fn: function () { JLR.konfirmasi(); } } : null,
              lj ? null : { t: 'Jadikan jalur Lanjutan…', fn: function () { JLR.dlg(); JLR.keLanjut(); } }].filter(Boolean);
          }
        }].concat(n.kids || []);
      }
      out.push(n);
    });
    if (fk) {
      /* Tahap B (Studio Estimasi): wadah domain + urutan pohon mengikuti alur estimasi. Semua pintu domain
         (node ini, Model Estimation, Geostatistik) memanggil fungsi inti yang sama: gxDomAct / gmRename / gmDelDom / JLR.wfGanti. */
      var M = geoM(), tops = ok(function () { return gmTops(); }, []), act = ok(function () { return gmTopId(GM.act); }, null);
      out.push({ id: 'dom', t: 'Domain Estimasi', ic: 'folder', fold: 1, b: tops.length ? tops.length + ' domain' : '', dim: !tops.length && !M.length,
        hint: 'Domain = wireframe impor (batas eksak). Klik domain = domain aktif. Tombol \u22ef: jadikan wireframe sebagai domain.',
        menu: function () {
          var L = []; M.forEach(function (m, i) { if (!domWf(m.name).length) L.push({ t: 'Jadikan domain: ' + m.name, fn: function () { JLR.wfDomain(i); } }); });
          return L.length ? L : [{ t: M.length ? 'Semua wireframe sudah menjadi domain' : 'Import wireframe dulu (node Import Wireframe Geologi)', dis: 1 }];
        },
        kids: tops.map(function (d) {
          return { id: 'dom.' + d.id, t: d.name, ic: 'dom', mark: d.id === act ? 'aktif' : '', b: d.wfx ? d.wfx + (wfIdx(d.wfx) < 0 ? ' (hilang)' : '') : 'tanpa wireframe',
            hint: 'Klik = domain aktif untuk Geostatistik dan Model Estimation', go: function () { gxDomAct(d.id); }, menu: function () { return menuDom(d.id); } };
        }) });
      var URUT = ['proj', 'sp', 'db', 'wf', 'dom', 'og', 'gs', 'bm', 'me', 'val', 'rep', 'out', 'set'], no = 0;
      out.forEach(function (n, i) { n._o = i; });
      var rk = function (n) { var k = URUT.indexOf(n.id); if (k >= 0) return k; for (var j = n._o - 1; j >= 0; j--) { var q = URUT.indexOf(out[j].id); if (q >= 0) return q + 0.5; } return -0.5; };
      var R = out.map(function (n) { return [rk(n), n._o, n]; }).sort(function (a, b) { return a[0] - b[0] || a[1] - b[1]; });
      out = R.map(function (r) { var n = r[2]; delete n._o; return n; });
      out.forEach(function (n) {
        if (n.id === 'og') { delete n.step; n.mark = 'opsional'; n.hint = 'Opsional: ore shoot / grade shell sebagai sumber orientasi variogram.'; }
        else if (URUT.indexOf(n.id) >= 0 && n.id !== 'set') n.step = String(++no);
      });
    }
    return out;
  };
  (function pasang(n) {
    if (window.PT && PT.def && typeof PT.def.nodes === 'function') {
      if (PT.def.nodes._jlr) return;
      var f = PT.def.nodes; PT.def.nodes = function () { var L = f.apply(this, arguments); try { return JLR.tree(L); } catch (e) { console.warn('jalur tree', e); return L; } };
      PT.def.nodes._jlr = 1; try { PT.render(true); } catch (e) {}
      return;
    }
    if (n < 120) setTimeout(function () { pasang(n + 1); }, 250);
  })(0);

  setTimeout(function () { try { JLR.terapkan(); } catch (e) {} }, 300);

  /* ================= Demo: langkah "Jalur proyek" sesudah pembuka (hanya menampilkan, tidak mengubah jalur) ================= */
  if (typeof dmSteps === 'function' && !dmSteps._jlr) {
    var _dsJ = dmSteps;
    dmSteps = window.dmSteps = function () {
      var S = _dsJ.apply(this, arguments), k = -1;
      S.forEach(function (st, i) { if (st.s === 'Pembuka') k = i; });
      S.splice(k + 1, 0, { s: 'Pembuka', t: 'Jalur proyek: ' + JLR.label(JLR.mode), el: '#jlrPita', dur: 9,
        d: 'Setiap proyek berada di satu jalur, dipilih di halaman pembuka. Mulai dari nol: domain, solid, kerangka blok dan parameter dibuat di GC-Ex; fitur adaptasi (import wireframe / block model, Serap, Eksak) tidak tampil. Lanjutkan dari Surpac / Leapfrog: tiap tahap bisa memakai acuan yang dicentang atau dibuat baru. Detail dan jejaknya di Proyek \u203a Jalur.',
        run: function (A) {
          A(0, function () { try { PT.open['proj'] = 1; PT.render(true); } catch (e) {} });
          A(1, function () { dmPoint('.ptr[data-id="proj.jalur"]'); });
          A(5, function () { dmPoint('#jlrPita'); });
        } });
      return S;
    };
    dmSteps._jlr = 1;
  }
})();

/* ================= SKENARIO PARAMETER PER DOMAIN (Studio Estimasi tahap D3) =================
   Skenario = salinan bernama dari parameter domain (d.est), disimpan di d.sk[] (ikut gmPack). d.est tetap satu-satunya
   parameter yang dipakai mesin estimasi; "Pakai" menyalin isi skenario ke d.est. Uji skenario TIDAK menyentuh block
   model / ME.store:
     - validasi silang: tiap komposit domain dibuang bergantian lalu diestimasi (kriging titik) dari tetangganya, dengan
       pass, jumlah sampel, batas pengaruh dan sumber sampel (hard / soft) yang sama dengan run;
     - grade x tonase: blok induk block model di dalam solid diestimasi ke larik sementara (kriging blok, diskretisasi
       skenario). Tidak memperhitungkan prioritas tumpang-tindih antar domain dan blok tambahan (sub-blok) seperti run.
   Opini = peringkat dari tiga angka validasi silang saja; bukan pengganti pertimbangan geologi. */
(function () {
  'use strict';
  if (window.SK) return;
  var SK = window.SK = { sibuk: '' };
  var $ = function (i) { return document.getElementById(i); };
  var E = function (t) { return String(t == null ? '' : t).replace(/[&<>"']/g, function (c) { return '&#' + c.charCodeAt(0) + ';'; }); };
  var cp = function (x) { return JSON.parse(JSON.stringify(x)); };
  var kini = function () { return new Date().toISOString().slice(0, 16).replace('T', ' '); };
  var dom = function (id) { return gmDom(gmTopId(id)); };
  var cari = function (d, n) { return (d.sk || []).filter(function (x) { return x.n === n; })[0]; };
  function segar() {
    try { gmDirty(true); } catch (e) {} try { mePanel(); } catch (e) {} try { PT.render(true); } catch (e) {} try { JLR.studioSync(); } catch (e) {}
    var d = $('jlrSk'); if (d && d.style.display !== 'none' && SK._id) SK.dlg(SK._id);
  }
  SK.simpan = function (id, nama, timpa) {
    var d = dom(id); nama = String(nama || '').trim(); if (!d || !meParOf(d) || !nama) return false;
    d.sk = d.sk || []; var s = cari(d, nama); if (s && !timpa) return false;
    if (s) { s.est = cp(d.est); s.t = kini(); delete s.cv; delete s.gt; } else d.sk.push({ n: nama, est: cp(d.est), t: kini() });
    d.skA = nama; segar(); return true;
  };
  SK.pakai = function (id, nama) {
    var d = dom(id), s = d && cari(d, nama); if (!s) return false;
    d.est = cp(s.est); d.est.src = String(s.est.src || '').replace(/ \(Skenario: [^)]*\)/g, '') + ' (Skenario: ' + nama + ')'; d.est.date = kini(); d.skA = nama;
    segar(); return true;
  };
  SK.hapus = function (id, nama) {
    var d = dom(id); if (!d || !cari(d, nama)) return false;
    d.sk = d.sk.filter(function (x) { return x.n !== nama; }); if (d.skA === nama) delete d.skA; if (!d.sk.length) delete d.skCo;
    segar(); return true;
  };
  /* susunan data estimasi satu skenario, sama dengan meRun. T = komposit domain (sasaran validasi silang),
     C = sampel yang dipakai mengestimasi (soft boundary: semua sampel, seperti run) */
  function siapkan(d, P) {
    var mo = meModel(P); if (P.sr && P.sr.length === 3 && P.sr.every(function (v) { return +v > 0; })) mo.R = P.sr.map(Number);
    var T = meComps(d, P), C = T, S = window.SUMBER;
    if (S && !P.hard) { var on = S.on; S.on = true; try { C = meComps(d, P); } finally { S.on = on; } }
    var LIM = meLimOf(P); if (LIM) C.forEach(function (c) { var u = String(c.id).toUpperCase(); c.lim = !LIM.P || LIM.P.some(function (q) { return u.indexOf(q) === 0; }); });
    return { T: T, C: C, mo: mo, P: P, lim: LIM, z: C.map(function (c) { return c.vc; }), I: okIndex(C, Math.max(5, mo.R[0] * P.P[0].mult / 2)) };
  }
  function estDi(X, x, y, z, D, cbb, buang) {
    var P = X.P;
    for (var p = 0; p < P.P.length; p++) {
      var pp = P.P[p], sel = okSearch(X.mo, X.I, X.C, x, y, z, +pp.mult, +pp.max + (buang >= 0 ? 1 : 0), +pp.mph || 0);
      if (buang >= 0) sel = sel.filter(function (i) { return i !== buang; }).slice(0, +pp.max);
      if (X.lim) sel = meLimSel(X, sel, x, y, z);
      if (sel.length < +pp.min) continue;
      var r = okKrige(X.mo, X.C, X.z, sel, x, y, z, D, cbb); if (r) return r.est;
    }
    return null;
  }
  function potong(n, langkah, selesai) {   /* kerjakan n butir tanpa membekukan layar */
    var i = 0; (function jalan() { var t = performance.now(); while (i < n && performance.now() - t < 40) langkah(i++); if (i < n) setTimeout(jalan, 0); else selesai(); })();
  }
  var bulat = function (v) { if (!(v > 0)) return 0; var p = Math.pow(10, 1 - Math.floor(Math.log10(v))); return Math.round(v * p) / p; };
  SK.uji = function (id, nama) {
    return new Promise(function (ok) {
      var d = dom(id), s = d && cari(d, nama); if (!s || SK.sibuk) { ok(null); return; }
      var X, R, m = BX.m;
      try { X = siapkan(d, s.est); R = meGrpR(d); } catch (e) { ok(null); return; }
      if (X.T.length < 3 || !R || !R.mesh || !m) { ok(null); return; }
      SK.sibuk = nama; segar();
      var T = X.T, lg = Math.max(1, Math.ceil(T.length / 3000)), tg = []; for (var q = 0; q < T.length; q += lg) tg.push(T[q]);
      var pos = {}; X.C.forEach(function (c, i) { pos[c.id + '|' + c.f + '|' + c.t] = i; });
      var D1 = [[0, 0, 0]], n = 0, sa = 0, se = 0, see = 0, sae = 0;
      potong(tg.length, function (k) {
        var c = tg[k], bu = pos[c.id + '|' + c.f + '|' + c.t], e = estDi(X, c.x, c.y, c.z, D1, 1, bu === undefined ? -1 : bu);
        if (e === null || !isFinite(e)) return; n++; sa += c.vc; se += e; see += e * e; sae += c.vc * e;
      }, function () {
        var mA = n ? sa / n : 0, mE = n ? se / n : 0, vE = n ? see / n - mE * mE : 0;
        s.cv = { n: tg.length, nEst: n, pct: +(100 * n / tg.length).toFixed(1), mAct: mA, mEst: mE, dMean: mA ? (mE - mA) / mA * 100 : 0, slope: vE > 1e-12 ? (sae / n - mA * mE) / vE : 0 };
        if (!d.skCo) { var V = T.map(function (c) { return c.vc; }).sort(function (a, b) { return a - b; }), co = [0]; [0.25, 0.5, 0.75, 0.9].forEach(function (f) { var v = bulat(V[Math.min(V.length - 1, Math.floor(f * V.length))]); if (v > co[co.length - 1]) co.push(v); }); d.skCo = co; }
        var ms = R.mesh, I = meInSolid(ms, R.W || wfInside(ms), meBBox(ms)), sg = (ME.store && +ME.store.sg) || 2.6, dc = {}, G = d.skCo.map(function (c) { return { co: c, nb: 0, vol: 0, t: 0, m: 0 }; });
        potong(I.length, function (k) {
          var i = I[k], key = m.sx[i] + '_' + m.sy[i] + '_' + m.sz[i], c = dc[key];
          if (!c) { var D = okDisc([m.sx[i], m.sy[i], m.sz[i]], s.est.nd || [3, 3, 2]); c = dc[key] = { D: D, cbb: okCbb(X.mo, D) }; }
          var e = estDi(X, m.x[i] - offX, m.y[i] - offY, m.z[i], c.D, c.cbb, -1); if (e === null || !isFinite(e)) return;
          var v = m.sx[i] * m.sy[i] * m.sz[i]; G.forEach(function (g) { if (e >= g.co) { g.nb++; g.vol += v; g.t += v * sg; g.m += v * sg * e; } });
        }, function () {
          s.gt = G.map(function (g) { return { co: g.co, nb: g.nb, vol: g.vol, t: g.t, g: g.t ? g.m / g.t : 0 }; }); s.nIn = I.length; s.tUji = kini();
          SK.sibuk = ''; segar(); ok(s);
        });
      });
    });
  };
  SK.ujiSemua = function (id) { var d = dom(id), L = (d && d.sk || []).map(function (x) { return x.n; }); return L.reduce(function (p, n) { return p.then(function () { return SK.uji(id, n); }); }, Promise.resolve()); };
  SK.opini = function (id) {
    var d = dom(id), L = (d && d.sk || []).filter(function (x) { return x.cv && x.cv.nEst > 0; }); if (L.length < 2) return null;
    var K = [function (x) { return Math.abs(x.cv.dMean); }, function (x) { return Math.abs(x.cv.slope - 1); }, function (x) { return -x.cv.pct; }], sk = L.map(function () { return 0; });
    K.forEach(function (f) { var v = L.map(f); L.forEach(function (x, i) { sk[i] += v.filter(function (w) { return w < v[i] - 1e-9; }).length; }); });
    var b = 0; sk.forEach(function (v, i) { if (v < sk[b]) b = i; });
    var B = L[b], u = L.filter(function (x, i) { return i !== b; }).sort(function (p, q) { return sk[L.indexOf(p)] - sk[L.indexOf(q)]; })[0], f = function (v, n) { return (+v).toFixed(n); };
    var dekat = Math.abs(Math.abs(B.cv.dMean) - Math.abs(u.cv.dMean)) < 1 && Math.abs(B.cv.slope - u.cv.slope) < 0.05 && Math.abs(B.cv.pct - u.cv.pct) < 2;
    return { nama: B.n, alasan: B.n + ' lebih baik dipakai: selisih mean ' + f(B.cv.dMean, 1) + '%, kemiringan regresi ' + f(B.cv.slope, 2) + ', ' + f(B.cv.pct, 0) + '% komposit terestimasi (pembanding terdekat ' + u.n + ': ' + f(u.cv.dMean, 1) + '%, ' + f(u.cv.slope, 2) + ', ' + f(u.cv.pct, 0) + '%).' +
      (dekat ? ' Selisih antar skenario kecil; putuskan dengan pertimbangan geologi.' : '') + ' Opini ini hanya dari angka validasi silang.' };
  };
  var st = document.createElement('style');
  st.textContent = '#jlrSk table{border-collapse:collapse;width:100%;font-size:12px;margin:6px 0}#jlrSk th{text-align:left;font-size:10.5px;text-transform:uppercase;letter-spacing:.04em;color:var(--mu);padding:3px 6px;white-space:nowrap}' +
    '#jlrSk td{padding:4px 6px;border-top:1px solid var(--bd);white-space:nowrap}#jlrSk tr.on td{background:var(--sf2);font-weight:700}#jlrSk td button{min-height:24px!important;height:24px;padding:0 8px!important;font-size:11.5px;margin-right:3px}#jlrSk .impBody{overflow-x:auto}' +
    '#jlrSk .skop{margin:8px 0;padding:8px 10px;border:1px solid var(--bd);border-left:4px solid var(--pr);border-radius:6px;font-size:12.5px}#jlrSk .skpop{margin:8px 0;padding:10px;border:1px solid var(--pr);border-radius:6px}' +
    '#jlrSk .skpop label{display:flex;gap:8px;align-items:center;margin:5px 0;font-size:12.5px}#jlrSk .skpop input[type=text],#jlrSk .skpop select{flex:1;min-height:28px}#jlrSk .ski{display:inline-flex;width:18px;height:18px;border:1px solid var(--bd);border-radius:50%;align-items:center;justify-content:center;font-size:11px;font-style:italic;color:var(--mu);cursor:help}';
  document.head.appendChild(st);
  SK.dlg = function (id, pop) {
    var d = dom(id); if (!d) return; SK._id = d.id;
    var g = $('jlrSk'); if (!g) { g = document.createElement('div'); g.id = 'jlrSk'; g.className = 'bxdlg jlrDlg'; document.body.appendChild(g); }
    var L = d.sk || [], op = SK.opini(d.id), f = function (v, n) { return v == null || !isFinite(v) ? '-' : (+v).toFixed(n); }, par = !!meParOf(d);
    var h = '<div class=impBox style=width:min(980px,100%)><div class=impHead><div class=impBrand><div><b>Skenario parameter · ' + E(d.name) + '</b></div></div><button class="ib ghost" data-a=tutup>Tutup</button></div><div class=impBody>' +
      '<div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap"><button class="ib pri" data-a=simpan' + (par ? '' : ' disabled') + '>Simpan parameter saat ini ke skenario…</button><button class=ib data-a=ujisemua' + (L.length && !SK.sibuk ? '' : ' disabled') + '>Uji semua</button>' +
      '<span class=ski title="Uji = validasi silang (tiap komposit domain dibuang bergantian lalu diestimasi dari tetangganya) dan grade x tonase blok di dalam solid. Block model dan riwayat run tidak berubah. Pakai = parameter domain diganti isi skenario; block model baru berubah saat Jalankan domain aktif.">i</span>' +
      (SK.sibuk ? '<span class=warn>Menguji ' + E(SK.sibuk) + '…</span>' : '') + '</div>';
    if (pop) {
      var nx = 'Skenario ' + String.fromCharCode(65 + Math.min(25, L.length)); while (cari(d, nx)) nx += "'";
      h += '<div class=skpop><label><input type=radio name=skm value=baru checked>Jadikan skenario baru<input type=text value="' + E(nx) + '"></label>' +
        '<label><input type=radio name=skm value=timpa' + (L.length ? '' : ' disabled') + '>Timpa skenario yang ada<select' + (L.length ? '' : ' disabled') + '>' + L.map(function (x) { return '<option value="' + E(x.n) + '"' + (x.n === d.skA ? ' selected' : '') + '>' + E(x.n) + '</option>'; }).join('') + '</select></label>' +
        '<div class=hint>Menimpa mengganti parameter dan menghapus hasil uji skenario itu.</div><div style="display:flex;gap:8px"><button class=ib data-a=batal style="flex:1">Batal</button><button class="ib pri" data-a=ok style="flex:1">Simpan</button></div></div>';
    }
    h += '<table><thead><tr><th>Skenario</th><th>Parameter</th><th>Selisih mean</th><th>Kemiringan regresi</th><th>Terestimasi</th><th></th></tr></thead><tbody class=sk>' +
      (L.length ? L.map(function (x) {
        var P = x.est, c = x.cv;
        return '<tr' + (x.n === d.skA ? ' class=on' : '') + '><td>' + E(x.n) + (x.n === d.skA ? ' · terpakai' : '') + (op && op.nama === x.n ? ' · disarankan' : '') + '</td><td>' + E(P.el + ' · nugget ' + (+P.m.c0).toFixed(2) + ' · ' + P.P.length + ' pass · ' + (P.hard ? 'hard' : 'soft') + (+P.tc ? ' · top-cut ' + (+P.tc) : '')) + '</td>' +
          '<td>' + (c ? f(c.dMean, 1) + '%' : 'belum diuji') + '</td><td>' + (c ? f(c.slope, 2) : '-') + '</td><td>' + (c ? f(c.pct, 0) + '% dari ' + c.n : '-') + '</td>' +
          '<td><button class=ib data-a=pakai data-n="' + E(x.n) + '">Pakai</button><button class=ib data-a=uji data-n="' + E(x.n) + '"' + (SK.sibuk ? ' disabled' : '') + '>Uji</button><button class=ib data-a=hapus data-n="' + E(x.n) + '">Hapus</button></td></tr>';
      }).join('') : '<tr><td colspan=6>Belum ada skenario.</td></tr>') + '</tbody></table>';
    var G = L.filter(function (x) { return x.gt; });
    if (G.length) h += '<table><thead><tr><th>Grade × tonase</th>' + d.skCo.map(function (c) { return '<th>≥ ' + c + '</th>'; }).join('') + '</tr></thead><tbody class=gt>' + G.map(function (x) {
      return '<tr><td>' + E(x.n) + '</td>' + x.gt.map(function (r) { return '<td>' + (r.t >= 1e5 ? (r.t / 1000).toFixed(0) + ' kt' : r.t.toFixed(0) + ' t') + ' · ' + r.g.toFixed(2) + '</td>'; }).join('') + '</tr>';
    }).join('') + '</tbody></table>';
    h += '<div class=skop>' + (op ? E(op.alasan) : 'Opini: uji minimal dua skenario.') + '</div></div></div>';
    g.innerHTML = h; g.style.display = 'flex';
    g.onclick = function (ev) {
      var b = ev.target.closest('[data-a]'); if (!b || b.disabled) return; var a = b.dataset.a, n = b.dataset.n;
      if (a === 'tutup') g.style.display = 'none';
      else if (a === 'simpan') SK.dlg(d.id, true);
      else if (a === 'batal') SK.dlg(d.id);
      else if (a === 'ok') { var p = g.querySelector('.skpop'), tm = p.querySelector('input[value=timpa]').checked, nm = tm ? p.querySelector('select').value : p.querySelector('input[type=text]').value; if (!SK.simpan(d.id, nm, tm)) { alert(String(nm).trim() ? 'Nama skenario sudah dipakai. Pilih "Timpa" atau beri nama lain.' : 'Isi nama skenario.'); return; } SK.dlg(d.id); }
      else if (a === 'pakai') SK.pakai(d.id, n);
      else if (a === 'uji') SK.uji(d.id, n);
      else if (a === 'ujisemua') SK.ujiSemua(d.id);
      else if (a === 'hapus') { if (confirm('Hapus ' + n + '?')) SK.hapus(d.id, n); }
    };
  };
})();
