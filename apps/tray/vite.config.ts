import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import { fileURLToPath } from "node:url";

const repoRoot = fileURLToPath(new URL("../..", import.meta.url));

// Tauri: cổng cố định, không mở ra mạng LAN; token giao diện nạp từ .standards (ngoài thư mục app).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
    fs: { allow: [repoRoot] },
  },
  preview: { port: 4173, strictPort: true, host: "127.0.0.1" },
  build: {
    target: "es2022",
    sourcemap: false,
  },
  test: {
    environment: "jsdom",
    globals: true,
    include: ["src/**/*.test.{ts,tsx}"],
    setupFiles: ["src/setupTests.ts"],
    // jsdom + truy vấn theo vai trò chậm ở lần render đầu trên máy tải nặng.
    testTimeout: 20000,
  },
});
