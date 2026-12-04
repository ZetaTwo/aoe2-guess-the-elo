import { fileURLToPath, URL } from 'node:url'

import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import wasm from 'vite-plugin-wasm'

export default defineConfig({
  plugins: [vue(), wasm()],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
      // The anonymizer, built by `pnpm build:wasm`
      'guess-elo-wasm': fileURLToPath(
        new URL('../crates/guess-elo-wasm/pkg/guess_elo_wasm.js', import.meta.url)
      )
    }
  },
  build: {
    target: 'es2022'
  }
})
