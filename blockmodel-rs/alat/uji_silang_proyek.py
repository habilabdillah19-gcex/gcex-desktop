"""Uji silang: folder proyek, .prj, dan .dh3d tulisan native dibuka HTML acuan; folder simpanan HTML dibuka lagi oleh native.

Jalan   : python alat/uji_silang_proyek.py   (cargo dan Playwright)
Keluar  : 0 bila semua cocok; selain itu pesan ketidakcocokannya.
"""
import base64, gzip, json, pathlib, subprocess, tempfile

from bm_html import RS, buka, js

SITE = 'Dari native é "x"\\ 😀'
ALAT = ['cargo', 'run', '--release', '--locked', '-q', '-p', 'bm-core', '--example', 'tulis_proyek', '--']

BANTU = r"""()=>{
 window.u8=function(s){var b=atob(s),u=new Uint8Array(b.length);for(var i=0;i<b.length;i++)u[i]=b.charCodeAt(i);return u;};
 window.b64=function(u){var s='';for(var i=0;i<u.length;i+=32768)s+=String.fromCharCode.apply(null,u.subarray(i,i+32768));return btoa(s);};
 window.tanya=[];window.confirm=function(q){tanya.push(q);return !/^Salin file/.test(q);};window.prompt=function(){return 'HTML';};window.alert=function(q){tanya.push(q);};
 window.sel=async function(ok,apa){for(var i=0;i<300&&!ok();i++)await new Promise(function(r){setTimeout(r,50);});if(!ok())throw new Error('waktu habis: '+apa+' D='+!!SA.D+' BX='+!!(window.BX&&BX.m)+' MD='+(window.MD&&MD.models.length)+' '+FP.err+' '+(document.getElementById('imp')||{}).innerText+' '+tanya);};
 window.lihat=function(){return {nama:SA.pname,site:SA.site,topo:SA.D.topoData.length,blok:BX.m?BX.m.n:0,model:MD.models.length};};}"""
# satu berkas per halaman segar: HTML memuat ulang halamannya sendiri bila project lain sudah terbuka
BERKAS = r"""async(A)=>{await SA.openProjFile(new File([u8(A.isi)],'n.'+A.jenis));await sel(function(){return window.SA.D&&window.BX&&BX.m&&window.MD&&MD.models.length;},A.jenis);return lihat();}"""
FOLDER = r"""async(A)=>{
 var d=await (await navigator.storage.getDirectory()).getDirectoryHandle('Silang',{create:true});
 for(var n in A.folder){var P=n.split('/'),h=d;for(var i=0;i<P.length-1;i++)h=await h.getDirectoryHandle(P[i],{create:true});
  var w=await (await h.getFileHandle(P[P.length-1],{create:true})).createWritable();await w.write(u8(A.folder[n]));await w.close();}
 await FP.openFolder(d,await FP.readText(d,FP.MAINF));
 await sel(function(){return SA.D&&FP.dataHash&&FP.lastHash&&window.MD&&MD.models.length&&!FP.busy;},'folder');
 var H=lihat();H.meta=FP.openedMeta;H.dataSama=FP.dataHash===FP.loadedDataHash;H.tanya=tanya.slice();
 SA.setSite('Balasan HTML');SA.dirty();if(!(await FP.save(true,'simpan manual')))throw new Error('HTML gagal menyimpan: '+FP.err);
 clearInterval(FP.hb);var F={};async function isi(h,p){for await(var e of h.values()){if(e.kind==='directory')await isi(e,p+e.name+'/');else F[p+e.name]=b64(new Uint8Array(await (await e.getFile()).arrayBuffer()));}}
 await isi(d,'');return {lihat:H,folder:F};}"""


def segar(pg):
    pg.reload()
    pg.wait_for_function("window.Plotly && window.SA && SA.prjOpen && document.getElementById('imp')")
    pg.evaluate(BANTU)


def tulis(d, isi):
    for n, v in isi.items():
        p = d / n
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(base64.b64decode(v))


def baca(d):
    return {p.relative_to(d).as_posix(): base64.b64encode(p.read_bytes()).decode() for p in d.rglob('*') if p.is_file()}


def native(*a):
    r = subprocess.run(ALAT + [str(x) for x in a], cwd=RS, capture_output=True, text=True, encoding='utf-8')
    if r.returncode:
        raise SystemExit('native gagal: ' + r.stderr[-1500:])
    return r.stdout.split('\n')


def sama(apa, dapat, mau):
    if dapat != mau:
        raise SystemExit(f'BEDA {apa}: {dapat!r}, seharusnya {mau!r}')


if __name__ == '__main__':
    k = json.loads(gzip.decompress((RS / 'data/proyek/folder_k.json.gz').read_bytes()))
    with tempfile.TemporaryDirectory(prefix='bm_silang_') as t:
        t = pathlib.Path(t)
        tulis(t / 'f', k['folder'])
        (t / 'a.prj').write_bytes(base64.b64decode(k['berkas']['VeinA_Simulasi.prj']))
        native('tulis', t / 'f', t / 'a.prj', t, SITE)
        L = {}
        with buka() as pg:
            for x in ('dh3d', 'prj'):
                segar(pg)
                L[x] = pg.evaluate('(%s)(%s)' % (BERKAS, js({'jenis': x, 'isi': base64.b64encode((t / ('n.' + x)).read_bytes()).decode()})))
            segar(pg)
            r = pg.evaluate('(%s)(%s)' % (FOLDER, js({'folder': baca(t / 'f')})))
        L['folder'] = r['lihat']
        for x in L:
            sama(x, {a: L[x][a] for a in ('nama', 'site', 'topo', 'model', 'blok')}, {'nama': 'VeinA_Simulasi', 'site': SITE, 'topo': 300, 'model': 1, 'blok': 59})
        L = L['folder']
        sama('meta', {a: L['meta'][a] for a in ('rev', 'savedBy', 'why')}, {'rev': 3, 'savedBy': 'Native Sátu 測', 'why': 'uji silang'})
        sama('hash data spasial', L['dataSama'], True)
        sama('pertanyaan saat membuka', L['tanya'], [])
        tulis(t / 'g', r['folder'])
        sama('folder balasan HTML', native('periksa', t / 'g')[:2], ['Balasan HTML', '4'])
    print('silang cocok: .dh3d, .prj, folder (native -> HTML), folder (HTML -> native)')
