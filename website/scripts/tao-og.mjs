// Sinh public/og-image.png (1200x630, BRAND_ASSETS mục 1) TÁI LẬP ĐƯỢC: một khung HTML dùng đúng biểu tượng chính thức
// (assets/brand/web/tsuguard-app-icon-512.png, sinh bởi tools/brand) + chữ, chụp bằng Playwright Chromium. Không vẽ tay.
// Chạy: npm run og (cần trình duyệt Playwright đã cài). Đổi chữ/logo ⇒ chạy lại rồi commit ảnh.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const goc = join(dirname(fileURLToPath(import.meta.url)), '..');
const icon = readFileSync(join(goc, '../assets/brand/web/tsuguard-app-icon-512.png')).toString('base64');
const font = (f) => readFileSync(join(goc, 'public/fonts', f)).toString('base64');

const html = `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face { font-family: B; font-weight: 400; src: url(data:font/woff2;base64,${font('be-vietnam-pro-400-vietnamese.woff2')}); unicode-range: U+0102-0103, U+0110-0111, U+0128-0129, U+0168-0169, U+01A0-01A1, U+01AF-01B0, U+1EA0-1EF9; }
@font-face { font-family: B; font-weight: 400; src: url(data:font/woff2;base64,${font('be-vietnam-pro-400-latin.woff2')}); }
@font-face { font-family: B; font-weight: 700; src: url(data:font/woff2;base64,${font('be-vietnam-pro-700-vietnamese.woff2')}); unicode-range: U+0102-0103, U+0110-0111, U+0128-0129, U+0168-0169, U+01A0-01A1, U+01AF-01B0, U+1EA0-1EF9; }
@font-face { font-family: B; font-weight: 700; src: url(data:font/woff2;base64,${font('be-vietnam-pro-700-latin.woff2')}); }
@font-face { font-family: M; src: url(data:font/woff2;base64,${font('chivo-mono-400-700-latin.woff2')}); }
html, body { margin: 0; width: 1200px; height: 630px; background: #0a0a0a; color: #ededed; font-family: B, sans-serif; }
.k { display: flex; flex-direction: column; justify-content: center; height: 100%; padding: 0 88px; box-sizing: border-box; }
.dau { display: flex; align-items: center; gap: 22px; font-size: 40px; font-weight: 700; }
.dau img { width: 96px; height: 96px; }
h1 { font-size: 56px; line-height: 1.12; margin: 44px 0 26px; letter-spacing: -1px; }
p { font-size: 28px; color: #a1a1a1; margin: 0; }
.t { margin-top: 40px; font: 24px M, monospace; color: #f87171; }
.ten { position: absolute; right: 88px; bottom: 48px; font-size: 22px; color: #8f8f8f; }
</style></head><body><div class="k">
<div class="dau"><img src="data:image/png;base64,${icon}" alt="">Tsu Guard</div>
<h1>Chặn secret trước khi nó rời máy bạn</h1>
<p>Commit, push, phát hành, agent AI - quét ngay trên máy, không gửi gì đi.</p>
<div class="t">chặn [nghiêm trọng] aws-access-key  config/prod.js:3</div>
</div><div class="ten">guard.tsumind.com · Thuộc hệ sinh thái TsuMIND</div></body></html>`;

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
await page.setContent(html, { waitUntil: 'load' });
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: join(goc, 'public/og-image.png'), type: 'png' });
await browser.close();
console.log('[tao-og] public/og-image.png 1200x630');
