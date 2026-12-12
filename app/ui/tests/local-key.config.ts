// The window's key check (local-key.spec.ts) against a server started by hand (see the spec)
import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: ".",
  testMatch: ["local-key.spec.ts"],
  timeout: 60_000,
  workers: 1,
  reporter: [["list"]],
  use: { headless: true },
  projects: [
    { name: "edge", use: { browserName: "chromium", channel: process.env.LS_PW_CHANNEL || undefined } },
    { name: "webkit", use: { browserName: "webkit" } },
  ],
});
