#!/usr/bin/env node
/**
 * Dây chuyền DUY NHẤT sinh bộ nhận diện Tsu Guard từ một ảnh gốc (tsumind-standards BRAND_ASSETS mục 15).
 *
 *   npm --prefix tools/brand ci            # một lần (sharp + svgo ghim phiên bản, lockfile)
 *   npm --prefix tools/brand run build     # sinh lại mọi tệp
 *   npm --prefix tools/brand run check     # CI: tệp đã commit có khớp ảnh gốc + dây chuyền không (lệch/thừa/thiếu ⇒ thoát 1)
 *
 * Cần `vtracer` 0.6.4 trên PATH: `cargo install vtracer --version 0.6.4 --locked`.
 *
 * Ảnh gốc (`assets/brand/source/logo-tsuguard.png`, 1408x768) là ô vuông bo góc nền xanh chuyển sắc, giữa là biểu
 * tượng (khiên + ổ khoá + ô cửa sổ + dải vô cực) màu trắng/xanh nhạt, dưới là chữ TSUGUARD, quanh là nền xám nhạt và
 * dấu ✦ của công cụ tạo ảnh. Các bước:
 *
 *   1. Đối chiếu SHA-256 ảnh gốc với brand.json (ảnh đổi mà cấu hình không đổi ⇒ dừng).
 *   2. Khớp nền chuyển sắc của ô bằng bình phương tối thiểu (mặt phẳng tuyến tính mỗi kênh, bỏ vùng biểu tượng + chữ)
 *      ⇒ dựng lại ô thành `linearGradient` SVG sạch, KHÔNG còn chữ.
 *   3. Tách biểu tượng: khoá màu theo nền CỤC BỘ đã khớp (không flood fill: lòng khiên, khe cửa sổ, lỗ khoá cũng là
 *      nền), alpha mềm theo khoảng cách màu, khử nhân với nền ⇒ biên không viền xanh.
 *   4. Lượng tử hoá k-means (hạt giống cố định ⇒ chạy lại ra đúng byte), mỗi bậc màu một mặt nạ CỘNG DỒN (bậc sáng
 *      đè lên bậc tối, không khe hở giữa các vùng), phóng x`traceScale` Lanczos rồi `vtracer` spline ⇒ SVG vector:
 *      sắc nét ở mọi cỡ, không vỡ điểm ảnh khi phóng to.
 *   5. Biến thể theo nền, mỗi màu ≥ 3:1 với nền (WCAG 1.4.11): `-mark.svg` (nền Tối, màu gốc), `-mark-light.svg`
 *      (nền Sáng: nét trắng đổi sang xanh của ô), `-mark-adaptive.svg` (theo prefers-color-scheme ⇒ favicon.svg).
 *   6. Icon ứng dụng = ô bo góc chuyển sắc + biểu tượng (SVG), raster hoá bằng librsvg ở ĐÚNG cỡ đích (không thu nhỏ
 *      ảnh lớn ⇒ nét nhất); `.ico` nhiều lớp PNG; web: AVIF → WebP → PNG, favicon, PWA (+ maskable), apple-touch.
 *   7. SVGO tối ưu SVG; PNG nén mức 9 + bảng màu thích ứng khi không mất chất lượng.
 */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';
import { optimize } from 'svgo';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const BRAND = path.join(ROOT, 'assets', 'brand');
const cfg = JSON.parse(fs.readFileSync(path.join(BRAND, 'brand.json'), 'utf8'));
const ID = cfg.id;

const BG_DARK = [10, 10, 10]; // bg-base Tối của lớp nền (DESIGN_SYSTEM 1.1)
const BG_LIGHT = [255, 255, 255];
const MIN_CONTRAST = 3;

// Thư mục do dây chuyền SỞ HỮU toàn bộ: --check báo cả tệp thừa.
const OWNED_DIRS = ['assets/brand/svg', 'assets/brand/app', 'assets/brand/web', 'apps/tray/public/brand', 'apps/tray/src-tauri/icons'];

