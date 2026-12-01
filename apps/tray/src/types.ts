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
