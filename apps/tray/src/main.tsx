import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";
import { App } from "./App";
import { createTauriApi, type Api } from "./api";
import type { MockOptions } from "./mockApi";

/** Chỉ bản thử (mock): `?gate=warning|critical&lang=en` dựng "bản kê giả", `?state=loading|error|empty` dựng trạng thái danh sách cho Playwright. */
function mockOptions(): MockOptions {
  const q = new URLSearchParams(location.search);
  const gate = q.get("gate");
  const state = q.get("state");
  return {
    state: state === "loading" || state === "error" || state === "empty" ? state : null,
    gate: gate === "warning" ? "warning" : gate === "critical" ? "critical" : null,
    lang: q.get("lang") === "en" ? ("en" as const) : ("vi" as const),
  };
}

async function boot() {
  const api: Api =
    import.meta.env.VITE_TSUGUARD_MOCK === "1"
      ? (await import("./mockApi")).createMockApi(mockOptions())
      : await createTauriApi();
  const root = document.getElementById("root");
  if (root) {
    createRoot(root).render(
      <StrictMode>
        <App api={api} />
      </StrictMode>,
    );
  }
}

void boot();
