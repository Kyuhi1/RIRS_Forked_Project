import type { Config } from './config.js'

/** Error from the backend, with the same code, message and field as AppError. */
export class ApiError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
    public field?: string,
  ) {
    super(message)
  }
}

interface LoginResponse {
  token: string
  user: { role: string }
}

/**
 * Calls the existing Popravi.si REST API as the agent's own customer account.
 * Logs in on the first call and once more if the token has expired (401).
 */
export class PopraviClient {
  private token: string | null = null

  constructor(
    private readonly cfg: Config,
    private readonly fetchFn: typeof fetch = fetch,
  ) {}

  async request<T>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
    if (!this.token) await this.login()
    let res = await this.send(path, options)
    if (res.status === 401) {
      this.token = null
      await this.login()
      res = await this.send(path, options)
    }
    return parse<T>(res)
  }

  private async login(): Promise<void> {
    const res = await this.fetchFn(`${this.cfg.apiUrl}/api/v1/auth/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email: this.cfg.email, password: this.cfg.password }),
    })
    const data = await parse<LoginResponse>(res)
    if (data.user.role !== 'CUSTOMER') {
      throw new Error('Račun agenta mora imeti vlogo CUSTOMER (stranka).')
    }
    this.token = data.token
  }

  private send(path: string, options: { method?: string; body?: unknown }): Promise<Response> {
    return this.fetchFn(`${this.cfg.apiUrl}/api/v1${path}`, {
      method: options.method ?? 'GET',
      headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${this.token}` },
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
    })
  }
}

async function parse<T>(res: Response): Promise<T> {
  const text = await res.text()
  const data = text ? JSON.parse(text) : null
  if (!res.ok) {
    throw new ApiError(res.status, data?.code ?? 'ERROR', data?.message ?? `Napaka ${res.status}.`, data?.field ?? undefined)
  }
  return data as T
}
