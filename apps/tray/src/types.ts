/** Dữ liệu đi qua IPC - ĐÃ CHE, không bao giờ chứa giá trị secret. */
export interface Guide {
  id: string;
  provider: string;
  url: string;
}

export type Resolution = "gitignored" | "false_positive";

export interface Alert {
  id: number;
  sensor: string;
  severity: string;
  title: string;
  body: string;
  location: string;
  rule?: string;
  first_seen: number;
  last_seen: number;
  count: number;
  delivery: string | null;
  resolution: Resolution | null;
  resolved_at: number | null;
  guide: Guide | null;
}

export interface Status {
  version: string;
  pid: number;
  started: number;
  roots: string[];
  watched_dirs: number;
  key_backend: string;
  alerts_seen: number;
  notifications: number;
  suppressed: number;
  last_posture: number | null;
  last_posture_findings: number | null;
  errors: string[];
  /** Trạng thái S6 (vd. "tắt (chưa đồng ý)", "bật (wl-paste)"). Daemon cũ không có trường này. */
  clipboard?: string;
}

/** Đồng ý cho cảm biến xâm phạm riêng tư (ADR-0009). Mặc định TẮT. */
export interface ConsentState {
  /** Phiên bản văn bản quyền riêng tư daemon đang áp dụng; bật phải gửi đúng số này. */
  privacy_version: number;
  clipboard: {
    active: boolean;
    granted_at: number | null;
    granted_version: number | null;
    /** Máy có công cụ đọc clipboard (wl-paste/xclip) hay không. */
    available: boolean;
  };
}

export interface ActionResult {
  ok: boolean;
  result: {
    outcome: "added" | "already_present";
    file: string;
    relative: string;
    warning: string | null;
  };
}

/** Văn bản modal khoá NGUYÊN VĂN do phần Rust soạn từ `tsuguard_core::update::lock_text_in` (APP_INTEGRITY 2.2). */
export interface LockText {
  title: string;
  body: string;
  update_now: string;
  export: string;
}

/** Trạng thái cổng phiên bản (lệnh `update_gate` / sự kiện `update-gate`). Giao diện chỉ đọc, không tự suy luật. */
export interface GateState {
  gate: "not_applicable" | "unknown" | "current" | "update_required" | "no_cli";
  version: string | null;
  latest: string | null;
  url: string | null;
  behind: number | null;
  badge: "warning" | "critical" | null;
  label: string | null;
  lang: "vi" | "en";
  sticky: boolean;
  error: string | null;
  /** Chỉ có khi `gate === "update_required"`. */
  lock: LockText | null;
  /** Khay Windows: chỉ xuất dữ liệu phía Windows (dữ liệu trong WSL xuất bằng CLI trong WSL). */
  windows: boolean;
}

export type UpdateResult = { mode: "install" } | { mode: "browser"; url: string; reason: string };

/** Kết quả `export_data`: người dùng huỷ hộp chọn nơi lưu, hoặc JSON của `tsuguard export --json`. */
export type ExportResult =
  | { cancelled: true }
  | { cancelled?: false; out: string; encrypted: boolean; bytes: number; files: { path: string; size: number }[] };
