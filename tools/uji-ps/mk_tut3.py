import re,json
from reportlab.lib.pagesizes import A4,landscape
from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer,Image,PageBreak,Table,TableStyle,KeepTogether
from reportlab.lib.styles import getSampleStyleSheet,ParagraphStyle
from reportlab.lib import colors
from reportlab.lib.units import cm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.fonts import addMapping
D='/usr/share/fonts/truetype/dejavu/'
for n,f in [('DV','DejaVuSans.ttf'),('DVB','DejaVuSans-Bold.ttf'),('DVI','DejaVuSans-Oblique.ttf')]:pdfmetrics.registerFont(TTFont(n,D+f))
addMapping('DV',0,0,'DV');addMapping('DV',1,0,'DVB');addMapping('DV',0,1,'DVI');addMapping('DV',1,1,'DVB')
ss=getSampleStyleSheet()
H0=ParagraphStyle('h0',fontName='DVB',fontSize=24,leading=30,textColor=colors.HexColor('#14203a'))
H1=ParagraphStyle('h1',fontName='DVB',fontSize=17,leading=22,textColor=colors.HexColor('#1d5fd1'),spaceAfter=6)
H2=ParagraphStyle('h2',fontName='DVB',fontSize=12.5,leading=16,textColor=colors.HexColor('#14203a'),spaceBefore=2,spaceAfter=2)
B=ParagraphStyle('b',fontName='DV',fontSize=9.6,leading=13.4)
S=ParagraphStyle('s',fontName='DV',fontSize=8.4,leading=11,textColor=colors.HexColor('#555555'))
# langkah dari skrip demo: urutan dmCap → dmShot
js=open('/home/claude/gcex-desktop/web-src-ps/a24_demo.js').read()+'\n'+open('/home/claude/gcex-desktop/web-src-ps/a28_demo2.js').read()
ev=[(m.start(),'cap',m.groups()) for m in re.finditer(r"dmCap\('([^']*)','([^']*)','((?:[^'\\]|\\.)*)'\)",js)]+[(m.start(),'shot',m.group(1)) for m in re.finditer(r"dmShot\('([A-Za-z0-9_]+)'",js)]
ev.sort();cur=None;steps=[]
for _,k,v in ev:
  if k=='cap':cur=v
  else:steps.append((v,cur))
out=[]
for nm,cap in steps:
  if nm=='D02_jalan_luar_':
    out.append(('D02_jalan_luar_lurus',('D · Jalan luar','Alinyemen lurus','Lurus: terpendek, tetapi potong / timbun bisa besar.')))
    out.append(('D02_jalan_luar_kelok',('D · Jalan luar','Alinyemen berkelok','Berkelok: mengikuti kontur, potong / timbun kecil, tikungan datar dan dilebarkan.')))
  else:out.append((nm,cap))
steps=out
import glob
LOG=[];[LOG.extend(json.load(open(f))) for f in sorted(glob.glob('/tmp/tut/dmlog_*.json'),key=lambda f:int(re.findall(r'_(\d+)\.json',f)[0]))]
_d={};[_d.__setitem__(q['nm'],q) for q in LOG];LOG=list(_d.values())
for q in LOG:q['sec']=q['sec'].replace('Turun per elevasi','Turun per bench')
M=[(q['nm'],(q['sec'],q['ti'],q['tx'])) for q in LOG if q['nm'][0]=='M'];M.sort()
steps=steps+M+[(q['nm'],(q['sec'],q['ti'],q['tx'])) for q in LOG if q['nm'][0] in 'STUVWXY']
CH={'A':'A. Persiapan & Trim Topografi','B':'B. Pit final dari garis urat','C':'C. Staging','D':'D. Jalan luar (hauling)','E':'E. Contoh desain lain: lantai bertingkat + jalan tengah','F':'F. Edit pit (Edit Otomatis)','G':'G. Edit Manual: bilah alat, Pindah titik, Kuas Dinding, Potong overcut, Trim','H':'G. Edit Manual: bilah alat, Pindah titik, Kuas Dinding, Potong overcut, Trim','I':'H. Layout peta','J':'I. Contoh desain lain: pit dua lantai segi enam + 3 mulut jalan','M':'Block model (.mdl) & laporan Grade × Tonnage desain (bagian bab A, B, C)','S':'J. Pit Schedule — blok tambang, jalur gali per fleet, hauling, desain dari face position','T':'K. Tutorial: Turun per bench & laporan Grade × Tonnage × SR','U':'L. Blok tambang: bench × strip × blok, cadangan per blok, jadwal klik blok','V':'Q. Rainbow Contour: peta warna selisih dua permukaan','W':'R. Warna garis: panel Lapisan & sayatan','X':'S. Ortofoto: foto udara di atas topografi','Y':'T. Catchment area (daerah tangkapan air)'}
def foot(c,d):
  c.saveState();c.setFont('DV',8);c.setFillColor(colors.grey);c.drawString(1.2*cm,0.7*cm,'Tutorial Pit Studio · data latihan fiktif · semua gambar diambil dari tombol ▶ Demo di aplikasi');c.drawRightString(landscape(A4)[0]-1.2*cm,0.7*cm,'hal. %d'%d.page);c.restoreState()
