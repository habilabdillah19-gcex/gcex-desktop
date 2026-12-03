import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('error','warning') and errs.append('C '+m.text[:300]));pg.on('dialog',lambda d:(errs.append('D '+d.message[:300]),asyncio.ensure_future(d.accept())))
    async def shot(name):return None
    await pg.expose_function('__DMSHOT',shot)
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.spd(30)")
    await pg.evaluate("(()=>{__PS3.demo.play(8,10);})()")
    last=None
    for i in range(150):
      await pg.wait_for_timeout(1000);st=await pg.evaluate("__PS3.demo.st()")
      s=json.dumps(st)[:200]
      if s!=last:print(i,s,flush=True);last=s
    print(errs[-8:])
    print(await pg.evaluate("({res:!!RES,pf:RES&&RES.__pf,tp:TP.map(t=>t.nm),r:document.getElementById('res').innerText.slice(0,300)})"))
    await b.close()
asyncio.run(main())
