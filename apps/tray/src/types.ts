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
