import type { ActionResult, Alert, ConsentState, ExportResult, GateState, Status, UpdateResult } from "./types";

export interface Api {
  status(): Promise<Status>;
  alerts(limit?: number): Promise<Alert[]>;
  addGitignore(id: number): Promise<ActionResult>;
  markFalsePositive(id: number): Promise<ActionResult>;
  openGuide(provider: string): Promise<void>;
  consent(): Promise<ConsentState>;
  /** Bật cần `privacyVersion` của văn bản vừa hiển thị; tắt không cần. */
  setConsent(sensor: "clipboard", granted: boolean, privacyVersion?: number): Promise<ConsentState>;
  /** Kết quả lần kiểm bản kê gần nhất (khay chạy CLI; không mạng từ giao diện). */
  updateGate(): Promise<GateState>;
  /** Nghe sự kiện cổng đổi; trả hàm huỷ nghe. */
  onUpdateGate(listener: (state: GateState) => void): Promise<() => void>;
  updateNow(): Promise<UpdateResult>;
  /** Mở hộp chọn nơi lưu của hệ thống (phía Rust) rồi xuất; `null` = không mã hoá. */
  exportData(password: string | null): Promise<ExportResult>;
}

/** Lời gọi tới phần Rust của khay (Tauri). Lỗi từ Rust là chuỗi tiếng Việt. */
export async function createTauriApi(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  return {
    status: () => invoke<Status>("status"),
    alerts: (limit = 100) => invoke<Alert[]>("alerts", { limit }),
    addGitignore: (id) => invoke<ActionResult>("add_gitignore", { id }),
    markFalsePositive: (id) => invoke<ActionResult>("mark_false_positive", { id }),
    openGuide: (provider) => invoke<void>("open_guide", { provider }),
    consent: () => invoke<ConsentState>("consent"),
    setConsent: (sensor, granted, privacyVersion) =>
      invoke<ConsentState>("set_consent", { sensor, granted, privacyVersion: privacyVersion ?? null }),
    updateGate: () => invoke<GateState>("update_gate"),
    onUpdateGate: async (listener) => {
      const { listen } = await import("@tauri-apps/api/event");
      return listen<GateState>("update-gate", (event) => listener(event.payload));
    },
    updateNow: () => invoke<UpdateResult>("update_now"),
    exportData: (password) => invoke<ExportResult>("export_data", { password }),
  };
}

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Lỗi không xác định";
}
