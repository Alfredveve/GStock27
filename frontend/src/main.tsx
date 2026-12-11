import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import App from './App'
import { AppUpdate } from './components/AppUpdate'
import './index.css'
import { installSnapshotPurge } from './features/offline/privacy'
import { ApiError } from './lib/api'

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      // Pas de nouvel essai sur une erreur métier (4xx).
      retry: (count, e) => !(e instanceof ApiError && e.status < 500) && count < 2,
    },
  },
})

// Instantané hors ligne (données clients) effacé hors session.
installSnapshotPurge()

const root = document.getElementById('root')
if (root) {
  createRoot(root).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <App />
        <AppUpdate />
      </QueryClientProvider>
    </StrictMode>,
  )
}
