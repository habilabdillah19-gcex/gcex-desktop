# -*- coding: utf-8 -*-
"""Kunci jawaban Layout & Plot PDF dan ringkasan harian -> data/lembar/lembar_k.json.gz. Isi PDF disimpan utuh (fiktif)."""
import math
from bm_html import buka, js, tulis
from rekam_flitch import AWAL, MODEL, kotak

JAM = 1766545445000  # 2025-12-24 03:04:05 UTC; halaman berjalan di zona UTC
OX, OY = 504000, 9011000

JS = """async (K)=>{var RD=Date,JAM=%d;window.Date=class extends RD{constructor(...a){if(a.length)super(...a);else super(JAM);}static now(){return JAM}};
  var b64=async function(b){if(typeof b==='string')b=new Blob([b]);var u=new Uint8Array(await b.arrayBuffer()),s='';for(var i=0;i<u.length;i++)s+=String.fromCharCode(u[i]);return btoa(s)},H=[];
  var prep=function(L){var x=[],y=[];L.forEach(function(p,i){if(i){x.push(null);y.push(null)}p.forEach(function(q){x.push(q[0]-offX);y.push(q[1]-offY)})});return {x:x,y:y}};
  for(const k of K){__ui(k.u,k.l);DG.S=JSON.parse(JSON.stringify(k.s||[]));lyApply();if(!k.s)dbAuto();var awal=__s();OV.topoF=prep(k.topo||[]);OV.pitF=prep(k.pit||[]);window.collars=k.bor||[];SA.sp={topo:{files:[{name:'topo uji.str'}]},pit:{files:[{name:'pit (v2).dxf'}]}};
    if(k.orto){ORT={m:Object.assign({},k.orto),px:Uint8Array.from({length:k.orto.w*k.orto.h*3},function(_,i){return (i*37+(i>>3)*11)&255}),cache:{}}}else ORT=null;
    var raster=[],_p=CanvasRenderingContext2D.prototype.putImageData;if(k.orto)CanvasRenderingContext2D.prototype.putImageData=function(im){var o=new Uint8Array(im.width*im.height*3);for(var i=0,j=0;i<im.data.length;i+=4){o[j++]=im.data[i];o[j++]=im.data[i+1];o[j++]=im.data[i+2]}raster.push([im.width,im.height,__f(o)]);return _p.apply(this,arguments)};
    var P=lyBuild(),h={awal:awal,raster:raster,skala:P&&P.map(function(p){return p.scale})};CanvasRenderingContext2D.prototype.putImageData=_p;
    if(P&&!k.orto)h.pdf=await b64(lyPdf(P));
    if(P&&k.orto)h.kotak=P.map(function(p){return p.ops.filter(function(o){return o.t==='img'}).map(function(o){return [o.x,o.y,o.w,o.h]})});
    var R=[],_g=gxSimpan;gxSimpan=window.gxSimpan=function(b,n){R.push([n,b])};GCO.dayCsv();gxSimpan=window.gxSimpan=_g;if(R.length)h.hari=[R[0][0],await b64(R[0][1])];
    H.push(h);}
  window.Date=RD;return H;}""" % JAM

