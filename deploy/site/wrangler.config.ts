import { defineWranglerConfig } from "wrangler/experimental-config";

export default defineWranglerConfig({
  sendMetrics: false,
  assetsDirectory: "../../target/workers/site",
});
