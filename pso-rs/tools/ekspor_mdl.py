"""Kunci jawaban pembaca .mdl (MDLSA + mdlKeTabel) dari HTML: berkas sintetis seragam, bersub-blok, atribut int/char/kalkulasi."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const b64=u=>{let s='';const a=new Uint8Array(u);for(let i=0;i<a.length;i+=8192)s+=String.fromCharCode.apply(null,a.subarray(i,i+8192));return btoa(s);};
 const R=mulberry32(4),U=(a,b)=>a+(b-a)*R();
 const enc=t=>Uint8Array.from(t,ch=>ch.charCodeAt(0)&255),z1=new Uint8Array(1);
 const i32=v=>{const b=new Uint8Array(4);new DataView(b.buffer).setInt32(0,v);return b;},f64=v=>{const b=new Uint8Array(8);new DataView(b.buffer).setFloat64(0,v);return b;};
 const cat=(a)=>{const n=a.reduce((t,x)=>t+x.length,0),o=new Uint8Array(n);let k=0;for(const x of a){o.set(x,k);k+=x.length;}return o;};
 const kode=(L,i,j,k)=>{let dg=0,ib=0,lo=0;for(let l=1;l<=L;l++){const b=L-l,d=(((i>>b)&1)<<2)|(((j>>b)&1)<<1)|((k>>b)&1);if(l<=3)dg|=d<<(3*(l-1));else if(l<=9)ib|=d<<(3*(l-4));else lo|=d<<(3*(l-10));}
   const o=new Uint8Array(8),dv=new DataView(o.buffer);dv.setUint32(0,((ib<<14)|(dg<<5)|L)>>>0);dv.setUint32(4,lo>>>0);return o;};
 const O=[1000,2000,100],RT=[80,80,80],EX=[80,80,80];
 const tulis=(nama,attrs,blocks,rot)=>{const P=[enc('### Block Model ###\\nVersion 4.0\\n'),z1,enc(nama+'.mdl'),z1,z1,new Uint8Array(12)];
   for(const v of [...O,...RT,...EX]) P.push(f64(v)); P.push(i32(rot||0),i32(attrs.length));
   for(const a of attrs){P.push(enc(a.n),z1); if(a.calc){P.push(i32(1),i32(0),enc(a.expr),z1);} else if(a.t==='r') P.push(i32(0),i32(2),i32(2),f64(0),z1); else if(a.t==='i') P.push(i32(0),i32(2),i32(1),i32(0),z1); else P.push(i32(0),i32(2),i32(3),z1,z1);}
   P.push(i32(0));
   const dict={};let nd=0;
   for(const b of blocks){P.push(kode(b.L,b.i,b.j,b.k)); for(const a of attrs.filter(x=>!x.calc)){const v=b.v[a.n]; if(a.t==='r')P.push(f64(v)); else if(a.t==='i')P.push(i32(v)); else{ if(dict[v]===undefined){dict[v]=++nd;P.push(i32(-nd),enc(v),z1);} else P.push(i32(dict[v]));}}}
   const e=new Uint8Array(8);e.fill(255);P.push(e);return cat(P);};
 const atr=[{n:'au',t:'r'},{n:'dens',t:'r'},{n:'flag',t:'i'},{n:'rock',t:'c'},{n:'au2',calc:true,expr:"IIF(rock = 'PRO' AND au>1,au*0.80,au)"},{n:'x2',calc:true,expr:'au*2 + flag'},{n:'lab',calc:true,expr:"IIF(au>1,'Hi','Lo')"}];
 const rocks=['PRO','OXI','FRE'];
 const nilai1=()=>({au:+U(0,3).toFixed(3),dens:+U(2,3).toFixed(2),flag:Math.floor(U(0,5)),rock:rocks[Math.floor(U(0,3))]});
 const K=[];
 // seragam: level 3 (10 m), sebagian kolom dikosongkan
 const seragam=[];for(let k=0;k<8;k++)for(let j=0;j<8;j++)for(let i=0;i<8;i++){if(R()<0.2)continue;seragam.push({L:3,i,j,k,v:nilai1()});}
 // bersub-blok: sebagian level 4 (5 m), sebagian level 2 (20 m)
 const sub=[];for(let k=0;k<4;k++)for(let j=0;j<4;j++)for(let i=0;i<4;i++){const r=R(); if(r<0.15)continue; if(r<0.45){for(let d=0;d<8;d++)sub.push({L:4,i:i*2+(d&1),j:j*2+((d>>1)&1),k:k*2+((d>>2)&1),v:nilai1()});} else sub.push({L:3,i:i*2,j:j*2,k:k*2,v:nilai1()});}
 // level 2 (20 m) pada sudut
 for(const [i,j,k] of [[2,2,0],[2,0,2]]) sub.push({L:2,i,j,k,v:nilai1()});
 const lanjut=[];for(const [nama,blocks,attrs] of [['seragam',seragam,atr],['bersub',sub,atr],['tanpa_kalkulasi',seragam,atr.filter(a=>!a.calc)]]){
   const u=tulis(nama,attrs,blocks); let hasil,galat=null;
   try{const t=await mdlKeTabel(new File([u],nama+'.mdl'));hasil={teks:t.teks,n:t.n,nSumber:t.nSumber,blok:t.blok,sub:t.sub,atribut:t.atribut,kategori:t.kategori};}catch(e){galat=String(e.message);}
   K.push({nama,b64:b64(u),hasil,galat});}
 // file rusak
 const rusak=[['bukan','x'.repeat(100)],['versi',enc('### Block Model ###\\nVersion 3.0\\n'+'\\0'.repeat(200))]];
 for(const [nama,s] of rusak){const u=typeof s==='string'?enc(s):s;let galat=null;try{await mdlKeTabel(new File([u],nama+'.mdl'));}catch(e){galat=String(e.message);}K.push({nama,b64:b64(u),hasil:null,galat});}
 // keluaran bangunMdl halaman sendiri dibaca kembali
 nilai.sumber='sintetis';Object.assign(nilai,{nx:12,ny:10,nz:7,dx:10,dy:10,dz:5,x0:3000,y0:4000,z0:50,rlTopo:80,reliefTopo:6});const M=await bangunModel();
 const H={shell:[{mask:Uint8Array.from({length:M.nx*M.ny*M.nz},(_,q)=>q%3===0?1:0)},{mask:Uint8Array.from({length:M.nx*M.ny*M.nz},(_,q)=>q%2===0?1:0)}]};
 const r=__pso.mdl.bangun(M,H,1);const u=new Uint8Array(await r.blob.arrayBuffer());let t=await mdlKeTabel(new File([u],'p.mdl'));
 K.push({nama:'tulis_sendiri',b64:b64(u),hasil:{teks:t.teks,n:t.n,nSumber:t.nSumber,blok:t.blok,sub:t.sub,atribut:t.atribut,kategori:t.kategori},galat:null});
 return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K: print(k['nama'],(k['hasil'] and (k['hasil']['n'],k['hasil']['nSumber'],k['hasil']['blok'],k['hasil']['atribut'])),k['galat'] and k['galat'][:90])
    (AKAR/'pso-rs'/'data'/'mesin'/'mdl_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
