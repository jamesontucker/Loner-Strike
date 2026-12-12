// The app's page with a whole fake Loner-Strike behind it (fake-api.ts), to click through in a
// browser with no Rust side:   npm run fake:app   (LS_VITE_PORT picks the port, default 5300)
import { fileURLToPath } from "node:url";
import { defineConfig, mergeConfig } from "vite";
import base from "../../vite.config";
import { fakeApi } from "./fake-api";

const port = Number(process.env.LS_VITE_PORT) || 5300;

export default mergeConfig(
  { ...base, server: { ...base.server, proxy: {} } },
  defineConfig({
    // (fileURLToPath: on Windows a file URL's pathname is "/C:/...")
    root: fileURLToPath(new URL("../..", import.meta.url)),
    // (LS_VITE_CACHE: a cache of its own, so two dev servers sharing node_modules don't fight)
    ...(process.env.LS_VITE_CACHE ? { cacheDir: process.env.LS_VITE_CACHE } : {}),
    server: { port, strictPort: true, host: "127.0.0.1" },
    plugins: [{ name: "ls-fake-api", configureServer: (s) => void s.middlewares.use(fakeApi) }],
  }),
);
