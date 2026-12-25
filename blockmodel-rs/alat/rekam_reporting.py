# -*- coding: utf-8 -*-
"""Kunci jawaban Reporting BM (constraint, metode tonase, pit & progres), ringkasan per RL, dan Topo x Pit -> data/reporting/*.json.gz.
Model octree, topografi, pit, DTM, wireframe, dan poligon dibuat di sini (fiktif)."""
import base64, json, math
import rekam_blok as rb
from bm_html import buka, js, tulis

rb.O = O = (305000.0, 9107000.0, 200.0)
OFF = [305040.0, 9107050.0]


def bola(cx, cy, cz, r, n=10):
    """solid tertutup: dua kutub + sabuk"""
    v = [[cx, cy, cz + r]] + [[cx + r * math.sin(math.pi * a / n) * math.cos(2 * math.pi * b / n), cy + r * math.sin(math.pi * a / n) * math.sin(2 * math.pi * b / n), cz + r * math.cos(math.pi * a / n)] for a in range(1, n) for b in range(n)] + [[cx, cy, cz - r]]
    s = lambda a, b: 1 + (a - 1) * n + b % n
    t = [[0, s(1, b), s(1, b + 1)] for b in range(n)] + [[len(v) - 1, s(n - 1, b + 1), s(n - 1, b)] for b in range(n)]
    for a in range(1, n - 1):
        for b in range(n): t += [[s(a, b), s(a + 1, b), s(a + 1, b + 1)], [s(a, b), s(a + 1, b + 1), s(a, b + 1)]]
    return v, t


def dtm(z0, d=13.0, n=11, geser=0.0):
    z = lambda i, j: z0 + 5 * math.sin(i * 0.8) + 3 * math.cos(j * 1.1)
    v = [[O[0] - 3.5 + geser + d * i, O[1] - 2.5 + d * j, z(i, j)] for i in range(n) for j in range(n)]
    k = lambda i, j: i * n + j
    t = [q for i in range(n - 1) for j in range(n - 1) for q in ([k(i, j), k(i + 1, j), k(i + 1, j + 1)], [k(i, j), k(i + 1, j + 1), k(i, j + 1)])]
    return v, t


def lingkar(cx, cy, r, n=12, ry=None):
    return [[O[0] + cx + r * math.cos(2 * math.pi * k / n), O[1] + cy + (ry or r) * math.sin(2 * math.pi * k / n)] for k in range(n)]


MUKA = [['oksidasi', 'surf'] + list(dtm(232.0)), ['badan', 'geo'] + list(bola(O[0] + 60, O[1] + 66, 228, 31.0)), ['pit_dtm', 'surf'] + list(dtm(221.0, 9.0, 9, 14.0))]
STR = [['batas.str', [1, 2, 2], [lingkar(40, 50, 25), lingkar(90, 80, 18), lingkar(20, 110, 12, 5)]], ['satu.str', [7], [lingkar(64, 64, 40, 9, 22)]]]
DG = [[3, lingkar(60, 60, 20)], [3, lingkar(95, 95, 9)], [5, lingkar(30, 30, 14)]]
AM = [lingkar(70, 40, 17), lingkar(20, 90, 11)]
# survei bulan berikutnya: topografi turun di tengah
SURVEI = [None if p is None else [p[0], p[1], p[2] - max(0.0, 14 - 0.25 * math.hypot(p[0] - O[0] - 64, p[1] - O[1] - 60))] for p in rb.topo()]

