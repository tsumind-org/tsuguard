const pad = (n: number) => String(n).padStart(2, "0");

/** `DD/MM/YYYY` (giờ máy). */
export function formatDate(seconds: number): string {
  const d = new Date(seconds * 1000);
  return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()}`;
}

/** `HH:mm DD/MM/YYYY` (giờ máy) - định dạng bắt buộc của hệ (DESIGN_SYSTEM mục 4). */
export function formatDateTime(seconds: number): string {
  const d = new Date(seconds * 1000);
  return `${pad(d.getHours())}:${pad(d.getMinutes())} ${formatDate(seconds)}`;
}

export type Tone = "danger" | "warning" | "info" | "success";

/** Nhãn + tông màu theo mức nghiêm trọng (S4 trả nhãn tiếng Việt, S8 trả mã tiếng Anh). */
export function severityOf(severity: string): { label: string; tone: Tone } {
  const s = severity.toLowerCase();
  if (s === "nghiêm trọng" || s === "critical") return { label: "Nghiêm trọng", tone: "danger" };
  if (s === "cao" || s === "high") return { label: "Cao", tone: "danger" };
  if (s === "trung bình" || s === "medium") return { label: "Trung bình", tone: "warning" };
  if (s === "thấp" || s === "low") return { label: "Thấp", tone: "info" };
  return { label: severity, tone: "info" };
}

export const SENSOR_LABEL: Record<string, string> = {
  S4: "Tệp chứa secret",
  S8: "Tư thế máy",
};

export const RESOLUTION_LABEL: Record<string, string> = {
  gitignored: "Đã thêm .gitignore",
  false_positive: "Dương tính giả",
};

export const DELIVERY_LABEL: Record<string, string> = {
  toast: "thông báo Windows",
  "notify-send": "thông báo Linux",
  history: "chỉ ghi lịch sử",
  suppressed: "bị giới hạn tần suất",
  dedup: "trùng lặp",
};