doc=SimpleDocTemplate('/mnt/user-data/outputs/Pit_Studio_Tutorial_Penggunaan.pdf',pagesize=landscape(A4),leftMargin=1.3*cm,rightMargin=1.3*cm,topMargin=1.0*cm,bottomMargin=1.3*cm,title='Tutorial Pit Studio — semua fitur')
st=[Spacer(1,40),Paragraph('Tutorial Pit Studio — Semua Fitur',H0),Spacer(1,8),Paragraph('Desain pit final, staging, jalan luar, lantai bertingkat, edit pit, Edit Manual, Trim Topo, Potong overcut, layout peta, contoh pit dua lantai dengan 3 mulut jalan, block model & laporan grade × tonnage, Pit Schedule, blok tambang · 30 November 2026 · Pit Studio 0.1.8 + pratinjau (bentuk pit acuan baru, jalan ke dalam)',B),Spacer(1,14)]
rows=[['Hal','Isi'],
['Data','Data latihan <b>fiktif</b> yang tertanam di Pit_Studio.html: bukit sintetis (koordinat rekaan E 500000–501600, N 9100000–9101200), satu garis urat berkelok (pit final satu mangkok, bijih block model tepat di bawahnya), dan topografi "aktual" dengan bekas galian untuk contoh overcut. Semua bab berpatokan pada pit final bab B; hanya bab I (contoh desain pit dua lantai) memakai topografi rekaan kedua (E 600000–602400, N 9200000–9202400) yang dibangkitkan dari rumus. Tidak memakai data perusahaan.'],
['Tombol ▶ Demo','Menu atas → <b>▶ Demo</b> memutar seluruh alur buku ini seperti video: kursor mengklik, angka diketik, poligon digambar, kamera berpindah. Jeda = Spasi, Stop = Esc, kecepatan 0,5× / 1× / 2×, bisa mulai dari bab tertentu (A–L); "Putar semua" memutar bab A–J, bab K dan L adalah tutorial tersendiri. <b>Setiap gambar di buku ini ditangkap langsung dari demo itu</b>, jadi hasil Demo sama dengan gambar.'],
['Tolok ukur','Semua desain di buku ini memenuhi empat tolok ukur kerapian: ujung jalan menggantung 0 · string saling silang 0 · ruas tidak dipatuhi permukaan 0 · string bergelombang / keriting 0 (lihat B07, C06, E04, J08). Sejak 19 Nov tolok ukurnya <b>ketat</b>: silang diperiksa per ruas penuh, berm negatif (toe masuk ke dalam crest) dihitung silang, dan tangga / kait kecil ±1 m serta tepi jalan ikut diperiksa bergelombang.'],
['Block model','Block model Surpac <b>.mdl</b> dibuka dari menu Impor (di awal alur). Laporan grade × tonnage memakai aturan Surpac (pusat blok) dan kelas / tujuan berformat preset GC-Ex Block Model. Block model di buku ini fiktif (dibangkitkan demo).'],
['Blok tambang','Pit Schedule berpusat pada <b>blok tambang</b> bench × strip × blok. "Kotak hitung" di dalamnya (dulu blok AOI) dibuat sistem dan tidak perlu diisi. Cara gali: Turun per bench, Klik blok, atau Jalur gali per fleet — satu mesin jadwal, satu laporan.'],
['Kotak merah','Kotak merah bernomor pada gambar menandai tombol / isian yang dipakai pada langkah itu, sesuai urutan nomornya (bab A–I). Gambar bab J–L diambil pada akhir tiap langkah, tanpa kotak merah.']]
t=Table([[Paragraph(a,B),Paragraph(b,B)] for a,b in rows],colWidths=[3.6*cm,22.6*cm]);t.setStyle(TableStyle([('GRID',(0,0),(-1,-1),0.4,colors.lightgrey),('BACKGROUND',(0,0),(-1,0),colors.HexColor('#14203a')),('TEXTCOLOR',(0,0),(-1,0),colors.white),('VALIGN',(0,0),(-1,-1),'TOP')]))
st.append(t);st.append(Spacer(1,10))
toc=[];seen=[]
for nm,cap in steps:
  c=CH[nm[0]]
  if c not in seen:seen.append(c)
