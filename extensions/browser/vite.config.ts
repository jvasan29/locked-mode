import { cpSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const rootDir = fileURLToPath(new URL(".", import.meta.url));

export default defineConfig(({ mode }) => {
  const outDir = resolve(rootDir, `dist/${mode}`);
  return {
    build: {
      outDir,
      emptyOutDir: true,
      rollupOptions: {
        input: {
          background: resolve(rootDir, "src/background.ts"),
          popup: resolve(rootDir, "popup.html"),
          blocked: resolve(rootDir, "blocked.html"),
        },
        output: { entryFileNames: "[name].js", chunkFileNames: "chunks/[name]-[hash].js", assetFileNames: "assets/[name][extname]" },
      },
    },
    plugins: [{
      name: "locked-mode-extension-assets",
      closeBundle() {
        mkdirSync(outDir, { recursive: true });
        const manifest = readFileSync(resolve(rootDir, `manifests/${mode}.json`), "utf8");
        writeFileSync(resolve(outDir, "manifest.json"), manifest);
        cpSync(resolve(rootDir, "src/shared.css"), resolve(outDir, "shared.css"));
      },
    }],
  };
});
