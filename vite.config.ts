import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// Port fixe pour Tauri ; la page est construite dans `dist-web/` (`dist/` sert déjà aux DMG).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**", "**/LabPanel/**", "**/build/**"] },
  },
  build: { outDir: "dist-web", emptyOutDir: true, target: "safari16" },
});