// ---------- màu ----------
const hex = (c) => '#' + c.map((v) => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, '0')).join('').toUpperCase();
const lum = (c) => {
  const [r, g, b] = c.map((v) => {
    const s = Math.min(255, Math.max(0, v)) / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contrast = (a, b) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
/** Trộn dần về `toward` tới khi đạt ngưỡng tương phản với nền. */
function ensureContrast(c, bg, toward) {
  let out = c;
  for (let t = 0; t <= 1 && contrast(out, bg) < MIN_CONTRAST; t += 0.01) out = c.map((v, i) => v + (toward[i] - v) * t);
  return out;
}

// ---------- đại số nhỏ ----------
/** Giải hệ 3x3 (khử Gauss). */
function solve3(A, b) {
  const M = A.map((r, i) => [...r, b[i]]);
  for (let i = 0; i < 3; i++) {
    let p = i;
    for (let r = i + 1; r < 3; r++) if (Math.abs(M[r][i]) > Math.abs(M[p][i])) p = r;
    [M[i], M[p]] = [M[p], M[i]];
    for (let r = 0; r < 3; r++) {
      if (r === i) continue;
      const f = M[r][i] / M[i][i];
      for (let c = i; c < 4; c++) M[r][c] -= f * M[i][c];
    }
  }
  return M.map((r, i) => r[3] / r[i]);
}

// ---------- bước 1-3: đọc, khớp nền, tách biểu tượng ----------
async function analyse() {
  const srcPath = path.join(BRAND, cfg.source);
  const raw = fs.readFileSync(srcPath);
  const sha = createHash('sha256').update(raw).digest('hex');
  if (sha !== cfg.sha256) throw new Error(`SHA-256 ảnh gốc ${sha} khác brand.json (${cfg.sha256}) - ảnh gốc đổi? Đo lại toạ độ rồi sửa brand.json.`);
  const { data, info } = await sharp(raw).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const W = info.width;
  const px = (x, y) => [data[(y * W + x) * 3], data[(y * W + x) * 3 + 1], data[(y * W + x) * 3 + 2]];
  const { x: tx, y: ty, size: ts } = cfg.tile;
  const [ex, ey, ew, eh] = cfg.emblem;

  // Khớp mặt phẳng c = a + b·u + d·v (u, v ∈ [0,1] theo ô) trên điểm nền: trong ô, cách mép 24px (tránh góc bo),
  // chỉ điểm "xanh đậm" (B - R > 80, R < 90). Hai lượt: lượt 2 bỏ điểm lệch > 10 so với lượt 1 (viền khử răng cưa
  // của biểu tượng + chữ, lỗ khoá tối) ⇒ khớp vững.
  const inset = 24;
  const isBg = (c) => c[2] - c[0] > 80 && c[0] < 90;
  const fitPass = (keep) => {
    const AtA = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
    const Atb = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
    for (let y = ty + inset; y < ty + ts - inset; y++)
      for (let x = tx + inset; x < tx + ts - inset; x++) {
        const c = px(x, y);
        const u = (x - tx) / ts;
        const v = (y - ty) / ts;
        if (!isBg(c) || !keep(c, u, v)) continue;
        const f = [1, u, v];
        for (let i = 0; i < 3; i++) {
          for (let j = 0; j < 3; j++) AtA[i][j] += f[i] * f[j];
          for (let k = 0; k < 3; k++) Atb[k][i] += f[i] * c[k];
        }
      }
    return [0, 1, 2].map((k) => solve3(AtA, Atb[k])); // [kênh] = [a, b, d]
  };
  const evalAt = (co, u, v) => co.map(([a, b, d]) => a + b * u + d * v);
  const dev = (co, c, u, v) => {
    const m = evalAt(co, u, v);
    return (Math.abs(c[0] - m[0]) + Math.abs(c[1] - m[1]) + Math.abs(c[2] - m[2])) / 3;
  };
  const first = fitPass(() => true);
  const coef = fitPass((c, u, v) => dev(first, c, u, v) <= 10);
  const bgAt = (u, v) => evalAt(coef, u, v);

  // Sai số khớp (để log): trung bình |sai| trên điểm nền được giữ.
  let err = 0;
  let n = 0;
  for (let y = ty + inset; y < ty + ts - inset; y += 3)
    for (let x = tx + inset; x < tx + ts - inset; x += 3) {
      const c = px(x, y);
      const u = (x - tx) / ts;
      const v = (y - ty) / ts;
      if (!isBg(c) || dev(first, c, u, v) > 10) continue;
      err += dev(coef, c, u, v);
      n++;
    }

  // Tách biểu tượng trong vùng `emblem` theo nền cục bộ.
  const rgb = new Float32Array(ew * eh * 3);
  const alpha = new Float32Array(ew * eh);
  for (let j = 0; j < eh; j++)
    for (let i = 0; i < ew; i++) {
      const x = ex + i;
      const y = ey + j;
      const c = px(x, y);
      const bg = bgAt((x - tx) / ts, (y - ty) / ts);
      const d = Math.hypot(c[0] - bg[0], c[1] - bg[1], c[2] - bg[2]);
      const a = Math.min(1, Math.max(0, (d - 30) / 45));
      const p = j * ew + i;
      alpha[p] = a;
      for (let k = 0; k < 3; k++) rgb[p * 3 + k] = a > 0 ? Math.min(255, Math.max(0, (c[k] - (1 - a) * bg[k]) / a)) : 0;
    }
  // Khung bao biểu tượng.
  let x0 = ew, y0 = eh, x1 = -1, y1 = -1;
  for (let j = 0; j < eh; j++)
    for (let i = 0; i < ew; i++)
      if (alpha[j * ew + i] > 0.5) {
        x0 = Math.min(x0, i); x1 = Math.max(x1, i); y0 = Math.min(y0, j); y1 = Math.max(y1, j);
      }
  // Chừa 2px để nét Lanczos ở biên không bị cắt.
  x0 = Math.max(0, x0 - 2); y0 = Math.max(0, y0 - 2); x1 = Math.min(ew - 1, x1 + 2); y1 = Math.min(eh - 1, y1 + 2);
  const w = x1 - x0 + 1;
  const h = y1 - y0 + 1;
  const cr = new Float32Array(w * h * 3);
  const ca = new Float32Array(w * h);
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const s = (j + y0) * ew + (i + x0);
      const t = j * w + i;
      ca[t] = alpha[s];
      for (let k = 0; k < 3; k++) cr[t * 3 + k] = rgb[s * 3 + k];
    }
  return { sha, coef, fitErr: err / Math.max(1, n), rgb: cr, alpha: ca, W: w, H: h, origin: [ex + x0, ey + y0] };
}

// ---------- bước 4: lượng tử hoá + vector hoá ----------
function quantize({ rgb, alpha, W, H }, k) {
  const solid = [];
  for (let p = 0; p < W * H; p++) if (alpha[p] > 0.9) solid.push(p);
  let seed = 1;
  const rand = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  const at = (p) => [rgb[p * 3], rgb[p * 3 + 1], rgb[p * 3 + 2]];
  const d2 = (a, b) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2;
  // k-means++ hạt giống cố định: tâm đầu xa nhau ⇒ ổn định giữa các lần chạy.
  let C = [at(solid[Math.floor(rand() * solid.length)])];
  while (C.length < k) {
    let best = solid[0];
    let bd = -1;
    for (let s = 0; s < solid.length; s += 7) {
      const c = at(solid[s]);
      const dm = Math.min(...C.map((cc) => d2(c, cc)));
      if (dm > bd) { bd = dm; best = solid[s]; }
    }
    C.push(at(best));
  }
  const nearest = (c) => C.reduce((b, cc, i) => (d2(c, cc) < d2(c, C[b]) ? i : b), 0);
  for (let it = 0; it < 40; it++) {
    const sum = C.map(() => [0, 0, 0, 0]);
    for (const p of solid) {
      const c = at(p);
      const s = sum[nearest(c)];
      s[0] += c[0]; s[1] += c[1]; s[2] += c[2]; s[3]++;
    }
    C = C.map((c, i) => (sum[i][3] ? sum[i].slice(0, 3).map((v) => v / sum[i][3]) : c));
  }
  // Xếp bậc theo độ sáng tăng dần: bậc 0 tối nhất (vẽ dưới cùng, phủ toàn biểu tượng).
  const order = C.map((c, i) => i).sort((a, b) => lum(C[a]) - lum(C[b]));
  const rank = new Uint8Array(k);
  order.forEach((ci, r) => (rank[ci] = r));
  const label = new Uint8Array(W * H);
  for (let p = 0; p < W * H; p++) label[p] = rank[nearest(at(p))];
  return { palette: order.map((i) => C[i]), label };
}

const VTRACER_ARGS = ['--colormode', 'bw', '--mode', 'spline', '--filter_speckle', '8', '--corner_threshold', '70',
  '--segment_length', '6', '--splice_threshold', '45', '--path_precision', '2'];

async function trace(mask, w, h, scale, smooth) {
  const g = Buffer.alloc(w * h);
  for (let i = 0; i < w * h; i++) g[i] = 255 - Math.round(mask[i] * 255);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'tsuguard-brand-'));
  try {
    const png = path.join(tmp, 'm.png');
    const svg = path.join(tmp, 'm.svg');
    await sharp(g, { raw: { width: w, height: h, channels: 1 } })
      .resize(w * scale, h * scale, { kernel: 'lanczos3' })
      .blur(smooth * scale) // làm mượt bậc thang điểm ảnh (và ranh giới bậc màu) trước khi cắt ngưỡng
      .threshold(128)
      .png()
      .toFile(png);
    execFileSync('vtracer', ['--input', png, '--output', svg, ...VTRACER_ARGS]);
    const out = fs.readFileSync(svg, 'utf8');
    return [...out.matchAll(/<path\b[^>]*>/g)].map((m) => {
      const d = /\bd="([^"]+)"/.exec(m[0])[1].trim();
      const tr = /transform="translate\(([^)]+)\)"/.exec(m[0]);
      return { d, tr: tr ? tr[1] : null };
    });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

