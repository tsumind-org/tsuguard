// Kiểm tra bản build (ECOSYSTEM_IDENTITY mục 2.2 và 4): mọi trang có title đúng khuôn, og:site_name = TsuMIND, canonical
// không www, description 120-160 ký tự, không CSS nội tuyến (CSP), script duy nhất là /theme.js nạp chặn trong <head>
// trước stylesheet và được CSP cho phép, liên kết mở tab mới có rel đủ,
// chỉ dùng gạch ngang ngắn trong chữ hiển thị (AGENTS.md mục 7), liên kết nội bộ không gãy.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const dist = join(dirname(fileURLToPath(import.meta.url)), '../dist');
// Tên miền: một nguồn ../ten-mien.json (phiếu 20261201-TMD1).
const TEN_MIEN = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), '../../ten-mien.json'), 'utf8'));
const SITE = TEN_MIEN.trangSanPham;
const loi = [];
const lienKet = [];
function duyet(thuMuc) {
  for (const e of readdirSync(thuMuc, { withFileTypes: true })) {
    const p = join(thuMuc, e.name);
    if (e.isDirectory()) duyet(p);
    else if (e.isFile() && e.name.endsWith('.html')) kiemTra(p, readFileSync(p, 'utf8'));
  }
}
function kiemTra(tep, html) {
  const ten = tep.slice(dist.length);
  const title = html.match(/<title>([^<]*)<\/title>/)?.[1] ?? '';
  if (!/^(.+ - )?Tsu Guard \| TsuMIND$/.test(title)) loi.push(`${ten}: title sai khuôn: ${title}`);
  if (!html.includes('<meta property="og:site_name" content="TsuMIND">')) loi.push(`${ten}: thiếu og:site_name TsuMIND`);
  if (!html.includes(`<link rel="canonical" href="${SITE}/`)) loi.push(`${ten}: thiếu canonical ${SITE}`);
  if (!html.includes(`<meta property="og:url" content="${SITE}/`)) loi.push(`${ten}: og:url không trỏ ${SITE}`);
  const mota = html.match(/<meta name="description" content="([^"]*)"/)?.[1] ?? '';
  const dai = [...mota.replace(/&[a-z#0-9]+;/g, 'x')].length;
  if (dai < 120 || dai > 160) loi.push(`${ten}: description ${dai} ký tự (cần 120-160)`);
  // Script: đúng một thẻ <script src="/theme.js"></script> (không defer/async/module: phải chặn để không nháy màu),
  // nằm trong <head> và trước stylesheet đầu tiên. Script nội tuyến bị CSP chặn im lặng ở production.
  // Script: <script src="/theme.js"> (chặn, không defer/async: không nháy màu) trong <head> trước stylesheet; riêng trang
  // chủ thêm đúng <script defer src="/demo.js"> (terminal chạy thử). Script nội tuyến bị CSP chặn im lặng ở production.
  const theScript = [...html.matchAll(/<script(?![^>]*type="application\/ld\+json")[^>]*>/g)].map((m) => m[0]);
  const canCo = ten === '/index.html' ? ['<script src="/theme.js">', '<script defer src="/demo.js">'] : ['<script src="/theme.js">'];
  if (theScript.join(' ') !== canCo.join(' ')) loi.push(`${ten}: script phải đúng ${canCo.join(' ')}: ${theScript.join(' ')}`);
  const viTriScript = html.indexOf('<script src="/theme.js">');
  const viTriCss = html.search(/<link[^>]*rel="stylesheet"/);
  if (viTriScript < 0 || viTriScript > html.indexOf('</head>') || (viTriCss >= 0 && viTriScript > viTriCss)) loi.push(`${ten}: theme.js phải nằm trong <head>, trước stylesheet`);
  // Bộ chọn giao diện (phiếu 20261110-05): đúng ba lựa chọn, radiogroup, nằm ở chân trang; mặc định Tối.
  const luaChon = [...html.matchAll(/data-chon-giao-dien="([a-z]+)"/g)].map((m) => m[1]).join(',');
  if (luaChon !== 'light,dark,system') loi.push(`${ten}: bộ chọn giao diện cần đúng light,dark,system: ${luaChon}`);
  const viTriChon = html.indexOf('id="giao-dien"');
  if (viTriChon < html.indexOf('<footer') || !/id="giao-dien" role="radiogroup" aria-label="Giao diện"/.test(html)) loi.push(`${ten}: bộ chọn giao diện phải là radiogroup trong <footer>`);
  if (!/<html lang="vi"[^>]*\sdata-theme="dark"[^>]*>/.test(html)) loi.push(`${ten}: <html> phải có data-theme="dark" (mặc định trước theme.js)`);
  if (/<style[\s>]/.test(html) || / style="/.test(html)) loi.push(`${ten}: có CSS nội tuyến (CSP chặn)`);
  for (const a of html.matchAll(/<a [^>]*target="_blank"[^>]*>/g)) {
    if (!a[0].includes('rel="noopener noreferrer"')) loi.push(`${ten}: thiếu rel noopener noreferrer: ${a[0]}`);
  }
  // Em-dash/en-dash trong phần chữ do trang này viết. Nhật ký thay đổi và văn bản giấy phép sao
  // nguyên văn nên được bỏ qua.
  if (!/^\/(privacy|security)\//.test(ten)) {
    const chu = html.replace(/<pre[\s\S]*?<\/pre>/g, '').replace(/<[^>]+>/g, ' ');
    if (/[\u2013\u2014]/.test(chu)) loi.push(`${ten}: có em-dash/en-dash trong chữ hiển thị`);
  }
  // CERTIFICATION.md mục 2.2 điểm 2: trang chủ có JSON-LD SoftwareApplication. Không khai giá (offers, isAccessibleForFree).
  if (ten === '/index.html') {
    const ld = html.match(/<script type="application\/ld\+json">([^<]*)<\/script>/)?.[1];
    let d = null; try { d = JSON.parse(ld ?? ''); } catch { d = null; }
    if (!d || d['@type'] !== 'SoftwareApplication' || d.name !== 'Tsu Guard' || 'offers' in d || 'isAccessibleForFree' in d) loi.push(`${ten}: JSON-LD SoftwareApplication thiếu/sai (cần name Tsu Guard, không có offers/isAccessibleForFree)`);
  }
  for (const m of html.matchAll(/(?:href|src)="(\/[^"#?]*)/g)) lienKet.push([ten, m[1]]);
}
duyet(dist);
// CSP của production (public/_headers -> dist/_headers): cho phép script cùng nguồn, không 'unsafe-inline'/'unsafe-eval'
const csp = readFileSync(join(dist, '_headers'), 'utf8').match(/Content-Security-Policy:\s*(.+)/)?.[1] ?? '';
const scriptSrc = csp.split(';').map((x) => x.trim()).find((x) => x.startsWith('script-src ')) ?? '';
if (!scriptSrc.split(/\s+/).includes("'self'")) loi.push(`_headers: CSP thiếu script-src 'self' (theme.js sẽ bị chặn): ${csp}`);
if (/'unsafe-(inline|eval)'/.test(csp)) loi.push(`_headers: CSP không được có 'unsafe-inline'/'unsafe-eval'`);
if (!existsSync(join(dist, 'theme.js'))) loi.push('thiếu dist/theme.js');
if (!existsSync(join(dist, 'og-image.png'))) loi.push('thiếu dist/og-image.png (npm run og)');
// Đường tải: đích ở _redirects phải đúng phiên bản đang hiển thị (ban-phat-hanh.json), bản đó phải có trong CHANGELOG.
const goc = join(dirname(fileURLToPath(import.meta.url)), '..');
const BAN = JSON.parse(readFileSync(join(goc, 'ban-phat-hanh.json'), 'utf8')).phienBan;
const chuyen = new Map(readFileSync(join(dist, '_redirects'), 'utf8').split('\n').filter((x) => x.startsWith('/')).map((x) => x.split(/\s+/)));
for (const [tu, den] of chuyen) {
  if (!den.includes(`/releases/download/v${BAN}/`)) loi.push(`_redirects: ${tu} không trỏ bản ${BAN}`);
}
if (!chuyen.get('/download/windows')?.endsWith(`/tsuguard_${BAN}_windows-x64-setup.exe`)) loi.push('_redirects: /download/windows sai tệp');
if (!readFileSync(join(goc, '../CHANGELOG.md'), 'utf8').includes(`\n## ${BAN}\n`)) loi.push(`CHANGELOG.md thiếu mục ${BAN}`);
for (const [ten, duong] of lienKet) {
  if (chuyen.has(duong)) continue;
  const dich = join(dist, decodeURI(duong));
  if (!existsSync(dich) && !existsSync(join(dich, 'index.html'))) loi.push(`${ten}: liên kết nội bộ gãy: ${duong}`);
}
// Mạng (ADR-0008 bộ quy ước): JavaScript của trang không gọi mạng - không fetch/XHR/WebSocket/sendBeacon/EventSource;
// tổng JS <= 170 KB (PRODUCT_POLICY 5.1 điểm 5).
{
  let tong = 0;
  for (const f of readdirSync(dist).filter((f) => f.endsWith('.js'))) {
    const js = readFileSync(join(dist, f), 'utf8');
    tong += Buffer.byteLength(js);
    const m = js.match(/\b(fetch|XMLHttpRequest|WebSocket|sendBeacon|EventSource|importScripts)\b/);
    if (m) loi.push(`${f}: gọi mạng (${m[1]}) - trang không được ra mạng`);
  }
  if (tong > 170 * 1024) loi.push(`JS tổng ${tong} byte > 170 KB`);
}
// Token: CSS riêng không được tự khai vai trò màu (--primary, --accent...) hay phông mã (--font-mono) - đọc .standards/tokens/.
// Lớp bản sắc `guard` (products.css, bộ quy ước >= 13.6.0): mọi trang mang data-product="guard", CSS dựng ra có khối đó.
const quet = (d) => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? quet(join(d, e.name)) : [join(d, e.name)]);
{
  for (const f of quet(dist).filter((f) => f.endsWith('.html'))) {
    if (!/<html[^>]*\sdata-product="guard"/.test(readFileSync(f, 'utf8'))) loi.push(`${f.slice(dist.length)}: thiếu data-product="guard" trên <html>`);
  }
  const css = quet(dist).filter((f) => f.endsWith('.css')).map((f) => readFileSync(f, 'utf8')).join('');
  if (!/\[data-product=["']?guard["']?\]/.test(css)) loi.push('CSS dựng ra không có lớp [data-product=guard] (thiếu import products.css)');
}
{
  const nguon = join(dirname(fileURLToPath(import.meta.url)), '../src');
  for (const f of quet(nguon).filter((f) => /\.(css|astro)$/.test(f))) {
    const s = readFileSync(f, 'utf8');
    const tuKhai = s.match(/--(text-link|primary(-hover|-active)?|on-primary|focus-ring|accent|glow[\w-]*|icon-info|icon-nav|bg-[a-z]+|text-(primary|secondary|muted)|border(-strong|-control)?|radius-[a-z]+|font-mono)\s*:/);
    if (tuKhai) loi.push(`${f.slice(nguon.length)}: tự khai token ${tuKhai[0]} (dùng .standards/tokens/)`);
    if (/#a970ff|#7c3aed/i.test(s)) loi.push(`${f.slice(nguon.length)}: còn mã tím cũ dùng chung với TsuFiles`);
  }
}
// Tệp tĩnh không đọc được ten-mien.json: đối chiếu ở đây. wrangler.jsonc routes phải khai ĐỦ host - deploy
// đồng bộ ĐÈ custom domain, host không khai bị GỠ (AKB tsumind-infra#LES-20261201-0910-9f92).
{
  if (!readFileSync(join(dist, 'robots.txt'), 'utf8').includes(`Sitemap: ${SITE}/sitemap.xml`)) loi.push(`robots.txt: Sitemap không trỏ ${SITE}`);
  const sec = readFileSync(join(dist, '.well-known/security.txt'), 'utf8');
  if (!sec.includes(`Canonical: ${SITE}/.well-known/security.txt`) || !sec.includes(`Policy: ${SITE}/`)) loi.push(`security.txt: Canonical/Policy không trỏ ${SITE}`);
  if (!/^Contact: mailto:security@tsumind\.com$/m.test(sec) || /^Contact: (?!mailto:)/m.test(sec)) loi.push('security.txt: Contact chỉ là mailto:security@tsumind.com (HD-0220)');
  const KHO_CUA_HE = ['github.com', 'tsu'].join('/'); // tiền tố chung của các tài khoản GitHub trong hệ
  for (const f of quet(dist).filter((f) => /\.(html|txt|xml|webmanifest)$/.test(f))) {
    if (readFileSync(f, 'utf8').toLowerCase().includes(KHO_CUA_HE)) loi.push(`${f.slice(dist.length)}: dẫn tới GitHub của hệ (PRODUCT_POLICY 3.10)`);
  }
  if (!readFileSync(join(dist, 'sitemap.xml'), 'utf8').includes(`<loc>${SITE}/</loc>`)) loi.push(`sitemap.xml: không trỏ ${SITE}`);
  const wr = readFileSync(join(dirname(fileURLToPath(import.meta.url)), '../wrangler.jsonc'), 'utf8');
  const routes = [...wr.matchAll(/"pattern":\s*"([^"]+)",\s*"custom_domain":\s*true/g)].map((m) => m[1]).sort();
  const can = [TEN_MIEN.trangSanPham].map((u) => new URL(u).host).sort();
  if (JSON.stringify(routes) !== JSON.stringify(can)) loi.push(`wrangler.jsonc routes ${routes.join(', ')} khác ten-mien.json ${can.join(', ')}`);
}
for (const l of loi) console.error('[check-dist] LỖI', l);
console.log(`[check-dist] ${loi.length} lỗi`);
process.exit(loi.length ? 1 : 0);
