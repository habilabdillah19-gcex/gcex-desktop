/* ================= Blok INDUK octree dipecah ke sub-blok minimum (Reporting BM & ringkasan per RL) =================
   Umpan balik Mine Design Accuracy (15 Des 2026; acuan Pit Studio 0.1.39 gtSubMin / gtSubN): block model Surpac octree
   menyimpan blok induk besar (mis. 48 x 48 x 24 m) di area seragam. Menguji PUSAT blok induk langsung terhadap RL, poligon,
   permukaan, DTM, atau bench membuat blok yang terpotong dihitung utuh atau hilang utuh (Plan September 41.668 vs
   +-96.850 bcm). Seperti Surpac, blok dipecah ke ukuran sub-blok MINIMUM (terkecil per sumbu di model yang dimuat) dan tiap
   sub-blok dinilai dari pusatnya; bagian volume = jumlah sub-blok yang lolos / jumlah sub-blok. Blok yang sudah berukuran
   minimum tetap satu titik (pusatnya) -> hasil identik dengan cara lama. Padanan Python: backend/gcex_backend/laporan.py
   (_sub_n) dan mdl_io.bench_summary. */
function rpSubMin(m){var a=Infinity,b=Infinity,c=Infinity;for(var q=0;q<m.n;q++){var u=m.sx[q],v=m.sy[q],w=m.sz[q];if(u>0&&u<a)a=u;if(v>0&&v<b)b=v;if(w>0&&w<c)c=w;}return{x:a,y:b,z:c};}
/* jumlah sub-blok per sumbu [nx, ny, nz]; maksimum 65.536 sub-blok per blok (dibagi dua per sumbu bila lebih) */
function rpSubN(S,sx,sy,sz){var f=function(s,mn){var k=Math.round(s/mn);return isFinite(k)&&k>1?k:1;},nx=f(sx,S.x),ny=f(sy,S.y),nz=f(sz,S.z);
  while(nx*ny*nz>65536){nx=Math.ceil(nx/2);ny=Math.ceil(ny/2);nz=Math.ceil(nz/2);}return [nx,ny,nz];}
