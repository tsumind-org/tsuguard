// Sinh ảnh chụp THẬT cửa sổ khay Tsu Guard cho trang chủ (PB5) - TÁI LẬP ĐƯỢC, dữ liệu GIẢ:
// dựng giao diện khay thật (apps/tray, Vite) với API giả (VITE_TSUGUARD_MOCK=1, src/mockApi.ts: khoá mẫu đã che, đường dẫn
// /home/dev/...), chụp bằng Playwright Chromium ở cỡ cửa sổ mặc định 960x680 (tauri.conf.json), Sáng + Tối, 1x + 2x.
// Không chứa dữ liệu thật của máy nào. Chạy: npm run chup-khay (cần trình duyệt Playwright + `npm --prefix ../apps/tray ci`).
// Đổi giao diện khay ⇒ chạy lại rồi commit ảnh.
import { spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const goc = join(dirname(fileURLToPath(import.meta.url)), '..');
const khay = join(goc, '../apps/tray');
const CONG = 1431;
const ra = join(goc, 'public/anh');
mkdirSync(ra, { recursive: true });

const vite = spawn('npx', ['vite', '--port', String(CONG), '--strictPort'], {
  cwd: khay,
  env: { ...process.env, VITE_TSUGUARD_MOCK: '1' },
  stdio: ['ignore', 'pipe', 'inherit'],
  detached: true, // nhóm tiến trình riêng: tắt cả npx lẫn Vite con khi xong
});
const tat = () => {
  try {
    process.kill(-vite.pid, 'SIGTERM');
  } catch {
    /* đã thoát */
  }
};

try {
  await new Promise((xong, loi) => {
    const hen = setTimeout(() => loi(new Error('Vite không khởi động sau 60 giây')), 60_000);
    vite.stdout.on('data', (d) => {
      if (String(d).includes(`${CONG}`)) {
        clearTimeout(hen);
        xong();
      }
    });
    vite.on('exit', (ma) => loi(new Error(`Vite thoát sớm (mã ${ma})`)));
  }).finally(() => {
    vite.stdout.resume(); // tiếp tục xả stdout để Vite không bị nghẽn ống
    vite.removeAllListeners('exit');
  });

  const browser = await chromium.launch();
  for (const [che, ten] of [['light', 'sang'], ['dark', 'toi']]) {
    for (const tile of [1, 2]) {
      const page = await browser.newPage({ viewport: { width: 960, height: 680 }, deviceScaleFactor: tile, colorScheme: che, reducedMotion: 'reduce' });
      await page.goto(`http://127.0.0.1:${CONG}/`);
      await page.getByRole('list', { name: 'Danh sách cảnh báo' }).waitFor();
      await page.evaluate(() => document.fonts.ready);
      const tep = join(ra, `khay-${ten}-${tile}x.png`);
      await page.screenshot({ path: tep, type: 'png' });
      console.log(`[chup-khay] ${tep.slice(goc.length + 1)} ${960 * tile}x${680 * tile}`);
      await page.close();
    }
  }
  await browser.close();
} finally {
  tat();
}
