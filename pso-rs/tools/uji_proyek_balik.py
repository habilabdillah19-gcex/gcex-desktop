"""Berkas .owproj tulisan Rust harus terbuka di HTML (bacaProyek) dengan model & hasil utuh. Jalankan: cargo test lalu skrip ini."""
import os, sys, subprocess, tempfile, json
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
d=Path(tempfile.mkdtemp())
env=dict(os.environ,PSO_KELUAR=str(d))
subprocess.run(['cargo','test','--release','--test','proyek_paritas','proyek_identik'],cwd=AKAR/'pso-rs',env=env,check=True,capture_output=True)
JS="""async b64=>{const s=atob(b64),u=new Uint8Array(s.length);for(let i=0;i<s.length;i++)u[i]=s.charCodeAt(i);
  const inf=await __pso.bacaProyek(u); const M=__pso.model,H=__pso.hasil;
  return {aplikasi:inf.aplikasi,nama:__pso.nilai.namaProyek,model:M?{nx:M.nx,ny:M.ny,nz:M.nz,g:M.grade.length,tp:M.topo.length}:null,shell:H?H.shell.length:0,
    mask:H?H.shell[0].mask.length:0,berkas:Object.keys(__pso.berkas)};}"""
ok=True
with sync_playwright() as p:
    b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]; pg.on('pageerror',lambda e:gal.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(800)
    import base64
    for f in sorted(d.glob('*.owproj')):
        r=pg.evaluate(JS,base64.b64encode(f.read_bytes()).decode())
        print(f.name,r)
        if r['aplikasi']!='Pit Shell Optimization': ok=False
        if f.stem!='tanpa_model' and (not r['model'] or r['shell']<1 or r['mask']!=r['model']['nx']*r['model']['ny']*r['model']['nz']): ok=False
        if f.stem=='dengan_berkas' and len(r['berkas'])<3: ok=False
    if gal: print(gal); ok=False
print('LULUS' if ok else 'GAGAL'); sys.exit(0 if ok else 1)
