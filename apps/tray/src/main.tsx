import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";
import { App } from "./App";
import { createTauriApi, type Api } from "./api";

async function boot() {
  const api: Api =
    import.meta.env.VITE_TSUGUARD_MOCK === "1"
      ? (await import("./mockApi")).createMockApi()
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
