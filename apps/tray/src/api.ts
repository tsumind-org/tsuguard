import type { ActionResult, Alert, ConsentState, ExportResult, GateState, Status, UpdateProgress, UpdateResult } from "./types";

export interface Api {
  status(): Promise<Status>;
  alerts(limit?: number): Promise<Alert[]>;
  addGitignore(id: number): Promise<ActionResult>;
  markFalsePositive(id: number): Promise<ActionResult>;
  /** URL trang thu hồi của nhà cung cấp (bảng cố định phía Rust). KHÔNG mở gì: phải qua modal xác nhận. */
  guideUrl(provider: string): Promise<string>;
  consent(): Promise<ConsentState>;
  /** Bật cần `privacyVersion` của văn bản vừa hiển thị; tắt không cần. */
  setConsent(sensor: "clipboard", granted: boolean, privacyVersion?: number): Promise<ConsentState>;
  /** Kết quả lần kiểm bản kê gần nhất (khay chạy CLI; không mạng từ giao diện). */
  updateGate(): Promise<GateState>;
  /** Nghe sự kiện cổng đổi; trả hàm huỷ nghe. */
  onUpdateGate(listener: (state: GateState) => void): Promise<() => void>;
  /** Tải + kiểm + giao cài ngầm (CLI làm, khay chỉ đọc sự kiện). */
  updateNow(): Promise<UpdateResult>;
  /** Nghe tiến trình cập nhật; trả hàm huỷ nghe. */
  onUpdateProgress(listener: (event: UpdateProgress) => void): Promise<() => void>;
  /** Huỷ lần cập nhật đang tải (CLI xoá tệp tạm). */
  cancelUpdate(): Promise<void>;
  /** Khay vừa được mở lại sau một lần cài không thành (đọc một lần). */
  updateFailedBefore(): Promise<boolean>;
  /** Kiểm danh sách trắng lối ra ngoài app (phía Rust): chuỗi đã tuần tự hoá lại + tên miền, hoặc `null` nếu bị từ chối. */
  externalCheck(url: string): Promise<{ url: string; host: string } | null>;
  /** Mở trình duyệt - CHỈ sau khi người dùng bấm nút chính của modal xác nhận; Rust kiểm lại danh sách trắng. */
  openExternal(url: string): Promise<void>;
  /** Mở hộp chọn nơi lưu của hệ thống (phía Rust) rồi xuất; `null` = không mã hoá. */
  exportData(password: string | null): Promise<ExportResult>;
  /** Màu thanh tiêu đề Windows theo lựa chọn Sáng/Tối; `null` = theo Windows. Lỗi bỏ qua (chỉ thẩm mỹ). */
  setWindowTheme(theme: "light" | "dark" | null): Promise<void>;
}

/** Lời gọi tới phần Rust của khay (Tauri). Lỗi từ Rust là chuỗi tiếng Việt. */
export async function createTauriApi(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  return {
    status: () => invoke<Status>("status"),
    alerts: (limit = 100) => invoke<Alert[]>("alerts", { limit }),
    addGitignore: (id) => invoke<ActionResult>("add_gitignore", { id }),
    markFalsePositive: (id) => invoke<ActionResult>("mark_false_positive", { id }),
    guideUrl: (provider) => invoke<string>("guide_url", { provider }),
    consent: () => invoke<ConsentState>("consent"),
    setConsent: (sensor, granted, privacyVersion) =>
      invoke<ConsentState>("set_consent", { sensor, granted, privacyVersion: privacyVersion ?? null }),
    updateGate: () => invoke<GateState>("update_gate"),
    onUpdateGate: async (listener) => {
      const { listen } = await import("@tauri-apps/api/event");
      return listen<GateState>("update-gate", (event) => listener(event.payload));
    },
    updateNow: () => invoke<UpdateResult>("update_now"),
    onUpdateProgress: async (listener) => {
      const { listen } = await import("@tauri-apps/api/event");
      return listen<UpdateProgress>("update-progress", (event) => listener(event.payload));
    },
    cancelUpdate: () => invoke<void>("update_cancel"),
    updateFailedBefore: () => invoke<boolean>("update_failed_before"),
    externalCheck: (url) => invoke<{ url: string; host: string } | null>("external_check", { url }),
    openExternal: (url) => invoke<void>("open_external", { url }),
    exportData: (password) => invoke<ExportResult>("export_data", { password }),
    setWindowTheme: async (theme) => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().setTheme(theme);
    },
  };
}

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Lỗi không xác định";
}
