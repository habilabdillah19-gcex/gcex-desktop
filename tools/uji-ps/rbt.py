import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880},device_scale_factor=1.25);errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type=='error' and 'GL Driver' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(1000)
    S=await pg.evaluate("__PS3.rb.surf()");print(S)
    tp=[s[0] for s in S if s[0].startswith('tp:')][0]
    r=await pg.evaluate(f"__PS3.rb.run({json.dumps(tp)},'ds:res',{{step:10}})");print(json.dumps(r)[:900])
    r2=await pg.evaluate(f"__PS3.rb.run('ds:res',{json.dumps(tp)},{{step:10}})");print('swap',r2['lo'],r2['hi'],r2['vp'],r2['vn'])
    await pg.evaluate("__PS3.rb.run(%s,'ds:res',{step:10})"%json.dumps(tp))
    await pg.evaluate("(()=>{__PS3.rb.open();document.getElementById('rbgo').click();})()");await pg.wait_for_timeout(800)
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,300,1000,0.2])");await pg.wait_for_timeout(2500)
    await pg.screenshot(path='/tmp/tut/rb1.png')
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(2500)
    await pg.screenshot(path='/tmp/tut/rb2.png')
    print('errs',errs[:5]);await b.close()
asyncio.run(main())
