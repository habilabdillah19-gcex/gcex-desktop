/* a109 (0.1.39) — pembaca Surpac .str RINCI untuk modul Mine Design Accuracy (desain bulanan).
   Pembaca lama (strRead / topoParse / topoBin, a1_core) TIDAK diubah: ia membuang nomor string dan deskripsi, cukup untuk topografi.
   Desain bulanan butuh keduanya: nomor string membedakan batas desain (mis. string 8) dari crest / toe, dan kolom deskripsi D1…Dn
   (mis. nama bench, kode) ikut terbaca. Keluaran: [{sn, p:[[x,y,z],…], d:[[D1,D2,…],…]}] — satu segmen per string; segmen baru
   di record pemisah (nomor 0) atau saat nomor string berganti. Teks: "sn, Y, X, Z, D1, D2, …"; biner: int32 sn, 3 × float64
   (Y, X, Z), lalu teks deskripsi diakhiri byte 0 (panjang record berubah-ubah — pembaca backend lama mengira selalu 29 byte).
   DXF tidak punya nomor string: sn = 1 untuk semua segmen. */
function strReadRinci(buf,nm){
 if(/\.dxf$/i.test(nm||''))return (strRead(buf,nm)||[]).map(p=>({sn:1,p,d:p.map(()=>[])}));
 const B=strRinciBin(buf);if(B)return B;
 const S=[];let cur=null;const tutup=()=>{if(cur&&cur.p.length)S.push(cur);cur=null;};
 new TextDecoder('utf-8').decode(buf).split(/\r?\n/).slice(2).forEach(s=>{const f=s.split(',');if(f.length<4)return;const sn=parseInt(f[0],10);if(!(sn>=0))return;
  if(sn===0){tutup();return;}const y=+f[1],x=+f[2],z=+f[3];if(!(isFinite(x)&&isFinite(y)&&isFinite(z)))return;
  const d=f.slice(4).map(v=>v.trim());while(d.length&&d[d.length-1]==='')d.pop();
  if(cur&&cur.sn!==sn)tutup();if(!cur)cur={sn,p:[],d:[]};cur.p.push([x,y,z]);cur.d.push(d);});
 tutup();return S;}
function strRinciBin(buf){const u=new Uint8Array(buf);let nl=0,h=0;for(;h<u.length&&nl<2;h++)if(u[h]===10)nl++;if(nl<2)return null;
 let z0=0;for(let i=h;i<Math.min(u.length,h+400);i++)if(u[i]===0)z0++;if(z0<20)return null;const dv=new DataView(buf),td=new TextDecoder('latin1');
 const rec=(p,le)=>{if(p+29>u.length)return null;const sn=dv.getInt32(p,le);if(sn<0||sn>1e7)return null;const v=[dv.getFloat64(p+4,le),dv.getFloat64(p+12,le),dv.getFloat64(p+20,le)];
  for(const q of v)if(!isFinite(q)||Math.abs(q)>1e9||(q!==0&&Math.abs(q)<1e-6))return null;if(sn>0&&v[0]===0&&v[1]===0)return null;
  let e=p+28;const lim=Math.min(u.length,p+28+1024);while(e<lim&&u[e]!==0)e++;if(e>=lim)return null;return {sn,v,t:td.decode(u.subarray(p+28,e)),n:e-p+1};};
 let best=null;for(const le of [false,true])for(let s=h;s<h+16;s++){let p=s,n=0;while(n<3000){const r=rec(p,le);if(!r)break;n++;p+=r.n;}if(!best||n>best.n)best={s,le,n};}
 if(!best||best.n<2)return null;
 const S=[];let cur=null,p=best.s;const tutup=()=>{if(cur&&cur.p.length)S.push(cur);cur=null;};
 for(;;){const r=rec(p,best.le);if(!r)break;p+=r.n;if(r.sn===0){tutup();continue;}if(cur&&cur.sn!==r.sn)tutup();if(!cur)cur={sn:r.sn,p:[],d:[]};
  const d=r.t?r.t.split(',').map(v=>v.trim()):[];while(d.length&&d[d.length-1]==='')d.pop();if(d.length&&d[0]==='')d.shift();cur.p.push([r.v[1],r.v[0],r.v[2]]);cur.d.push(d);}
 tutup();return S;}
/* hook uji regresi (kasus 24): bait berkas → hasil pembaca baru dan pembaca lama (pembanding: pembaca lama tidak berubah) */
try{window.__PS3=window.__PS3||{};window.__PS3.strRinci=(b,nm)=>{const buf=Uint8Array.from(b).buffer;return {baru:strReadRinci(buf,nm),lama:strRead(buf,nm)};};}catch(_){}
