import { defineConfig, devices } from "@playwright/test";

const production = process.env.DEMO_PRODUCTION === "1";
const port = process.env.PLAYWRIGHT_PORT ?? "18189";
const sitePort = process.env.SITE_PORT ?? "9381";
const baseURL = production
  ? `http://127.0.0.1:${port}`
  : process.env.PLAYWRIGHT_BASE_URL ?? "http://127.0.0.1:8080";

export default defineConfig({
  globalSetup: production ? undefined : "./e2e/readiness.ts",
  webServer: production
    ? {
        command: "caddy run --config playwright.Caddyfile --adapter caddyfile",
        env: { PLAYWRIGHT_PORT: port, SITE_PORT: sitePort },
        url: baseURL,
      }
    : undefined,
  testDir: "./e2e",
  outputDir: "./build/playwright/test-results",
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  retries: 0,
  workers: 1,
  timeout: 30_000,
  expect: {
    timeout: 10_000,
  },
  reporter: [
    ["line"],
    ["html", { open: "never", outputFolder: "./build/playwright/report" }],
  ],
  use: {
    baseURL,
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
    video: "retain-on-failure",
  },
  projects: [
    {
      name: "readiness",
      use: { ...devices["Desktop Chrome"], channel: "chromium" },
      testMatch: /readiness\.setup\.ts/,
      timeout: 600_000,
    },
    ...(!production ? [{
      name: "web",
      use: { ...devices["Desktop Chrome"], channel: "chromium" },
      testMatch: /new-document\.spec\.ts/,
      dependencies: ["readiness"],
    }] : []),
    ...(production
      ? (["chromium", "firefox", "webkit"] as const).map((browserName) => ({
          name: browserName,
          use: {
            browserName,
            channel: browserName === "chromium" ? "chromium" : undefined,
            launchOptions: browserName === "webkit" && process.env.WEBKIT_EGL_VENDOR
              ? {
                  env: {
                    ...process.env,
                    __EGL_VENDOR_LIBRARY_FILENAMES: process.env.WEBKIT_EGL_VENDOR,
                    LIBGL_ALWAYS_SOFTWARE: "1",
                  },
                }
              : undefined,
          },
          testMatch: /(?:public-site|new-document)\.spec\.ts/,
          dependencies: ["readiness"],
          // WebKit repeats the gallery and route sequence six times.
          timeout: 600_000,
        }))
      : []),
  ],
});
