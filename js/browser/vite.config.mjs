import { defineConfig } from 'vite';

export default defineConfig({
  // The Pages project prefix and the app subdirectory are both relocatable.
  base: './',
  esbuild: { jsx: 'automatic' },
  build: {
    assetsInlineLimit: 0,
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes('/node_modules/@xyflow/')) return 'graph';
          if (id.includes('/node_modules/@link-foundation/')) return 'navigation';
        },
      },
    },
  },
});
