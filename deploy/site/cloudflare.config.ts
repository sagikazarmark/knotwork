import { defineConfig } from "cf/config";

export default defineConfig(({ mode }) => ({
  worker: {
    name: mode === "staging" ? "knotwork-site-staging" : "knotwork-site",
    compatibilityDate: "2026-10-01",
    workersDev: false,
    previewUrls: true,
    observability: {
      enabled: true,
    },
    domains: [mode === "staging" ? "staging.knotwork.cc" : "knotwork.cc"],
    assets: {
      htmlHandling: "none",
      notFoundHandling: "none",
    },
  },
}));
