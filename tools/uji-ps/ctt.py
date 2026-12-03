import asyncio,json,base64
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and 'rampInward' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    S=await pg.evaluate("__PS3.ct.surf()");print(S)
    for src in [S[0][0],S[1][0]]:
      r=await pg.evaluate("__PS3.ct.run(%s,{fill:2,pts:[]})"%json.dumps(src))
      print(src,'grid',r['nx'],r['ny'],'sel',r['cell'],'ambang',r['thr'],'cekungan nyata',r['ndep'],'dangkal',r['nshal'],'alur',r['lines'])
      tot=sum(c['area'] for c in r['C'])+r['un'];print('  luas total',round(r['area']/1e4,2),'ha; jumlah catchment+lain',round(tot/1e4,2));
      for c in r['C'][:6]:print('  ',c['k'],c['nm'],round(c['area']/1e4,2),'ha RL',round(c['zlo'],1),'limpasan',round(c['vol']))
    await pg.evaluate("(()=>{document.querySelectorAll('.flw.win').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});__PS3.ct.open();document.getElementById('ctgo').click();})()");await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,300,1500,0.35])");await pg.wait_for_timeout(2500);await pg.screenshot(path='/tmp/tut/ct1.png')
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(1500)
    u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.88)");open('/tmp/tut/ct_ly.jpg','wb').write(base64.b64decode(u.split(',')[1]))
    print('errs',errs[:5]);await b.close()
asyncio.run(main())
