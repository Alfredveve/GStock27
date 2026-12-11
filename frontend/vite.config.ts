import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { VitePWA } from 'vite-plugin-pwa'
import { defineConfig } from 'vitest/config'

// L'API Rust écoute sur 8081 (8080 occupé sur ce poste) : proxy en dev, pas de CORS.
const API_TARGET = process.env.VITE_API_TARGET ?? 'http://127.0.0.1:8081'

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
    proxy: { '/api': { target: API_TARGET, changeOrigin: true } },
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test-setup.ts'],
  },
})
