import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    S=await pg.evaluate("__PS3.rb.surf()");tp=S[0][0]
    r0=await pg.evaluate("__PS3.rb.run(%s,'ds:res',{mode:'int',step:10})"%json.dumps(tp))
    r=await pg.evaluate("__PS3.rb.run(%s,'ds:res',{mode:'cus',br:'10, 25, 50, 75'})"%json.dumps(tp))
    print('interval vp',round(r0['vp']),'kelas',len(r0['C']));print('diskret vp',round(r['vp']),[[c[0],c[1],round(c[2]),round(c[3])] for c in r['C']])
    await pg.evaluate("(()=>{document.querySelectorAll('.flw.win').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});__PS3.rb.open();document.getElementById('rbgo').click();})()");await pg.wait_for_timeout(800)
    print('baris',await pg.evaluate("[...document.querySelectorAll('#rbres tr')].slice(1).map(t=>t.children[1].textContent)"))
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,300,760,0])");await pg.wait_for_timeout(2000);await pg.screenshot(path='/tmp/tut/rbd.png')
    async with pg.expect_download() as d:
      await pg.evaluate('__PS3.rb.png()')
    dd=await d.value;await dd.save_as('/tmp/tut/rbd_export.png');print('errs',errs);await b.close()
asyncio.run(main())
