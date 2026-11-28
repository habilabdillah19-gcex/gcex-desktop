import asyncio,os,time
from playwright.async_api import async_playwright
SPD=float(os.environ.get('SPD','1'));MARK=os.environ.get('MARK','')
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    ctx=await b.new_context(viewport={'width':1440,'height':880},record_video_dir=os.environ.get('VD','/tmp/tut/vid'),record_video_size={'width':1440,'height':880})
    t0=time.time();pg=await ctx.new_page();pg.on('dialog',lambda d:asyncio.ensure_future(d.accept()))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1500)
    await pg.evaluate("document.getElementById('mbdemo').click()");await pg.wait_for_timeout(2500)
    await pg.evaluate(f"__PS3.demo.spd({SPD})");await pg.evaluate(f"(__PS3.demo.play({os.environ.get('FROM','0')},{os.environ.get('TO','undefined')}),0)")
    mk=None
    for i in range(20000):
      await pg.wait_for_timeout(500);st=await pg.evaluate("__PS3.demo.st()")
      if MARK and mk is None and st['ti']==MARK:mk=time.time()-t0;print('MARK',mk,flush=True)
      if st['ti']!=globals().get('_lt'):globals()['_lt']=st['ti'];print('T',round(time.time()-t0,1),st['ti'],flush=True)
      if not st['on']:break
    await pg.wait_for_timeout(3000);print('END',time.time()-t0,flush=True);await ctx.close();await b.close()
asyncio.run(main())
