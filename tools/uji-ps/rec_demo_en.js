/* Rekam video demo Pit Studio berbahasa Inggris (pemilik 22 Des 2026). Keterangan & antarmuka EN berasal dari aplikasi
   (a114_demo_en.js, a113_i18n14.js); skrip ini hanya menyetel bahasa English, memutar satu bab dan memotong video.
   Pakai (Node + Playwright global, ffmpeg):
     NODE_PATH=$(npm root -g) node tools/uji-ps/rec_demo_en.js app-ps/index.html <indeks bab> <nama> <folder keluaran>
   Bab penjadwalan: 9 J · 10 K · 11 L · 12 M · 20 U, plus 16 Q (Rainbow). Persiapan awal bab ("Menyiapkan ...") dipotong. */
const {chromium}=require('playwright');const fs=require('fs'),path=require('path'),cp=require('child_process');
const [HTML,FROM,NAMA,OUT]=process.argv.slice(2);
(async()=>{const vd=path.join(OUT,'_raw_'+NAMA);fs.rmSync(vd,{recursive:true,force:true});fs.mkdirSync(vd,{recursive:true});
const b=await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
const ctx=await b.newContext({viewport:{width:1440,height:880},recordVideo:{dir:vd,size:{width:1440,height:880}}});
await ctx.addInitScript(()=>localStorage.setItem('ps_lang','en'));
const t0=Date.now(),T=()=>(Date.now()-t0)/1000;const pg=await ctx.newPage();pg.on('dialog',d=>d.accept());pg.on('pageerror',e=>console.log('ERR',e.message));
await pg.goto('file://'+path.resolve(HTML),{timeout:120000});await pg.waitForTimeout(1500);
await pg.evaluate(()=>document.getElementById('mbdemo').click());await pg.waitForTimeout(1500);
await pg.evaluate(()=>{__PS3.demo.ringkas(true);__PS3.demo.spd(1);});await pg.evaluate(a=>{void __PS3.demo.play(a,a+1);},+FROM);
let mulai=null,akhir=null,lt=null;for(let i=0;i<40000;i++){await pg.waitForTimeout(250);const st=await pg.evaluate(()=>__PS3.demo.st());
 if(st.ti!==lt){lt=st.ti;console.log('T',T().toFixed(1),lt);if(mulai===null&&lt&&!/^(Menyiapkan|Pit final cepat)/.test(lt))mulai=T()-0.6;}if(!st.on){akhir=T();break;}}
await pg.waitForTimeout(1500);await ctx.close();await b.close();
const raw=fs.readdirSync(vd).filter(f=>f.endsWith('.webm')).map(f=>path.join(vd,f))[0];const dst=path.join(OUT,NAMA+'.mp4');mulai=Math.max(0,mulai||0);
cp.execFileSync('ffmpeg',['-y','-loglevel','error','-ss',String(mulai),'-i',raw,'-t',String(akhir+1.5-mulai),'-c:v','libx264','-preset','veryfast','-crf','24','-pix_fmt','yuv420p','-r','25','-an',dst]);
console.log('HASIL',dst,(akhir-mulai).toFixed(1),'dtk');fs.rmSync(vd,{recursive:true,force:true});})();
