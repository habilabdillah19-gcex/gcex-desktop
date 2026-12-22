"""Ekspor SKEMA (formulir parameter), KAMUS / POLA (EN) dan teks tetap dari HTML ke pso-app/data/*.json. Sumber tunggal kebenaran = HTML."""
import os, json
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""()=>{
 const sk=SKEMA.map(g=>({grup:g.grup,buka:!!g.buka,item:g.item.map(i=>{const o={};for(const k in i){const v=i[k]; if(k==='tampil') o.tampil=v.toString().replace(/^\\s*p\\s*=>\\s*/,''); else if(k==='opsiFn') o.opsiPer=Object.fromEntries(['sintetis','proyek','csv'].map(s=>[s,v({sumber:s})])); else o[k]=v;} return o;})}));
 const pola=POLA.map(([r,e])=>({src:r.source,flags:r.flags,fn:typeof e==='function'?e.toString():null,rep:typeof e==='string'?e:null}));
 return {skema:sk,kamus:KAMUS,pola};}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(600)
        r=pg.evaluate(JS); assert not gal,gal
    d=AKAR/'pso-rs'/'pso-core'/'data'
    (d/'skema.json').write_text(json.dumps(r['skema'],ensure_ascii=False,indent=0),encoding='utf-8')
    (d/'kamus.json').write_text(json.dumps(r['kamus'],ensure_ascii=False,indent=0),encoding='utf-8')
    (d/'pola.json').write_text(json.dumps(r['pola'],ensure_ascii=False,indent=0),encoding='utf-8')
    print(len(r['skema']),len(r['kamus']),len(r['pola']))

# kunci jawaban syarat tampil: 60 keadaan acak (pilihan acak dari opsi) -> daftar id terlihat menurut HTML
JS2="""()=>{const R=mulberry32(11),out=[];
 for(let n=0;n<60;n++){const p=JSON.parse(JSON.stringify(nilai));
  for(const g of SKEMA)for(const it of g.item) if(it.tipe==='pilih'){const o=it.opsiFn?it.opsiFn(p):it.opsi;p[it.id]=o[Math.floor(R()*o.length)][0];}
  const vis=[];for(const g of SKEMA)for(const it of g.item) if(!it.tampil||it.tampil(p)) vis.push(it.id);
  const pil={};for(const g of SKEMA)for(const it of g.item) if(it.tipe==='pilih') pil[it.id]=p[it.id];
  out.push({p:pil,vis});}
 return out;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); pg.goto(HTML); pg.wait_for_timeout(600)
        r=pg.evaluate(JS2)
    (AKAR/'pso-rs'/'pso-core'/'data'/'mesin'/'tampil_k.json').write_text(json.dumps(r),encoding='utf-8') if False else None
    import gzip
    (AKAR/'pso-rs'/'data'/'mesin'/'tampil_k.json.gz').write_bytes(gzip.compress(json.dumps(r,separators=(',',':')).encode(),9))
    print('tampil',len(r))
