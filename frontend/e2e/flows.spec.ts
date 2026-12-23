import { expect, test } from '@playwright/test'
import { acceptQuote, createJob, CUSTOMER, login, logout, PASSWORD, PROVIDER, sendQuote, uniqueTitle } from './helpers'

test('nova stranka se registrira, prijavi in objavi povpraševanje', async ({ page }) => {
  const email = `nova.${Date.now()}@popravi.test`
  const title = uniqueTitle('Menjava pipe')

  await page.goto('/registracija')
  await page.getByLabel('E-naslov').fill(email)
  await page.getByLabel('Ime in priimek').fill('Nova Stranka')
  await page.getByLabel('Geslo').fill(PASSWORD)
  await page.getByRole('radio', { name: 'Stranka' }).check()
  await page.getByRole('button', { name: 'Ustvari račun' }).click()
  await expect(page.getByText('Račun je ustvarjen')).toBeVisible()

  await login(page, email)
  await expect(page.getByText('Še nimate povpraševanj.')).toBeVisible()
  await createJob(page, title)

  await page.getByRole('link', { name: 'Moja povpraševanja' }).first().click()
  await expect(page.getByRole('link', { name: title })).toContainText('Objavljeno')
})

test('izvajalec najde ustrezno delo, odda ponudbo in jo popravi', async ({ page }) => {
  const title = uniqueTitle('Puščanje sifona')
  await login(page, CUSTOMER)
  await createJob(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await sendQuote(page, title, '80')
  await page.getByRole('button', { name: 'Uredi' }).click()
  await page.getByLabel('Cena z materialom').fill('65')
  await page.getByRole('button', { name: 'Shrani ponudbo' }).click()
  await expect(page.getByRole('heading', { name: 'Vaša ponudba' })).toBeVisible()

  await page.getByRole('link', { name: 'Moje ponudbe' }).click()
  const quote = page.getByRole('link', { name: title })
  await expect(quote).toContainText('Ponudba: Čaka')
  await expect(quote).toContainText('65,00')
})

test('stranka sprejme ponudbo, izvajalec nato vidi njen naslov', async ({ page }) => {
  const title = uniqueTitle('Montaža umivalnika')
  await login(page, CUSTOMER)
  await createJob(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await sendQuote(page, title, '120')
  await expect(page.getByText('Koroška cesta 46')).toBeHidden()
  await logout(page)

  await login(page, CUSTOMER)
  await acceptQuote(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await page.getByRole('link', { name: 'Moje ponudbe' }).click()
  await page.getByRole('link', { name: title }).click()
  await expect(page.getByText('Ana Novak').first()).toBeVisible()
  await expect(page.getByText('Naslov: Koroška cesta 46, 2000 Maribor')).toBeVisible()
})

test('delo se zaključi, stranka odda oceno, ki je vidna na javnem profilu', async ({ page }) => {
  const title = uniqueTitle('Zamenjava bojlerja')
  const comment = `Hitro in kakovostno ${Date.now()}`
  await login(page, CUSTOMER)
  await createJob(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await sendQuote(page, title, '200')
  await logout(page)

  await login(page, CUSTOMER)
  await page.getByRole('link', { name: title }).click()
  const profileUrl = await page.getByRole('link', { name: /^Profil/ }).getAttribute('href')
  await page.getByRole('link', { name: 'Moja povpraševanja' }).first().click()
  await acceptQuote(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await page.getByRole('link', { name: 'Moje ponudbe' }).click()
  await page.getByRole('link', { name: title }).click()
  await page.getByRole('button', { name: 'Začni delo' }).click()
  await page.getByRole('button', { name: 'Zaključi delo' }).click()
  await expect(page.getByText('Stranka še ni oddala ocene.')).toBeVisible()
  await logout(page)

  await login(page, CUSTOMER)
  await page.getByRole('link', { name: title }).click()
  await page.getByRole('radio', { name: '5 od 5' }).check()
  await page.getByLabel('Komentar').fill(comment)
  await page.getByRole('button', { name: 'Oddaj oceno' }).click()
  await expect(page.getByText(comment)).toBeVisible()
  await logout(page)

  // public profile works without login
  await page.goto(profileUrl!)
  const review = page.getByRole('listitem').filter({ hasText: comment })
  await expect(review).toContainText('Ana N.')
  await expect(review.getByLabel('Ocena 5 od 5')).toBeVisible()
})

test('stranka prekliče povpraševanje z razlogom, izvajalec ga ne vidi več', async ({ page }) => {
  const title = uniqueTitle('Popravilo kotlička')
  await login(page, CUSTOMER)
  await createJob(page, title)
  await logout(page)

  await login(page, PROVIDER)
  await expect(page.getByText(title)).toBeVisible()
  await logout(page)

  await login(page, CUSTOMER)
  await page.getByRole('link', { name: title }).click()
  await page.getByLabel('Razlog za preklic').fill('prekratko')
  await expect(page.getByRole('button', { name: 'Prekliči delo' })).toBeDisabled()
  await page.getByLabel('Razlog za preklic').fill('Težavo sem odpravil sam.')
  await page.getByRole('button', { name: 'Prekliči delo' }).click()
  await expect(page.getByText('Objavljeno → Preklicano')).toBeVisible()
  await logout(page)

  await login(page, PROVIDER)
  await expect(page.getByText('Prikazana so odprta povpraševanja')).toBeVisible()
  await expect(page.getByText(title)).toBeHidden()
})
