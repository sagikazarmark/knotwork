import { defineConfig } from "cf/config";

export default defineConfig(({ mode }) => ({
  worker: {
    name: mode === "staging" ? "knotwork-studio-staging" : "knotwork-studio",
    compatibilityDate: "2026-10-01",
    workersDev: false,
    previewUrls: true,
    observability: {
      enabled: true,
    },
    domains: [mode === "staging" ? "studio-staging.knotwork.cc" : "studio.knotwork.cc"],
    assets: {
      // The service worker precaches /index.html. Only the routes listed
      // in _redirects should resolve to it; missing modules must return 404.
      htmlHandling: "none",
      notFoundHandling: "none",
    },
  },
}));
