import { expect, type Page } from '@playwright/test'

// demo accounts from backend/service/src/seed.rs
export const CUSTOMER = 'stranka@popravi.test'
export const PROVIDER = 'mojster@popravi.test'
export const PASSWORD = 'demogeslo'

/** Unique title, so tests can run more than once on the same database. */
export const uniqueTitle = (text: string) => `${text} ${Date.now()}`

export async function login(page: Page, email: string) {
  await page.goto('/prijava')
  await page.getByLabel('E-naslov').fill(email)
  await page.getByLabel('Geslo').fill(PASSWORD)
  await page.getByRole('button', { name: 'Prijava' }).click()
  await expect(page.getByRole('button', { name: 'Odjava' })).toBeVisible()
}

export async function logout(page: Page) {
  await page.getByRole('button', { name: 'Odjava' }).click()
  await expect(page.getByRole('heading', { name: 'Prijava' })).toBeVisible()
}

/** Logged in customer publishes a job request that matches the demo provider. */
export async function createJob(page: Page, title: string) {
  await page.getByRole('link', { name: 'Novo povpraševanje' }).first().click()
  await page.getByLabel('Kategorija').selectOption({ label: 'Vodovodna dela' })
  await page.getByLabel('Naslov').fill(title)
  await page.getByLabel('Opis').fill('Pipa v kuhinji pušča, potrebna je menjava tesnila.')
  await page.getByLabel('Kraj').fill('Maribor')
  await page.getByLabel('Poštna številka').fill('2000')
  await page.getByLabel('Ulica in hišna številka').fill('Koroška cesta 46')
  await page.getByRole('button', { name: 'Objavi povpraševanje' }).click()
  await expect(page.getByRole('heading', { name: title })).toBeVisible()
}

/** Logged in provider finds the job among matching jobs and sends a quote. */
export async function sendQuote(page: Page, title: string, price: string) {
  await page.getByRole('link', { name: 'Ustrezna dela' }).click()
  await page.locator('.card', { hasText: title }).getByRole('link', { name: 'Oddaj ponudbo' }).click()
  await page.getByLabel('Cena z materialom').fill(price)
  await page.getByLabel('Ocena trajanja').fill('2')
  await page.getByLabel('Najzgodnejši začetek').fill('2099-01-15')
  await page.getByRole('button', { name: 'Pošlji ponudbo' }).click()
  await expect(page.getByRole('heading', { name: 'Vaša ponudba' })).toBeVisible()
}

/** Logged in customer opens the job and accepts the only quote. */
export async function acceptQuote(page: Page, title: string) {
  await page.getByRole('link', { name: title }).click()
  await page.getByRole('button', { name: 'Sprejmi' }).click()
  await page.getByRole('button', { name: 'Da, sprejmi' }).click()
  await expect(page.getByRole('heading', { name: 'Izbrani mojster' })).toBeVisible()
}
