/* Draws a figure, described once as a list of shapes, to a PNG (canvas) or a vector PDF */

export type Shape =
  | { kind: 'rect'; x: number; y: number; w: number; h: number; fill: string }
  | { kind: 'line'; x1: number; y1: number; x2: number; y2: number; stroke: string; width: number }
  | { kind: 'triangle'; points: [number, number][]; fill: string }
  | { kind: 'text'; x: number; y: number; text: string; size: number; fill: string;
      anchor?: 'start' | 'middle' | 'end'; bold?: boolean };

export interface Figure { width: number; height: number; shapes: Shape[]; }

/* Arial has the same character widths as the Helvetica that is built into PDF readers */
const font = (size: number, bold?: boolean) => `${bold ? 'bold ' : ''}${size}px Arial, Helvetica, sans-serif`;
const PNG_SCALE = 3;

export function textWidth(text: string, size: number, bold?: boolean): number {
  const context = document.createElement('canvas').getContext('2d')!;
  context.font = font(size, bold);
  return context.measureText(text).width;
}

function textStart(s: Extract<Shape, { kind: 'text' }>): number {
  if (!s.anchor || s.anchor === 'start') return s.x;
  const width = textWidth(s.text, s.size, s.bold);
  return s.anchor === 'end' ? s.x - width : s.x - width / 2;
}

export async function toPng(figure: Figure): Promise<Uint8Array> {
  const canvas = document.createElement('canvas');
  canvas.width = Math.ceil(figure.width * PNG_SCALE);
  canvas.height = Math.ceil(figure.height * PNG_SCALE);
  const c = canvas.getContext('2d')!;
  c.scale(PNG_SCALE, PNG_SCALE);
  c.fillStyle = '#ffffff';
  c.fillRect(0, 0, figure.width, figure.height);
  for (const s of figure.shapes) {
    if (s.kind === 'rect') {
      c.fillStyle = s.fill;
      c.fillRect(s.x, s.y, s.w, s.h);
    } else if (s.kind === 'line') {
      c.strokeStyle = s.stroke;
      c.lineWidth = s.width;
      c.beginPath();
      c.moveTo(s.x1, s.y1);
      c.lineTo(s.x2, s.y2);
      c.stroke();
    } else if (s.kind === 'triangle') {
      c.fillStyle = s.fill;
      c.beginPath();
      s.points.forEach(([x, y], i) => i ? c.lineTo(x, y) : c.moveTo(x, y));
      c.fill();
    } else {
      c.fillStyle = s.fill;
      c.font = font(s.size, s.bold);
      c.fillText(s.text, textStart(s), s.y);
    }
  }
  const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/png'));
  if (!blob) throw new Error('Could not create the PNG image');
  return new Uint8Array(await blob.arrayBuffer());
}

/* The built-in PDF fonts only cover Western European characters */
const PDF_CHARS: Record<string, string> = {
  '\u2013': '\x96', '\u2014': '\x97', '\u2018': '\x91', '\u2019': '\x92', '\u201c': '\x93', '\u201d': '\x94',
  'α': 'alpha', 'β': 'beta', 'γ': 'gamma', 'δ': 'delta', 'κ': 'kappa', 'λ': 'lambda',
};

function pdfText(text: string): string {
  return Array.from(text, ch => PDF_CHARS[ch] ?? (ch.charCodeAt(0) < 256 ? ch : '?'))
    .join('')
    .replace(/[\\()]/g, '\\$&');
}

function rgb(hex: string): string {
  return [1, 3, 5].map(i => (parseInt(hex.slice(i, i + 2), 16) / 255).toFixed(3)).join(' ');
}

/* One page of the same size as the figure. PDF measures y from the bottom of the page. */
export function toPdf(figure: Figure): Uint8Array {
  const n = (v: number) => v.toFixed(2);
  const y = (v: number) => n(figure.height - v);
  const ops = figure.shapes.map(s => {
    if (s.kind === 'rect') {
      return `${rgb(s.fill)} rg ${n(s.x)} ${y(s.y + s.h)} ${n(s.w)} ${n(s.h)} re f`;
    }
    if (s.kind === 'line') {
      return `${rgb(s.stroke)} RG ${s.width} w ${n(s.x1)} ${y(s.y1)} m ${n(s.x2)} ${y(s.y2)} l S`;
    }
    if (s.kind === 'triangle') {
      const path = s.points.map(([px, py], i) => `${n(px)} ${y(py)} ${i ? 'l' : 'm'}`).join(' ');
      return `${rgb(s.fill)} rg ${path} f`;
    }
    return `BT ${rgb(s.fill)} rg /${s.bold ? 'F2' : 'F1'} ${s.size} Tf ` +
      `${n(textStart(s))} ${y(s.y)} Td (${pdfText(s.text)}) Tj ET`;
  }).join('\n');

  const helvetica = (name: string) =>
    `<< /Type /Font /Subtype /Type1 /BaseFont /${name} /Encoding /WinAnsiEncoding >>`;
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
    `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${n(figure.width)} ${n(figure.height)}] ` +
      '/Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> /Contents 4 0 R >>',
    `<< /Length ${ops.length} >>\nstream\n${ops}\nendstream`,
    helvetica('Helvetica'),
    helvetica('Helvetica-Bold'),
  ];

  /* Every character is one byte, so string positions are the byte offsets PDF asks for */
  let pdf = '%PDF-1.4\n';
  const offsets = objects.map((body, i) => {
    const offset = pdf.length;
    pdf += `${i + 1} 0 obj\n${body}\nendobj\n`;
    return offset;
  });
  const xref = pdf.length;
  pdf += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n` +
    offsets.map(o => `${String(o).padStart(10, '0')} 00000 n \n`).join('') +
    `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return Uint8Array.from(pdf, ch => ch.charCodeAt(0));
}
