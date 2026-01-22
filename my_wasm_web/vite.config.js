import { defineConfig } from 'vite';
import path from 'path';
import wasm from 'vite-plugin-wasm';

export default defineConfig({
  base: './',
  plugins: [
    wasm()
  ],
  build: {
    outDir: path.resolve(__dirname, './dist'),
    emptyOutDir: true,
    rollupOptions: {
      output: {
        manualChunks: undefined
      }
    }
  },
  server: {
    port: 3001
  },
  optimizeDeps: {
    exclude: ['@wasm-tool/wasm-pack-plugin']
  },
  worker: {
    format: 'es'
  }
});
