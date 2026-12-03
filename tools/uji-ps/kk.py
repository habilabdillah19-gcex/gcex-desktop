import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880},device_scale_factor=1.25)
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(1500)
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,290,420,0.75])");await pg.wait_for_timeout(2500)
    await pg.screenshot(path='/tmp/tut/kk_pre.png');print('pre',await pg.evaluate('__PS3.kk.st()'),flush=True)
    hit=None
    for y in range(430,640,22):
      for x in range(520,780,26):
        await pg.evaluate(f"__PS3.kk.open({x},{y})");await pg.wait_for_timeout(60)
        st=await pg.evaluate("__PS3.kk.st()")
        if st['menu'] and any(i.startswith('# String') for i in st['items']):hit=(x,y,st['items'][:3]);break
        print(x,y,st['items'][:1],flush=True)
        await pg.keyboard.press('Escape')
      if hit:break
    print(hit);await pg.wait_for_timeout(500)
    if hit:
      x,y=hit[0],hit[1];x0=max(0,min(1440-776,x-330));y0=max(0,min(880-512,y-190))
      await pg.screenshot(path='/tmp/tut/kk_full.png');await pg.screenshot(path='/tmp/tut/kk.png',clip={'x':x0,'y':y0,'width':776,'height':512})
    await b.close()
asyncio.run(main())
