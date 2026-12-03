import asyncio
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.rb.open()");await pg.wait_for_timeout(500)
    bb=lambda:pg.evaluate("(()=>{const r=document.getElementById('rbw').getBoundingClientRect();return [Math.round(r.left),Math.round(r.top),Math.round(r.width)];})()")
    a=await bb();x=a[0]+120;y=a[1]+12
    await pg.mouse.move(x,y);await pg.mouse.down();await pg.mouse.move(x-200,y+150,steps=8);await pg.mouse.up();await pg.wait_for_timeout(300)
    print(a,await bb(),errs)
    print(await pg.evaluate("(()=>{const w=document.getElementById('rbw');return {par:w.parentNode.id,cls:w.className,pos:getComputedStyle(w).position,btn:[...w.querySelectorAll('.flh button')].map(b=>b.className+':'+b.title)};})()"))
    await pg.evaluate("(()=>{const w=document.getElementById('rbw');const b=[...w.querySelectorAll('.flh button')].find(b=>/lepas|mengambang|Lepas/i.test(b.title));if(b)b.click();})()");await pg.wait_for_timeout(400)
    a=await bb();x=a[0]+120;y=a[1]+12
    await pg.mouse.move(x,y);await pg.mouse.down();await pg.mouse.move(x-200,y+150,steps=8);await pg.mouse.up();await pg.wait_for_timeout(300)
    print('float',a,await bb());await pg.screenshot(path='/tmp/tut/drg.png');await b.close()
asyncio.run(main())
