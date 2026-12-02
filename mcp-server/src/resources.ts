import { readFile } from 'node:fs/promises'
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import type { PopraviClient } from './client.js'

const DATA_MODEL = new URL('../resources/data-model.md', import.meta.url)

export function registerResources(server: McpServer, api: PopraviClient) {
  server.registerResource(
    'data-model',
    'popravi://data-model',
    {
      title: 'Podatkovni model Popravi.si',
      description: 'Entitete, omejitve polj, statusi povpraševanja in ponudbe ter oblika napak API. Preberi pred uporabo orodij.',
      mimeType: 'text/markdown',
    },
    async (uri) => ({ contents: [{ uri: uri.href, mimeType: 'text/markdown', text: await readFile(DATA_MODEL, 'utf8') }] }),
  )

  server.registerResource(
    'categories',
    'popravi://categories',
    {
      title: 'Aktivne kategorije',
      description: 'Trenutno aktivne kategorije storitev (id, name, slug) iz API.',
      mimeType: 'application/json',
    },
    async (uri) => ({
      contents: [{ uri: uri.href, mimeType: 'application/json', text: JSON.stringify(await api.request('/categories'), null, 2) }],
    }),
  )
}
