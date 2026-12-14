import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

async function audit(page: import("@playwright/test").Page) {
  const result = await new AxeBuilder({ page }).withTags(WCAG).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

for (const theme of ["light", "dark"] as const) {
  test.describe(`giao diện ${theme === "light" ? "Sáng" : "Tối"}`, () => {
    test.use({ colorScheme: theme });

    test("trang chính đạt WCAG 2.1 AA", async ({ page }) => {
      await page.goto("/");
      await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
      await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
      await audit(page);
      await page.getByRole("tab", { name: /Tất cả/ }).click();
      await audit(page);
    });

    test("hộp xác nhận đạt WCAG, đóng bằng ESC, trả focus", async ({ page }) => {
      await page.goto("/");
      const trigger = page.getByRole("button", { name: "Dương tính giả" }).first();
      await trigger.click();
      const dialog = page.getByRole("dialog", { name: "Đánh dấu dương tính giả?" });
      await expect(dialog).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Huỷ" })).toBeFocused();
      await audit(page);
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(trigger).toBeFocused();
    });

    test("Giới thiệu, Ủng hộ và xác nhận mở ra ngoài đạt WCAG; Esc = Huỷ, trả focus", async ({ page }) => {
      await page.goto("/");
      const about = page.getByRole("button", { name: "Giới thiệu" });
      await about.click();
      await audit(page);
      await page.getByRole("button", { name: /Ủng hộ/ }).click();
      await expect(page.getByRole("dialog", { name: "Ủng hộ tính năng mới" })).toBeVisible();
      await audit(page);
      await page.getByRole("button", { name: "Mở trang ủng hộ" }).click();
      const confirm = page.getByRole("alertdialog", { name: "Mở trang ủng hộ trên tsumind.com?" });
      await expect(confirm).toBeVisible();
      await expect(confirm.getByRole("button", { name: "Huỷ" })).toBeFocused();
      await audit(page);
      await page.keyboard.press("Escape");
      await expect(confirm).toBeHidden();
      await expect(page.getByRole("button", { name: "Mở trang ủng hộ" })).toBeFocused();
    });

    test("màn hình đồng ý clipboard đạt WCAG, bắt buộc tick trước khi bật", async ({ page }) => {
      await page.goto("/");
      const panel = page.getByRole("region", { name: "Quyền riêng tư" });
      await expect(panel.getByText("Đang tắt")).toBeVisible();
      const trigger = panel.getByRole("button", { name: "Bật theo dõi clipboard…" });
      await trigger.click();
      const dialog = page.getByRole("dialog", { name: "Bật theo dõi clipboard?" });
      await expect(dialog).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Huỷ" })).toBeFocused();
      const confirm = dialog.getByRole("button", { name: "Đồng ý và bật" });
      await expect(confirm).toBeDisabled();
      await audit(page);
      await dialog.getByRole("checkbox", { name: /Tôi đã đọc và đồng ý/ }).check();
      await expect(confirm).toBeEnabled();
      await audit(page);
      await confirm.click();
      await expect(dialog).toBeHidden();
      await expect(panel.getByText("Đang bật")).toBeVisible();
      await expect(page.getByRole("status")).toContainText("Đã bật theo dõi clipboard");
      await audit(page);
    });
  });
}

test("luồng bàn phím: bỏ qua tới nội dung, thêm .gitignore, thông báo kết quả", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Bỏ qua tới danh sách cảnh báo" })).toBeFocused();
  await page.getByRole("button", { name: "Thêm vào .gitignore" }).first().focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("status")).toContainText("Đã ghi config-1.js");
  await audit(page);
});

test("ngày giờ dạng HH:mm DD/MM/YYYY, không có chuỗi chữ định dạng", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
  const text = (await page.locator("body").textContent()) ?? "";
  expect(text).toMatch(/\d{2}:\d{2} \d{2}\/\d{2}\/\d{4}/);
  expect(text.toLowerCase()).not.toContain("dd/mm/yyyy");
});

test("khổ hẹp 360 px không tràn ngang", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 720 });
  await page.goto("/");
  await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  await audit(page);
});
