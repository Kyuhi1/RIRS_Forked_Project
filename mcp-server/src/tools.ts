import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import type { CallToolResult } from '@modelcontextprotocol/sdk/types.js'
import { z } from 'zod'
import { ApiError, type PopraviClient } from './client.js'

const date = z.string().regex(/^\d{4}-\d{2}-\d{2}$/, 'Datum mora biti v obliki YYYY-MM-DD.')
const amount = z.number().min(0, 'Znesek mora biti med 0 in 100.000 €.').max(100_000, 'Znesek mora biti med 0 in 100.000 €.')

/** Same limits as backend/service/src/jobs.rs validate(), so bad input is rejected before the API call. */
export const createJobShape = {
  category_id: z.string().uuid().describe('ID aktivne kategorije iz list_categories ali vira popravi://categories'),
  title: z.string().trim().min(5, 'Naslov mora imeti od 5 do 150 znakov.').max(150, 'Naslov mora imeti od 5 do 150 znakov.').describe('Kratek naslov dela, npr. "Pušča kuhinjska pipa"'),
  description: z.string().trim().min(20, 'Opis mora imeti vsaj 20 znakov.').describe('Opis težave, vsaj 20 znakov'),
  city: z.string().trim().min(1, 'Vpišite kraj.').max(100, 'Vpišite kraj.'),
  postal_code: z.string().trim().regex(/^\d{4}$/, 'Poštna številka mora imeti 4 števke.'),
  address_line: z.string().trim().max(200, 'Ulica je predolga.').optional().describe('Ulica in hišna številka, vidi jo samo izbrani mojster'),
  preferred_from: date.optional().describe('Želeni začetek, YYYY-MM-DD'),
  preferred_to: date.optional().describe('Želeni konec, YYYY-MM-DD'),
  budget_min: amount.optional().describe('Najnižji proračun v €'),
  budget_max: amount.optional().describe('Najvišji proračun v €'),
}

export const createJobSchema = z
  .object(createJobShape)
  .refine((v) => !(v.preferred_from && v.preferred_to && v.preferred_from > v.preferred_to), {
    message: 'Konec termina ne sme biti pred začetkom.',
    path: ['preferred_to'],
  })
  .refine((v) => !(v.budget_min !== undefined && v.budget_max !== undefined && v.budget_min > v.budget_max), {
    message: 'Najnižji znesek mora biti manjši ali enak najvišjemu.',
    path: ['budget_max'],
  })

const json = (data: unknown): CallToolResult => ({ content: [{ type: 'text', text: JSON.stringify(data, null, 2) }] })

/** Backend errors go back to the agent as a tool error, so it can fix the input and try again. */
async function run(fn: () => Promise<unknown>): Promise<CallToolResult> {
  try {
    return json(await fn())
  } catch (e) {
    const text =
      e instanceof ApiError
        ? `Napaka ${e.status} ${e.code}${e.field ? ` (polje ${e.field})` : ''}: ${e.message}`
        : `Napaka: ${(e as Error).message}`
    return { isError: true, content: [{ type: 'text', text }] }
  }
}

export function registerTools(server: McpServer, api: PopraviClient) {
  server.registerTool(
    'list_categories',
    {
      title: 'Seznam kategorij',
      description: 'Vrne aktivne kategorije storitev (id, name, slug). Pred create_job_request poišči id prave kategorije.',
      annotations: { readOnlyHint: true },
    },
    () => run(() => api.request('/categories')),
  )

  server.registerTool(
    'list_my_jobs',
    {
      title: 'Moja povpraševanja',
      description: 'Vrne povpraševanja prijavljene stranke (id, naslov, kategorija, kraj, status, število ponudb), najnovejša najprej.',
      annotations: { readOnlyHint: true },
    },
    () => run(() => api.request('/job-requests/mine')),
  )

  server.registerTool(
    'get_job_quotes',
    {
      title: 'Ponudbe za povpraševanje',
      description:
        'Vrne ponudbe mojstrov za eno povpraševanje stranke: cena, trajanje, najzgodnejši začetek, ocena in število del mojstra, status ponudbe.',
      inputSchema: {
        job_id: z.string().uuid().describe('ID povpraševanja iz list_my_jobs'),
        sort: z.enum(['price', 'start']).default('price').describe('Razvrsti po ceni (price) ali najzgodnejšem začetku (start)'),
      },
      annotations: { readOnlyHint: true },
    },
    ({ job_id, sort }) => run(() => api.request(`/job-requests/${job_id}/quotes?sort=${sort}`)),
  )

  server.registerTool(
    'create_job_request',
    {
      title: 'Objavi povpraševanje',
      description:
        'Objavi novo povpraševanje stranke (status OPEN, poteče po 14 dneh). Ustrezni mojstri ga vidijo in pošljejo ponudbe. Vrne ustvarjeno povpraševanje.',
      inputSchema: createJobShape,
      annotations: { readOnlyHint: false, destructiveHint: false, idempotentHint: false },
    },
    (args) =>
      run(async () => {
        // checks across fields (date range, budget) that a plain shape cannot express
        const input = createJobSchema.parse(args)
        return api.request('/job-requests', { method: 'POST', body: input })
      }),
  )

  server.registerTool(
    'accept_quote',
    {
      title: 'Sprejmi ponudbo',
      description:
        'Sprejme ponudbo mojstra. Povpraševanje gre v ACCEPTED, vse ostale ponudbe postanejo REJECTED. Tega ni mogoče razveljaviti, zato pred klicem uporabniku povej ceno in mojstra.',
      inputSchema: { quote_id: z.string().uuid().describe('ID ponudbe iz get_job_quotes (status PENDING)') },
      annotations: { readOnlyHint: false, destructiveHint: true, idempotentHint: false },
    },
    ({ quote_id }) => run(() => api.request(`/quotes/${quote_id}/accept`, { method: 'POST' })),
  )
}
