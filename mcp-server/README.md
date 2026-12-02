# Popravi.si MCP strežnik

MCP strežnik, prek katerega kodirni agent (npr. Claude Code) **uporablja** aplikacijo Popravi.si kot stranka: pregleda kategorije, objavi povpraševanje, primerja ponudbe mojstrov in sprejme eno od njih.

Strežnik ne dostopa do baze. Kliče obstoječi REST API backenda (`/api/v1`), zato zanj veljajo ista pravila, validacija in dovoljenja kot za uporabnika v brskalniku.

- uradni SDK [`@modelcontextprotocol/sdk`](https://github.com/modelcontextprotocol/typescript-sdk) (TypeScript), transport stdio
- sheme in validacija argumentov z `zod`, z enakimi omejitvami kot backend (`backend/service/src/jobs.rs`)

## Poverilnice

Strežnik se prijavi z **ločenim računom agenta** prek obstoječe prijave (`POST /auth/login`). Račun mora imeti vlogo stranka (`CUSTOMER`), drugače se strežnik ne zažene. Žeton hrani samo v pomnilniku in se ob poteku (`401`) sam ponovno prijavi.

Poverilnice prebere iz okoljskih spremenljivk, v repozitoriju jih ni:

| Spremenljivka | Obvezna | Pomen |
|---|---|---|
| `POPRAVI_AGENT_EMAIL` | da | e-naslov računa agenta |
| `POPRAVI_AGENT_PASSWORD` | da | geslo računa agenta |
| `POPRAVI_API_URL` | ne | naslov backenda brez `/api/v1`, privzeto `http://localhost:8080` |

Račun agenta ustvariš enkrat, v aplikaciji na `/registracija` (vloga **Stranka**) ali z API:

```bash
curl -X POST http://localhost:8080/api/v1/auth/register -H 'Content-Type: application/json' \
  -d '{"email":"agent@popravi.test","full_name":"Agent MCP","password":"<geslo>","role":"CUSTOMER"}'
```

## Zagon

```bash
cd mcp-server
npm ci
npm run build
```

Backend mora teči (`docker compose up --build` ali `cd backend && cargo run -p api`).

Strežnik je že vpisan v [`.mcp.json`](../.mcp.json) kot `popravi`. Pred zagonom `claude` v korenu repozitorija nastavi spremenljivke:

```bash
export POPRAVI_AGENT_EMAIL=agent@popravi.test
export POPRAVI_AGENT_PASSWORD='<geslo>'
claude
```

V Claude Code z ukazom `/mcp` preveriš, da je `popravi` povezan. Ob prvem zagonu strežnik odobri (ali ga dodaj v `enabledMcpjsonServers` v `.claude/settings.json`).

Ročni zagon za preizkus (strežnik čaka na sporočila MCP na stdin):

```bash
POPRAVI_AGENT_EMAIL=... POPRAVI_AGENT_PASSWORD=... npm start
```

Za interaktivni pregled orodij lahko uporabiš MCP Inspector: `npx @modelcontextprotocol/inspector node dist/index.js`.

## Orodja

| Orodje | Vrsta | Argumenti | Kaj naredi |
|---|---|---|---|
| `list_categories` | branje | / | aktivne kategorije (`id`, `name`, `slug`) |
| `list_my_jobs` | branje | / | povpraševanja agentove stranke s statusom in številom ponudb |
| `get_job_quotes` | branje | `job_id` (UUID), `sort` (`price` ali `start`, privzeto `price`) | ponudbe mojstrov z oceno in številom opravljenih del |
| `create_job_request` | pisanje | `category_id` (UUID), `title` (5–150), `description` (≥ 20), `city`, `postal_code` (4 števke), neobvezno `address_line` (≤ 200), `preferred_from`/`preferred_to` (`YYYY-MM-DD`, od ≤ do), `budget_min`/`budget_max` (0–100.000 €, min ≤ max) | objavi povpraševanje (`OPEN`) |
| `accept_quote` | pisanje, nepovratno | `quote_id` (UUID) | sprejme ponudbo, ostale postanejo `REJECTED` |

Napačen vnos zavrne strežnik še pred klicem API. Napako backenda (npr. `409` pri že sprejeti ponudbi) vrne agentu kot napako orodja (`isError`) s kodo, poljem in slovenskim sporočilom, da lahko agent vnos popravi.

Orodja za branje imajo `readOnlyHint`, `accept_quote` pa `destructiveHint`, zato ga odjemalec pred klicem potrdi pri uporabniku.

## Viri

| URI | Vsebina |
|---|---|
| `popravi://data-model` | entitete, omejitve polj, statusi povpraševanja in ponudbe, oblika napak ([resources/data-model.md](resources/data-model.md)) |
| `popravi://categories` | trenutno aktivne kategorije iz API (JSON) |

## Primer uporabe z agentom

Poziv v Claude Code:

> Objavi povpraševanje: v kuhinji v Mariboru (2000) mi pušča pipa, proračun do 80 €. Ko pride ponudba, mi jo pokaži.

Agent pri tem uporabi več orodij:

1. `list_categories` → najde `id` kategorije "Vodovodna dela",
2. `create_job_request` z `category_id`, naslovom, opisom, krajem, poštno številko in `budget_max: 80` → povpraševanje v statusu `OPEN`,
3. pozneje `list_my_jobs` → povpraševanje je `QUOTED`, 1 ponudba,
4. `get_job_quotes` → "Marko Kovač s.p., 65 €, 1,5 h, ocena 4,5 (2 deli)",
5. po potrditvi uporabnika `accept_quote` → povpraševanje `ACCEPTED`.

Celoten zapis seje z agentom je v opisu pull requesta.

## Razvoj

```bash
npm run lint   # tsc --noEmit
npm test       # vitest: konfiguracija, API odjemalec, celoten strežnik prek InMemoryTransport
npm run build  # dist/
```

Struktura: `src/config.ts` (okoljske spremenljivke), `src/client.ts` (prijava in klici API), `src/tools.ts` (orodja in sheme), `src/resources.ts` (vira), `src/server.ts` (sestavi strežnik), `src/index.ts` (stdio).
