// Ảnh nghiệm thu website (PB5/PB7, BRAND_ASSETS 15.2 điểm 5): đầu trang ở 390 + 1280 px, Sáng + Tối, và mục tải về ở 1280 px.
// Chụp bản build thật (`astro preview` trên dist/) bằng Playwright; lưu vào docs/anh-nghiem-thu/website/. Không chứa dữ liệu thật.
// Chạy: npm run build && npm run chup-nghiem-thu
import { spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const goc = join(dirname(fileURLToPath(import.meta.url)), '..');
const CONG = 4329;
const ra = join(goc, '../docs/anh-nghiem-thu/website');
mkdirSync(ra, { recursive: true });

const sv = spawn('npx', ['astro', 'preview', '--port', String(CONG), '--host', '127.0.0.1'], {
  cwd: goc,
  stdio: ['ignore', 'pipe', 'inherit'],
  detached: true, // nhóm tiến trình riêng: tắt cả npx lẫn máy chủ con khi xong
});
const tat = () => {
  try {
    process.kill(-sv.pid, 'SIGTERM');
  } catch {
    /* đã thoát */
  }
};

try {
  await new Promise((xong, loi) => {
    const hen = setTimeout(() => loi(new Error('astro preview không khởi động sau 60 giây')), 60_000);
    sv.stdout.on('data', (d) => {
      if (String(d).includes(`${CONG}`)) {
        clearTimeout(hen);
        xong();
      }
    });
    sv.once('exit', (ma) => loi(new Error(`astro preview thoát sớm (mã ${ma})`)));
  });

  const browser = await chromium.launch();
  for (const [che, ten] of [['light', 'sang'], ['dark', 'toi']]) {
    for (const rong of [390, 1280]) {
      const page = await browser.newPage({ viewport: { width: rong, height: 800 }, deviceScaleFactor: 2, colorScheme: che, reducedMotion: 'reduce' });
      await page.goto(`http://127.0.0.1:${CONG}/`);
      await page.evaluate(() => document.fonts.ready);
      const tep = join(ra, `dau-trang-${rong}-${ten}.png`);
      await page.locator('header.dau-trang').screenshot({ path: tep });
      console.log(`[nghiem-thu] ${relative(join(goc, '..'), tep)}`);
      if (rong === 1280) {
        const tai = join(ra, `tai-ve-1280-${ten}.png`);
        // Thanh đầu trang bám dính sẽ đè lên ảnh chụp từng khối: chỉ trong lần chụp này cho nó nằm yên ở đầu trang.
        await page.addStyleTag({ content: 'header.dau-trang { position: static !important; }' });
        const muc = page.locator('#tai-ve');
        await muc.scrollIntoViewIfNeeded();
        await page.locator('.anh-khay img:visible').evaluate((img) => img.decode());
        await muc.screenshot({ path: tai });
        console.log(`[nghiem-thu] ${relative(join(goc, '..'), tai)}`);
      }
      await page.close();
    }
  }
  await browser.close();
} finally {
  sv.stdout.destroy();
  tat();
}
