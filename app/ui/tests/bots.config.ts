// The Bots and Play pages' tests (bots-tabs.spec.ts, play-page.spec.ts): the app's own page with every request faked, so it
// needs only Vite, not the Rust side:
//   npx playwright test -c tests/bots.config.ts
// (deck.spec.ts needs the whole fake app's server, so it runs from tests/deck.config.ts instead)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5247;

export default defineConfig({
  testDir: ".",
  testMatch: ["play-pickers.spec.ts", "bots-tabs.spec.ts", "bot-voices.spec.ts", "micspam.spec.ts", "bot-sprays.spec.ts", "play-page.spec.ts", "play-maps.spec.ts", "play-surf.spec.ts", "play-jump.spec.ts", "career*.spec.ts", "nav-hubs.spec.ts", "botfriends.spec.ts", "server-sections.spec.ts", "side-nav.spec.ts", "small-screens.spec.ts", "color-vision.spec.ts", "server-bot-voices.spec.ts", "skin-studio-fake.spec.ts", "botmemory.spec.ts", "skins2-fake.spec.ts", "hub-keys.spec.ts", "server-moved-links.spec.ts", "browser-join-restart.spec.ts", "weapons-undo-select.spec.ts", "host-r4b16.spec.ts", "auto-radar.spec.ts", "jump-index.spec.ts", "jump-settings.spec.ts", "bots-groups.spec.ts", "overlay-round.spec.ts", "play-hub.spec.ts", "mode-groups.spec.ts", "whats-new-200.spec.ts", "remove-everything.spec.ts", "number-slider.spec.ts", "resolution.spec.ts", "play-server-name.spec.ts"],
  timeout: 15_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
