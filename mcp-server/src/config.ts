/** Settings from environment variables only, so no credentials are ever in the repository. */
export interface Config {
  apiUrl: string
  email: string
  password: string
}

export function loadConfig(env: NodeJS.ProcessEnv = process.env): Config {
  const missing = ['POPRAVI_AGENT_EMAIL', 'POPRAVI_AGENT_PASSWORD'].filter((k) => !env[k])
  if (missing.length > 0) {
    throw new Error(`Manjkajo okoljske spremenljivke: ${missing.join(', ')}. Glej mcp-server/README.md.`)
  }
  return {
    apiUrl: (env.POPRAVI_API_URL || 'http://localhost:8080').replace(/\/+$/, ''),
    email: env.POPRAVI_AGENT_EMAIL!,
    password: env.POPRAVI_AGENT_PASSWORD!,
  }
}
