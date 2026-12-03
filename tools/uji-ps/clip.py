import asyncio,json,sys
from playwright.async_api import async_playwright
VW=int(sys.argv[1]) if len(sys.argv)>1 else 1650
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':VW,'height':910})
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(1200)
    r=await pg.evaluate("""(()=>{const R=e=>{if(!e)return null;const r=e.getBoundingClientRect();return [Math.round(r.left),Math.round(r.top),Math.round(r.right),Math.round(r.bottom)];};
      const cv=document.querySelector('canvas').parentElement;const o={vw:innerWidth,cv:R(document.querySelector('#cv')||cv),lyw:R(document.getElementById('lyw')),par:document.getElementById('lyw').parentElement.id,side:R(document.getElementById('side')),prop:R(document.querySelector('#shprop,#prop,.shprop'))};
      o.ids=[...document.querySelectorAll('body > *, #app > *, #main > *')].filter(e=>e.id).map(e=>e.id+':'+R(e).join(','));return o;})()""")
    print(json.dumps(r)[:1500]);await pg.screenshot(path='/tmp/tut/clip.png');await b.close()
asyncio.run(main())
