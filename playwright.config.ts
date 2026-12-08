import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: false,
  retries: 0,
  reporter: [["html", { open: "never" }], ["list"]],
  use: { baseURL: "http://127.0.0.1:4187/story-current/", trace: "retain-on-failure", screenshot: "only-on-failure" },
  webServer: { command: "npm run build && npm exec vite preview", url: "http://127.0.0.1:4187/story-current/", reuseExistingServer: false, timeout: 180_000 },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"] } },
    { name: "mobile", use: { ...devices["Pixel 7"] } },
  ],
});

