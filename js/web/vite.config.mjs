import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  esbuild: { jsx: 'automatic' },
  server: { fs: { allow: ['..'] } },
  build: {
    rollupOptions: { output: { manualChunks: { cytoscape: ['cytoscape'] } } },
  },
});
