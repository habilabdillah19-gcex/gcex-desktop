"""Regresi Z4: shell identik per blok dengan hasil skrip asli opt3.py (USD 3.000/oz, SR < 10 bcm/t)."""
import os
from pathlib import Path
import numpy as np, pytest

DATA = Path(os.environ.get('PITSHELL_Z4_DATA', '/__tidak_ada__'))
pytestmark = [pytest.mark.z4, pytest.mark.skipif(not (DATA / 'data_antara').is_dir() or not (DATA / 'wilayah_z4.json').is_file(), reason='PITSHELL_Z4_DATA tidak diset / tidak ada')]
ACUAN = {'ST': (285, 119), 'SSE': (205, 1357), 'BD': (225, 632), 'TG': (195, 1924)}


@pytest.mark.parametrize('sk', list(ACUAN))
def test_regresi_z4(sk):
    from z4_adapter import jalankan_z4
    terbaik, _ = jalankan_z4(DATA, sk)
    acuan = np.load(DATA / 'regresi' / f'sh3_3000_{sk}_ev1.npy')
    assert terbaik is not None
    assert (terbaik.mask == acuan).all(), f'{int((terbaik.mask != acuan).sum())} blok berbeda'
    assert round(terbaik.rl) == ACUAN[sk][0]
    assert round(terbaik.st['tot'] / 1e3) == ACUAN[sk][1]
