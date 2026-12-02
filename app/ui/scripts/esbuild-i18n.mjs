// For the node tests esbuild bundles: Vite's import.meta.glob of the English catalogs in
// src/i18n/index.ts becomes plain imports of src/locales/en/*.json, so text comes out in
// English there too (other languages aren't loaded in tests).
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export function i18nGlob(root) {
  const en = join(root, "src/locales/en");
  return {
    name: "i18n-glob",
    setup(b) {
      b.onLoad({ filter: /[\\/]src[\\/]i18n[\\/]index\.ts$/ }, (a) => {
        const files = readdirSync(en).filter((f) => f.endsWith(".json"));
        const imports = files.map((f, i) => `import c${i} from ${JSON.stringify(resolve(en, f))};`).join("\n");
        const map = `{ ${files.map((f, i) => `${JSON.stringify(`../locales/en/${f}`)}: c${i}`).join(", ")} }`;
        let src = readFileSync(a.path, "utf8");
        src = src.replace(/import\.meta\.glob<Catalog>\("\.\.\/locales\/en\/\*\.json", \{ eager: true, import: "default" \}\)/, map);
        return { contents: `${imports}\n${src}`, loader: "ts" };
      });
    },
  };
}
