import { cpSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => {
  const outDir = resolve(__dirname, `dist/${mode}`);
  return {
    build: {
      outDir,
      emptyOutDir: true,
      rollupOptions: {
        input: {
          background: resolve(__dirname, "src/background.ts"),
          popup: resolve(__dirname, "popup.html"),
          blocked: resolve(__dirname, "blocked.html"),
        },
        output: { entryFileNames: "[name].js", chunkFileNames: "chunks/[name]-[hash].js", assetFileNames: "assets/[name][extname]" },
      },
    },
    plugins: [{
      name: "locked-mode-extension-assets",
      closeBundle() {
        mkdirSync(outDir, { recursive: true });
        const manifest = readFileSync(resolve(__dirname, `manifests/${mode}.json`), "utf8");
        writeFileSync(resolve(outDir, "manifest.json"), manifest);
        cpSync(resolve(__dirname, "src/shared.css"), resolve(outDir, "shared.css"));
      },
    }],
  };
});
