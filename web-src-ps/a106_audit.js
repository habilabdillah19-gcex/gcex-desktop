/* a106: AUDIT 15 Des 2026.
   1) lereng kerja ≥ 89° dulu diam-diam kembali ke 25° → kini dibatasi 1–88°;
   2) petunjuk "Detail & aturan" disusun dari potongan teks (angka di <b>) agar ikut diterjemahkan (dulu tetap bahasa Indonesia);
   3) pesan "Jadwal otomatis dihentikan" (kuncian SR): bila SR maks sudah ≥ SR sisa, penyebabnya urutan fisik (lereng kerja /
      akses / beda bench) yang memaksa kupas waste — saran "naikkan SR maks" diganti saran yang sesuai;
   4) ikon ⚠ ganda di status bar dibuang (pesan yang sudah berikon tidak diberi ikon lagi). */
apSlopeDeg=function(sq){const a=+(sq&&sq.slope);if(!(a>0))return 25;return Math.min(88,Math.max(1,a));};
apAturHint=function(c){const s=c.sq,auto=c.mode==='auto',rad=auto&&apRadial(s.str),sp=t=>'<span>'+t+'</span>',bb=t=>'<b>'+t+'</b>';
 if(!s.prec&&!s.acc)return sp(!auto?'Aturan mati: Klik blok hanya mengikuti urutan klik Anda.':rad?'Aturan mati — lereng kerja di atas tetap dipakai untuk urutan kerucut dari titik pusat / dari tepi.':'Aturan mati: Otomatis hanya memakai "beda bench maks" di Aturan penggalian.');
 let h=sp(auto?'Berlaku di Klik blok & Otomatis —':'Berlaku di Klik blok —')+' ';
 if(s.prec){const H=apBh(),al=apSlopeDeg(s),R1=H/Math.tan(al*Math.PI/180);h+=sp('lereng kerja')+' '+bb(al.toLocaleString('id-ID')+'°')+sp(': bench di atas harus sudah mundur ≥')+' '+bb(R1.toLocaleString('id-ID',{maximumFractionDigits:1})+' m')+' '+sp('per bench ke segala arah (kerucut).')+' ';}
 if(s.acc)h+=sp('Akses: satu bukaan per bench lalu melebar ke blok tetangga.')+' ';
 if(rad)h+=sp('Lereng ini juga dipakai untuk urutan kerucut strategi dari titik pusat / dari tepi.');
 return h.trim();};
function apSaranSR(st,tg){const fS=v=>isFinite(v)?v.toFixed(2):'∞',need=Math.max(st.srLeft,st.srAll),sq=plCfg().sq;
 if(tg.srmax>=need){const a=[];if(sq.prec)a.push('perbesar lereng kerja (sekarang '+apSlopeDeg(sq)+'°)');if(sq.acc)a.push('matikan aturan akses');a.push('pakai periode lebih panjang','turunkan % wajib');
  return 'Saran: SR sisa ('+fS(st.srLeft)+') sudah di bawah SR maks '+tg.srmax+' — periode meleset karena urutan fisik (lereng / akses / beda bench) memaksa kupas waste lebih dulu. '+a.join(', ')+'.';}
 return 'Saran: naikkan SR maks ke ≥ '+fS(need)+', turunkan % wajib, atau perkecil area / kupas waste lebih dulu.';}