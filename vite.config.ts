import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// @ts-expect-error - process is a Node.js global
const host = process.env.TAURI_DEV_HOST;

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  plugins: [react()],

  // Vite options tailored for Tauri development
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 不監看 Rust src 變化,讓 Tauri 自己處理
      ignored: ['**/src-tauri/**'],
    },
  },

  // 為 monaco-editor 啟用 worker
  build: {
    rollupOptions: {
      output: {
        manualChunks: {
          monaco: ['monaco-editor'],
          xterm: ['@xterm/xterm', '@xterm/addon-fit', '@xterm/addon-webgl', '@xterm/addon-search'],
        },
      },
    },
  },
}));
