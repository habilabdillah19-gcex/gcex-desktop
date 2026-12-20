"""Kunci jawaban NPV / sensitivitas / CSV ringkasan dari HTML. Data SINTETIS; kapasitas, diskonto, modal divariasikan."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const A=a=>Array.from(a);
 const awal=JSON.parse(JSON.stringify(nilai)); const reset=()=>{for(const k of Object.keys(nilai)) delete nilai[k]; Object.assign(nilai,JSON.parse(JSON.stringify(awal)));};
 const cap=[]; window.unduh=(n,c)=>{cap.push([n,c]);};
 const K=[];
 const kasus=[['bersarang',{nx:24,ny:18,nz:12,rlTopo:120,rlAcuan:120,reliefTopo:15,kapTambang:2000000,kapProses:400000,diskon:10,modal:5000000}],
   ['bersarang_bawaan',{nx:20,ny:16,nz:10,rlTopo:110,rlAcuan:110}],
   ['pushback',{nx:20,ny:16,nz:10,mode:'pushback',levelPola:4,modePit:'sintetis',rlLantaiPit:60,jariLantaiPit:25,rlTopo:110,rlAcuan:110,diskon:0,kapTambang:500000,kapProses:100000}],
   ['kap_nol',{nx:16,ny:12,nz:8,rlTopo:100,rlAcuan:100,kapTambang:0,kapProses:300000,diskon:12.5,modal:123456.789}]];
 for(const [nama,o] of kasus){
   reset(); Object.assign(nilai,o); modelKotor(); await __pso.jalankan(); await new Promise(r=>{const t=setInterval(()=>{if(!document.querySelector('#bJalan').disabled){clearInterval(t);r();}},100);});
   const H=__pso.hasil; const NN=v=>Number.isFinite(v)?v:String(v);
   const shell=H.shell.map(s=>({label:s.label,harga:s.harga,st:Object.fromEntries(Object.entries(s.st).map(([k,v])=>[k,NN(v)])),bangku:{tot:A(s.bangku.tot),ore:A(s.bangku.ore),rv:A(s.bangku.rv),pc:A(s.bangku.pc),tb:A(s.bangku.tb)}}));
   const res={nama,mode:H.param.mode,satHarga:H.param.satHarga,shell,q:{kapTambang:+nilai.kapTambang,kapProses:+nilai.kapProses,diskon:+nilai.diskon,modal:+nilai.modal},npv:__pso.npv.hitung()};
   res.sens=[];
   for(const pil of [-1,0,Math.floor(H.shell.length/2)]) for(const ks of ['terbaik','terburuk']){shellPilih=pil; let el=document.querySelector('#kasusSens'); if(el) el.value=ks; const s=__pso.npv.sens(); res.sens.push({pil,kasus:ks,r:s});}
   cap.length=0; eksporRingkas(); res.csv=cap[0][1];
   K.push(res);}
 reset(); return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(800)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K: print(k['nama'],len(k['shell']),k['npv'][0] if k['npv'] else None, [(s['pil'],s['kasus'],(s['r'] or {}).get('shell')) for s in k['sens']][:2])
    (AKAR/'pso-rs'/'data'/'mesin'/'npv_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
