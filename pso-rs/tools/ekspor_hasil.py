"""Kunci jawaban ekspor (STR/DTM shell, outline, CSV blok, .mdl, wilayah) dari HTML. Data SINTETIS."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const A=a=>a?Array.from(a):null,NN=a=>a&&Array.from(a).map(v=>Number.isNaN(v)?null:v),b64=u=>{let s='';const a=new Uint8Array(u);for(let i=0;i<a.length;i+=8192)s+=String.fromCharCode.apply(null,a.subarray(i,i+8192));return btoa(s);};
 const awal=JSON.parse(JSON.stringify(nilai)); const reset=()=>{for(const k of Object.keys(nilai)) delete nilai[k]; Object.assign(nilai,JSON.parse(JSON.stringify(awal)));};
 const cap=[]; window.unduh=(n,c)=>{cap.push([n,typeof c==='string'?c:null]);}; window.tanggalSurpac=()=>'20-Dec-26';
 const K=[];
 for(const [nama,o] of [['bersarang',{nx:24,ny:18,nz:12,dx:12.5,dy:12.5,dz:10,rlTopo:120,rlAcuan:120,reliefTopo:15}],['pushback_pit',{nx:20,ny:16,nz:10,mode:'pushback',levelPola:4,modePit:'sintetis',rlLantaiPit:60,jariLantaiPit:25,rlTopo:110,rlAcuan:110,namaProyek:'Uji Proyek (A)'}]]){
   reset(); Object.assign(nilai,o); modelKotor(); await __pso.jalankan(); await new Promise(r=>{const t=setInterval(()=>{if(!document.querySelector('#bJalan').disabled){clearInterval(t);r();}},100);});
   const M=__pso.model,H=__pso.hasil; const kasus={nama,M:{nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,dy:M.dy,dz:M.dz,x0:M.x0,y0:M.y0,z0:M.z0,topo:NN(M.topo),pit:NN(M.pit),grade:A(M.grade),dens:A(M.dens)},densitas:nilai.densitas,namaProyek:nilai.namaProyek||'',
     shells:H.shell.map(s=>({label:s.label,rl:s.rl??null,mask:Array.from(s.mask).join('')})),per:[]};
   for(let pil=0;pil<H.shell.length;pil+=Math.max(1,H.shell.length-1)){ shellPilih=pil; cap.length=0;
     eksporStr(); await new Promise(r=>setTimeout(r,450)); eksporOutline(); const ol=teksOutline(pil); eksporBlok();
     const mdl=bangunMdl(M,H,pil); const mdl0=bangunMdl(M,{shell:[]},-1);
     const wil={P:[[M.x0+20,M.y0+15],[M.x0+90.5,M.y0+22.25],[M.x0+60,M.y0+80.125]],nama:'t'}; __pso.wilayah=wil; cap.push(['W',null]); const cw=[]; const u0=window.unduh; window.unduh=(n,c)=>cw.push([n,c]); eksporWilayah(); window.unduh=u0; __pso.wilayah=null;
     kasus.per.push({pil,files:cap.filter(x=>x[1]!==null).map(x=>({n:x[0],t:x[1]})),outline:{crest:ol.crest,lantai:ol.lantai,rl:ol.rl},mdl:b64(await mdl.blob.arrayBuffer()),mdlN:mdl.n,mdl0:b64(await mdl0.blob.arrayBuffer()),mdlNama:mdl.nama,wilayah:cw[0][1],wilP:wil.P});}
   K.push(kasus);}
 reset(); return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K: print(k['nama'],len(k['shells']),[(q['pil'],[f['n'] for f in q['files']],q['mdlN'],q['outline']) for q in k['per']])
    (AKAR/'pso-rs'/'data'/'mesin'/'ekspor_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
