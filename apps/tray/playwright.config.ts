import { defineConfig, devices } from "@playwright/test";

// Kiểm giao diện trong trình duyệt với API GIẢ (VITE_TSUGUARD_MOCK=1) - không cần daemon, không đụng máy.
export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  reporter: "list",
  use: { baseURL: "http://127.0.0.1:1430", trace: "off" },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: "npx vite --port 1430 --strictPort",
    env: { VITE_TSUGUARD_MOCK: "1" },
    url: "http://127.0.0.1:1430",
    reuseExistingServer: false,
    timeout: 120_000,
  },
});
