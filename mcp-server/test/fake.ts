/** Fake backend: answers by "METHOD path" (path without /api/v1), records every call. */
export function fakeFetch(routes: Record<string, { status?: number; body: unknown } | ((body: unknown) => { status?: number; body: unknown })>) {
  const calls: { method: string; path: string; auth?: string; body?: unknown }[] = []
  const fn = (async (url: string | URL | Request, init?: RequestInit) => {
    const path = String(url).replace(/^https?:\/\/[^/]+\/api\/v1/, '')
    const method = init?.method ?? 'GET'
    const body = init?.body ? JSON.parse(String(init.body)) : undefined
    calls.push({ method, path, auth: (init?.headers as Record<string, string>)?.Authorization, body })
    const route = routes[`${method} ${path}`]
    const r = typeof route === 'function' ? route(body) : route
    if (!r) return new Response(JSON.stringify({ code: 'NOT_FOUND', message: 'Ne obstaja.' }), { status: 404 })
    return new Response(JSON.stringify(r.body), { status: r.status ?? 200 })
  }) as typeof fetch
  return { fn, calls }
}

export const cfg = { apiUrl: 'http://api.test', email: 'agent@popravi.test', password: 'testno-geslo' }
export const loginOk = { body: { token: 't1', expires_in: 3600, user: { role: 'CUSTOMER' } } }
