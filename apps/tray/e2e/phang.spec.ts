import { expect, test, type Page } from "@playwright/test";

// Kiểu phẳng (ADR-0074 của bộ quy ước): không phần tử nào có bóng, kính mờ hay nền chuyển màu.
async function phanTuKhongPhang(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    Array.from(document.querySelectorAll("body, body *")).flatMap((el) => {
      const s = getComputedStyle(el);
      const loi = [
        s.boxShadow !== "none" ? "bóng" : "",
        s.textShadow !== "none" ? "bóng chữ" : "",
        s.backdropFilter !== "none" ? "kính mờ" : "",
        s.backgroundImage.includes("gradient") ? "chuyển màu" : "",
      ].filter((x) => x !== "");
      return loi.length > 0 ? [`${el.tagName.toLowerCase()}.${el.getAttribute("class") ?? ""}: ${loi.join(", ")}`] : [];
    }),
  );
}

for (const theme of ["light", "dark"] as const) {
  test(`giao diện phẳng hoàn toàn (${theme === "light" ? "Sáng" : "Tối"})`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await page.goto("/");
    await expect(page.getByRole("list", { name: "Danh sách cảnh báo" })).toBeVisible();
    expect(await phanTuKhongPhang(page)).toEqual([]);

    await page.getByRole("button", { name: "Bật theo dõi clipboard…" }).click();
    const dialog = page.getByRole("dialog", { name: "Bật theo dõi clipboard?" });
    await dialog.getByRole("checkbox", { name: /Tôi đã đọc và đồng ý/ }).check();
    const nut = dialog.getByRole("button", { name: "Đồng ý và bật" });
    await nut.hover();
    expect(await phanTuKhongPhang(page)).toEqual([]);

    await nut.click();
    await expect(page.getByRole("status")).toContainText("Đã bật theo dõi clipboard");
    expect(await phanTuKhongPhang(page)).toEqual([]);
  });
}
