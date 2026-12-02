import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import JobPage from '../pages/JobPage'
import { mockFetch, renderPage } from './utils'

const job = {
  id: 'j1', category_id: 'c1', category_name: 'Vodovodna dela', title: 'Pušča pipa', description: 'Pipa v kuhinji pušča.',
  city: 'Maribor', postal_code: '2000', address_line: null, preferred_from: null, preferred_to: null, budget_min: null,
  budget_max: 80, status: 'COMPLETED', accepted_quote_id: 'q1', expires_at: '2026-12-30T10:00:00Z', created_at: '2026-11-07T10:00:00Z',
  active_quote_count: 0, is_owner: true, is_accepted_provider: false,
  customer: null, provider: { full_name: 'Marko Mojster', phone: null, business_name: null },
}
const review = {
  id: 'r1', job_request_id: 'j1', rating: 4, comment: 'Hitro in čisto.', created_at: '2026-11-20T10:00:00Z',
  editable_until: '2026-11-27T10:00:00Z', can_edit: true,
}

function login(role: 'CUSTOMER' | 'PROVIDER') {
  localStorage.setItem('popravi_token', 't')
  localStorage.setItem('popravi_user', JSON.stringify({ id: 'u1', email: 'a@b.si', full_name: 'Ana', role }))
}

// JobPage reads the id from the route, in tests it is empty, so the paths are '/job-requests/', '/job-requests//review' and so on
function routes(j: object, r: object | null) {
  return { '/review': r, '/history': [], '/quotes': [], '/job-requests/': j }
}

afterEach(() => localStorage.clear())

describe('US-07 ocena na strani dela', () => {
  it('lastnik pri COMPLETED odda oceno z oceno in komentarjem', async () => {
    login('CUSTOMER')
    const calls = mockFetch(routes(job, null))
    renderPage(<JobPage />)
    const u = userEvent.setup()
    await u.click(await screen.findByRole('radio', { name: '5 od 5' }))
    await u.type(screen.getByLabelText('Komentar'), 'Odlično delo.')
    await u.click(screen.getByRole('button', { name: 'Oddaj oceno' }))
    await waitFor(() => expect(calls.some((c) => c.init?.method === 'POST' && c.url.includes('/review'))).toBe(true))
    const post = calls.find((c) => c.init?.method === 'POST')!
    expect(JSON.parse(String(post.init!.body))).toEqual({ rating: 5, comment: 'Odlično delo.' })
  })

  it('napako strežnika prikaže pri polju', async () => {
    login('CUSTOMER')
    mockFetch(routes(job, null))
    renderPage(<JobPage />)
    const u = userEvent.setup()
    await u.click(await screen.findByRole('radio', { name: '3 od 5' }))
    globalThis.fetch = vi.fn(async () =>
      new Response(JSON.stringify({ code: 'VALIDATION', message: 'Komentar ima lahko največ 1000 znakov.', field: 'comment' }), { status: 400 }),
    ) as typeof fetch
    await u.click(screen.getByRole('button', { name: 'Oddaj oceno' }))
    expect(await screen.findByText('Komentar ima lahko največ 1000 znakov.')).toBeInTheDocument()
  })

  it('gumb Uredi je samo pri can_edit in odpre obrazec z obstoječo oceno', async () => {
    login('CUSTOMER')
    mockFetch(routes({ ...job, status: 'REVIEWED' }, review))
    const view = renderPage(<JobPage />)
    expect(await screen.findByText('Hitro in čisto.')).toBeInTheDocument()
    await userEvent.setup().click(screen.getByRole('button', { name: 'Uredi' }))
    expect(screen.getByRole('radio', { name: '4 od 5' })).toBeChecked()
    expect(screen.getByRole('button', { name: 'Shrani oceno' })).toBeInTheDocument()
    view.unmount()

    mockFetch(routes({ ...job, status: 'REVIEWED' }, { ...review, can_edit: false }))
    renderPage(<JobPage />)
    expect(await screen.findByText('Hitro in čisto.')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Uredi' })).toBeNull()
  })

  it('ocenjeni izvajalec vidi oceno brez urejanja', async () => {
    login('PROVIDER')
    mockFetch(routes({ ...job, status: 'REVIEWED', is_owner: false, is_accepted_provider: true }, { ...review, can_edit: false }))
    renderPage(<JobPage />)
    expect(await screen.findByText('Hitro in čisto.')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Uredi' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Oddaj oceno' })).toBeNull()
  })
})
