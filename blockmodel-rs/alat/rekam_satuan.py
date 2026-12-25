# -*- coding: utf-8 -*-
"""Kunci jawaban satuan elemen (web-src/multiel.js: elUnit elDp elF elMetU elMet elMetF) -> data/satuan/satuan_k.json.gz"""
from bm_html import buka, js, tulis

NAMA = ['AU_GC', 'AU', 'AU_GPT', 'AUGT', 'AG', 'AG_PPM', 'PT', 'PD', 'CU', 'CU_PPM', 'CU_PCT', 'CU_P', 'CUPC', 'ZN_PPM', 'ZN',
        'PB_PPM', 'PB', 'FE', 'FE_PCT', 'MN', 'NI', 'S', 'S_PCT', 'STOT', 'SCIS', 'SXS', 'C', 'AL', 'SI', 'MG', 'CA', 'SG',
        'DENSITY', 'SB_FRAC', 'AS_PPB', 'HG_PPB', 'XYZ', 'GRADE', 'KADAR', 'TEMP', 'PERC_FE', 'FE_PERC', 'X_PC',
        'cu%', 'x_g_t', 'gpt_x', '']
INF, NAN = float('inf'), float('nan')
NILAI = [0.0, -0.0, 0.05, 0.25, 0.9995, 1.0, 1.005, 9.995, 10.0, 99.95, 100.0, 12345.678, -3.25, NAN, INF]
TON = [0.0, 1.0, 1234.5, NAN]
PENGGUNA = [{}, {'CU_PPM': '%', 'AU': '', 'XYZ': 'ppb'}]

JS = """([N,V,T,P])=>{var U=BX.ui,lama=U.rptU;try{return P.map(function(p){U.rptU=p;return {rptU:p,kasus:N.map(function(a){return {
  a:a,unit:elUnit(a),metU:elMetU(a),dp:V.map(function(v){return elDp(a,v)}),f:V.map(function(v){return elF(a,v)}),
  metF:V.map(function(v){return elMetF(a,v)}),met:V.map(function(g){return T.map(function(t){return elMet(a,g,t)})})}})}})}finally{U.rptU=lama;}}"""

if __name__ == '__main__':
    with buka() as pg:
        tulis('satuan/satuan_k.json', {'nilai': NILAI, 'ton': TON, 'set': pg.evaluate('(%s)(%s)' % (JS, js([NAMA, NILAI, TON, PENGGUNA])))})