async function vectorise(img) {
  const { palette, label } = quantize(img, cfg.colors);
  const { alpha, W, H } = img;
  // Bậc tối nhất là BÓNG ĐỔ quanh nét (tối hơn hẳn nét sáng) ⇒ bỏ: trên nền Tối nó thành quầng bẩn, trên nền Sáng
  // thành viền đậm. `shadowLum` trong brand.json: ngưỡng độ sáng tương đối dưới đó một bậc bị coi là bóng.
  const first = palette.findIndex((c) => lum(c) >= (cfg.shadowLum ?? 0));
  const layers = [];
  for (let r = Math.max(0, first); r < palette.length; r++) {
    const m = new Float32Array(W * H);
    let n = 0;
    for (let p = 0; p < W * H; p++) {
      // Mặt nạ bậc r = điểm có bậc ≥ r ⇒ lồng nhau: bậc sáng đè bậc tối, không khe hở giữa các vùng.
      m[p] = label[p] >= r ? alpha[p] : 0;
      if (m[p] > 0.5) n++;
    }
    if (n < 30) continue;
    // Viền ngoài giữ sắc (smooth nhỏ); ranh giới giữa các bậc màu bên trong là chuyển sắc mềm ở ảnh gốc ⇒ làm mượt
    // mạnh hơn để thành đường cong gọn thay vì răng cưa "giấy xé".
    const smooth = layers.length === 0 ? cfg.smooth.outline : cfg.smooth.tones;
    layers.push({ color: palette[r], paths: await trace(m, W, H, cfg.traceScale, smooth) });
  }
  return { layers, vw: W * cfg.traceScale, vh: H * cfg.traceScale };
}

