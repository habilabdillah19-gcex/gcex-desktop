/* a101 · Strategi gali "Kejar ore → melebar ke tepi" — BAWAAN jadwal otomatis (14 Des 2026, pemilik: "proses penambangan aktual
   selalu mengejar zona ore lalu melebar ke luar sampai tepi batas pit; bila alat mulai dari pinggir, SR sulit tercapai").
   Diagnosa a68 (data demo, periode harian): kapasitas 1 periode ≈ 1 blok → SR per periode 0,08–2,7 (p10–p90); blok sisa selalu
   dilanjutkan dulu; waste dipilih tanpa melihat jarak mendatar ke ore + "bench atas didahulukan"; "ratakan SR" memaksa waste.
   Strategi baru (sq.str = 'ore'; 'lama' = perilaku a68):
   1) tiap blok diberi JARAK MENDATAR ke zona ore (ore pada bench sama / lebih dalam), dalam satuan jarak antar-blok; waste diambil
      cincin demi cincin dari yang terdekat ke ore menuju tepi batas (aturan "bench atas didahulukan" tidak dipakai);
   2) DUA FRONT seimbang: blok diambil per potongan ≤ 25 % sehingga keputusan ore / waste dinilai ulang berkali-kali dalam satu
      periode — SR periode mendekati SR sasaran; blok sisa dilanjutkan bila jenisnya cocok (bonus), bukan dipaksa;
   3) SR sasaran = SR maks yang diisi (tidak diratakan ke SR sisa cadangan);
   4) periode sesudah ore cadangan habis = "kupas akhir", tidak dihitung meleset;
   5) peringatan bila kapasitas 1 periode < 3 blok; lereng kerja ditampilkan dalam derajat.
   Konfigurasi lama yang sudah tersimpan (sq.smart sudah ada) tetap 'lama'; konfigurasi baru → 'ore'. */
function apDzOre(B,Gd){const xy=o=>{if(Gd&&Gd.cx){const c=Math.round((o.j0+o.j1)/2)*Gd.nx+Math.round((o.i0+o.i1)/2),x=Gd.cx[c],y=Gd.cy[c];if(x===x&&y===y)return [x,y];}return [(o.i0+o.i1)/2,(o.j0+o.j1)/2];};
 const P=new Map(B.map(o=>[o.key,xy(o)])),O=B.filter(o=>(o.ore||0)>0),D=new Map();
 /* satuan = median jarak ke blok tetangga terdekat pada bench yang sama */const byK=new Map();for(const o of B)(byK.get(o.k)||byK.set(o.k,[]).get(o.k)).push(o);const nn=[];
 for(const o of B.slice(0,400)){const a=P.get(o.key);let m=Infinity;for(const q of byK.get(o.k)){if(q===o)continue;const b=P.get(q.key),d=Math.hypot(a[0]-b[0],a[1]-b[1]);if(d>1e-9&&d<m)m=d;}if(isFinite(m))nn.push(m);}
 nn.sort((x,y)=>x-y);const u=nn.length?nn[nn.length>>1]:1;
 for(const o of B){if((o.ore||0)>0){D.set(o.key,0);continue;}const a=P.get(o.key);let m=Infinity,m2=Infinity;for(const q of O){const b=P.get(q.key),d=Math.hypot(a[0]-b[0],a[1]-b[1]);if(q.k<=o.k){if(d<m)m=d;}else if(d<m2)m2=d;}
  D.set(o.key,(isFinite(m)?m:isFinite(m2)?m2:0)/u);}
 return D;}
function apSkorOre(q,dZ,rem){/* waste: makin jauh dari zona ore makin belakang; blok sisa yang cocok dilanjutkan (kurangi face terbuka) */return -1.0*(dZ.get(q.key)||0)+(rem.has(q.key)?2.5:0);}
const AP_STRH={ore:'Kejar ore: front ore dibuka di zona ore, waste dikupas cincin demi cincin dari yang terdekat ke ore menuju tepi batas. Ore dan waste diambil bergantian dalam potongan kecil sehingga SR tiap periode mendekati SR maks.',
 lama:'Titik muat dinamis: blok berikutnya dipilih dari semua blok yang boleh digali sesuai kebutuhan periode, tidak harus menyisir berurutan.'};
function apStrHint(v){return AP_STRH[v==='ore'?'ore':'lama'];}
/* lereng kerja dari beda bench maks (satuan blok) */
function apLereng(maxd){const H=+($('mbbh')||{}).value||0,sw=+($('mbsw')||{}).value||0,bl=+($('mbbl')||{}).value||0;if(!(H>0&&sw>0&&bl>0))return '';const a=d=>Math.atan(Math.max(1,maxd|0)*H/d)*180/Math.PI,f=v=>v.toLocaleString('id-ID',{maximumFractionDigits:0});
 const lo=a(Math.max(sw,bl)),hi=a(Math.min(sw,bl));return '≈ lereng kerja '+f(lo)+(Math.abs(hi-lo)>=1?'–'+f(hi):'')+'°'+(hi<15?' (landai: zona ore sulit diperdalam tanpa mengupas cincin waste yang lebar)':'');}
/* ringkasan hasil: strategi, kupas akhir, granularitas periode */
{const _r=apRun;apRun=function(){const r=_r.apply(this,arguments);try{const c=plCfg(),X=plBlocks();r.str=AP_STRN[c.sq.str]?c.sq.str:'lama';/* a103 */r.nKupas=r.P.filter(q=>q.tail&&q.blocks.length).length;
  const v=X.B.map(o=>o.vol).sort((a,b)=>a-b),cap=r.P.length?r.P[0].cap:0;r.gran=v.length&&cap>0?cap/v[v.length>>1]:null;}catch(e){console.warn('a101',e);}return r;};}
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{const c=plCfg();const el=$('apslope');if(el)el.textContent=apLereng(c.sq.maxd);const eh=$('apstrh');if(eh)eh.textContent=apStrHint(c.sq.str);
  const sm=$('apsum'),R0=PL.res;if(sm&&R0&&R0.smart&&!sm.dataset.a101){sm.dataset.a101='1';let h=' Strategi: <b>'+apStrNm(R0.str)+'</b>.';
   if(R0.nKupas)h+=' '+R0.nKupas+' periode kupas akhir (ore sudah habis) tidak dihitung meleset.';if(R0.gran!=null&&R0.gran<3)h+=' <span class="warn">⚠ Kapasitas 1 periode ≈ '+R0.gran.toLocaleString('id-ID',{maximumFractionDigits:1})+' blok: SR per periode sulit stabil — pakai periode lebih panjang atau blok lebih kecil.</span>';sm.insertAdjacentHTML('beforeend',h);}}catch(e){console.warn('a101 ui',e);}return r;};}