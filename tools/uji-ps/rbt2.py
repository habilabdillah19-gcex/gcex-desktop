import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880},device_scale_factor=1.25);errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    for f in ['topo_latihan.str','topo_sesudah.str']:
      await pg.set_input_files('#tpf','/tmp/tut/'+f);await pg.wait_for_timeout(4000)
    S=await pg.evaluate("__PS3.rb.surf()");print(S)
    r=await pg.evaluate(f"__PS3.rb.run({json.dumps(S[0][0])},{json.dumps(S[1][0])},{{step:1}})");print(json.dumps(r)[:700])
    await pg.evaluate("(()=>{__PS3.rb.open();document.getElementById('rbgo').click();})()");await pg.wait_for_timeout(800)
    await pg.evaluate("__PS3.demo.cam([500800,9100620,330,420,0.6])");await pg.wait_for_timeout(2500)
    async with pg.expect_download() as d:
      await pg.evaluate('__PS3.rb.png()')
    dd=await d.value;await dd.save_as('/tmp/tut/rb_export.png');print('png',dd.suggested_filename)
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(2000)
    import base64
    u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.8)");open('/tmp/tut/rb_layout.jpg','wb').write(base64.b64decode(u.split(',')[1]));print('errs',errs[:5]);await b.close()
asyncio.run(main())
