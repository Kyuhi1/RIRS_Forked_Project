import { defineConfig } from '@playwright/test'

// E2E tests start their own backend and frontend on separate ports,
// so they never touch the development app and its database.
export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  timeout: 60_000,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  use: {
    baseURL: 'http://localhost:5190',
    locale: 'sl-SI',
    video: 'retain-on-failure',
  },
  webServer: [
    {
      command: 'cargo run -p api',
      cwd: '../backend',
      url: 'http://localhost:8090/api/v1/categories',
      timeout: 600_000,
      // test values only, the database is thrown away
      env: {
        PORT: '8090',
        DATABASE_URL: 'postgres://popravi:popravi@localhost:55432/popravi_e2e',
        JWT_SECRET: 'e2e-test-secret',
        ADMIN_EMAIL: 'admin@popravi.test',
        ADMIN_PASSWORD: 'demogeslo',
        DEMO_PASSWORD: 'demogeslo',
      },
    },
    {
      command: 'npm run dev -- --port 5190 --strictPort',
      url: 'http://localhost:5190',
      env: { API_PROXY_TARGET: 'http://localhost:8090', VITE_API_URL: '' },
    },
  ],
})
