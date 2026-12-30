import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { readFileSync } from 'node:fs'
import { VitePWA } from 'vite-plugin-pwa'
import { configDefaults, defineConfig } from 'vitest/config'

// L'API Rust écoute sur 8081 (8080 occupé sur ce poste) : proxy en dev, pas de CORS.
const API_TARGET = process.env.VITE_API_TARGET ?? 'http://127.0.0.1:8081'

// HTTPS sur le réseau local (téléphone) : le mode hors ligne (service worker, IndexedDB protégé)
// exige un contexte sécurisé. Certificat fourni par l'environnement (mkcert), jamais versionné.
const HTTPS =
  process.env.VITE_HTTPS_CERT && process.env.VITE_HTTPS_KEY
    ? { cert: readFileSync(process.env.VITE_HTTPS_CERT), key: readFileSync(process.env.VITE_HTTPS_KEY) }
    : undefined

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
    // Application installable : seul le shell (HTML/JS/CSS/polices/icônes) est mis en cache.
    // Jamais l'API : les données hors ligne vivent dans IndexedDB (features/offline/).
    VitePWA({
      registerType: 'prompt',
      includeAssets: ['favicon.svg'],
      workbox: {
        globPatterns: ['**/*.{js,css,html,svg,png,woff2}'],
        navigateFallback: '/index.html',
        navigateFallbackDenylist: [/^\/api\//],
        runtimeCaching: [],
        maximumFileSizeToCacheInBytes: 4 * 1024 * 1024,
      },
      manifest: {
        name: 'GStock27',
        short_name: 'GStock27',
        description: 'Gestion commerciale du dépôt de boissons',
        lang: 'fr',
        start_url: '/',
        scope: '/',
        display: 'standalone',
        background_color: '#0b3540',
        theme_color: '#0b3540',
        icons: [
          { src: '/pwa-192.png', sizes: '192x192', type: 'image/png' },
          { src: '/pwa-512.png', sizes: '512x512', type: 'image/png' },
          { src: '/pwa-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
    }),
  ],
  server: {
    https: HTTPS,
    proxy: { '/api': { target: API_TARGET, changeOrigin: true } },
  },
  preview: {
    https: HTTPS,
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test-setup.ts'],
    // Les parcours Playwright (e2e/) ne sont pas des tests Vitest.
    exclude: [...configDefaults.exclude, 'e2e/**'],
  },
})
