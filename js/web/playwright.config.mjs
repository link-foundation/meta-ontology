import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests/e2e',
  timeout: 20_000,
  workers: 1,
  use: { baseURL: 'http://127.0.0.1:4174/meta-ontology/app/' },
  webServer: {
    command:
      'npm run preview -- --host 127.0.0.1 --port 4174 --strictPort --base /meta-ontology/app/',
    url: 'http://127.0.0.1:4174/meta-ontology/app/',
  },
});