// ---------- SVG ----------
const pathsXml = (layers, fills) =>
  layers
    .map((l, i) => l.paths.map((p) => `<path fill="${fills[i]}"${p.tr ? ` transform="translate(${p.tr})"` : ''} d="${p.d}"/>`).join(''))
    .join('');

const minify = (svg) =>
  optimize(svg, {
    multipass: true,
    floatPrecision: 1,
    plugins: ['preset-default'],
  }).data;

/** Biểu tượng nền trong suốt, viewBox vuông (căn giữa) để dùng như icon. */
function markSvg(mark, fills, title) {
  const s = Math.max(mark.vw, mark.vh);
  const dx = (s - mark.vw) / 2;
  const dy = (s - mark.vh) / 2;
  return minify(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${s} ${s}" role="img"><title>${title}</title>` +
      `<g transform="translate(${dx} ${dy})">${pathsXml(mark.layers, fills)}</g></svg>`,
  );
}

function adaptive(darkSvg, lightSvg) {
  const inner = (s) => s.replace(/^<svg[^>]*>/, '').replace(/<\/svg>$/, '').replace(/<title>[^<]*<\/title>/, '');
  const open = /^<svg[^>]*>/.exec(darkSvg)[0];
  const title = /<title>[^<]*<\/title>/.exec(darkSvg)?.[0] ?? '';
  return (
    open + title +
    '<style>.l{display:none}@media (prefers-color-scheme:light){.d{display:none}.l{display:inline}}</style>' +
    `<g class="d">${inner(darkSvg)}</g><g class="l">${inner(lightSvg)}</g></svg>`
  );
}

