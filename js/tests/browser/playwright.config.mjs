import { defineConfig, devices } from '@playwright/test';
import { fileURLToPath } from 'node:url';

export default defineConfig({
  testDir: '.',
  timeout: 25_000,
  workers: 1,
  reporter: 'line',
  use: {
    ...devices['Desktop Chrome'],
    baseURL: 'http://localhost:4173/meta-ontology/app/',
    trace: 'retain-on-failure',
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE },
  },
  webServer: {
    command: 'node tests/browser/serve.mjs',
    cwd: fileURLToPath(new URL('../..', import.meta.url)),
    url: 'http://localhost:4173/meta-ontology/app/',
    reuseExistingServer: !process.env.CI,
  },
});
