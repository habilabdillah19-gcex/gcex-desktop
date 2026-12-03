import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1650,'height':910});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(800)
    # kasus pemilik: jendela lebar tetap, lalu area 3D menyempit
    await pg.evaluate("(()=>{const w=document.getElementById('lyw');w.style.width='1100px';w.style.left='0px';})()");await pg.wait_for_timeout(300)
    print('lebar paksa @1650',await pg.evaluate("__PS3.fit.out()"))
    await pg.set_viewport_size({'width':1200,'height':700});await pg.wait_for_timeout(600)
    print('viewport 1200x700',await pg.evaluate("__PS3.fit.out()"),await pg.evaluate("(()=>{const r=document.getElementById('lyw').getBoundingClientRect(),p=document.getElementById('cv').getBoundingClientRect();return [Math.round(r.left),Math.round(r.right),Math.round(p.left),Math.round(p.right)];})()"))
    await pg.screenshot(path='/tmp/tut/fit1.png')
    # audit semua jendela mengambang, satu per satu
    ids=await pg.evaluate("[...document.querySelectorAll('#cv > .flw')].map(w=>w.id)");bad=[]
    for vw,vh in [(1280,700),(1650,910)]:
      await pg.set_viewport_size({'width':vw,'height':vh});await pg.wait_for_timeout(300)
      for i in ids:
        await pg.evaluate("(id=>{document.querySelectorAll('#cv > .flw').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});const w=document.getElementById(id);if(!w.classList.contains('docked'))w.style.display='block';})(%s)"%json.dumps(i));await pg.wait_for_timeout(120)
        o=await pg.evaluate("__PS3.fit.out()")
        if o:bad.append((vw,o))
    print('jendela',len(ids),ids);print('di luar area',bad);print('errs',errs);await b.close()
asyncio.run(main())
