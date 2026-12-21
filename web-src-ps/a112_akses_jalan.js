/* ================= Pit Studio · Aturan tambang jadwal otomatis (0.1.42, 21 Des 2026) =================
   Pemilik: "berfikir sebagai mine planner" — bench baru tidak boleh dibuka sebagai lubang di tengah pit.
   1) DROP CUT DARI JALAN (sq.ramp): blok pertama sebuah bench harus berada dekat jalan angkut (string 'road' desain aktif)
      pada elevasi bench itu — alat & truk masuk lewat ramp. Bench tanpa titik jalan pada elevasinya (mis. di atas bibir pit)
      tidak dibatasi.
   2) LANTAI KERJA (sq.lead2): bench bawah baru dibuka setelah bench di atasnya tergali ≥ n blok (atau habis) — cukup ruang
      untuk excavator + dump truck berputar, bukan sumur satu blok.
   Bila tidak ada blok yang memenuhi, satu bukaan dilonggarkan (dicatat di PL._nRelax, sama seperti aturan akses). */
function apRampPts(){const P=[];try{const S=(RES&&RES.S)||[];for(const s of S)if(s.t==='road')for(const q of s.pts)P.push(q);}catch(_){}return P;}
function apRampAkses(B){const R=apRampPts();if(!R.length)return null;let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}if(!Gd||!Gd.cx)return null;
 const {P}=apXY(B,Gd),H=apBh()||5,bx=(Gd&&Gd.bx)||5,by=(Gd&&Gd.by)||5;const ok=new Set(),adaJalan=new Set();
 /* jarak tiap blok ke titik jalan pada elevasi bench-nya; yang boleh = dalam 0,75 lebar blok + 10 m, atau (bila jalan di elevasi itu
    berada di luar tapak bench, mis. di bibir pit) blok-blok terdekat ke jalan */
 const D=new Map(),W=new Map(),dminK=new Map();
 for(const o of B){const top=o.top!=null?o.top:o.zt;if(!(top===top))continue;const zlo=top-H-0.5,zhi=top+0.5,c=P.get(o.key);if(!c)continue;
  let d=Infinity;for(const q of R){if(q[2]<zlo||q[2]>zhi)continue;const v=Math.hypot(q[0]-c[0],q[1]-c[1]);if(v<d)d=v;}
  if(!isFinite(d))continue;adaJalan.add(o.k);const w=Math.max((o.i1-o.i0+1)*bx,(o.j1-o.j0+1)*by);D.set(o.key,d);W.set(o.key,w);if(!(dminK.get(o.k)<=d))dminK.set(o.k,d);}
 for(const o of B){const d=D.get(o.key);if(d==null)continue;const w=W.get(o.key);if(d<=Math.max(0.75*w+10,dminK.get(o.k)+0.75*w))ok.add(o.key);}
 return o=>!adaJalan.has(o.k)||ok.has(o.key);}
