import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

// PB4 (DESIGN_SYSTEM 5.1): trạng thái đang tải / lỗi / rỗng có thiết kế; DPI 100-200% không vỡ chữ/icon; axe WCAG 2.2 AA.
const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

async function audit(page: Page) {
  const result = await new AxeBuilder({ page }).withTags(WCAG).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

/** Không cuộn ngang, và không phần tử nào trong thanh đầu tràn khỏi khung hay chồng lên nhau. */
async function expectNoOverflow(page: Page) {
  const report = await page.evaluate(() => {
    const doc = document.documentElement;
    const bar = document.querySelector(".topbar")!.getBoundingClientRect();
    const kids = [...document.querySelectorAll(".topbar > *, .topbar-actions > *")].map((el) => el.getBoundingClientRect());
    const outside = kids.filter((r) => r.left < bar.left - 0.5 || r.right > bar.right + 0.5).length;
    const items = [...document.querySelectorAll(".brand, .topbar .badge, .topbar-actions")].map((el) => el.getBoundingClientRect());
    let overlap = 0;
    for (let i = 0; i < items.length; i += 1)
      for (let j = i + 1; j < items.length; j += 1) {
        const a = items[i]!;
        const b = items[j]!;
        if (a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5) overlap += 1;
      }
    const clipped = [...document.querySelectorAll("button, .tab, h1, h2, .badge")].filter(
      (el) => el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).overflow === "hidden",
    ).length;
    return { scroll: doc.scrollWidth - doc.clientWidth, outside, overlap, clipped };
  });
  expect(report).toEqual({ scroll: 0, outside: 0, overlap: 0, clipped: 0 });
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`trạng thái danh sách - ${theme === "light" ? "Sáng" : "Tối"}`, () => {
    test.use({ colorScheme: theme });

    test("đang tải: khung chờ có aria-busy + lời đọc cho trình đọc màn hình", async ({ page }) => {
      await page.goto("/?state=loading");
      const panel = page.getByRole("tabpanel");
      await expect(panel.locator("[aria-busy='true']")).toBeVisible();
      await expect(panel.getByRole("status")).toHaveText("Đang tải cảnh báo…");
      await expect(panel.locator(".skeleton-row")).toHaveCount(3);
      await audit(page);
    });

    test("lỗi: khối lỗi có tiêu đề, giải thích, nút Thử lại; không kèm 'không có cảnh báo'", async ({ page }) => {
      await page.goto("/?state=error");
      const alert = page.getByRole("tabpanel").getByRole("alert");
      await expect(alert.getByRole("heading", { name: "Không đọc được dữ liệu từ daemon" })).toBeVisible();
      await expect(alert).toContainText("socket không tồn tại");
      await expect(alert.getByRole("button", { name: "Thử lại" })).toBeVisible();
      await expect(page.getByText("Không có cảnh báo nào đang mở")).toHaveCount(0);
      await audit(page);
    });

    test("rỗng: từng bộ lọc có lời riêng", async ({ page }) => {
      await page.goto("/?state=empty");
      const panel = page.getByRole("tabpanel");
      await expect(panel.getByRole("heading", { name: "Không có cảnh báo nào đang mở" })).toBeVisible();
      await audit(page);
      await page.getByRole("tab", { name: /Đã xử lý/ }).click();
      await expect(panel.getByRole("heading", { name: "Chưa xử lý cảnh báo nào" })).toBeVisible();
      await page.getByRole("tab", { name: /Tất cả/ }).click();
      await expect(panel.getByRole("heading", { name: "Chưa có cảnh báo nào" })).toBeVisible();
      await audit(page);
    });
  });
}

// Tauri đặt cỡ cửa sổ theo điểm ảnh logic: DPI Windows 100/150/200% = devicePixelRatio 1/1,5/2 trên cùng khung CSS.
for (const scale of [1, 1.5, 2]) {
  for (const [width, height, ten] of [
    [640, 480, "cỡ nhỏ nhất"],
    [960, 680, "cỡ mặc định"],
  ] as const) {
    test.describe(`DPI ${scale * 100}% - ${ten} ${width}x${height}`, () => {
      test.use({ viewport: { width, height }, deviceScaleFactor: scale });

      test("không cuộn ngang, thanh đầu không chồng/tràn, logo vẽ sắc nét", async ({ page }) => {
        await page.goto("/");
        await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
        expect(await page.evaluate(() => devicePixelRatio)).toBe(scale);
        await expectNoOverflow(page);
        // Logo là SVG (vector) ⇒ sắc nét ở mọi tỉ lệ; giữ đúng 28x28 CSS, không bị co/méo.
        const logo = page.locator(".brand-mark:visible");
        await expect(logo).toHaveAttribute("src", /\.svg$/);
        const box = await logo.boundingBox();
        expect([box?.width, box?.height]).toEqual([28, 28]);
        await page.getByRole("button", { name: "Giới thiệu" }).click();
        await expectNoOverflow(page);
      });
    });
  }
}
