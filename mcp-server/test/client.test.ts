import { describe, expect, it } from 'vitest'
import { ApiError, PopraviClient } from '../src/client.js'
import { cfg, fakeFetch, loginOk } from './fake.js'

describe('PopraviClient', () => {
  it('se prijavi enkrat in žeton uporabi za naslednje klice', async () => {
    const f = fakeFetch({ 'POST /auth/login': loginOk, 'GET /job-requests/mine': { body: [] } })
    const api = new PopraviClient(cfg, f.fn)
    await api.request('/job-requests/mine')
    await api.request('/job-requests/mine')
    expect(f.calls.map((c) => `${c.method} ${c.path}`)).toEqual(['POST /auth/login', 'GET /job-requests/mine', 'GET /job-requests/mine'])
    expect(f.calls[0].body).toEqual({ email: cfg.email, password: cfg.password })
    expect(f.calls[1].auth).toBe('Bearer t1')
  })

  it('ob 401 (potekel žeton) se ponovno prijavi in klic ponovi', async () => {
    let n = 0
    const f = fakeFetch({ 'POST /auth/login': loginOk, 'GET /job-requests/mine': () => (n++ === 0 ? { status: 401, body: {} } : { body: [1] }) })
    expect(await new PopraviClient(cfg, f.fn).request('/job-requests/mine')).toEqual([1])
    expect(f.calls.filter((c) => c.path === '/auth/login')).toHaveLength(2)
  })

  it('napako backenda vrne kot ApiError s kodo, sporočilom in poljem', async () => {
    const f = fakeFetch({
      'POST /auth/login': loginOk,
      'POST /job-requests': { status: 400, body: { code: 'VALIDATION', message: 'Opis mora imeti vsaj 20 znakov.', field: 'description' } },
    })
    const err = await new PopraviClient(cfg, f.fn).request('/job-requests', { method: 'POST', body: {} }).catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err).toMatchObject({ status: 400, code: 'VALIDATION', field: 'description', message: 'Opis mora imeti vsaj 20 znakov.' })
  })

  it('zavrne račun, ki ni stranka', async () => {
    const f = fakeFetch({ 'POST /auth/login': { body: { token: 't', user: { role: 'PROVIDER' } } } })
    await expect(new PopraviClient(cfg, f.fn).request('/categories')).rejects.toThrow('vlogo CUSTOMER')
  })
})
