import asyncio
from playwright.async_api import async_playwright
import os
F=os.environ['TOPO']  # topografi / as-built .str milik pengguna (tidak disimpan di repo)
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(900)
    await pg.set_input_files('#tpf',F);await pg.wait_for_timeout(9000)
    await pg.evaluate("(()=>{__PS3.ct.open();document.getElementById('ctgo').click();})()");await pg.wait_for_timeout(1200)
    await pg.click('#cpmk');await pg.wait_for_timeout(1400);await pg.click('#cped');await pg.wait_for_timeout(600)
    nv=lambda: pg.evaluate("(()=>{let n=0;__PS3.ct.arcs().forEach(a=>n+=a.v.length-1);return n;})()")
    n0=await nv()
    # cari titik tengah arc yang tampak di layar
    cand=await pg.evaluate("""(()=>{const A=__PS3.ct.arcs();for(const a of A){if(a.v.length<8)continue;for(let k=2;k<a.v.length-2;k++){const s=__PS3.ct.scr(a.v[k]);if(s&&s[0]>320&&s[0]<1000&&s[1]>150&&s[1]<760)return {vi:a.v[k],s};}}return null;})()""")
    # 1) tombol Delete saat kursor di atas titik
    await pg.mouse.move(cand['s'][0],cand['s'][1]);await pg.wait_for_timeout(250);await pg.keyboard.press('Delete');await pg.wait_for_timeout(900)
    n1=await nv();print('Delete di atas titik: jumlah titik',n0,'->',n1)
    # 2) Shift+klik
    c2=await pg.evaluate("""(()=>{const A=__PS3.ct.arcs();for(const a of A){if(a.v.length<8)continue;for(let k=2;k<a.v.length-2;k++){const s=__PS3.ct.scr(a.v[k]);if(s&&s[0]>320&&s[0]<1000&&s[1]>150&&s[1]<760)return {vi:a.v[k],s};}}return null;})()""")
    await pg.keyboard.down('Shift');await pg.mouse.click(c2['s'][0],c2['s'][1]);await pg.keyboard.up('Shift');await pg.wait_for_timeout(900)
    n2=await nv();print('Shift+klik: jumlah titik',n1,'->',n2)
    # 3) titik simpul 3 arc tidak bisa dihapus
    j=await pg.evaluate("""(()=>{const A=__PS3.ct.arcs(),c={};A.forEach(a=>{for(const k of [a.v[0],a.v[a.v.length-1]])c[k]=(c[k]||0)+1;});
      const t=Object.keys(c).filter(k=>c[k]>=3);return t.length?+t[0]:-1;})()""")
    ok=await pg.evaluate("__PS3.ct.del(%d)"%j);print('hapus titik simpul 3 arc (harus false):',ok)
    tot=await pg.evaluate("(()=>{let s=0;document.querySelectorAll('#ctres table tr').forEach(()=>s++);return s;})()")
    sum_=await pg.evaluate("""(()=>{const t=document.querySelectorAll('#ctres table tr');return t[t.length-1].textContent;})()""")
    print('baris tabel',tot,'| jumlah:',sum_)
    print('errs',errs[:3]);await b.close()
asyncio.run(main())
