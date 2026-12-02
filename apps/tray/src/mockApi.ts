/**
 * API giả CHỈ cho kiểm thử trình duyệt (Playwright/axe) và Vitest: dữ liệu giả, không đụng máy.
 * Bản build thật không nạp tệp này (chỉ import động khi VITE_TSUGUARD_MOCK=1).
 */
import type { Api } from "./api";
import type { Alert, ConsentState, Status } from "./types";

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

export function createMockApi(): Api {
  const alerts = mockAlerts();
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
  return {
    status: () => Promise.resolve(status),
    alerts: () => Promise.resolve(alerts.map((a) => ({ ...a }))),
    addGitignore: (id) => resolve(id, "gitignored"),
    markFalsePositive: (id) => resolve(id, "false_positive"),
    openGuide: () => Promise.resolve(),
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
  };
}
