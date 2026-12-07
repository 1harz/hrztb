import { defineConfig } from "vite";
import { resolve } from "path";

export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        dock: resolve(__dirname, "dock.html"),
        "control-center": resolve(__dirname, "control-center.html"),
      },
    },
  },
});
