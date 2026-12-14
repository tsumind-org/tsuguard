/**
 * API giả CHỈ cho kiểm thử trình duyệt (Playwright/axe) và Vitest: dữ liệu giả, không đụng máy.
 * Bản build thật không nạp tệp này (chỉ import động khi VITE_TSUGUARD_MOCK=1).
 */
import type { Api } from "./api";
import type { Alert, ConsentState, GateState, Status } from "./types";

const NOW = 1_796_200_000; // 02/12/2026

function alert(id: number, patch: Partial<Alert>): Alert {
  return {
    id,
    sensor: "S4",
    severity: "cao",
    title: "Tsu Guard: secret trong tệp CHƯA bị gitignore",
    body: "GitHub Personal Access Token ghp_…[40] - mức cao. Thêm tệp vào .gitignore hoặc chuyển secret ra .env.",
    location: `/home/dev/projects/demo/config-${id}.js dòng 3`,
    rule: "github-pat",
    first_seen: NOW - id * 600,
    last_seen: NOW - id * 600,
    count: 1,
    delivery: "toast",
    resolution: null,
    resolved_at: null,
    guide: { id: "github", provider: "GitHub", url: "https://github.com/settings/tokens" },
    ...patch,
  };
}

export function mockAlerts(): Alert[] {
  const list: Alert[] = [
    alert(1, {}),
    alert(2, {
      severity: "nghiêm trọng",
      body: "AWS Secret Access Key AKIA…[40] - mức nghiêm trọng. Thêm tệp vào .gitignore hoặc chuyển secret ra .env.",
      rule: "tsuguard-aws-secret-key",
      guide: {
        id: "aws",
        provider: "AWS",
        url: "https://console.aws.amazon.com/iam/home#/security_credentials",
      },
    }),
    alert(3, {
      sensor: "S8",
      severity: "high",
      title: "Tsu Guard: Infatica proxyware",
      body: "Tiến trình: infatica_agent.exe",
      location: "infatica_agent.exe",
      guide: null,
      delivery: "history",
    }),
  ];
  for (let id = 4; id <= 14; id += 1) {
    // Giống daemon thật (store.rs `resolve`): resolution và resolved_at luôn đi cùng nhau; mô tả khớp mức độ.
    const resolved = id % 2 === 1;
    list.push(
      alert(id, {
        severity: "trung bình",
        body: "GitHub Personal Access Token ghp_…[40] - mức trung bình. Thêm tệp vào .gitignore hoặc chuyển secret ra .env.",
        resolution: resolved ? "gitignored" : null,
        resolved_at: resolved ? NOW : null,
      }),
    );
  }
  return list;
}

/** "Bản kê giả": cổng khoá với văn bản đúng như phần Rust soạn (`lock_text_in`, APP_INTEGRITY 2.2). */
export function mockGate(badge: "warning" | "critical" | null, lang: "vi" | "en" = "vi"): GateState {
  const version = "26.12.0101";
  const latest = badge === "critical" ? "26.12.2801" : "26.12.1501";
  const locked = badge !== null;
  const lock = !locked
    ? null
    : lang === "vi"
      ? {
          title: "Cần cập nhật ứng dụng",
          body: `Đã có phiên bản ${latest}. Để bảo vệ an toàn cho bạn và hệ thống, phiên bản ${version} không còn được sử dụng. Vui lòng cập nhật lên phiên bản mới nhất.`,
          update_now: "Cập nhật ngay",
          export: "Xuất dữ liệu",
        }
      : {
          title: "Update required",
          body: `Version ${latest} is available. To keep you and the system safe, version ${version} can no longer be used. Please update to the latest version.`,
          update_now: "Update now",
          export: "Export data",
        };
  return {
    gate: locked ? "update_required" : "current",
    version,
    latest,
    url: locked ? "https://github.com/tsumind-org/tsuguard/releases/latest" : null,
    behind: badge === "critical" ? 3 : badge === "warning" ? 1 : null,
    badge,
    label: null,
    lang,
    sticky: false,
    error: null,
    lock,
    windows: true,
  };
}

export interface MockOptions {
  gate?: "warning" | "critical" | null;
  lang?: "vi" | "en";
  /** Trạng thái danh sách để kiểm thiết kế (PB4): đang tải mãi, daemon lỗi, hoặc chưa có cảnh báo nào. */
  state?: "loading" | "error" | "empty" | null;
}

