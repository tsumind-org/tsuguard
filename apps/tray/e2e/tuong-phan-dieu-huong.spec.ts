// Mẫu Playwright đo tương phản điều hướng/tab/menu (DESIGN_SYSTEM.md mục 1.1 v5.2.0, XD-0061).
// Chép vào tests/ của website/app web, sửa TRANG và BO_CHON, chạy `npx playwright test`.
// Đo ở CẢ Sáng và Tối: mỗi mục điều hướng (đang chọn và chưa chọn) - biểu tượng >= 3:1, chữ >= 4.5:1 so với nền
// thật phía sau (đi ngược lên cây DOM tới nền đặc đầu tiên, trộn các lớp trong suốt).
// Giới hạn: nền là background-image (viên chỉ báo gradient) không đo được - đo thêm bằng ảnh chụp hoặc thêm bộ chọn riêng;
// biểu tượng đo theo fill/stroke/color của <svg> gốc (path tô màu riêng thì kiểm bằng mắt).
import { expect, test } from '@playwright/test';

const TRANG = ['/']; // khay chỉ một trang (API giả VITE_TSUGUARD_MOCK=1)
const BO_CHON = '[role="tab"], nav.pager button, .topbar-actions button, .theme select'; // khay: tab lọc, phân trang, nút thanh đầu, bộ chọn giao diện

for (const cheDo of ['light', 'dark'] as const) {
  for (const duong of TRANG) {
    test(`Tương phản điều hướng ${duong} - ${cheDo === 'light' ? 'Sáng' : 'Tối'}`, async ({ page }) => {
      await page.emulateMedia({ colorScheme: cheDo });
      await page.goto(duong);
      // Khay (sửa so với mẫu): chờ data-theme áp xong + tắt transition, nếu không sẽ đo lúc nút còn đang chuyển màu từ Sáng sang Tối.
      await page.addStyleTag({ content: '*, *::before, *::after { transition: none !important; animation: none !important; }' });
      await expect(page.locator('html')).toHaveAttribute('data-theme', cheDo);
      await expect(page.getByRole('tab').first()).toBeVisible();
      const loi = await page.evaluate((boChon) => {
        // Chuẩn hoá mọi định dạng màu CSS (rgb, color(srgb ...), oklch, color-mix) qua canvas 1x1.
        const ctx = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
        // Khay (sửa so với mẫu): kiểu bộ 4 cố định để đạt `noUncheckedIndexedAccess` của tsconfig.
        type Mau = [number, number, number, number];
        const rgba = (s: string): Mau => {
          ctx.clearRect(0, 0, 1, 1);
          ctx.fillStyle = '#000';
          ctx.fillStyle = s;
          ctx.fillRect(0, 0, 1, 1);
          const d = ctx.getImageData(0, 0, 1, 1).data;
          return [d[0] ?? 0, d[1] ?? 0, d[2] ?? 0, (d[3] ?? 0) / 255];
        };
        const tron = (tren: Mau, duoi: Mau): Mau => {
          const k = (i: 0 | 1 | 2) => tren[i] * tren[3] + duoi[i] * (1 - tren[3]);
          return [k(0), k(1), k(2), 1];
        };
        const kenh = (c: number) => {
          const v = c / 255;
          return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        };
        const doSang = (c: Mau) => 0.2126 * kenh(c[0]) + 0.7152 * kenh(c[1]) + 0.0722 * kenh(c[2]);
        const tp = (a: Mau, b: Mau) => {
          const [x, y] = [doSang(a), doSang(b)];
          return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
        };
        const nenSau = (el: Element | null): Mau => {
          const lop: Mau[] = [];
          let day: Mau | null = null;
          for (let e = el; e; e = e.parentElement) {
            const c = rgba(getComputedStyle(e).backgroundColor);
            if (c[3] >= 1) {
              day = c;
              break;
            }
            if (c[3] > 0) lop.push(c);
          }
          let nen: Mau = day ?? [255, 255, 255, 1];
          while (lop.length) nen = tron(lop.pop()!, nen);
          return nen;
        };
        const ra: string[] = [];
        for (const el of Array.from(document.querySelectorAll(boChon))) {
          if (!(el as HTMLElement).offsetParent) continue;
          const nen = nenSau(el);
          const chuoi = (el.textContent ?? '').trim();
          const ten = chuoi.slice(0, 30) || el.getAttribute('aria-label') || el.tagName;
          const chu = tron(rgba(getComputedStyle(el).color), nen);
          if (chuoi && tp(chu, nen) < 4.5) ra.push(`chữ "${ten}" ${tp(chu, nen).toFixed(2)} < 4.5`);
          for (const svg of Array.from(el.querySelectorAll('svg'))) {
            const s = getComputedStyle(svg);
            const mau = s.fill !== 'none' ? s.fill : s.stroke !== 'none' ? s.stroke : s.color;
            const r = tp(tron(rgba(mau), nen), nen);
            if (r < 3) ra.push(`biểu tượng "${ten}" ${r.toFixed(2)} < 3`);
          }
        }
        return ra;
      }, BO_CHON);
      expect(loi, loi.join('\n')).toEqual([]);
    });
  }
}
