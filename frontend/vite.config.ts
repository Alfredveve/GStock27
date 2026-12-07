import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

// L'API Rust écoute sur 8081 (8080 occupé sur ce poste) : proxy en dev, pas de CORS.
const API_TARGET = process.env.VITE_API_TARGET ?? 'http://127.0.0.1:8081'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    proxy: { '/api': { target: API_TARGET, changeOrigin: true } },
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test-setup.ts'],
  },
})