AWAL = """{var RD=Date;window.Date=class extends RD{constructor(...a){if(a.length)super(...a);else super(1766545445000);}};Date.now=function(){return 1766545445000};}
window.__al=[];window.alert=function(t){__al.push(String(t))};window.confirm=function(){return true};updatePlot=window.updatePlot=function(){};
window.__out=[];window.dgDl=dgDl=function(t,n){__out.push([n,t])};window.gxSimpan=function(t,n){__out.push([n,t]);return Promise.resolve(true)};
window.__pasang=async function(D){var u=Uint8Array.from(atob(D.mdl),function(c){return c.charCodeAt(0)}),f=new File([u],'fiktif.mdl'),H=await SA.mdlHead(f);window.__f=f;
  var m=await SA.mdlRun(f,H,{lo:null,hi:null,pit:false,topo:false,keep:H.attrs.map(function(a){return a.name})},[],[],function(){},null);
  offX=D.off[0];offY=D.off[1];BX.m=m;BX.ver++;BX.ui=bxDefUI(m);BX.sc={};BX.rpMask=null;var au=m.num.au;for(var i=0;i<m.n;i++){if(i%17===0)au[i]=-99;if(i%23===0)au[i]=NaN;}
  m.num.sb_frac=new Float32Array(m.n);m.num.cu_pct=new Float32Array(m.n);for(i=0;i<m.n;i++){m.num.sb_frac[i]=i%29===0?NaN:((i*37)%11)/10;m.num.cu_pct[i]=i%31===0?NaN:((i*53)%97)/40;}
  OV.topoF=prep(D.topo,false);OV.pitF=prep(D.pit,false);
  MD.models=D.muka.map(function(q){return {name:q[0],jenis:q[1],v:Float64Array.from(q[2].flat()),t:Uint32Array.from(q[3].flat()),nv:q[2].length,nt:q[3].length,col:'#888888',op:0.5,vis:true}});
  MD.str=D.str.map(function(q){var X=[],Y=[],Z=[];q[2].forEach(function(p){p.forEach(function(a){X.push(a[0]);Y.push(a[1]);Z.push(230)});X.push(NaN);Y.push(NaN);Z.push(NaN)});return {name:q[0],sn:q[1],x:Float64Array.from(X),y:Float64Array.from(Y),z:Float32Array.from(Z),ns:q[1].length,np:X.length,col:'#888888',lw:3,vis:true}});
  var L=function(p){return p.map(function(a){return [a[0]-offX,a[1]-offY]})};DG.S=D.dg.map(function(q,i){return {id:'d'+i,no:q[0],closed:true,pts:L(q[1])}});amD().bnd=D.am.map(function(p,i){return {id:'b'+i,on:true,pts:L(p)}});
  RP.o=null;RP.res=null;return m.n;};
window.__res=function(){var R=RP.res;return R&&JSON.parse(JSON.stringify({rows:R.rows,cuts:R.cuts,atts:R.atts,unit:R.unit,nb:R.nb,nOut:R.nOut,lab:R.lab,grp:R.grp,frac:R.frac,sg:R.sg,nPar:R.nPar,nPart:R.nPart,nSf:R.nSf}))};
window.__fnv=function(a){var h=0xcbf29ce484222325n;for(var i=0;i<a.length;i++){h^=BigInt(a[i]);h=(h*0x100000001b3n)&0xffffffffffffffffn;}return h.toString();};0"""

JS_LAPOR = """(K)=>K.map(function(k){BX.ui=bxDefUI(BX.m);Object.assign(BX.ui,k.u||{});RP.o=null;RP.res=null;__al=[];__out=[];Object.assign(rpO(),JSON.parse(JSON.stringify(k.o)));var o=JSON.parse(JSON.stringify(rpO()));
  rpRun();if(!RP.res)return {o:o,galat:__al.slice()};rpCsv();return {o:o,r:__res(),mask:__fnv(BX.rpMask),csv:__out[0]}})"""
JS_METODE = """async (K)=>{var r=[];for(const k of K){BX.ui=bxDefUI(BX.m);Object.assign(BX.ui,k.u||{});if(k.tanpa){var s=BX.m.num.sb_frac;delete BX.m.num.sb_frac;}RP.o=null;RP.res=null;RPM.res=null;__out=[];Object.assign(rpO(),JSON.parse(JSON.stringify(k.o)));RP.sec='m';
  RPM.run();while(RPM.busy)await new Promise(function(f){setTimeout(f,5)});RPM.csv();r.push({k:k,nSf:RPM.res.presisi&&RPM.res.presisi.nSf,rinci:RPM.res.rinci,csv:__out[0]});if(k.tanpa)BX.m.num.sb_frac=s;}return r;}"""
JS_PIT = """(A)=>{var q=prep(A.survei,false),P={x:[],y:[],z:[]};q.x.forEach(function(x,i){if(x===null)return;P.x.push(x);P.y.push(q.y[i]);P.z.push(q.z[i])});MD.models=MD.models.slice(0,3);RPX.keRef('survei_b.csv',P);
  return A.k.map(function(k){BX.ui=bxDefUI(BX.m);RP.o=null;RP.res=null;__out=[];Object.assign(rpO(),JSON.parse(JSON.stringify(k.o||{})));Object.assign(RPX,{ci:0,allAtt:true,pits:[],topo:'',ta:'',tb:'',res:null,msg:''},k.x);RP.sec='x';RPX.run();
    if(!RPX.res)return {k:k,galat:RPX.msg.replace(/<[^>]+>/g,'')};RPX.csv();RPX.panel();return {k:k,csv:__out[0],tabel:[...document.querySelectorAll('#rpBody table')].map(function(t){return [...t.rows].slice(1).map(function(r){return [...r.cells].map(function(c){return c.textContent.trim()})})})}})}"""