/**
 * Ô ứng dụng: nền chuyển sắc dựng lại từ mặt phẳng đã khớp + biểu tượng màu gốc.
 * `shape`: 'rounded' (bo góc như ảnh gốc, góc trong suốt) | 'square' (tràn viền - apple-touch, maskable: nền tảng tự bo).
 */
function tileSvg(mark, fit, { shape, scale, size }) {
  const S = 1024;
  // Hướng chuyển sắc = gradient độ sáng của mặt phẳng; hai đầu là hai góc cực trị của ô.
  const L = [0.2126, 0.7152, 0.0722];
  const gu = fit.coef.reduce((s, c, k) => s + L[k] * c[1], 0);
  const gv = fit.coef.reduce((s, c, k) => s + L[k] * c[2], 0);
  const n = Math.hypot(gu, gv) || 1;
  const [du, dv] = [gu / n, gv / n];
  // Chiếu 4 góc lên hướng (du, dv) ⇒ đoạn [tmin, tmax] phủ trọn ô.
  const proj = [[0, 0], [1, 0], [0, 1], [1, 1]].map(([u, v]) => u * du + v * dv);
  const tmin = Math.min(...proj);
  const tmax = Math.max(...proj);
  const c0 = [0.5 + (tmin - (0.5 * du + 0.5 * dv)) * du, 0.5 + (tmin - (0.5 * du + 0.5 * dv)) * dv];
  const c1 = [0.5 + (tmax - (0.5 * du + 0.5 * dv)) * du, 0.5 + (tmax - (0.5 * du + 0.5 * dv)) * dv];
  const at = ([u, v]) => hex(fit.coef.map(([a, b, d]) => a + b * u + d * v));
  const ms = scale * S;
  const k = ms / Math.max(mark.vw, mark.vh);
  const mx = (S - mark.vw * k) / 2;
  const my = (S - mark.vh * k) / 2;
  const r = shape === 'rounded' ? cfg.tile.radius * S : 0;
  const fills = mark.layers.map((l) => hex(l.color));
  return minify(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${S} ${S}"${size ? ` width="${size}" height="${size}"` : ''}>` +
      `<defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${c0[0] * S}" y1="${c0[1] * S}" x2="${c1[0] * S}" y2="${c1[1] * S}">` +
      `<stop offset="0" stop-color="${at(c0)}"/><stop offset="1" stop-color="${at(c1)}"/></linearGradient></defs>` +
      `<rect width="${S}" height="${S}" rx="${r}" fill="url(#g)"/>` +
      `<g transform="translate(${mx} ${my}) scale(${k})">${pathsXml(mark.layers, fills)}</g></svg>`,
  );
}

// ---------- raster ----------
const withSize = (svg, size) => svg.replace(/^<svg /, `<svg width="${size}" height="${size}" `);
async function rasterPng(svg, size) {
  let img = sharp(Buffer.from(withSize(svg, size)), { density: 72 });
  if (size <= 48) img = img.sharpen({ sigma: 0.5 }); // cỡ nhỏ: làm nét nhẹ
  return img.png({ compressionLevel: 9, adaptiveFiltering: true }).toBuffer();
}
const rasterWebp = (svg, size) => sharp(Buffer.from(withSize(svg, size))).webp({ quality: 92, alphaQuality: 100, effort: 6 }).toBuffer();
const rasterAvif = (svg, size) => sharp(Buffer.from(withSize(svg, size))).avif({ quality: 70, effort: 7 }).toBuffer();

/** ICO nhiều lớp, mỗi lớp là PNG (Windows Vista+; trình duyệt). */
function ico(pngs) {
  const head = Buffer.alloc(6 + 16 * pngs.length);
  head.writeUInt16LE(0, 0);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pngs.length, 4);
  let off = head.length;
  pngs.forEach(({ size, buf }, i) => {
    const e = 6 + 16 * i;
    head.writeUInt8(size >= 256 ? 0 : size, e);
    head.writeUInt8(size >= 256 ? 0 : size, e + 1);
    head.writeUInt8(0, e + 2);
    head.writeUInt8(0, e + 3);
    head.writeUInt16LE(1, e + 4);
    head.writeUInt16LE(32, e + 6);
    head.writeUInt32LE(buf.length, e + 8);
    head.writeUInt32LE(off, e + 12);
    off += buf.length;
  });
  return Buffer.concat([head, ...pngs.map((p) => p.buf)]);
}

