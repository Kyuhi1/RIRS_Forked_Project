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

Dejanski zapis dveh sej Claude Code (`claude -p`, naložen samo strežnik `popravi`, dovoljena samo njegova orodja) proti lokalnemu backendu z demo podatki. ID-ji so skrajšani.

**Seja 1:** *"Objavi povpraševanje na Popravi.si: v kuhinji v Mariboru (poštna 2000, Glavni trg 5) mi že tri dni pušča pipa, kaplja tudi ponoči. Proračun do 80 €, termin naslednji teden. Nato mi povej, kaj si objavil in v kakšnem statusu je."*

| # | Klic | Rezultat |
|---|---|---|
| 1 | vir `popravi://data-model` | omejitve polj in statusi |
| 2 | `list_categories` | 5 kategorij, agent izbere "Vodovodna dela" |
| 3 | `create_job_request` (`category_id`, `title: "Pušča kuhinjska pipa"`, opis, `Maribor`, `2000`, `address_line`, `budget_min: 0`, `budget_max: 80`, `preferred_from: 2026-12-07`, `preferred_to: 2026-12-13`) | povpraševanje `ba54…`, status `OPEN` |

Agent je odgovoril s povzetkom in sam opozoril, kaj je izbral sam (kategorija, termin "naslednji teden" kot pon.–ned.) ter da je sprejem ponudbe nepovraten.

Nato je mojster prek aplikacije poslal ponudbo (65 €, začetek 8. 12.).

**Seja 2:** *"Ali je za moje povpraševanje za puščajočo pipo že prišla kakšna ponudba? Če je najcenejša pod 80 € in se lahko začne naslednji teden, jo sprejmi, sicer mi samo povej, kaj je prišlo."*

| # | Klic | Rezultat |
|---|---|---|
| 1 | `list_my_jobs` | "Pušča kuhinjska pipa", `QUOTED`, 1 ponudba |
| 2 | `get_job_quotes` (`job_id: ba54…`, `sort: price`) | Marko Kovač s.p., 65 €, 1,5 h, začetek 2026-12-08, `PENDING` |
| 3 | `accept_quote` (`quote_id: 58f4…`) | ponudba `ACCEPTED`, povpraševanje `ACCEPTED` |

Agent je pred klicem `accept_quote` preveril oba pogoja (65 € < 80 €, 8. 12. je naslednji teden) in v odgovoru povzel mojstra, ceno in začetek.

## Razvoj

```bash
npm run lint   # tsc --noEmit
npm test       # vitest: konfiguracija, API odjemalec, celoten strežnik prek InMemoryTransport
npm run build  # dist/
```

Struktura: `src/config.ts` (okoljske spremenljivke), `src/client.ts` (prijava in klici API), `src/tools.ts` (orodja in sheme), `src/resources.ts` (vira), `src/server.ts` (sestavi strežnik), `src/index.ts` (stdio).
