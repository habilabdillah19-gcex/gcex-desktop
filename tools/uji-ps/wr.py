import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("localStorage.removeItem('psWarna')")
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    await pg.evaluate("(()=>{document.querySelectorAll('.flw.win').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});})()")
    await pg.evaluate("__PS3.demo.cam([500828.8,9100567.3,290,520,0.3])");await pg.wait_for_timeout(1500)
    await pg.evaluate("__PS3.say.set([500700,9100480],[500950,9100650])");await pg.wait_for_timeout(2000)
    print('say awal',await pg.evaluate("__PS3.warna.say()"))
    await pg.screenshot(path='/tmp/tut/w0.png')
    # klik kotak warna baris "String desain" di panel Lapisan
    ok=await pg.evaluate("(()=>{const d=[...document.querySelectorAll('#layb .lrow')].find(d=>d.querySelector('.t')&&/^String/.test(d.querySelector('.t').textContent));if(!d)return 'tak ada baris';d.querySelector('i').click();const p=document.getElementById('uwpop');if(!p)return 'popup tidak muncul';const L=[...p.querySelectorAll('label')].map(l=>l.textContent);const e=p.querySelectorAll('input[type=color]');e[0].value='#00b050';e[0].dispatchEvent(new Event('change'));e[1].value='#ff00ff';e[1].dispatchEvent(new Event('change'));return L;})()");print('popup',ok)
    await pg.wait_for_timeout(800);print('COL',await pg.evaluate("__PS3.warna.col()"))
    # legenda sayatan: klik kotak warna permukaan pertama (topografi)
    ok2=await pg.evaluate("(()=>{const p0=document.getElementById('uwpop');if(p0)p0.remove();const c=document.querySelector('#saylg input[data-sy]');if(!c)return 'legenda sayatan kosong';const i=c.nextElementSibling;i.click();const p=document.getElementById('uwpop');if(!p)return 'popup tidak muncul';const e=p.querySelector('input[type=color]');e.value='#ff7f00';e.dispatchEvent(new Event('change'));return [c.dataset.sy,c.checked];})()");print('sayatan',ok2)
    await pg.wait_for_timeout(800);print('say akhir',await pg.evaluate("__PS3.warna.say()"),await pg.evaluate("localStorage.getItem('psWarna')"))
    await pg.evaluate("(()=>{const p=document.getElementById('uwpop');if(p)p.remove();})()")
    print('legenda DOM',await pg.evaluate("[...document.querySelectorAll('#saylg label i')].map(i=>i.style.background)"))
    cl=await pg.query_selector('#sayw');await cl.screenshot(path='/tmp/tut/w1.png');print('errs',errs[:4]);await b.close()
asyncio.run(main())
