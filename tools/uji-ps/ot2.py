import asyncio,json,base64
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    await pg.evaluate("(()=>{document.querySelectorAll('.flw.win').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});__PS3.orto.open();})()")
    await pg.set_input_files('#orf',['/tmp/tut/orto_uji.png','/tmp/tut/orto_uji.pgw']);await pg.wait_for_timeout(2500)
    await pg.evaluate("__PS3.demo.cam([500700,9100800,330,420,0.5])");await pg.wait_for_timeout(2500);await pg.screenshot(path='/tmp/tut/o4.png')
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(1500)
    u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.88)");open('/tmp/tut/ly_orto.jpg','wb').write(base64.b64decode(u.split(',')[1]))
    await pg.evaluate("document.getElementById('lytg').click()")
    async with pg.expect_download() as d:
      await pg.evaluate("document.getElementById('pjs').click()")
    f=await d.value;await f.save_as('/tmp/tut/t2.pit.json')
    j=json.load(open('/tmp/tut/t2.pit.json'));print('simpan orto',[(q['nm'],len(q['src'])) for q in j.get('orto',[])],'ukuran file MB',round(len(open('/tmp/tut/t2.pit.json').read())/1e6,2))
    await pg.evaluate("document.querySelector('#orl [data-k=del]').click()");print('hapus',await pg.evaluate("__PS3.orto.list().length"))
    await pg.set_input_files('#pjo','/tmp/tut/t2.pit.json');await pg.wait_for_timeout(6000)
    print('muat',await pg.evaluate("__PS3.orto.list().map(o=>[o.nm,o.tri,o.w,o.h])"),'errs',errs);await b.close()
asyncio.run(main())
