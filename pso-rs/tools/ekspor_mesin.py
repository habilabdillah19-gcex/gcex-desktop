"""Ekspor kunci jawaban mesin optimasi PSO (HTML) untuk uji paritas Rust.
Data SINTETIS (model bawaan prototipe, grid kecil). Jalankan: python pso-rs/tools/ekspor_mesin.py
Keluaran: pso-rs/data/mesin/mesin_k.json.gz  (butuh: pip install playwright)"""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
KECIL={'nx':30,'ny':24,'nz':14,'dx':10,'dy':10,'dz':10,'rlTopo':130,'rlAcuan':130,'rlLantaiPit':60,'jariLantaiPit':30}
KASUS=[
 ('bersarang_global',{}),
 ('ultimate_sektor',{'mode':'ultimate','modeLereng':'sektor','levelPola':4}),
 ('pushback',{'mode':'pushback','lebarLantai':30,'minOreLantai':2,'levelPola':4,'srMaks':10}),
 ('bersarang_pit',{'modePit':'sintetis','rf':'0.7, 1.0','satHarga':'g','harga':80}),
 ('manual_cutoff_prioritas',{'mode':'ultimate','modeCutoff':'manual','cutoff':0.4,'gabungDomain':'prioritas','srSatuan':'t'}),
]
JS="""async(o)=>{Object.assign(__pso.nilai,o); __pso.modelKotor(); await __pso.jalankan();
 await new Promise(r=>{const t=setInterval(()=>{if(!document.querySelector('#bJalan').disabled){clearInterval(t);r();}},100);});
 const M=__pso.model,h=__pso.hasil,A=a=>a?Array.from(a):null,m=a=>Array.from(a).join('');
 return {p:JSON.parse(JSON.stringify(__pso.nilai)),
  M:{nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,dy:M.dy,dz:M.dz,x0:M.x0,y0:M.y0,z0:M.z0,topo:A(M.topo),pit:A(M.pit),dens:A(M.dens),frac:A(M.frac),grade:A(M.grade)},
  H:{cutoff:h.cutoff,jmlBusur:h.jmlBusur,busur:h.busur,simpul:h.simpul,val:A(h.val),jmlSolve:h.jmlSolve??null,
     shell:h.shell.map(s=>({label:s.label,rf:s.rf,harga:s.harga,cutoff:s.cutoff,rl:s.rl??null,st:s.st,mask:m(s.mask),bangku:Object.fromEntries(Object.entries(s.bangku).map(([k,v])=>[k,A(v)]))})),
     kandidat:h.kandidat.map(c=>({rl:c.rl,komp:c.komp,sel:c.sel,st:c.st,takLayak:c.takLayak}))}};}"""
if __name__=='__main__':
    out=[]
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        for nama,o in KASUS:
            d=pg.evaluate(JS,{**KECIL,'mode':'bersarang','modeLereng':'global','levelPola':6,'modePit':'tidak','rf':'0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1','satHarga':'oz','harga':2500,'modeCutoff':'auto','gabungDomain':'maks','srSatuan':'bcmt','lebarLantai':30,'minOreLantai':2,'srMaks':10,**o})
            d['nama']=nama; out.append(d)
            print(nama,len(d['H']['shell']),'shell',d['M']['nx']*d['M']['ny']*d['M']['nz'],'blok',[round(s['st']['tot']) for s in d['H']['shell']][:4])
        assert not gal,gal
    (AKAR/'pso-rs'/'data'/'mesin'/'mesin_k.json.gz').write_bytes(gzip.compress(json.dumps(out,separators=(',',':')).encode(),9))
