import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "knotwork-site",
    compatibilityDate: "2026-10-01",
    workersDev: false,
    previewUrls: true,
    observability: {
      enabled: true,
    },
    domains: ["knotwork.cc"],
    assets: {
      htmlHandling: "none",
      notFoundHandling: "none",
    },
  },
});
