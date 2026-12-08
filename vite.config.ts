import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  base: "/story-current/",
  plugins: [react()],
  build: { outDir: "dist", sourcemap: true },
  server: { host: "127.0.0.1", port: 4187, strictPort: true },
  preview: { host: "127.0.0.1", port: 4187, strictPort: true },
});

