import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";
import { App } from "./App";
import { createTauriApi, type Api } from "./api";

/** Chỉ bản thử (mock): `?gate=warning|critical&lang=en` dựng "bản kê giả" cho Playwright. */
function mockOptions(): { gate: "warning" | "critical" | null; lang: "vi" | "en" } {
  const q = new URLSearchParams(location.search);
  const gate = q.get("gate");
  return {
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
