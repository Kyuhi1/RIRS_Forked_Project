import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import type { PopraviClient } from './client.js'
import { registerResources } from './resources.js'
import { registerTools } from './tools.js'

export function createServer(api: PopraviClient): McpServer {
  const server = new McpServer(
    { name: 'popravi', version: '0.1.0' },
    { instructions: 'Orodja za Popravi.si v imenu stranke. Najprej preberi vir popravi://data-model.' },
  )
  registerTools(server, api)
  registerResources(server, api)
  return server
}
