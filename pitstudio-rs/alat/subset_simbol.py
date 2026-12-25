"""Subset simbol DejaVu Sans untuk antarmuka (ps-app/fonts/DejaVuSans-simbol.ttf): glyph yang sudah ada + simbol di
teks antarmuka yang tidak ada di IBM Plex. Jalankan bila uji `huruf_antarmuka_lengkap` gagal: python alat/subset_simbol.py <DejaVuSans.ttf>"""
import glob, sys
from fontTools import subset
from fontTools.ttLib import TTFont

F = 'ps-app/fonts/DejaVuSans-simbol.ttf'
asal = sys.argv[1]
punya = set(TTFont(asal).getBestCmap())
plex = set.intersection(*(set(TTFont(f).getBestCmap()) for f in glob.glob('ps-app/fonts/IBMPlex*.ttf')))
u = set(TTFont(F).getBestCmap())
for f in glob.glob('ps-app/src/*.rs') + ['ps-app/src/kamus.tsv'] + glob.glob('ps-core/src/**/*.rs', recursive=True):
    for ln in open(f, encoding='utf-8'):
        u |= {ord(c) for c in ln if ord(c) > 0x7F and ord(c) not in plex}
kurang = sorted(u - punya)
if kurang:
    print('tidak ada di DejaVu Sans:', ' '.join(f'{chr(c)} U+{c:04X}' for c in kurang))
o = subset.Options()
o.layout_features = []
o.hinting = False
s = subset.Subsetter(o)
font = TTFont(asal)
s.populate(unicodes=u & punya)
s.subset(font)
font.save(F)
print(len(u & punya), 'glyph')
