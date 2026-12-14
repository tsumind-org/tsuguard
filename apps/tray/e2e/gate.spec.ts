/**
 * PK4 (ADR-0015 mục 2.3-2.4, APP_INTEGRITY 2.2): modal khoá + hộp xuất dữ liệu với "bản kê giả" của API giả
 * (`?gate=warning|critical&lang=en`). Không daemon, không mạng.
 */
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

async function audit(page: Page) {
  const result = await new AxeBuilder({ page }).withTags(WCAG).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

const TEXT = {
  vi: {
    title: "Cần cập nhật ứng dụng",
    body: "Đã có phiên bản 26.12.2801. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản 26.12.0101 không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.",
    buttons: ["Cập nhật ngay", "Xuất dữ liệu"],
  },
  en: {
    title: "Update required",
    body: "Version 26.12.2801 is available. To keep you and the system safe, version 26.12.0101 can no longer be used. Please update to the latest version.",
    buttons: ["Update now", "Export data"],
  },
} as const;

for (const theme of ["light", "dark"] as const) {
  for (const lang of ["vi", "en"] as const) {
    test.describe(`modal khoá ${lang} - ${theme === "light" ? "Sáng" : "Tối"}`, () => {
      test.use({ colorScheme: theme });

      test("toàn màn, nguyên văn, hai nút, không đóng được, bẫy focus, WCAG", async ({ page }) => {
        const t = TEXT[lang];
        await page.goto(`/?gate=critical&lang=${lang}`);
        const lock = page.getByRole("alertdialog", { name: t.title });
        await expect(lock).toBeVisible();
        await expect(lock).toHaveAttribute("aria-modal", "true");
        await expect(lock.locator(".lock-body")).toHaveText(t.body);
        await expect(lock.getByRole("button")).toHaveText([...t.buttons]);
        await expect(lock.getByRole("button", { name: t.buttons[0] })).toBeFocused();

        // Phủ kín khung nhìn.
        const box = await lock.boundingBox();
        const view = page.viewportSize();
        expect(box && view && Math.round(box.width) >= view.width && Math.round(box.height) >= view.height).toBe(true);

        // Esc (hai lần - CloseWatcher) và bấm góc màn hình: vẫn khoá.
        await page.keyboard.press("Escape");
        await page.keyboard.press("Escape");
        await page.mouse.click(4, 4);
        await expect(lock).toBeVisible();

        // Tab chỉ đi vòng giữa hai nút (bấm vùng trống làm focus về chính hộp ⇒ Tab về nút đầu).
        await page.keyboard.press("Tab");
        await expect(lock.getByRole("button", { name: t.buttons[0] })).toBeFocused();
        for (const expected of [t.buttons[1], t.buttons[0], t.buttons[1]]) {
          await page.keyboard.press("Tab");
          await expect(lock.getByRole("button", { name: expected })).toBeFocused();
        }
        await page.keyboard.press("Shift+Tab");
        await expect(lock.getByRole("button", { name: t.buttons[0] })).toBeFocused();

        // Phần còn lại của cửa sổ không bấm được (inert).
        const reachable = await page.evaluate(() => {
          const btn = [...document.querySelectorAll<HTMLButtonElement>(".topbar button")][0];
          btn?.focus();
          const box = btn?.getBoundingClientRect();
          const hit = box ? document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2) : null;
          return { focused: document.activeElement === btn, hit: hit === btn };
        });
        expect(reachable).toEqual({ focused: false, hit: false });
        await audit(page);
      });

      test("hộp xuất dữ liệu trên modal khoá đạt WCAG (lỗi, bỏ mã hoá, kết quả)", async ({ page }) => {
        const t = TEXT[lang];
        await page.goto(`/?gate=warning&lang=${lang}`);
        const lock = page.getByRole("alertdialog");
        await lock.getByRole("button", { name: t.buttons[1] }).click();
        const dialog = page.getByRole("dialog", { name: t.buttons[1] });
        await expect(dialog).toBeVisible();
        await audit(page);

        const submit = dialog.getByRole("button", { name: lang === "vi" ? "Chọn nơi lưu và xuất…" : "Choose location and export…" });
        await submit.click();
        await expect(dialog.getByRole("alert")).toBeVisible();
        await audit(page);

        await dialog.getByRole("checkbox").uncheck();
        await expect(dialog.getByRole("alert")).toContainText(lang === "vi" ? "KHÔNG được mã hoá" : "NOT be encrypted");
        await audit(page);

        await submit.click();
        await expect(dialog.getByRole("status")).toContainText(lang === "vi" ? "Đã xuất 3 tệp" : "Exported 3 files");
        await audit(page);

        await page.keyboard.press("Escape");
        await expect(dialog).toBeHidden();
        await expect(lock.getByRole("button", { name: t.buttons[1] })).toBeFocused();
        await expect(lock).toBeVisible();
      });
    });
  }
}

test("tương phản cao (forced-colors) + khổ hẹp 360 px: modal khoá không tràn, WCAG", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto("/?gate=critical");
  const lock = page.getByRole("alertdialog");
  await expect(lock).toBeVisible();
  const overflow = await lock.evaluate((el) => el.scrollWidth - el.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  await audit(page);
});

test("Cập nhật ngay ⇒ báo kết quả trong modal", async ({ page }) => {
  await page.goto("/?gate=warning");
  const lock = page.getByRole("alertdialog");
  await lock.getByRole("button", { name: "Cập nhật ngay" }).click();
  await expect(lock.getByRole("status")).toContainText("Hãy tải bản mới thủ công");
  // Lỗi ⇒ Thử lại + Tải thủ công ngay trong modal (không tự mở trình duyệt - APP_INTEGRITY 2.7).
  await expect(lock.getByRole("button", { name: "Thử lại" })).toBeFocused();
  await expect(lock.getByRole("button", { name: "Tải thủ công" })).toBeVisible();
  const overflow = await lock.evaluate((el) => el.scrollWidth - el.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  await audit(page);
});

test("không khoá ⇒ Xuất dữ liệu vẫn có ở cửa sổ chính", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  const panel = page.getByRole("region", { name: "Dữ liệu" });
  await panel.getByRole("button", { name: "Xuất dữ liệu…" }).click();
  await expect(page.getByRole("dialog", { name: "Xuất dữ liệu" })).toBeVisible();
  await audit(page);
});
