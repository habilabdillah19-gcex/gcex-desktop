"""Kunci jawaban berkas proyek .owproj dari HTML (tulisProyek). Data SINTETIS. Menyimpan berkas utuh (base64) + isi logis."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const b64=u=>{let s='';const a=new Uint8Array(u);for(let i=0;i<a.length;i+=8192)s+=String.fromCharCode.apply(null,a.subarray(i,i+8192));return btoa(s);};
 const awal=JSON.parse(JSON.stringify(nilai)); const reset=()=>{for(const k of Object.keys(nilai)) delete nilai[k]; Object.assign(nilai,JSON.parse(JSON.stringify(awal)));};
 const K=[];
 const F=(n,t)=>new File([t],n);
 const collar='hole id;x;y;z;depth;Nama Unik\\nA1;100;200;50;30;abc\\nA2;120.5;210;52;40;def\\n';
 const survey='hole id;depth;azimuth;dip\\nA1;0;0;-90\\nA1;30;0;-90\\nA2;0;10;-85\\nA2;40;12;-84\\n';
 const assay='hole id;from;to;au g/t;1st\\nA1;0;10;1.2;x\\nA1;10;20;;y\\nA2;0;40;0.5;z\\n';
 for(const [nama,o,dgn] of [['sintetis_hasil',{nx:20,ny:16,nz:10,rlTopo:110,rlAcuan:110,namaProyek:'Uji Proyek'},false],['dengan_berkas',{nx:12,ny:10,nz:8,rlTopo:100,rlAcuan:100,namaProyek:'Uji Berkas'},true],['tanpa_model',{nx:10,ny:10,nz:6},false]]){
   reset(); Object.assign(nilai,o);
   const bk=__pso.berkas; for(const k of Object.keys(bk)) delete bk[k];
   if(dgn){bk.collarGC={nama:'collar.csv',files:[F('collar.csv',collar)],teks:collar};bk.surveyGC={nama:'survey.csv',files:[F('survey.csv',survey)],teks:survey};bk.assayGC={nama:'assay.csv',files:[F('assay.csv',assay)],teks:assay};}
   if(nama!=='tanpa_model'){modelKotor(); await __pso.jalankan(); await new Promise(r=>{const t=setInterval(()=>{if(!document.querySelector('#bJalan').disabled){clearInterval(t);r();}},100);});}
   const u=await __pso.tulisProyek();
   K.push({nama,b64:b64(u),aplikasi:'Pit Shell Optimization'});
 }
 reset(); return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(800)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K: print(k['nama'],len(k['b64']))
    (AKAR/'pso-rs'/'data'/'mesin'/'proyek_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
