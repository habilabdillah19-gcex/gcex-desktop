"""Uji regresi Geo Pocket: mesh besar (DTM topografi ratusan ribu segitiga) harus tergambar di peta 2D dalam waktu wajar.
Dulu fill() satu path kanvas berisi 835 rb segitiga membuat browser macet (laporan pemilik 2 Des 2026).
Jalankan: python web-src-gp/uji/uji_mesh_besar.py   (perlu playwright + Chrome; data fiktif dibangkitkan di halaman)"""
import asyncio, os, sys, time
from pathlib import Path
from playwright.async_api import async_playwright
APP = (Path(__file__).resolve().parents[2] / 'docs' / 'geo-pocket' / 'Geo_Pocket.html').as_uri()
CHROME = os.environ.get('CHROME') or ('/usr/bin/google-chrome' if os.path.exists('/usr/bin/google-chrome') else None)
async def main():
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=CHROME, headless=True, args=['--no-sandbox'])
        pg = await b.new_page(viewport={'width': 1400, 'height': 850}); await pg.goto(APP)
        n = await pg.evaluate("""(()=>{const GC=__GC.GC,N=450,gb=new GC.GB('topo_fiktif');
          for(let j=0;j<=N;j++)for(let i=0;i<=N;i++)gb.add(10000+i*2,20000+j*2,150+10*Math.sin(i/30)*Math.cos(j/40));
          for(let j=0;j<N;j++)for(let i=0;i<N;i++){const a=j*(N+1)+i;gb.tri(a,a+1,a+N+2);gb.tri(a,a+N+2,a+N+1);}
          const g=gb.done('dtm');g.file='topo_fiktif.dtm';g.base='topo_fiktif';g.fold=null;__GC.S.geoms.unshift(g);__GC.select(g.id);__GC.M2.fit();return g.F.length/3;})()""")
        t = time.time()
        ms = await asyncio.wait_for(pg.evaluate("new Promise(r=>{const t=performance.now();__GC.M2.draw();requestAnimationFrame(()=>requestAnimationFrame(()=>r(performance.now()-t)));})"), 30)
        px = await pg.evaluate("(()=>{const c=document.getElementById('mc'),x=c.getContext('2d'),d=x.getImageData(c.width>>1,c.height>>1,1,1).data;return Array.from(d)})()")
        await b.close()
    ok = ms < 3000 and px[3] > 0 and not (px[0] > 240 and px[1] > 240 and px[2] > 235)
    print(('PASS' if ok else 'FAIL'), f'{n} segitiga tergambar dalam {ms:.0f} ms; piksel tengah {px}')
    sys.exit(0 if ok else 1)
asyncio.run(main())
