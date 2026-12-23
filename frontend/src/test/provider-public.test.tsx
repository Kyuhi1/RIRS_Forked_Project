import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import ProviderPublicPage from '../pages/ProviderPublicPage'
import { date } from '../lib/format'
import { mockFetch, renderPage } from './utils'

const provider = {
  id: 'p1', business_name: 'Marko Kovač s.p.', description: 'Vodovodna dela in elektrika.', service_city: 'Maribor',
  category_names: ['Vodovodna dela', 'Elektrika'], avg_rating: 4.33, completed_jobs: 12,
}
const review = (i: number) => ({
  id: `r${i}`, rating: 4, comment: `ocena ${i}`, created_at: '2026-11-20T10:00:00Z', customer_name: 'Ana N.',
})
const page = (items: object[], total: number, n = 1) => ({ items, page: n, page_size: 10, total })

// the page reads the id from the route, in tests it is empty, so the paths are '/providers/' and '/providers//reviews?page=N'
afterEach(() => localStorage.clear())

describe('US-09 javni profil izvajalca', () => {
  it('brez prijave prikaže podatke profila in povprečje na eno decimalko', async () => {
    mockFetch({ '/reviews': page([review(1)], 1), '/providers/': provider })
    renderPage(<ProviderPublicPage />)
    expect(await screen.findByRole('heading', { name: 'Marko Kovač s.p.' })).toBeInTheDocument()
    expect(screen.getByText(/Maribor · Vodovodna dela, Elektrika/)).toBeInTheDocument()
    expect(screen.getByText('Vodovodna dela in elektrika.')).toBeInTheDocument()
    expect(screen.getByLabelText('Povprečna ocena 4,3')).toBeInTheDocument()
    expect(screen.getByText(/12 opravljenih del/)).toBeInTheDocument()
    expect(await screen.findByText('ocena 1')).toBeInTheDocument()
    expect(screen.getByText(`Ana N., ${date('2026-11-20T10:00:00Z')}`)).toBeInTheDocument()
  })

  it('brez ocen prikaže besedilo in ni straničenja', async () => {
    mockFetch({ '/reviews': page([], 0), '/providers/': provider })
    renderPage(<ProviderPublicPage />)
    expect(await screen.findByText('Izvajalec še nima ocen.')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Naslednja' })).toBeNull()
  })

  it('pri več kot 10 ocenah gre z gumbom Naslednja na drugo stran', async () => {
    const calls = mockFetch({
      'page=2': page([review(11)], 11, 2),
      '/reviews': page(Array.from({ length: 10 }, (_, i) => review(i + 1)), 11),
      '/providers/': provider,
    })
    renderPage(<ProviderPublicPage />)
    expect(await screen.findByText('ocena 10')).toBeInTheDocument()
    expect(screen.getByText('Stran 1 od 2')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Prejšnja' })).toBeDisabled()
    await userEvent.setup().click(screen.getByRole('button', { name: 'Naslednja' }))
    expect(await screen.findByText('ocena 11')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Naslednja' })).toBeDisabled()
    expect(calls.some((c) => c.url.endsWith('/reviews?page=2'))).toBe(true)
  })

  it('za neobstoječ ali nepreverjen profil prikaže Profil ne obstaja', async () => {
    mockFetch({})
    renderPage(<ProviderPublicPage />)
    expect(await screen.findByText('Profil ne obstaja.')).toBeInTheDocument()
  })
})
