import { defineConfig } from '@playwright/test'

// Runs against the production build (`pnpm build` first) served by `vite preview`, in the
// system's Chrome.
export default defineConfig({
  testDir: 'e2e',
  timeout: 120_000,
  use: {
    baseURL: 'http://127.0.0.1:4173',
    channel: 'chrome'
  },
  webServer: {
    command: 'pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: false
  }
})