JS_RL = """async (K)=>{var r=[];SA.mdlFileLast=__f;BX.m.mdl.file='fiktif.mdl';for(const k of K){BX.ui=bxDefUI(BX.m);Object.assign(BX.ui,k.u||{});BX.bs=Object.assign({pit:false,topo:false},k.s);__out=[];var R;try{R=k.s.pit||k.s.topo?await bsStream(BX.bs,k.a,{pit:!!k.s.pit,topo:!!k.s.topo}):bsLocal(BX.bs,k.a)}catch(e){r.push({k:k,galat:e.message});continue;}
  BX.bsR=R;bsCsv();r.push({k:k,rows:R.rows,total:R.total,n:R.n_model,csv:__out[0]});}return r;}"""
JS_TP = """(K)=>{var r={gab:[]};MD.models=MD.models.slice(0,3);K.pasang.forEach(function(p){MD.models=MD.models.filter(function(m){return !m.gab});TP.cfg={t:p[0],p:p[1]};var m=TP.gabung();
  var g=TP.garis(m).map(function(g){return {nm:g.nm,c:g.c,w:g.w,op:g.op,x:g.x,y:g.y,z:g.z}});BX._tpM=null;var a=TP.mask();__out=[];TP.ekspor(m);
  r.gab.push({p:p,v:Array.from(m.v),t:Array.from(m.t),fsrc:Array.from(m.fsrc),nC:m.gab.nC,garis:g,mask:__fnv(a),n1:a.reduce(function(s,q){return s+(q&1)},0),n2:a.reduce(function(s,q){return s+(q>>1&1)},0),berkas:p[2]?__out[0]:null,z:[p[0],p[1]].map(function(k){var f=TP.zf(k);return K.titik.map(function(q){return f(q[0],q[1])})})})});
  MD.models=MD.models.filter(function(m){return !m.gab});TP.cfg={t:'',p:''};return r;}"""

