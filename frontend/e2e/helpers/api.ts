import { expect, type APIRequestContext } from '@playwright/test'
import { ADMIN, API_URL } from '../../playwright.config'

/** Données de test uniques par exécution (la base est partagée entre les lancements). */
export interface Seed {
  depotCode: string
  depotName: string
  productName: string
  sku: string
  /** Vendeur dédié à ce passage : un compte ne peut ouvrir qu'une caisse à la fois. */
  username: string
  password: string
}

const api = (path: string) => `${API_URL}/api/v1${path}`

async function json<T>(res: Awaited<ReturnType<APIRequestContext['get']>>): Promise<T> {
  expect(res.ok(), `${res.url()} → ${res.status()} ${await res.text()}`).toBeTruthy()
  return (await res.json()) as T
}

async function tokenFor(request: APIRequestContext, username: string, password: string) {
  const login = await json<{ access_token: string }>(
    await request.post(api('/auth/login'), { data: { username, password } }),
  )
  return { authorization: `Bearer ${login.access_token}` }
}

/**
 * Crée par l'API : un dépôt, un produit (bouteille + casier), du stock initial, un client
 * avec téléphone, un vendeur dédié au dépôt et sa session de caisse (fond 0).
 * Tout passe par les routes de l'application : aucun raccourci en base.
 */
export async function seedSale(request: APIRequestContext): Promise<Seed> {
  const admin = await tokenFor(request, ADMIN.username, ADMIN.password)

  const tag = Date.now().toString(36).toUpperCase()
  const depotCode = `PW${tag.slice(-6)}`
  const depotName = `Dépôt test ${tag}`
  const sku = `SKU${tag}`
  const productName = `Bière test ${tag}`
  const username = `e2e-${tag.toLowerCase()}`
  const password = 'Vendeur-Test-2026!'

  const depot = await json<{ id: string }>(
    await request.post(api('/depots'), { headers: admin, data: { code: depotCode, name: depotName } }),
  )
  const product = await json<{ packagings: { id: string; name: string }[] }>(
    await request.post(api('/products'), {
      headers: admin,
      data: {
        sku,
        name: productName,
        base_unit: { name: 'bouteille', price_retail: '650' },
        packagings: [{ name: 'casier', units_per_package: 24, price_wholesale: '14400' }],
      },
    }),
  )
  const casier = product.packagings.find((p) => p.name === 'casier')
  expect(casier, 'casier créé').toBeDefined()

  await json(
    await request.post(api(`/depots/${depot.id}/stock/adjustments`), {
      headers: admin,
      data: {
        idempotency_key: `e2e-stock-${tag}`,
        reason: 'stock initial e2e',
        lines: [{ packaging_id: casier!.id, quantity: 2, unit_cost: '12000' }],
      },
    }),
  )
  await json(
    await request.post(api('/users'), {
      headers: admin,
      data: { username, full_name: `Vendeur ${tag}`, password, role: 'staff', depot_ids: [depot.id] },
    }),
  )
  await json(
    await request.post(api(`/depots/${depot.id}/cash-sessions`), {
      headers: await tokenFor(request, username, password),
      data: { opening_float: '0' },
    }),
  )

  return { depotCode, depotName, productName, sku, username, password }
}
