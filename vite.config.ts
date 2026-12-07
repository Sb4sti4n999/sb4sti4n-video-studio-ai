import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Puerto fijo requerido por Tauri para la ventana de desarrollo.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
    watch: {
      ignored: ["**/src-tauri/**", "**/core/**"],
    },
  },
  build: {
    target: "es2022",
    sourcemap: false,
  },
});
