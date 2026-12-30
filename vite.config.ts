import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// Port fixe pour Tauri ; la page est construite dans `dist-web/` (`dist/` sert déjà aux DMG).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // `TAURI_ENV_DEBUG` : build de développement, même avec `tauri build --debug` (voir `src/updates.ts`).
  envPrefix: ["VITE_", "TAURI_ENV_DEBUG"],
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**", "**/swift/**", "**/build/**"] },
  },
  build: { outDir: "dist-web", emptyOutDir: true, target: "safari16" },
  // `aervorn-ui` est publié en TypeScript : Vitest doit le transformer.
  test: { server: { deps: { inline: ["aervorn-ui"] } } },
});
