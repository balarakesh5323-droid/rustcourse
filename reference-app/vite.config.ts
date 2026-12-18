import path from 'node:path';
import { fileURLToPath } from 'node:url';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      '@content': path.resolve(__dirname, '../reference-content'),
    },
  },
  server: {
    fs: {
      allow: [path.resolve(__dirname, '..')],
    },
    proxy: {
      '/api/tts': {
        target: 'http://127.0.0.1:8001',
        changeOrigin: true,
        rewrite: (reqPath) => reqPath.replace(/^\/api\/tts/, ''),
      },
      '/api/opencode': {
        target: 'http://127.0.0.1:4096',
        changeOrigin: true,
        rewrite: (reqPath) => reqPath.replace(/^\/api\/opencode/, ''),
      },
    },
  },
});
