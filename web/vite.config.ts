import { defineConfig } from "vitest/config";

export default defineConfig({
  base: "/addendum-relay/",
  build: { target: "es2022", sourcemap: true },
  test: { environment: "node", include: ["src/**/*.test.ts"] }
});
