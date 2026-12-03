#!/usr/bin/env node
// ghep-huy-hieu.mjs - ghép huy hiệu "bản cũ" (vàng/đỏ) vào góc dưới phải biểu tượng app (APP_INTEGRITY.md mục 2.6).
//
// Chạy ở repo sản phẩm, đọc huy hiệu từ chính thư mục bộ quy ước đã sync (.standards/templates/update-badge/):
//
//   npm i -D sharp@0.35.5                            # một lần, công cụ miễn phí (mục tiêu 0 đồng)
//   node .standards/templates/update-badge/ghep-huy-hieu.mjs --icon assets/icon-1024.png --ra assets/icon-update
//
// Đầu ra: <ten>-warning-<n>.png, <ten>-critical-<n>.png (n = 16..256), <ten>-warning.ico, <ten>-critical.ico; thêm --hc
// để sinh bản tương phản cao (-hc). Tái lập được: cùng đầu vào ⇒ cùng byte. Commit đầu ra vào repo sản phẩm (app
// đổi biểu tượng lúc chạy, không ghép lúc chạy).
//
// Tuỳ chọn:
//   --icon <tệp>     PNG/SVG vuông, >= 256 px (bắt buộc)
//   --ra <thư mục>   thư mục đầu ra (bắt buộc)
//   --ten <tiền tố>  tiền tố tên tệp (mặc định: tên tệp icon bỏ đuôi)
//   --ti-le <số>     tỉ lệ cạnh huy hiệu / cạnh biểu tượng ở cỡ >= 32 px, 0.38-0.45 (mặc định 0.42); cỡ 16-24 px luôn 0.5
//   --hc             sinh thêm bản tương phản cao
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, dirname, basename, extname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const KIT = dirname(fileURLToPath(import.meta.url));
const CO = [16, 20, 24, 32, 48, 64, 128, 256];
const CO_NHO = new Set([16, 20, 24]);

function thamSo(argv) {
  const a = { tiLe: 0.42, hc: false };
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i];
    if (k === '--hc') a.hc = true;
    else if (k === '--icon') a.icon = argv[++i];
    else if (k === '--ra') a.ra = argv[++i];
    else if (k === '--ten') a.ten = argv[++i];
    else if (k === '--ti-le') a.tiLe = Number(argv[++i]);
    else if (k === '-h' || k === '--help') a.help = true;
    else throw new Error(`tham số lạ: ${k}`);
  }
  return a;
}

// ICO nhúng PNG (Windows Vista+ đọc PNG ở mọi cỡ): nhỏ hơn BMP nhiều lần, không cần thư viện.
function taoIco(entries) {
  const head = Buffer.alloc(6 + 16 * entries.length);
  head.writeUInt16LE(0, 0);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(entries.length, 4);
  let off = head.length;
  entries.forEach(([n, png], i) => {
    const p = 6 + 16 * i;
    head.writeUInt8(n >= 256 ? 0 : n, p);
    head.writeUInt8(n >= 256 ? 0 : n, p + 1);
    head.writeUInt16LE(1, p + 4);
    head.writeUInt16LE(32, p + 6);
    head.writeUInt32LE(png.length, p + 8);
    head.writeUInt32LE(off, p + 12);
    off += png.length;
  });
  return Buffer.concat([head, ...entries.map(([, png]) => png)]);
}

const a = thamSo(process.argv.slice(2));
if (a.help || !a.icon || !a.ra) {
  console.error('Dùng: node ghep-huy-hieu.mjs --icon <png|svg vuông >= 256 px> --ra <thư mục> [--ten <tiền tố>] [--ti-le 0.42] [--hc]');
  process.exit(a.help ? 0 : 2);
}
if (!(a.tiLe >= 0.38 && a.tiLe <= 0.45)) {
  console.error('--ti-le phải trong 0.38-0.45 (APP_INTEGRITY.md mục 2.6)');
  process.exit(2);
}

const req = createRequire(join(process.cwd(), 'package.json'));
let sharp;
try {
  sharp = req('sharp');
} catch {
  console.error('Thiếu sharp trong repo này: npm i -D sharp@0.35.5');
  process.exit(1);
}

const iconBuf = readFileSync(resolve(a.icon));
const meta = await sharp(iconBuf).metadata();
if (meta.width !== meta.height || (meta.format !== 'svg' && meta.width < 256)) {
  console.error(`Biểu tượng phải vuông và >= 256 px (đang ${meta.width}x${meta.height})`);
  process.exit(2);
}
const ten = a.ten ?? basename(a.icon, extname(a.icon));
mkdirSync(a.ra, { recursive: true });

const svgHuyHieu = (muc, kieu) => readFileSync(join(KIT, 'svg', `badge-update-${muc}${kieu}.svg`));
const veSvg = (buf, n) => sharp(buf, { density: (72 * n) / 64 }).resize(n, n).png().toBuffer();
const veIcon = (n) =>
  meta.format === 'svg'
    ? sharp(iconBuf, { density: (72 * n) / meta.width }).resize(n, n).png().toBuffer()
    : sharp(iconBuf).resize(n, n, { kernel: 'lanczos3' }).png().toBuffer();

for (const muc of ['warning', 'critical']) {
  for (const hc of a.hc ? [false, true] : [false]) {
    const bufs = [];
    for (const n of CO) {
      const b = Math.round(n * (CO_NHO.has(n) ? 0.5 : a.tiLe));
      // Kiểu vẽ chọn theo cỡ HUY HIỆU (không theo cỡ biểu tượng): huy hiệu <= 24 px dùng bản rút gọn `-small`.
      const huyHieu = await veSvg(svgHuyHieu(muc, hc ? '-hc' : b <= 24 ? '-small' : ''), b);
      const out = await sharp(await veIcon(n))
        .composite([{ input: huyHieu, left: n - b, top: n - b }])
        .png({ compressionLevel: 9 })
        .toBuffer();
      writeFileSync(join(a.ra, `${ten}-${muc}${hc ? '-hc' : ''}-${n}.png`), out);
      bufs.push([n, out]);
    }
    writeFileSync(join(a.ra, `${ten}-${muc}${hc ? '-hc' : ''}.ico`), taoIco(bufs));
  }
}
console.log(`Đã ghép huy hiệu vào ${a.ra}/ (${a.hc ? 4 : 2} bộ x ${CO.length} cỡ + .ico)`);
