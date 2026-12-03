import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and 'rampInward' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    print('GeoTIFF lib',await pg.evaluate("typeof GeoTIFF"))
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    await pg.evaluate("(()=>{document.querySelectorAll('.flw.win').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});__PS3.orto.open();})()")
    await pg.set_input_files('#orf',['/tmp/tut/orto_uji.png','/tmp/tut/orto_uji.pgw']);await pg.wait_for_timeout(2500)
    print('png',await pg.evaluate("document.getElementById('orw').textContent"),await pg.evaluate("__PS3.orto.list()"))
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,290,900,0.75])");await pg.wait_for_timeout(2500);await pg.screenshot(path='/tmp/tut/o1.png')
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,290,900,0])");await pg.wait_for_timeout(2000);await pg.screenshot(path='/tmp/tut/o2.png')
    await pg.evaluate("document.querySelector('#orl [data-k=del]').click()")
    await pg.set_input_files('#orf',['/tmp/tut/orto_uji_geo.tif']);await pg.wait_for_timeout(4000)
    print('tif',await pg.evaluate("document.getElementById('orw').textContent"),await pg.evaluate("__PS3.orto.list()"))
    await pg.wait_for_timeout(1500);await pg.screenshot(path='/tmp/tut/o3.png');print('errs',errs[:5]);await b.close()
asyncio.run(main())
