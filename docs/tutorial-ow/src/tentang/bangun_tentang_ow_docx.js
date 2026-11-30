// Word (.docx) "Tentang Ore Works" dari blok isi_tentang_ow.py (JSON dari bangun_tentang_ow.py).
// node bangun_tentang_ow_docx.js <isi.json>
const fs = require('fs');
const {
  Document, Packer, Paragraph, TextRun, ImageRun, Table, TableRow, TableCell, WidthType, ShadingType,
  AlignmentType, HeadingLevel, LevelFormat, BorderStyle, Footer, PageNumber, PageBreak,
} = require('docx');

const J = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const BLUE = '185FA5', GREY = '5F5E5A', LIGHT = 'E6F1FB', FONT = 'Arial';
const dxa = cm => Math.round(cm * 567);
const ent = s => s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');

// markup sebaris <b> <i> <br/> → TextRun
function runs(txt, base) {
  base = base || {};
  const out = []; let b = false, i = false;
  for (const part of String(txt).split(/(<\/?b>|<\/?i>|<br\/?>)/)) {
    if (!part) continue;
    if (part === '<b>') b = true; else if (part === '</b>') b = false;
    else if (part === '<i>') i = true; else if (part === '</i>') i = false;
    else if (/^<br/.test(part)) out.push(new TextRun({ break: 1, font: FONT }));
    else out.push(new TextRun(Object.assign({ text: ent(part), font: FONT, bold: b || base.bold, italics: i || base.italics }, base.size ? { size: base.size } : {}, base.color ? { color: base.color } : {})));
  }
  return out;
}
const para = (txt, o) => new Paragraph(Object.assign({ children: runs(txt, o && o.run), spacing: { after: 100, line: 276 } }, o && o.p));
const bd = { style: BorderStyle.SINGLE, size: 4, color: 'B4B2A9' };
const borders = { top: bd, bottom: bd, left: bd, right: bd };

function tabel(rows, wcm) {
  const w = wcm.map(dxa), tot = w.reduce((a, b) => a + b, 0);
  return new Table({
    width: { size: tot, type: WidthType.DXA }, columnWidths: w,
    rows: rows.map((r, ri) => new TableRow({
      tableHeader: ri === 0,
      children: r.map((c, ci) => new TableCell({
        borders, width: { size: w[ci], type: WidthType.DXA },
        shading: { fill: ri === 0 ? BLUE : (ri % 2 ? 'FFFFFF' : LIGHT), type: ShadingType.CLEAR, color: 'auto' },
        margins: { top: 60, bottom: 60, left: 100, right: 100 },
        children: [new Paragraph({ children: runs(c, { size: 18, bold: ri === 0, color: ri === 0 ? 'FFFFFF' : undefined }) })],
      })),
    })),
  });
}
function ukuranGambar(buf) {
  if (buf[0] === 0x89) return [buf.readUInt32BE(16), buf.readUInt32BE(20)];
  let i = 2; // JPEG
  while (i < buf.length) { if (buf[i] !== 0xFF) { i++; continue; } const m = buf[i + 1], L = buf.readUInt16BE(i + 2);
    if (m >= 0xC0 && m <= 0xC3) return [buf.readUInt16BE(i + 7), buf.readUInt16BE(i + 5)]; i += 2 + L; }
  return [800, 600];
}
function gambar(path, wcm) {
  const buf = fs.readFileSync(path), [iw, ih] = ukuranGambar(buf), w = Math.round(wcm / 2.54 * 96);
  return new Paragraph({ alignment: AlignmentType.CENTER, spacing: { before: 80, after: 80 },
    children: [new ImageRun({ type: /\.png$/i.test(path) ? 'png' : 'jpg', data: buf, transformation: { width: w, height: Math.round(w * ih / iw) },
      altText: { title: 'Gambar', description: 'Gambar dokumen Tentang Ore Works', name: 'gambar' } })] });
}

