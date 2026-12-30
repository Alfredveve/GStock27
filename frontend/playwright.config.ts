import { defineConfig, devices } from '@playwright/test'

/**
 * Parcours de bout en bout : vrai backend Rust + base PostgreSQL dédiée + interface Vite.
 *
 * Prérequis (base jetable, jamais la base de production ni la base de développement) :
 *   E2E_DATABASE_URL  ex. postgres://postgres:…@localhost:5432/gstock27_playwright
 *                     (base créée à la main : `CREATE DATABASE gstock27_playwright`)
 *   E2E_ADMIN_PASSWORD  mot de passe du premier Admin (créé au premier démarrage, 8 caractères min.)
 *   E2E_ADMIN_USERNAME  optionnel, défaut `e2e-admin`
 *
 * Le navigateur est Chrome installé sur le poste (`channel: 'chrome'`) : pas de téléchargement.
 */

const DATABASE_URL = process.env.E2E_DATABASE_URL
const ADMIN_PASSWORD = process.env.E2E_ADMIN_PASSWORD
const ADMIN_USERNAME = process.env.E2E_ADMIN_USERNAME ?? 'e2e-admin'

if (!DATABASE_URL || !ADMIN_PASSWORD) {
  throw new Error('Tests e2e : définir E2E_DATABASE_URL (base dédiée) et E2E_ADMIN_PASSWORD.')
}

const API_PORT = 8083
const WEB_PORT = 5174
export const API_URL = `http://127.0.0.1:${API_PORT}`
export const ADMIN = { username: ADMIN_USERNAME, password: ADMIN_PASSWORD }

export default defineConfig({
  testDir: './e2e',
  fullyParallel: false,
  workers: 1,
  retries: process.env.CI ? 1 : 0,
  reporter: [['list'], ['html', { open: 'never' }]],
  use: {
    baseURL: `http://127.0.0.1:${WEB_PORT}`,
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },
  projects: [
    {
      name: 'chrome',
      use: { ...devices['Desktop Chrome'], channel: 'chrome' },
    },
  ],
  webServer: [
    {
      command: 'cargo run',
      cwd: '../backend',
      url: `${API_URL}/api/v1/health`,
      reuseExistingServer: false,
      timeout: 600_000,
      env: {
        DATABASE_URL,
        PORT: String(API_PORT),
        JWT_SECRET: process.env.E2E_JWT_SECRET ?? 'e2e-local-secret-not-for-production-0123456789',
        BOOTSTRAP_ADMIN_USERNAME: ADMIN.username,
        BOOTSTRAP_ADMIN_PASSWORD: ADMIN.password,
        BUSINESS_TIMEZONE: 'UTC',
      },
    },
    {
      command: `npm run dev -- --port ${WEB_PORT} --strictPort --host 127.0.0.1 --bypass-lock`,
      url: `http://127.0.0.1:${WEB_PORT}`,
      reuseExistingServer: false,
      env: { VITE_API_TARGET: API_URL },
    },
  ],
})