if __name__ == '__main__':
    D = {'mdl': base64.b64encode(rb.mdl()).decode(), 'topo': rb.topo(), 'pit': rb.pit(), 'muka': MUKA, 'str': STR, 'dg': DG, 'am': AM, 'off': OFF}
    sx = [{'k': 'wf:0', 'side': 'below'}, {'k': 'wf:2', 'side': 'above'}]
    LAPOR = [{'o': {}}, {'o': {'surf': 'none'}}, {'o': {'surf': 'none', 'grp': 'none', 'cuts': '1;0,5 2'}}, {'o': {'surf': 'pit'}}, {'o': {'surf': 'topo', 'grp': 'cat', 'catAttr': 'alttype'}},
             {'o': {'surf': 'none', 'grp': 'cat', 'catAttr': 'alttype', 'cuts': 'x'}}, {'o': {'surf': 'none', 'sx': sx, 'bh': 2.5, 'bref': 201.25}}, {'o': {'surf': 'topo', 'sx': sx[:1], 'sfrac': True}},
             {'o': {'surf': 'pit', 'sfrac': True, 'sfN': 6, 'frac': True}}, {'o': {'surf': 'none', 'frac': True, 'atts': ['au', 'cu_pct'], 'unit': {'au': 'g/t', 'cu_pct': '%'}}},
             {'o': {'surf': 'none', 'z0': '215', 'z1': '241.3', 'bref': 260, 'bh': 5}}, {'o': {'surf': 'none', 'dom': 'cat:alttype', 'cat': {'ARG': False, 'zz': False}}}, {'o': {'surf': 'topo', 'dom': 'wf:1', 'bh': 4}},
             {'o': {'surf': 'none', 'fA': 'cu_pct', 'fOp': 'ge', 'fV': '1.2'}}, {'o': {'surf': 'none', 'fA': 'cu_pct', 'fOp': 'le', 'fV': '0.5'}}, {'o': {'surf': 'none', 'fA': 'kode', 'fOp': 'eq', 'fV': '2', 'unit': {'au': 'ppb'}}},
             {'o': {'surf': 'none', 'fA': 'kode', 'fOp': 'ge', 'fV': ''}}, {'o': {'gr': 'cu_pct', 'surf': 'none'}, 'u': {'sgCol': 'sg'}}, {'o': {'surf': 'none', 'z0': '260', 'grp': 'none'}, 'u': {'sg': 0}},
             {'o': {'surf': 'pit', 'poly': 'st:0:*', 'sx': sx[1:]}}] + [{'o': {'surf': 'none', 'poly': p, 'polyOut': l}} for p in ('st:0:*', 'st:0:2', 'st:1:*', 'dg:*', 'dg:3', 'am:*') for l in (False, True)] + [
             {'o': {'poly': 'st:9:*'}}, {'o': {'sx': [{'k': 'wf:9', 'side': 'below'}]}}, {'o': {'dom': 'wf:9'}}, {'o': {'gr': 'tidak'}}]
    PIT = [{'x': {'mode': 'pit', 'topo': 'ov:topo', 'pits': ['wf:2', 'ov:pit']}}, {'x': {'mode': 'pit', 'topo': 'wf:0', 'pits': ['ov:pit'], 'ci': 2}, 'o': {'atts': ['au', 'cu_pct'], 'unit': {'au': 'ppb', 'cu_pct': '%'}, 'poly': 'dg:*'}},
           {'x': {'mode': 'tt', 'ta': 'ov:topo', 'tb': 'wf:3'}}, {'x': {'mode': 'tt', 'ta': 'ov:topo', 'tb': 'wf:3', 'allAtt': False, 'ci': 1}, 'o': {'grp': 'cat', 'catAttr': 'alttype', 'sfrac': True}},
           {'x': {'mode': 'tt', 'ta': 'ov:topo', 'tb': 'wf:3'}, 'o': {'grp': 'none'}}, {'x': {'mode': 'tt', 'ta': 'ov:topo', 'tb': 'ov:topo'}}, {'x': {'mode': 'pit', 'topo': 'ov:topo'}}, {'x': {'mode': 'tt', 'ta': 'ov:topo'}}]
    RL = [{'s': {'bench': 5, 'ref': 200, 'cut': '', 'cutA': 'au'}, 'a': ['au']}, {'s': {'bench': 2.5, 'ref': 241.2, 'cut': '0.7', 'cutA': 'au'}, 'a': ['au', 'cu_pct'], 'u': {'sgCol': 'sg'}}, {'s': {'bench': 0, 'ref': 0, 'cut': '', 'cutA': ''}, 'a': ['au']},
          {'s': {'bench': 5, 'ref': 200, 'cut': '1', 'cutA': 'kode', 'pit': True}, 'a': ['au', 'kode']}, {'s': {'bench': 4, 'ref': 201, 'cut': '', 'cutA': '', 'topo': True}, 'a': ['au']}, {'s': {'bench': 8, 'ref': 200, 'cut': '0.4', 'cutA': 'au', 'pit': True, 'topo': True}, 'a': ['au'], 'u': {'sgCol': 'sg'}}]
    titik = [[-60 + 17.3 * i, -70 + 19.1 * j] for i in range(9) for j in range(9)]
    with buka() as pg:
        ev = lambda f, a: pg.evaluate('(%s)(%s)' % (f, js(a)))
        pg.evaluate(AWAL)
        n = ev('(D)=>__pasang(D)', D)
        tulis('reporting/lapor_k.json', {'d': dict(D, survei=SURVEI), 'n': n, 'jam': '24/12/2025, 03.04.05', 'lapor': [dict(k=k, **r) for k, r in zip(LAPOR, ev(JS_LAPOR, LAPOR))],
                                         'metode': ev(JS_METODE, [{'o': LAPOR[8]['o']}, {'o': {'surf': 'none', 'cuts': '0,1'}}, {'o': {'surf': 'none'}, 'tanpa': 1}]), 'pit': ev(JS_PIT, {'survei': SURVEI, 'k': PIT}), 'rl': ev(JS_RL, RL)})
        tulis('reporting/topopit_k.json', dict(ev(JS_TP, {'pasang': [['ov:topo', 'ov:pit', 1], ['ov:topo', 'md:pit_dtm', 0], ['md:oksidasi', 'md:pit_dtm', 0], ['md:oksidasi', 'ov:pit', 0]], 'titik': titik}), titik=titik))
