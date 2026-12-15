/* a104: LERENG KERJA (derajat) + KERUCUT dari titik pusat → pit bertingkat (14 Des 2026).
   Dulu aturan "bench atas lebih dulu, unggul N blok" memakai satuan blok: 1 blok (20–40 m) dengan bench 10 m sudah setara lereng
   14–26°, dan 7 blok ≈ 2–4°. Akibatnya kolom di pusat tak boleh digali selama ada kolom lebih tinggi dalam radius 7 blok,
   sehingga galian selalu dimulai dari puncak bukit. Sekarang:
   1) Aturan memakai lereng kerja α (°) dan jarak nyata antar-kolom: blok bench k tertahan bila kolom lain sejauh d masih
      menyisakan blok di bench k+j dengan d ≤ j·H/tan α (kerucut presedensi standar).
   2) Strategi "dari titik pusat" / "dari tepi": urutan mengikuti kerucut yang tumbuh — prioritas = elevasi − jarak·tan α.
      Pusat diperdalam sambil melebar, tiap bench mundur selebar H/tan α → teras. */
function apSlopeDeg(sq){const a=+(sq&&sq.slope);return a>0&&a<89?a:25;}
function apBh(){let H=0;try{H=MB.R&&MB.R.bhE;}catch(_){}if(!(H>0))H=+($('mbbh')||{}).value||10;return H;}
function apCone(B,sq){let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}const {P,u}=apXY(B,Gd),H=apBh(),R1=H/Math.tan(apSlopeDeg(sq)*Math.PI/180);
 const col=new Map(),xy=new Map();let kmin=1e9,kmax=-1e9;for(const o of B){const ck=o.s+'|'+o.b;(col.get(ck)||col.set(ck,[]).get(ck)).push(o);if(!xy.has(ck))xy.set(ck,P.get(o.key));if(o.k<kmin)kmin=o.k;if(o.k>kmax)kmax=o.k;}
 for(const a of col.values())a.sort((p,q)=>q.k-p.k);
 const Rmax=Math.min((kmax-kmin+1)*R1,60*(u||1))*(1+1e-6),ks=[...xy.keys()],nb=new Map();
 for(const a of ks){const p=xy.get(a),L=[];for(const b of ks){const q=xy.get(b),d=Math.hypot(p[0]-q[0],p[1]-q[1]);if(d<=Rmax)L.push([b,d]);}L.sort((x,y)=>x[1]-y[1]);nb.set(a,L);}
 return {col,nb,R1,H,kmax,eps:1e-6*(u||1)};}
/* boleh digali menurut kerucut lereng kerja; topK(ck) = bench blok teratas yang belum habis di kolom ck (−1e9 bila habis) */
function apConeOK(CN,o,topK){const L=CN.nb.get(o.s+'|'+o.b);if(!L)return true;const dMax=(CN.kmax-o.k)*CN.R1+CN.eps;
 for(const [ck,d] of L){if(d>dMax)break;const t=topK(ck);if(t==null||t<=o.k)continue;if(d<=(t-o.k)*CN.R1+CN.eps)return false;}return true;}
/* urutan kerucut untuk strategi pusat / tepi (satuan bench; kecil = lebih dulu) */
{const _d=apDzStr;apDzStr=function(B,Gd,sq){if(!apRadial(sq.str))return _d.apply(this,arguments);
 const {P,u}=apXY(B,Gd),{C}=apPusat(B,P,sq),rad=apRadFn(B,P,C,sq.pola||'radial',Gd,u),rs=[];for(let i=0;i<36;i++)rs.push(rad(i/36*2*Math.PI));rs.sort((a,b)=>a-b);
 const Rm=rs[rs.length>>1],H=apBh(),tb=Math.tan(apSlopeDeg(sq)*Math.PI/180),D=new Map();let kx=-1e9;for(const o of B)if(o.k>kx)kx=o.k;
 for(const o of B){const p=P.get(o.key),dx=p[0]-C[0],dy=p[1]-C[1],rho=Math.min(1.2,Math.hypot(dx,dy)/Math.max(1e-9,rad(Math.atan2(dy,dx)))),r=(sq.str==='tepi'?Math.max(0,1-rho):rho)*Rm;
  D.set(o.key,AP_KW*(r*tb/H+(kx-o.k)));}
 return D;};}
const AP_KW=1.5;/* bobot 1 bench kerucut dalam skor calon */
AP_STRH.pusat='Dari titik pusat: galian dibuka di titik pusat lalu diperdalam sambil melebar seperti kerucut — tiap bench mundur selebar lereng kerja (Detail & aturan), sehingga terbentuk teras. Bukit yang jauh dari pusat baru dikupas saat kerucut sampai ke sana. Ore dan waste tetap diambil bergantian menuju SR maks.';
AP_STRH.tepi='Dari tepi ke tengah: bench teratas di tepi batas lebih dulu, lalu bertahap ke tengah dan ke bawah mengikuti lereng kerja (Detail & aturan). Pola loading dari arah tidak dipakai.';
{const _h=apAturHint;apAturHint=function(c){const s=c.sq,a=[];if(s.prec){const H=apBh(),al=apSlopeDeg(s),R1=H/Math.tan(al*Math.PI/180);a.push('lereng kerja '+al.toLocaleString('id-ID')+'°: bench di atas harus sudah mundur ≥ '+R1.toLocaleString('id-ID',{maximumFractionDigits:1})+' m per bench ke segala arah (kerucut)');}
 if(s.acc)a.push('akses: satu bukaan per bench lalu melebar ke blok tetangga');
 return a.length?'Berlaku di Klik blok & Otomatis — '+a.join(' · ')+'. Lereng ini juga dipakai untuk urutan kerucut strategi dari titik pusat / dari tepi.':'Aturan mati: Otomatis hanya memakai "beda bench maks" di Aturan penggalian.';};}
try{window.__PS3.cone={deg:()=>apSlopeDeg(plCfg().sq),R1:()=>apBh()/Math.tan(apSlopeDeg(plCfg().sq)*Math.PI/180)};}catch(_){}