if __name__ == '__main__':
    z = lambda i, no, col, p, **q: dict({'no': no, 'id': 's%d' % i, 'd': 'HG', 'closed': True, 'pts': [[x - OX, y - OY, 102] for x, y in p], 'col': col, 'vis': True, 'pl': {'m': 'H', 'pos': 102.75, 'thick': 1.5}, 'db': {'top': 103.5, 'bot': 102, 'zs': 102.75}}, **q)
    ling = lambda x, y, r, n: [[x + r * math.cos(2 * math.pi * i / n), y + r * math.sin(2 * math.pi * i / n)] for i in range(n)]
    tangan = [z(1, 17, '#ff1a1a', kotak(1004, 2006, 1020, 2021)), z(2, 14, '#7ee04a', kotak(1006, 2008, 1007, 2016), d='LG', dest='ROM, A'), z(3, 17, '#ff1a1a', kotak(1080, 2060, 1081, 2069), d='LG'),
              z(4, 5, '#0011ff', [[1022, 2004], [1030, 2012], [1034, 2004]], d='A,B "x"'), z(5, 17, '#ff1a1a', kotak(1005, 2007, 1019, 2020), inner=True, parent='s1', fl='Cu tinggi', fcol='#112233'),
              z(6, 5, '#0011ff', kotak(1030, 2020, 1040, 2030), d='', vis=False), {k: v for k, v in z(7, 9, '#123456', [[1000, 2000], [1003, 2002], [1009, 2001]], closed=False, d='jalan').items() if k != 'db'},
              z(8, 3, '#ffffff', ling(1040, 2030, 6, 150), d='Bukit é (x)'), z(9, 3, '#eeeeee', kotak(1040.5, 2012, 1046, 2020), d='LG')]
    padat = [z(i, 17 if i % 3 else 14, '#ff1a1a' if i % 3 else '#7ee04a', kotak(1000 + 5 * (i % 9), 2000 + 5 * (i // 9), 1004.5 + 5 * (i % 9), 2004 + 5 * (i // 9)), d=['LG', 'HG', 'MG'][i % 3]) for i in range(72)]
    TOPO = [[[990 + i * 0.01, 1990 + 30 * math.sin(i / 900) + i * 0.004] for i in range(6500)], [[900, 1900], [1200, 1900]], [[1000, 2050], [1050, 2055], [1200, 2300]]]
    PIT = [ling(1025, 2020, 40, 60) + [[1065, 2020]], ling(1025, 2020, 48, 60)]
    BOR = [['BH-01', 1010, 2010, 120, 50], ['BH-02', 1033, 2017, 120, 50], ['JAUH', 5000, 2010, 1, 1]]
    AF = [{'n': 'Cu tinggi', 'k': 'num', 'a': 'CU_PPM', 'op': '>=', 'c': 500, 'on': True, 'col': '#1177ee', 'sn': 31}]
    fl = {'fh': 1.5, 'top': 103.5}
    dasar = {'topo': [TOPO[0][::60]] + TOPO[1:], 'pit': PIT}
    L = lambda **q: dict(fl, **q)
    C = [
        dict(n='bawaan', topo=TOPO, pit=PIT, u={}, l=L()),
        dict(dasar, n='tangan', u={'af': AF, 'sgCol': 'SG'}, l=L(company='PT (Contoh) ~é\\', dept='Dept Uji', by='Ani', chk='Budi', apr='Citra', rev='3', crs='Lokal', planNo='P-9'), s=tangan, bor=BOR),
        dict(dasar, n='each', u={}, l=L(mode='each', paper='A3', orient='P', scale='250', grid='7.5', colMode='one', col='#3ddc3d', others=False, src='Sumber yang sangat panjang ' * 9), s=tangan),
        dict(dasar, n='polos', u={}, l=L(mode='one', lx=False, sum=False), s=tangan, bor=BOR),
        dict(n='plus', topo=TOPO, pit=PIT, u={'attr': 'KODE'}, l=L(gridStyle='plus', insetSrc='topo', gap=0, pos={'inset': [0.1, -0.2], 'north': [-0.3, 0.05], 'koord': [0.02, 0.01], 'legend': [0, 0.1], 'bar': [0.2, 0]},
             notes=[{'txt': 'Jalan masuk', 'x': 1010, 'y': 2015, 'ax': 1015, 'ay': 2010, 'arrow': True}, {'txt': 'tanpa panah', 'x': 1012, 'y': 2018, 'ax': 0, 'ay': 0, 'arrow': False}, {'txt': 'jauh', 'x': 0, 'y': 0, 'ax': 0, 'ay': 0, 'arrow': True}, {'txt': '', 'x': 1010, 'y': 2015}]), s=tangan),
        dict(dasar, n='edge', u={'rptEl': ['AG', 'CU_PPM', 'SXS'], 'rptElM': ''}, l=L(gridStyle='edge', paper='A2', kopX=False, drag=False, flMode='mid', title='Rencana {DATE} {ZONE} {TOP}/{BOT}', logo='TIM', gap=12), s=tangan),
        dict(n='sakelar', u={'fAttr': 'AU_GC', 'fOp': 'ge', 'fVal': '0.4'}, l=L(num=False, blk=False, pit=False, topo=False, legend=False, north=False, bar=False, inset=False, lblIn=False, tKoord=False, lblEl=False, holes=False, lw=1.2, zone='Zona 7'), s=tangan),
        dict(dasar, n='padat', u={'rptEl': ['AG', 'CU_PPM', 'SXS'], 'rptElM': '', 'af': AF}, l=L(mode='one'), s=padat),
        dict(dasar, n='padat4', u={'rptEl': [], 'rptElM': ''}, l=L(mode='one', orient='P', sel={'s1': False, 's5': True}), s=padat[:40]),
        dict(n='orto', u={}, l=L(ortho=True), s=tangan, orto={'w': 90, 'h': 70, 'e0': 995, 'n0': 2040, 'dx': 0.5, 'dy': 0.6}),
        dict(n='kosong', u={}, l=L(top=500)),
    ]
    with buka() as pg:
        pg.evaluate(AWAL)
        pg.evaluate('(%s)(%s)' % ('([k,c])=>__pakai(k,c)', js(['kasar', MODEL['kasar']])))
        h = pg.evaluate('(%s)(%s)' % (JS, js(C)))
        print([(c['n'], x.get('skala')) for c, x in zip(C, h)])
        tulis('lembar/lembar_k.json', {'jam': JAM, 'q': [dict(c, k=x) for c, x in zip(C, h)]})
