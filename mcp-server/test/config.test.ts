import { describe, expect, it } from 'vitest'
import { loadConfig } from '../src/config.js'

describe('loadConfig', () => {
  it('bere poverilnice iz okoljskih spremenljivk in ima privzet naslov API', () => {
    expect(loadConfig({ POPRAVI_AGENT_EMAIL: 'a@b.si', POPRAVI_AGENT_PASSWORD: 'x' })).toEqual({
      apiUrl: 'http://localhost:8080', email: 'a@b.si', password: 'x',
    })
    expect(loadConfig({ POPRAVI_API_URL: 'https://api.primer.si/', POPRAVI_AGENT_EMAIL: 'a@b.si', POPRAVI_AGENT_PASSWORD: 'x' }).apiUrl).toBe('https://api.primer.si')
  })

  it('brez poverilnic javi, katere spremenljivke manjkajo', () => {
    expect(() => loadConfig({})).toThrow('Manjkajo okoljske spremenljivke: POPRAVI_AGENT_EMAIL, POPRAVI_AGENT_PASSWORD')
  })
})
