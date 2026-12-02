import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Kiseki Anime usa el puerto 1420 para el frontend en desarrollo (Tauri).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    target: "es2021",
    sourcemap: false,
  },
});
