"""Ekstrak paket demo terpandu (#ow-demo, data bor & topografi FIKTIF) dari app-ow/index.html ke aset/demo.json.gz.

Jalankan dari oreworks-rs/:  python alat/demo_dari_html.py
"""
import base64, gzip, json, re, sys
from pathlib import Path

html = Path(sys.argv[1] if len(sys.argv) > 1 else "../app-ow/index.html").read_text(encoding="utf8")
m = re.search(r'<script[^>]*id="ow-demo"[^>]*>', html)
if not m:
    sys.exit("paket #ow-demo tidak ditemukan")
isi = html[m.end():html.index("</script>", m.end())].strip()
d = json.loads(gzip.decompress(base64.b64decode(isi)))
b = json.dumps(d, separators=(",", ":"), ensure_ascii=False).encode()
Path("aset/demo.json.gz").write_bytes(gzip.compress(b, 9))
print(f"aset/demo.json.gz: {len(d['sistem'])} sistem, {len(b):,} bait JSON")
