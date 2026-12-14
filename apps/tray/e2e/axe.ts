import AxeBuilder from "@axe-core/playwright";
import { expect, type Page } from "@playwright/test";

/** Bộ luật WCAG 2.2 AA dùng chung cho mọi test giao diện khay (DESIGN_SYSTEM 5.1). */
export const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/**
 * Chạy axe trên trang hiện tại, buộc 0 vi phạm.
 *
 * `setLegacyMode(true)`: chạy `axe.run` ngay trong trang. Chế độ mặc định (`runPartial` + `finishRun`) mở thêm một trang
 * trống trong cùng context rồi quay lại `evaluate` trên trang gốc đã bị đẩy xuống nền - bước đó thỉnh thoảng treo tới hết
 * 30 s (đo 14/12/2026: 8/40 lượt, cả Sáng lẫn Tối, ở mọi lần gọi axe khi hộp thoại đang mở). Chế độ mặc định chỉ cần cho
 * iframe khác nguồn; giao diện khay không có iframe nào.
 */
export async function audit(page: Page) {
  const result = await new AxeBuilder({ page }).withTags(WCAG).setLegacyMode(true).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}
