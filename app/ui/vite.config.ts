import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { realpathSync } from "node:fs";

// three.js is only used by the Tools page (loaded on first open) and gets its own chunk,
// cached apart from our code. Only the `three` package itself is named: a manual chunk also
// takes in what its modules import, so naming React Three Fiber here would move React (and
// a CommonJS helper from the smaller 3D packages) out of the start bundle and make the app
// load the 3D chunks at start. R3F and drei land in the Tools page's own chunk instead.
const THREE = /[\\/]node_modules[\\/]three[\\/]/;

// In development the panel API is the Rust server inside the app (port 8027), or the Tools dev
// server `npm run tools:dev` starts (LS_API, docs/TOOLS-DEV.md)
const API = process.env.LS_API || "http://127.0.0.1:8027";

// What the dev server may serve: the repo, plus node_modules where it really lives (a test copy
// of the repo can have it as a link to another folder: Monaco's font then answered 403) and the
// dependency cache wherever a config puts it (each agent's own cacheDir)
const real = (p: string) => {
  try {
    return realpathSync(p);
  } catch {
    return p;
  }
};
const allowCache = {
  name: "ls-allow-cache-dir",
  configResolved(c: { cacheDir: string; server: { fs: { allow: string[] } } }) {
    c.server.fs.allow.push(real(c.cacheDir));
  },
};

export default defineConfig({
  plugins: [react(), allowCache],
  // Each JSON module as JSON.parse("..."), not an object literal: the 45 languages' catalogs
  // (~3,300 files, 139 MB) made the build peak at 7.2 GB of memory, more than a macOS release
  // runner has; with this it peaks at ~4.2 GB and builds twice as fast. (No JSON file is imported
  // by name: every catalog is its default export.)
  json: { stringify: true },
  server: { port: Number(process.env.LS_VITE_PORT) || 5173, fs: { allow: ["../..", real("node_modules")] }, proxy: { "/api": API, "/thumb": API } },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (THREE.test(id)) return "three";
        },
      },
    },
  },
});
