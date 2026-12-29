// The website's radio (site/index.html), every station live in headless Edge, where an MP3 stream
// only starts after ~1 MB unless it's fed in (the site's feed): radio-site-edge.spec.ts. Plain files,
// no app. The page is at 127.0.0.1: SomaFM turns away a localhost Referer and a "HeadlessChrome"
// user agent (a visitor's Edge sends neither).
//   npx playwright test -c tests/radio-site-edge.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_SITE_PORT) || 8764;
const python = process.platform === "win32" ? "python" : "python3";

export default defineConfig({
  testDir: ".",
  testMatch: ["radio-site-edge.spec.ts"],
  timeout: 45_000,
  workers: 1,
  reporter: [["list"]],
  use: { baseURL: `http://127.0.0.1:${port}`, headless: true, launchOptions: { args: ["--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36 Edg/159.0.0.0"] } },
  projects: [{ name: "edge", use: { browserName: "chromium", channel: "msedge", viewport: { width: 1440, height: 900 } } }],
  webServer: {
    command: `${python} -m http.server ${port} --bind 127.0.0.1 --directory ../../../site`,
    url: `http://127.0.0.1:${port}/docs.html`,
    reuseExistingServer: false,
    timeout: 30_000,
    stdout: "ignore",
  },
});