export function createMockApi(options: MockOptions = {}): Api {
  const gate = mockGate(options.gate ?? null, options.lang ?? "vi");
  const alerts = options.state === "empty" ? [] : mockAlerts();
  const status: Status = {
    version: "0.1.0",
    pid: 4242,
    started: NOW - 3600,
    roots: ["/home/dev/projects"],
    watched_dirs: 128,
    key_backend: "DPAPI Windows (CurrentUser)",
    alerts_seen: alerts.length,
    notifications: 3,
    suppressed: 0,
    last_posture: NOW - 300,
    last_posture_findings: 0,
    errors: [],
    clipboard: "tắt (chưa đồng ý)",
  };
  const consent: ConsentState = {
    privacy_version: 1,
    clipboard: { active: false, granted_at: null, granted_version: null, available: true },
  };
  const resolve = (id: number, resolution: "gitignored" | "false_positive") => {
    const found = alerts.find((a) => a.id === id);
    if (!found) return Promise.reject("không có cảnh báo này");
    found.resolution = resolution;
    found.resolved_at = NOW;
    return Promise.resolve({
      ok: true,
      result: {
        outcome: "added" as const,
        file: resolution === "gitignored" ? "/home/dev/projects/demo/.gitignore" : "/home/dev/projects/demo/.tsuguard.toml",
        relative: `config-${id}.js`,
        warning: null,
      },
    });
  };
  const load = <T,>(value: () => T): Promise<T> =>
    options.state === "loading"
      ? new Promise<T>(() => {})
      : options.state === "error"
        ? Promise.reject("không kết nối được daemon (socket không tồn tại)")
        : Promise.resolve(value());
  return {
    status: () => load(() => status),
    alerts: () => load(() => alerts.map((a) => ({ ...a }))),
    setWindowTheme: () => Promise.resolve(),
    addGitignore: (id) => resolve(id, "gitignored"),
    markFalsePositive: (id) => resolve(id, "false_positive"),
    guideUrl: () => Promise.resolve("https://github.com/settings/tokens"),
    consent: () => Promise.resolve(structuredClone(consent)),
    setConsent: (sensor, granted, privacyVersion) => {
      if (sensor !== "clipboard") return Promise.reject(`cảm biến không cần đồng ý: ${sensor}`);
      if (granted && privacyVersion !== consent.privacy_version) {
        return Promise.reject(`văn bản quyền riêng tư đã đổi (v${consent.privacy_version}); đọc lại rồi đồng ý`);
      }
      consent.clipboard = granted
        ? { ...consent.clipboard, active: true, granted_at: NOW, granted_version: consent.privacy_version }
        : { ...consent.clipboard, active: false, granted_at: null, granted_version: null };
      status.clipboard = granted ? "bật (wl-paste)" : "tắt (chưa đồng ý)";
      return Promise.resolve(structuredClone(consent));
    },
    updateGate: () => Promise.resolve(structuredClone(gate)),
    onUpdateGate: () => Promise.resolve(() => {}),
    updateNow: () =>
      Promise.resolve({
        mode: "error" as const,
        kind: "unavailable" as const,
        manual_url: "https://github.com/tsumind-org/tsuguard/releases/latest",
      }),
    onUpdateProgress: () => Promise.resolve(() => {}),
    cancelUpdate: () => Promise.resolve(),
    updateFailedBefore: () => Promise.resolve(false),
    externalCheck: (url) => {
      // Mô phỏng tối thiểu danh sách trắng của Rust (bản thật + bảng ca đầy đủ ở src-tauri/src/external.rs).
      try {
        const u = new URL(url);
        const ok =
          u.protocol === "https:" &&
          (u.hostname === "tsumind.com" ||
            u.hostname.endsWith(".tsumind.com") ||
            (u.hostname === "github.com" && (u.pathname.startsWith("/tsumind-org/") || u.pathname === "/settings/tokens")));
        return Promise.resolve(ok ? { url: u.href, host: u.hostname } : null);
      } catch {
        return Promise.resolve(null);
      }
    },
    openExternal: () => Promise.resolve(),
    exportData: (password) =>
      Promise.resolve({
        out: "C:\\Users\\dev\\Documents\\tsuguard-du-lieu.tsubak",
        encrypted: password !== null,
        bytes: 25_408,
        files: [
          { path: "history.jsonl", size: 18_204 },
          { path: "alerts.json", size: 6_120 },
          { path: "config.toml", size: 1_084 },
        ],
      }),
  };
}
