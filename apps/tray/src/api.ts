import type { ActionResult, Alert, Status } from "./types";

export interface Api {
  status(): Promise<Status>;
  alerts(limit?: number): Promise<Alert[]>;
  addGitignore(id: number): Promise<ActionResult>;
  markFalsePositive(id: number): Promise<ActionResult>;
  openGuide(provider: string): Promise<void>;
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
  };
}

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Lỗi không xác định";
}
