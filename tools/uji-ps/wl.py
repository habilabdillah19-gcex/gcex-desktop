import asyncio
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page()
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()")
    await pg.evaluate("__PS3.warna.set('str:crest','#123456')")
    async with pg.expect_download() as d:
      await pg.evaluate("document.getElementById('pjs').click()")
    f=await d.value;await f.save_as('/tmp/tut/t.pit.json')
    import json;j=json.load(open('/tmp/tut/t.pit.json'));print('simpan',j.get('warna'))
    await pg.evaluate("__PS3.warna.set('str:crest','')");print('reset',await pg.evaluate("__PS3.warna.col().crest"))
    await pg.set_input_files('#pjo','/tmp/tut/t.pit.json');await pg.wait_for_timeout(4000)
    print('muat',await pg.evaluate("__PS3.warna.col().crest"));await b.close()
asyncio.run(main())
