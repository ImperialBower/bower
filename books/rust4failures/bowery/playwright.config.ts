// EPIC-21 Phase 4: the proof runs against the rendered book (`make failures-book`
// writes ../book), served on localhost by serve.mjs. `make bowery-e2e`.
import { defineConfig } from '@playwright/test';

export const PORT = 8719;

export default defineConfig({
  testDir: './e2e',
  timeout: 120_000,
  retries: 0,
  reporter: 'list',
  use: { baseURL: `http://127.0.0.1:${PORT}/`, browserName: 'chromium' },
  webServer: {
    command: `node serve.mjs ${PORT} ../book`,
    url: `http://127.0.0.1:${PORT}/index.html`,
    reuseExistingServer: false,
  },
});