st.append(Paragraph('<b>Daftar bab:</b> '+' · '.join(seen),B));st.append(PageBreak())
last=None;n=0
for nm,cap in steps:
  c=CH[nm[0]]
  if c!=last:
    if last is not None:pass
    st.append(Paragraph(c,H1));last=c
  n+=1;sec,ti,tx=cap if cap else ('','','')
  ti=ti.replace('&','&amp;');tx=tx.replace('&','&amp;').replace('\\"','"')
  img=Image('/tmp/tut/dimg6/%s.jpg'%nm,width=23.2*cm,height=23.2*cm*880/1440)
  st.append(KeepTogether([Paragraph('%d. %s'%(n,ti),H2),Paragraph(tx,B),Paragraph('Gambar %s · bab Demo: %s'%(nm,sec),S),Spacer(1,3),img]));st.append(PageBreak())
st.append(Paragraph('Ringkasan angka (data latihan)',H1))
R=[['Desain','Hasil','Kerapian'],
['Pit final satu mangkok (urat berkelok, spiral, ujung persegi; jalan ke dalam)','24 bench · ±8,89 juta m³ · lantai RL 240 · RL atas 360 · jalan ±1.176 m · 7,18 jt t ore @ 1,54 g/t, SR 0,85 BCM/t','0 / 0 / 0 / 0'],
['Staging tahap 1 (batas topo, RL bawah 330)','5 bench · ±372 rb m³ · RL 330–355 · masuk langsung dari sisi rendah','0 / 0 / 0 / 0'],
['Lantai bertingkat + jalan tengah (bench 10 m, jalan 12 %)','7 bench · ±466 rb m³ · lantai RL 350 → 290','0 / 0 / 0 / 0'],
['Contoh desain lain (bab I, tidak dipakai bab lain): pit dua lantai segi enam R 22 m (RL200, jarak 300 m) + jalan penghubung 7,637 % + simpang RL210 · spiral 12 %, jalan tiap area berdiri sendiri','6 bench · ±1,487 juta m³ · RL 200–260 · jalan 1.498 m · 3 mulut jalan di RL ±249–250 (timur laut, barat laut, tenggara)','0 / 0 / 0 / 0 (ketat)'],
['Jalan luar sambung pit · lurus / berkelok','lurus: terpendek, timbunan besar · berkelok: lebih panjang, potong/timbun kecil (angka di tabel varian, D02)','—'],
['Blok tambang 10 × 20 × 40 m di area 240 × 160 m (bab K, L) + block model fiktif','620 blok tambang (13 bench) di dalam pit final · cadangan 3.858.999 t ore @ 1,70 g/t · waste 1.761.570 BCM · SR 0,46 BCM/t','—'],
['Edit: offset crest RL 300 −10 m · push back 12 m · sump RL 235','bench di bawah dibangun ulang; push back dan sump berjalan','belum 0 pada bentuk pit baru (lihat catatan)']]
t=Table([[Paragraph(x,B) for x in r] for r in R],colWidths=[9*cm,12.4*cm,4.8*cm]);t.setStyle(TableStyle([('GRID',(0,0),(-1,-1),0.4,colors.lightgrey),('BACKGROUND',(0,0),(-1,0),colors.HexColor('#14203a')),('TEXTCOLOR',(0,0),(-1,0),colors.white),('VALIGN',(0,0),(-1,-1),'TOP')]))
st.append(t);st.append(Spacer(1,8))
st.append(Paragraph('Catatan 29 Nov 2026: bab F, G, H (Edit pit / Edit Manual) pada bentuk pit acuan baru <b>belum</b> mencapai 0 / 0 / 0 / 0 setelah push back dan potong overcut; gambar bab itu menunjukkan cara pakai alatnya, bukan hasil yang sudah rapi.',B));st.append(Spacer(1,4));st.append(Paragraph('Catatan: tolok ukur kerapian dinilai pada hasil <b>Desain baru</b> (pit final, staging, lantai bertingkat). Langkah Edit Manual (trim, potong overcut, Kuas Dinding) sengaja memotong / mengubah string, sehingga ujung lepas di sana adalah hasil yang diharapkan; rapikan dengan "Perbaiki sambungan otomatis" bila desain itu akan dipakai.',B))
doc.build(st,onFirstPage=foot,onLaterPages=foot);print(len(steps))
