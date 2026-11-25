// EPIC-25 item 18: the proof runs against the rendered sample book (`make book`
// writes ../book), served on localhost by serve.mjs. `make hello-e2e`.
import { defineConfig } from '@playwright/test';

export const PORT = 8725;

export default defineConfig({
  testDir: './tests',
  timeout: 60_000,
  retries: 0,
  reporter: 'list',
  use: { baseURL: `http://127.0.0.1:${PORT}/`, browserName: 'chromium' },
  webServer: {
    command: `node serve.mjs ${PORT} ../book`,
    url: `http://127.0.0.1:${PORT}/index.html`,
    reuseExistingServer: false,
  },
});
