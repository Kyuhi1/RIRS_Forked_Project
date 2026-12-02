import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js'
import { describe, expect, it } from 'vitest'
import { PopraviClient } from '../src/client.js'
import { createServer } from '../src/server.js'
import { cfg, fakeFetch, loginOk } from './fake.js'

const JOB = '11111111-1111-4111-8111-111111111111'
const QUOTE = '22222222-2222-4222-8222-222222222222'
const CAT = '33333333-3333-4333-8333-333333333333'
const job = { category_id: CAT, title: 'Pušča kuhinjska pipa', description: 'Pipa v kuhinji pušča že tri dni.', city: 'Maribor', postal_code: '2000' }

async function connect(routes: Parameters<typeof fakeFetch>[0]) {
  const f = fakeFetch({ 'POST /auth/login': loginOk, ...routes })
  const [a, b] = InMemoryTransport.createLinkedPair()
  await createServer(new PopraviClient(cfg, f.fn)).connect(a)
  const client = new Client({ name: 'test', version: '1' })
  await client.connect(b)
  const text = (r: Awaited<ReturnType<typeof client.callTool>>) => (r.content as { text: string }[])[0].text
  return { client, calls: f.calls, text }
}

describe('MCP strežnik', () => {
  it('ponudi 5 orodij z opisom in shemo, od tega 3 za branje in 2 za pisanje', async () => {
    const { client } = await connect({})
    const { tools } = await client.listTools()
    expect(tools.map((t) => t.name).sort()).toEqual(['accept_quote', 'create_job_request', 'get_job_quotes', 'list_categories', 'list_my_jobs'])
    for (const t of tools) expect(t.description!.length).toBeGreaterThan(20)
    expect(tools.filter((t) => t.annotations?.readOnlyHint).map((t) => t.name).sort()).toEqual(['get_job_quotes', 'list_categories', 'list_my_jobs'])
    const create = tools.find((t) => t.name === 'create_job_request')!
    expect(create.inputSchema.required).toEqual(expect.arrayContaining(['category_id', 'title', 'description', 'city', 'postal_code']))
  })

  it('create_job_request pošlje povpraševanje v API', async () => {
    const { client, calls, text } = await connect({ 'POST /job-requests': { status: 201, body: { id: JOB, status: 'OPEN' } } })
    const r = await client.callTool({ name: 'create_job_request', arguments: { ...job, budget_max: 80 } })
    expect(r.isError).toBeFalsy()
    expect(JSON.parse(text(r))).toEqual({ id: JOB, status: 'OPEN' })
    expect(calls.at(-1)).toMatchObject({ method: 'POST', path: '/job-requests', body: { ...job, budget_max: 80 } })
  })

  it.each([
    [{ postal_code: '200' }, 'Poštna številka mora imeti 4 števke.'],
    [{ title: 'Pipa' }, 'Naslov mora imeti od 5 do 150 znakov.'],
    [{ category_id: 'vodovod' }, 'uuid'],
    [{ budget_min: 100, budget_max: 50 }, 'Najnižji znesek mora biti manjši ali enak najvišjemu.'],
    [{ preferred_from: '2026-12-10', preferred_to: '2026-12-01' }, 'Konec termina ne sme biti pred začetkom.'],
  ])('create_job_request zavrne napačen vnos %o brez klica API', async (bad, msg) => {
    const { client, calls, text } = await connect({ 'POST /job-requests': { status: 201, body: {} } })
    const r = await client.callTool({ name: 'create_job_request', arguments: { ...job, ...bad } })
    expect(r.isError).toBe(true)
    expect(text(r).toLowerCase()).toContain(msg.toLowerCase())
    expect(calls.some((c) => c.path === '/job-requests')).toBe(false)
  })

  it('get_job_quotes in accept_quote kličeta prave poti, napako backenda vrneta agentu', async () => {
    const { client, calls, text } = await connect({
      [`GET /job-requests/${JOB}/quotes?sort=start`]: { body: [{ id: QUOTE, price: 60 }] },
      [`POST /quotes/${QUOTE}/accept`]: { status: 409, body: { code: 'INVALID_TRANSITION', message: 'Ponudba je že sprejeta.' } },
    })
    const q = await client.callTool({ name: 'get_job_quotes', arguments: { job_id: JOB, sort: 'start' } })
    expect(JSON.parse(text(q))).toEqual([{ id: QUOTE, price: 60 }])
    const a = await client.callTool({ name: 'accept_quote', arguments: { quote_id: QUOTE } })
    expect(a.isError).toBe(true)
    expect(text(a)).toBe('Napaka 409 INVALID_TRANSITION: Ponudba je že sprejeta.')
    expect(calls.at(-1)).toMatchObject({ method: 'POST', path: `/quotes/${QUOTE}/accept` })
  })

  it('ima vira popravi://data-model in popravi://categories', async () => {
    const { client } = await connect({ 'GET /categories': { body: [{ id: CAT, name: 'Vodovodna dela', slug: 'vodovodna-dela' }] } })
    const { resources } = await client.listResources()
    expect(resources.map((r) => r.uri).sort()).toEqual(['popravi://categories', 'popravi://data-model'])
    const model = await client.readResource({ uri: 'popravi://data-model' })
    expect((model.contents[0] as { text: string }).text).toContain('QUOTED` → `ACCEPTED')
    const cats = await client.readResource({ uri: 'popravi://categories' })
    expect(JSON.parse((cats.contents[0] as { text: string }).text)[0].slug).toBe('vodovodna-dela')
  })
})
