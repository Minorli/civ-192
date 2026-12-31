import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
    sourcemap: false,
    assetsInlineLimit: 4096,
  },
  server: {
    port: 5192,
    strictPort: false,
    proxy: {
      '/api': {
        target: 'http://127.0.0.1:9192',
        changeOrigin: true,
      },
      '/ws': {
        target: 'ws://127.0.0.1:9192',
        ws: true,
        changeOrigin: true,
      },
    },
  },
});
