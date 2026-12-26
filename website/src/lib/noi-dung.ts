// Nội dung dùng chung của guard.tsumind.com. Văn bản pháp lý/bảo mật lấy thẳng từ tệp .md của repo lúc build (một nguồn
// sự thật: PRIVACY.md, SECURITY.md) - website không tự viết lại nên không thể lệch với sản phẩm.
import { readFileSync } from 'node:fs';
import { join, normalize } from 'node:path';
import { Marked } from 'marked';

export const SAN_PHAM = 'Tsu Guard';

// Gốc repo: build chạy trong website/ (npm run build).
const GOC = normalize(join(process.cwd(), '..'));
const TEN_MIEN = JSON.parse(readFileSync(join(GOC, 'ten-mien.json'), 'utf8'));
/** Host chính (canonical, og:url, sitemap). */
export const SITE: string = TEN_MIEN.trangSanPham;
/** Trang chủ hệ sinh thái TsuMIND (chân trang). */
export const TRANG_HE_SINH_THAI: string = TEN_MIEN.heSinhThai;

/** Tệp .md của repo -> đường dẫn trên website. Liên kết tới tệp khác của repo (repo còn Private) hiện thành chữ thường. */
const TRANG_MD: Record<string, string> = {
  'PRIVACY.md': '/privacy/',
  'SECURITY.md': '/security/',
};

const marked = new Marked({
  gfm: true,
  renderer: {
    link({ href, text }) {
      if (/^https:\/\//.test(href)) return `<a href="${href}" target="_blank" rel="noopener noreferrer">${text}</a>`;
      if (href.startsWith('#')) return `<a href="${href}">${text}</a>`;
      const dich = TRANG_MD[href.replace(/^\.\//, '').split('#')[0]];
      return dich ? `<a href="${dich}">${text}</a>` : `<span>${text}</span>`;
    },
  },
});

/** Đọc một tệp .md ở gốc repo, bỏ tiêu đề cấp 1 (trang tự đặt), trả HTML. Bảng bọc khung cuộn ngang (khổ 360 px). */
export function vanBan(tep: string): string {
  const md = readFileSync(join(GOC, tep), 'utf8').replace(/^# .*\n/, '');
  const html = marked.parse(md, { async: false }) as string;
  return html.replace(/<table>/g, '<div class="bang"><table>').replace(/<\/table>/g, '</table></div>');
}

/** Phiên bản văn bản quyền riêng tư (khớp PRIVACY_VERSION của sản phẩm - test ở crates/tsuguard-agent). */
export function phienBanQuyenRiengTu(): number {
  const m = readFileSync(join(GOC, 'PRIVACY.md'), 'utf8').match(/\*\*Phiên bản văn bản: (\d+)\*\*/);
  if (!m) throw new Error('PRIVACY.md thiếu dòng "Phiên bản văn bản"');
  return Number(m[1]);
}

// Các mục phiên bản trong CHANGELOG.md; mục "Chưa phát hành" ở đầu tệp không lên website.
export function nhatKy(): string {
  const md = readFileSync(join(GOC, 'CHANGELOG.md'), 'utf8');
  const dau = md.search(/\n## \d/);
  if (dau < 0) throw new Error('CHANGELOG.md chưa có mục phiên bản');
  return marked.parse(md.slice(dau), { async: false }) as string;
}

// Bản phát hành mới nhất; đích tải nằm ở public/_redirects.
const ban = JSON.parse(readFileSync(join(GOC, 'website/ban-phat-hanh.json'), 'utf8')) as
  { phienBan: string; ngay: string; kichThuoc: number; sha256: string };
export const BAN = { ...ban, mb: (ban.kichThuoc / 1048576).toFixed(1).replace('.', ',') };
