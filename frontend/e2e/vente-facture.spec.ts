import { readFileSync } from 'node:fs'
import { expect, test } from '@playwright/test'
import { seedSale } from './helpers/api'

/**
 * Parcours : connexion → dépôt → vente au comptoir (espèces) → émission de la facture
 * au nom d'un client → téléchargement du PDF.
 */
test('vente au comptoir puis facture PDF', async ({ page, request }) => {
  const seed = await seedSale(request)

  // Connexion.
  await page.goto('/login')
  await page.getByLabel('Identifiant').fill(seed.username)
  await page.getByLabel('Mot de passe').fill(seed.password)
  await page.getByRole('button', { name: 'Se connecter' }).click()
  await expect(page).not.toHaveURL(/\/login/)

  // Dépôt de travail : le sélecteur d'en-tête doit pointer sur le dépôt de test.
  const depotSelect = page.getByRole('combobox', { name: /^Dépôt/ })
  if (await depotSelect.isEnabled()) {
    await depotSelect.click()
    await page.getByRole('option', { name: new RegExp(`^${seed.depotCode}\\b`) }).click()
  }
  await expect(page.getByRole('combobox', { name: new RegExp(seed.depotCode) })).toBeVisible()

  // Vente : recherche par SKU, ajout de la bouteille (prix détail 650), encaissement espèces.
  await page.goto('/pos')
  await page.getByPlaceholder('Produit, SKU ou code-barres').fill(seed.sku)
  await page.getByRole('button', { name: /^bouteille/ }).first().click()
  await page.getByRole('button', { name: 'Encaisser' }).click()
  // Client de passage : le téléphone est obligatoire (règle du comptoir).
  await page.getByLabel('Téléphone du client de passage').fill('0700000000')
  await page.getByRole('button', { name: 'Valider la vente' }).click()

  // Reçu : le numéro de vente est porté par le libellé « Reçu … ».
  const receipt = page.locator('[aria-label^="Reçu "]').first()
  await expect(receipt).toBeVisible()
  const saleNumber = ((await receipt.getAttribute('aria-label')) ?? '').replace(/^Reçu /, '')
  expect(saleNumber).toMatch(new RegExp(`^${seed.depotCode}-V\\d{4}-\\d{6}$`))
  await page.getByRole('button', { name: 'Nouvelle vente' }).click()

  // Historique : ouvrir la vente par son numéro.
  await page.goto('/sales')
  await page.getByLabel('Rechercher par numéro').fill(saleNumber)
  await page.getByRole('link', { name: saleNumber }).first().click()
  await expect(page.getByRole('heading', { name: new RegExp(saleNumber) })).toBeVisible()

  // Facturer une vente de passage : la facture reprend le client de passage, sans saisie.
  await page.getByRole('button', { name: /Facturer/ }).first().click()
  const sheet = page.getByRole('dialog', { name: `Facturer ${saleNumber}` })
  await expect(sheet.getByText('Client de passage', { exact: true })).toBeVisible()
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    sheet.getByRole('button', { name: 'Émettre la facture' }).click(),
  ])

  // Le PDF est téléchargé automatiquement après émission.
  expect(download.suggestedFilename()).toMatch(/\.pdf$/i)
  const path = await download.path()
  expect(path).toBeTruthy()
  const head = readFileSync(path!).subarray(0, 5).toString('latin1')
  expect(head).toBe('%PDF-')
})