// BMP 24-bit không nén (NSIS/MUI2 chỉ nhận BMP cho header/sidebar). `rgb` = Buffer RGB liền hàng, trên xuống dưới.
function bmp24(rgb, w, h) {
  const row = Math.ceil((w * 3) / 4) * 4;
  const head = Buffer.alloc(54);
  head.write('BM', 0, 'ascii');
  head.writeUInt32LE(54 + row * h, 2);
  head.writeUInt32LE(54, 10);
  head.writeUInt32LE(40, 14);
  head.writeInt32LE(w, 18);
  head.writeInt32LE(h, 22);
  head.writeUInt16LE(1, 26);
  head.writeUInt16LE(24, 28);
  head.writeUInt32LE(row * h, 34);
  head.writeInt32LE(2835, 38);
  head.writeInt32LE(2835, 42);
  const body = Buffer.alloc(row * h);
  for (let y = 0; y < h; y++) {
    const dst = (h - 1 - y) * row;
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 3;
      body[dst + x * 3] = rgb[i + 2];
      body[dst + x * 3 + 1] = rgb[i + 1];
      body[dst + x * 3 + 2] = rgb[i];
    }
  }
  return Buffer.concat([head, body]);
}

// Ảnh bộ cài: nền + biểu tượng (không chữ - tên sản phẩm do bộ cài vẽ bằng chữ hệ thống), raster đúng cỡ đích.
async function installerBmp(w, h, bgXml, mark, fills, { size, x, y }) {
  const k = size / Math.max(mark.vw, mark.vh);
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${bgXml}` +
    `<g transform="translate(${x + (size - mark.vw * k) / 2} ${y + (size - mark.vh * k) / 2}) scale(${k})">${pathsXml(mark.layers, fills)}</g></svg>`;
  const { data } = await sharp(Buffer.from(svg), { density: 72 })
    .flatten({ background: '#FFFFFF' })
    .removeAlpha()
    .raw()
    .toBuffer({ resolveWithObject: true });
  return bmp24(data, w, h);
}

// ---------- dựng toàn bộ ----------
async function build() {
  const fit = await analyse();
  const mark = await vectorise(fit);
  const out = new Map();
  const put = (rel, data) => out.set(rel, Buffer.isBuffer(data) ? data : Buffer.from(data));

  // Biến thể theo nền.
  const tileMid = fit.coef.map(([a, b, d]) => a + b * 0.5 + d * 0.5);
  const tileDeep = fit.coef.map(([a, b, d]) => a + b * 0.85 + d * 0.85);
  const darkFills = mark.layers.map((l) => hex(ensureContrast(l.color, BG_DARK, BG_LIGHT)));
  // Nền Sáng: bậc sáng nhất (nét trắng) ⇒ xanh đậm của ô; các bậc dưới ⇒ xanh giữa ô, vẫn ≥ 3:1 với trắng.
  const lightFills = mark.layers.map((l, i) =>
    hex(ensureContrast(i === mark.layers.length - 1 ? tileDeep : tileMid, BG_LIGHT, [0, 0, 0])),
  );
  const title = cfg.name;
  const dark = markSvg(mark, darkFills, title);
  const light = markSvg(mark, lightFills, title);
  const adapt = adaptive(dark, light);
  put(`assets/brand/svg/${ID}-mark.svg`, dark);
  put(`assets/brand/svg/${ID}-mark-light.svg`, light);
  put(`assets/brand/svg/${ID}-mark-adaptive.svg`, adapt);

  const appSvg = tileSvg(mark, fit, { shape: 'rounded', scale: cfg.markScale.app });
  const squareSvg = tileSvg(mark, fit, { shape: 'square', scale: cfg.markScale.touch });
  const maskSvg = tileSvg(mark, fit, { shape: 'square', scale: cfg.markScale.maskable });
  put(`assets/brand/svg/${ID}-app-icon.svg`, appSvg);
  put(`assets/brand/svg/${ID}-app-icon-maskable.svg`, maskSvg);

  // Icon ứng dụng desktop.
  const app = {};
  for (const s of cfg.appSizes) {
    app[s] = await rasterPng(appSvg, s);
    put(`assets/brand/app/icon-${s}.png`, app[s]);
  }
  const appIco = ico(cfg.icoSizes.map((s) => ({ size: s, buf: app[s] })));
  put(`assets/brand/app/${ID}.ico`, appIco);

  // Web (website guard.tsumind.com + webview của app).
  put('assets/brand/web/favicon.ico', appIco);
  put('assets/brand/web/favicon.svg', adapt);
  put('assets/brand/web/favicon-96x96.png', await rasterPng(appSvg, 96));
  put('assets/brand/web/apple-touch-icon.png', await rasterPng(squareSvg, 180));
  for (const s of [192, 512]) {
    put(`assets/brand/web/android-chrome-${s}x${s}.png`, await rasterPng(appSvg, s));
    put(`assets/brand/web/maskable-${s}x${s}.png`, await rasterPng(maskSvg, s));
  }
  for (const s of cfg.webLogoSizes) {
    put(`assets/brand/web/${ID}-app-icon-${s}.png`, await rasterPng(appSvg, s));
    put(`assets/brand/web/${ID}-app-icon-${s}.webp`, await rasterWebp(appSvg, s));
    put(`assets/brand/web/${ID}-app-icon-${s}.avif`, await rasterAvif(appSvg, s));
  }
  const manifest = {
    name: cfg.name,
    short_name: cfg.shortName,
    icons: [
      { src: '/android-chrome-192x192.png', sizes: '192x192', type: 'image/png', purpose: 'any' },
      { src: '/android-chrome-512x512.png', sizes: '512x512', type: 'image/png', purpose: 'any' },
      { src: '/maskable-192x192.png', sizes: '192x192', type: 'image/png', purpose: 'maskable' },
      { src: '/maskable-512x512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
    ],
    theme_color: hex(tileDeep),
    background_color: cfg.backgroundColor,
    display: 'standalone',
  };
  put('assets/brand/web/site.webmanifest', JSON.stringify(manifest, null, 2) + '\n');
  put(
    'assets/brand/web/head-snippet.html',
    [
      '<!-- Sinh bởi tools/brand/build-brand.mjs - chép vào <head>, đặt các tệp assets/brand/web/ ở gốc site. -->',
      '<link rel="icon" href="/favicon.ico" sizes="any">',
      '<link rel="icon" href="/favicon.svg" type="image/svg+xml">',
      '<link rel="icon" href="/favicon-96x96.png" sizes="96x96" type="image/png">',
      '<link rel="apple-touch-icon" href="/apple-touch-icon.png">',
      '<link rel="manifest" href="/site.webmanifest">',
      `<meta name="theme-color" content="${hex(tileDeep)}">`,
      '',
    ].join('\n'),
  );

  // Ứng dụng khay (Tauri): icon cửa sổ/khay/.exe + logo trong giao diện webview.
  const tauri = 'apps/tray/src-tauri/icons';
  put(`${tauri}/32x32.png`, app[32]);
  put(`${tauri}/64x64.png`, app[64]);
  put(`${tauri}/128x128.png`, app[128]);
  put(`${tauri}/128x128@2x.png`, app[256]);
  put(`${tauri}/icon.png`, app[512]);
  put(`${tauri}/icon.ico`, appIco);

  // Khay hệ thống Windows: 16 px ở 100 %, 20/24/28/32/48 ở 125/150/175/200/300 % DPI (raster đúng cỡ, <= 48 làm nét nhẹ).
  for (const s of [16, 20, 24, 28, 32, 48, 64]) put(`${tauri}/tray-${s}.png`, await rasterPng(appSvg, s));
  put(`${tauri}/uninstall.ico`, appIco);
  put(`${tauri}/toast-icon.png`, app[256]);
  // Bộ cài NSIS (Tauri bundle.windows.nsis): header 150x57 nền trắng + biểu tượng bên phải; sidebar 164x314 nền chuyển sắc.
  put(
    `${tauri}/nsis-header.bmp`,
    await installerBmp(150, 57, '<rect width="150" height="57" fill="#FFFFFF"/>', mark, lightFills, { size: 45, x: 99, y: 6 }),
  );
  put(
    `${tauri}/nsis-sidebar.bmp`,
    await installerBmp(
      164,
      314,
      `<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${hex(tileMid)}"/><stop offset="1" stop-color="${hex(tileDeep)}"/></linearGradient></defs><rect width="164" height="314" fill="url(#g)"/>`,
      mark,
      mark.layers.map((l) => hex(l.color)),
      { size: 108, x: 28, y: 40 },
    ),
  );
  put(`apps/tray/public/brand/${ID}-mark.svg`, dark);
  put(`apps/tray/public/brand/${ID}-mark-light.svg`, light);
  put('apps/tray/public/brand/favicon.svg', adapt);

  // Website guard.tsumind.com (PB5): bản sao favicon/manifest ở gốc site + logo đầu trang nền trong suốt (Tối/Sáng, CSS chọn
  // theo data-theme). Các tệp này nằm ngoài OWNED_DIRS (website/public còn tệp khác) nhưng `--check` vẫn bắt LỆCH/THIẾU.
  for (const f of ['favicon.ico', 'favicon.svg', 'favicon-96x96.png', 'apple-touch-icon.png']) put(`website/public/${f}`, out.get(`assets/brand/web/${f}`));
  for (const s of [192, 512]) {
    for (const k of ['android-chrome', 'maskable']) put(`website/public/${k}-${s}x${s}.png`, out.get(`assets/brand/web/${k}-${s}x${s}.png`));
  }
  put('website/public/manifest.webmanifest', out.get('assets/brand/web/site.webmanifest'));
  put(`website/public/brand/${ID}-mark.svg`, dark);
  put(`website/public/brand/${ID}-mark-light.svg`, light);

  const log = [
    `ảnh gốc sha256 ${fit.sha.slice(0, 16)}…, biểu tượng ${fit.W}x${fit.H}px tại [${fit.origin}], khớp nền sai TB ${fit.fitErr.toFixed(1)}/255`,
    `bậc màu gốc [${mark.layers.map((l) => hex(l.color))}] ⇒ Tối [${darkFills}] / Sáng [${lightFills}] (≥ ${MIN_CONTRAST}:1)`,
    `vector: ${mark.layers.reduce((s, l) => s + l.paths.length, 0)} path, theme ${hex(tileDeep)}`,
  ];
  return { out, log };
}