const isi = [];
for (const b of J.blok) {
  const k = b[0];
  if (k === 'cover') {
    isi.push(new Paragraph({ spacing: { before: 3200 }, children: [] }),
      new Paragraph({ heading: HeadingLevel.TITLE, alignment: AlignmentType.CENTER, children: [new TextRun({ text: 'Tentang Ore Works', font: FONT })] }),
      para('Ore Works for Desktop: ringkasan produk untuk tim teknis dan investor', { p: { alignment: AlignmentType.CENTER, spacing: { after: 400 } }, run: { size: 26, color: GREY } }),
      para('Versi aplikasi yang dijelaskan: ' + J.ver + '<br/>Penyusun: Habil Abdillah', { p: { alignment: AlignmentType.CENTER, spacing: { after: 600 } }, run: { size: 24, color: GREY } }),
      para('Dokumen ini meringkas produk. Teks lengkap ketentuan ada di legal/SYARAT_PENGGUNAAN.txt. Semua contoh dalam dokumen bersifat umum; tidak memuat data proyek nyata.', { run: { size: 18, color: GREY }, p: { alignment: AlignmentType.CENTER } }),
      new Paragraph({ children: [new PageBreak()] }));
  } else if (k === 'h1') isi.push(new Paragraph({ heading: HeadingLevel.HEADING_1, children: runs(b[1]) }));
  else if (k === 'h2') isi.push(new Paragraph({ heading: HeadingLevel.HEADING_2, children: runs(b[1]) }));
  else if (k === 'p') isi.push(para(b[1], { p: { alignment: AlignmentType.JUSTIFIED } }));
  else if (k === 'small') isi.push(para(b[1], { run: { size: 17, color: GREY } }));
  else if (k === 'ul') b[1].forEach(t => isi.push(new Paragraph({ numbering: { reference: 'titik', level: 0 }, spacing: { after: 60 }, children: runs(t) })));
  else if (k === 'table') isi.push(tabel(b[1], b[2]), new Paragraph({ spacing: { after: 60 }, children: [] }));
  else if (k === 'fig') { isi.push(gambar(b[1], b[2])); if (b[3]) isi.push(para(b[3], { p: { alignment: AlignmentType.CENTER }, run: { size: 17, color: GREY } })); }
  else if (k === 'qa') isi.push(new Paragraph({ heading: HeadingLevel.HEADING_2, children: runs('T: ' + b[1]) }), para(b[2], { p: { alignment: AlignmentType.JUSTIFIED } }));
  else if (k === 'pb') isi.push(new Paragraph({ children: [new PageBreak()] }));
}

const doc = new Document({
  creator: 'Habil Abdillah', title: 'Tentang Ore Works', description: 'Ringkasan produk Ore Works for Desktop',
  styles: {
    default: { document: { run: { font: FONT, size: 20 } } },
    paragraphStyles: [
      { id: 'Title', name: 'Title', basedOn: 'Normal', run: { font: FONT, size: 52, bold: true, color: BLUE }, paragraph: { spacing: { before: 0, after: 200 } } },
      { id: 'Heading1', name: 'Heading 1', basedOn: 'Normal', next: 'Normal', quickFormat: true, run: { font: FONT, size: 30, bold: true, color: BLUE }, paragraph: { spacing: { before: 240, after: 120 }, keepNext: true, outlineLevel: 0 } },
      { id: 'Heading2', name: 'Heading 2', basedOn: 'Normal', next: 'Normal', quickFormat: true, run: { font: FONT, size: 21, bold: true, color: '1C2733' }, paragraph: { spacing: { before: 160, after: 60 }, keepNext: true, outlineLevel: 1 } },
    ],
  },
  numbering: { config: [{ reference: 'titik', levels: [{ level: 0, format: LevelFormat.BULLET, text: '•', alignment: AlignmentType.LEFT, style: { paragraph: { indent: { left: 400, hanging: 260 } } } }] }] },
  sections: [{
    properties: { page: { size: { width: 11906, height: 16838 }, margin: { top: 1134, bottom: 1134, left: 1134, right: 1134 } } },
    footers: { default: new Footer({ children: [new Paragraph({ children: [
      new TextRun({ text: 'Tentang Ore Works · versi aplikasi ' + J.ver + ' · hak cipta Habil Abdillah 2026 · Halaman ', font: FONT, size: 15, color: GREY }),
      new TextRun({ children: [PageNumber.CURRENT], font: FONT, size: 15, color: GREY })] })] }) },
    children: isi,
  }],
});
Packer.toBuffer(doc).then(buf => { fs.writeFileSync(J.out, buf); console.log('ok', J.out); });
