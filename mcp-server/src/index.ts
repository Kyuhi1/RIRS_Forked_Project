#!/usr/bin/env node
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js'
import { PopraviClient } from './client.js'
import { loadConfig } from './config.js'
import { createServer } from './server.js'

// stdout is the MCP channel, so messages for people go to stderr
try {
  const server = createServer(new PopraviClient(loadConfig()))
  await server.connect(new StdioServerTransport())
  console.error('Popravi MCP strežnik teče (stdio).')
} catch (e) {
  console.error((e as Error).message)
  process.exit(1)
}