function listOwned() {
  const files = [];
  for (const d of OWNED_DIRS) {
    const abs = path.join(ROOT, d);
    if (!fs.existsSync(abs)) continue;
    for (const f of fs.readdirSync(abs, { recursive: true })) {
      const rel = path.join(d, f);
      if (fs.statSync(path.join(ROOT, rel)).isFile()) files.push(rel.split(path.sep).join('/'));
    }
  }
  return files;
}

async function main() {
  const check = process.argv.includes('--check');
  const { out, log } = await build();
  log.forEach((l) => console.log(l));
  let bad = 0;
  for (const [rel, data] of out) {
    const abs = path.join(ROOT, rel);
    if (check) {
      const cur = fs.existsSync(abs) ? fs.readFileSync(abs) : null;
      if (!cur || !cur.equals(data)) {
        console.error(`  ${cur ? 'LỆCH' : 'THIẾU'}  ${rel}`);
        bad++;
      }
    } else {
      fs.mkdirSync(path.dirname(abs), { recursive: true });
      fs.writeFileSync(abs, data);
    }
  }
  for (const rel of listOwned()) {
    if (out.has(rel)) continue;
    if (check) {
      console.error(`  THỪA  ${rel} (thư mục do dây chuyền sở hữu)`);
      bad++;
    } else {
      fs.rmSync(path.join(ROOT, rel));
      console.log(`  xoá tệp cũ ${rel}`);
    }
  }
  if (check) {
    if (bad) {
      console.error(`${bad} tệp lệch dây chuyền - chạy \`npm --prefix tools/brand run build\` rồi commit.`);
      process.exit(1);
    }
    console.log(`OK: ${out.size} tệp khớp ảnh gốc + dây chuyền.`);
  } else {
    console.log(`Đã ghi ${out.size} tệp.`);
  }
}

main().catch((e) => {
  console.error(e.stack || e.message || e);
  process.exit(1);
});
