import { useAuth } from '../stores/auth'

const BASE = '/api/v1'

/** Erreur uniforme de l'API : `{ "error": { "code", "message" } }`. */
export class ApiError extends Error {
  readonly status: number
  readonly code: string

  constructor(status: number, code: string, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
  }
}

type Query = Record<string, string | number | boolean | null | undefined>

function url(path: string, query?: Query): string {
  const params = new URLSearchParams()
  for (const [k, v] of Object.entries(query ?? {})) {
    if (v !== undefined && v !== null && v !== '') params.set(k, String(v))
  }
  const qs = params.toString()
  return `${BASE}${path}${qs ? `?${qs}` : ''}`
}

async function toError(res: Response): Promise<ApiError> {
  // Proxy de dev / passerelle : API arrêtée ou injoignable.
  if (res.status === 502 || res.status === 503 || res.status === 504) {
    return new ApiError(res.status, 'SERVER_UNAVAILABLE', 'Serveur injoignable, réessayez dans un instant.')
  }
  try {
    const body = (await res.json()) as { error?: { code?: string; message?: string } }
    return new ApiError(
      res.status,
      body.error?.code ?? 'HTTP_ERROR',
      body.error?.message ?? res.statusText,
    )
  } catch {
    return new ApiError(res.status, 'HTTP_ERROR', res.statusText || 'Erreur réseau')
  }
}

async function send(
  method: string,
  path: string,
  opts: { query?: Query; body?: unknown; headers?: Record<string, string>; timeoutMs?: number } = {},
) {
  const token = useAuth.getState().token
  const headers: Record<string, string> = { ...opts.headers }
  if (token) headers.Authorization = `Bearer ${token}`
  if (opts.body !== undefined) headers['Content-Type'] = 'application/json'
  // Délai maximal (lien à moitié mort : Wi-Fi associé, serveur injoignable) → TimeoutError,
  // traitée comme une coupure réseau (`isNetworkError`) : la caisse bascule hors ligne.
  const ctrl = opts.timeoutMs ? new AbortController() : null
  const timer = ctrl
    ? setTimeout(() => ctrl.abort(new DOMException('Délai dépassé', 'TimeoutError')), opts.timeoutMs)
    : undefined
  let res: Response
  try {
    res = await fetch(url(path, opts.query), {
      method,
      headers,
      body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
      signal: ctrl?.signal,
    })
  } finally {
    clearTimeout(timer)
  }
  // Déconnexion forcée : la file hors ligne (IndexedDB) est conservée pour un envoi ultérieur.
  if (res.status === 401 && token) useAuth.getState().logout()
  if (res.status === 304) return res
  if (!res.ok) {
    const err = await toError(res)
    // Mot de passe réinitialisé par un Admin pendant la session : écran de changement.
    if (err.code === 'PASSWORD_CHANGE_REQUIRED') {
      const { user, setUser } = useAuth.getState()
      if (user && !user.must_change_password) setUser({ ...user, must_change_password: true })
    }
    throw err
  }
  return res
}

/** Corps JSON, ou `undefined` pour une réponse sans contenu (204, 202 vide…). */
async function json<T>(res: Response): Promise<T> {
  if (res.status === 204) return undefined as T
  const text = await res.text()
  return (text ? JSON.parse(text) : undefined) as T
}

export const api = {
  async get<T>(path: string, query?: Query): Promise<T> {
    return json<T>(await send('GET', path, { query }))
  },
  async post<T>(path: string, body?: unknown, opts: { timeoutMs?: number } = {}): Promise<T> {
    return json<T>(await send('POST', path, { body, ...opts }))
  },
  async patch<T>(path: string, body?: unknown): Promise<T> {
    return json<T>(await send('PATCH', path, { body }))
  },
  async put<T>(path: string, body?: unknown): Promise<T> {
    return json<T>(await send('PUT', path, { body }))
  },
  async delete<T>(path: string): Promise<T> {
    return json<T>(await send('DELETE', path))
  },
  /** GET conditionnel (`If-None-Match`) : `null` si inchangé (304), sinon corps et ETag. */
  async getIfChanged<T>(
    path: string,
    etag: string | null,
    opts: { timeoutMs?: number } = {},
  ): Promise<{ data: T; etag: string | null } | null> {
    const res = await send('GET', path, { headers: etag ? { 'If-None-Match': etag } : {}, ...opts })
    if (res.status === 304) return null
    return { data: await json<T>(res), etag: res.headers.get('ETag') }
  },
  /**
   * Envoi d'un fichier brut (corps = octets du fichier, `Content-Type` fourni). Un 422 porte un
   * rapport métier (erreurs de lignes) : il est renvoyé comme réponse, pas comme `ApiError`.
   */
  async upload<T>(path: string, file: Blob, contentType: string, query?: Query): Promise<{ status: number; report: T }> {
    const token = useAuth.getState().token
    const headers: Record<string, string> = { 'Content-Type': contentType }
    if (token) headers.Authorization = `Bearer ${token}`
    const res = await fetch(url(path, query), { method: 'POST', headers, body: file })
    if (res.status === 401 && token) useAuth.getState().logout()
    if (!res.ok && res.status !== 422) throw await toError(res)
    return { status: res.status, report: await json<T>(res) }
  },
  /** Téléchargement d'un export (PDF/Excel) avec le jeton, nom issu de Content-Disposition. */
  async download(path: string, query?: Query): Promise<void> {
    const res = await send('GET', path, { query })
    const disp = res.headers.get('Content-Disposition') ?? ''
    const name = /filename="([^"]+)"/.exec(disp)?.[1] ?? 'export'
    const href = URL.createObjectURL(await res.blob())
    const a = document.createElement('a')
    a.href = href
    a.download = name
    a.click()
    URL.revokeObjectURL(href)
  },
}

/**
 * Sonde de disponibilité (`GET /health`, public) : vrai si l'API répond dans le délai.
 * `navigator.onLine` ne dit que l'existence d'un réseau, pas l'accès à l'API.
 */
export async function probeApi(timeoutMs = 5000): Promise<boolean> {
  const ctrl = new AbortController()
  const timer = setTimeout(() => ctrl.abort(), timeoutMs)
  try {
    const res = await fetch(`${BASE}/health`, { cache: 'no-store', signal: ctrl.signal })
    return res.ok
  } catch {
    return false
  } finally {
    clearTimeout(timer)
  }
}

export function errorMessage(e: unknown): string {
  if (e instanceof ApiError) return e.message
  if (e instanceof Error) return e.message
  return 'Erreur inattendue'
}

/** Coupure : réseau injoignable, passerelle (502/503/504) ou délai dépassé. */
export function isNetworkError(e: unknown): boolean {
  if (e instanceof ApiError) return e.status === 502 || e.status === 503 || e.status === 504
  if (e instanceof TypeError) return true // fetch : réseau indisponible
  return e instanceof DOMException && (e.name === 'AbortError' || e.name === 'TimeoutError' || e.name === 'NetworkError')
}
