import asyncio,json,base64
from playwright.async_api import async_playwright
import os
F=os.environ['TOPO']  # topografi / as-built .str milik pengguna (tidak disimpan di repo)
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.set_input_files('#tpf',F);await pg.wait_for_timeout(9000)
    S=await pg.evaluate("__PS3.ct.surf()");print(S)
    for fill in [2,0.5]:
      r=await pg.evaluate("(()=>{const t=performance.now();const r=__PS3.ct.run('tp',{fill:%s,pts:[]});r.ms=performance.now()-t;return r;})()"%fill)
      print('isi',fill,'grid',r['nx'],r['ny'],'sel',r['cell'],'ambang',r['thr'],'nyata',r['ndep'],'dangkal',r['nshal'],'alur',r['lines'],'ms',round(r['ms']))
      tot=sum(c['area'] for c in r['C'])+r['un'];print('  luas',round(r['area']/1e4,2),'ha; jumlah',round(tot/1e4,2),'lain',round(r['un']/1e4,2),'n',len(r['C']))
      for c in r['C'][:12]:print('  ',c['k'],c['nm'],round(c['area']/1e4,2),'ha RL',round(c['zlo'],1),'limpasan',round(c['vol']))
    await pg.evaluate("__PS3.ct.run('tp',{fill:2,pts:[]})")
    await pg.evaluate("(()=>{__PS3.ct.open();document.getElementById('ctgo').click();})()");await pg.wait_for_timeout(1500)
    await pg.screenshot(path='/tmp/tut/z2a.png')
    await pg.evaluate("document.getElementById('ctly').click()");await pg.wait_for_timeout(2500)
    u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.9)");open('/tmp/tut/z2_ly.jpg','wb').write(base64.b64decode(u.split(',')[1]))
    print('errs',errs[:5]);await b.close()
asyncio.run(main())
