# Popravi.si

[![CI/CD](https://github.com/Kyuhi1/RIRS_Forked_Project/actions/workflows/ci-cd.yml/badge.svg)](https://github.com/Kyuhi1/RIRS_Forked_Project/actions/workflows/ci-cd.yml)

Projekt pri predmetu RIRS na FERI Maribor.

Popravi.si je spletna aplikacija za manjša dela v gospodinjstvu, npr. popravilo pipe ali pleskanje sobe. Stranka objavi povpraševanje, lokalni mojstri ji pošljejo ponudbe, ona izbere eno, potem pa oba spremljata, kako delo napreduje. Na koncu stranka mojstra še oceni.

## Tehnologije

- frontend: React, TypeScript, Vite
- backend: Rust (Axum, Tokio, SeaORM)
- baza: PostgreSQL 18
- prijava: JWT, gesla z Argon2id
- lokalni zagon: Docker Compose

## Lokalni zagon

Potrebna sta Docker in Docker Compose.

```bash
cp .env.example .env
docker compose up --build
```

V `.env` zamenjaj `JWT_SECRET` in geslo administratorja. Frontend je na http://localhost:5173, API na http://localhost:8080/api/v1, Swagger UI pa na http://localhost:8080/swagger-ui.

Če je v `.env` nastavljen `DEMO_PASSWORD`, se ob zagonu ustvarijo testni računi s tem geslom: stranka `stranka@popravi.test`, preverjen mojster `mojster@popravi.test` in nepreverjen mojster `novi.mojster@popravi.test`. Mojstra pokrivata vodovodna dela in elektriko za poštni številki 2000 in 2341.

Brez Dockerja za backend in frontend rabiš Rust in Node.js 20. Baza naj teče v Dockerju:

```bash
docker compose up db
cd backend && cargo run -p api
cd frontend && npm install && npm run dev
```

## Testi

```bash
cd backend && cargo test
cd frontend && npm test
```

Backend testi za API rabijo prazno bazo PostgreSQL, npr. `TEST_DATABASE_URL=postgres://popravi:popravi@localhost:5432/postgres cargo test`. Vsak test si ustvari svojo bazo. Brez te spremenljivke se ti testi preskočijo.

## Aplikacija

- frontend: https://frontend-pi-inky-7rkmvpb42i.vercel.app
- backend (API): https://popravi-api-latest.onrender.com/api/v1

Backend teče na brezplačnem Renderu, ki ga po 15 minutah neaktivnosti ugasne, zato prvi klic traja približno minuto.

## CI/CD

Pipeline je v [`.github/workflows/ci-cd.yml`](.github/workflows/ci-cd.yml) in teče ob pull requestu v `main` ter ob pushu v `main`.

1. **lint**: `eslint` za frontend, `cargo fmt --check` in `cargo clippy` za backend.
2. **build**: zgradi frontend (`npm run build`) in backend (`cargo build --release`) z uporabo cachea ter naloži `frontend-dist` in `backend-api` kot artefakta.
3. **test**: zažene teste (vitest in `cargo llvm-cov` s PostgreSQL storitvijo) in naloži poročila o pokritosti kot artefakta.
4. **deploy**: teče samo ob pushu v `main`, ko so `lint`, `build` in `test` uspešni. Prenese artefakta iz `build`, brez ponovne gradnje objavi frontend na Vercel, backend pa kot Docker sliko v GHCR in sproži posodobitev na Renderu. Skrivnosti so v GitHub okolju `production`.

E2E testi so v ločenem [`.github/workflows/e2e.yml`](.github/workflows/e2e.yml) in tečejo ob pull requestu v `main`. Pet testov (Playwright, `frontend/e2e/`) v brskalniku preveri glavne tokove. Rezultat vsakega zagona se zapiše kot komentar v PR, za padle teste pa se naloži še video (artefakt `e2e-videi`, povezava je v komentarju).

Analiza kode je v [`.github/workflows/mega-linter.yml`](.github/workflows/mega-linter.yml) in teče ob pull requestu v `main`. MegaLinter ([`.mega-linter.yml`](.mega-linter.yml)) rezultat zapiše kot komentar v PR:

- kakovost: ESLint in Clippy (napake, neuporabljena koda, zahtevnost), jscpd (podvojena koda, največ 3 %),
- bližnjice agentov: prazen `catch` ali `Err(_) => {}`, nedokončana koda (`todo!`, `not implemented`), izključeni testi (`test.skip`, `test.only`, `#[ignore]` brez razloga), lastna pravila so v [`.semgrep/agent-shortcuts.yml`](.semgrep/agent-shortcuts.yml),
- varnost: Semgrep (Rust, TypeScript, React, OWASP) in Trivy (ranljive odvisnosti stopnje HIGH in CRITICAL).

Varnostni pregled konfiguracije agenta je v [`.github/workflows/agent-scan.yml`](.github/workflows/agent-scan.yml). Teče le, če pull request spremeni `SKILL.md`, `.mcp.json` ali `.github/mcp.json`. Cisco Skill Scanner pregleda skille, Snyk Agent Scan pa skille in MCP konfiguracijo. MCP strežniki se pri tem ne zaženejo. Rezultat obeh se zapiše kot komentar v PR. Snyk ima v brezplačni različici dnevno omejitev, ob kateri v komentarju piše »ni pregledano«. Žeton za Snyk je v GitHub Secret `SNYK_TOKEN`.

Veja `main` je zaščitena: združitev je mogoča le prek pull requesta, v katerem so `lint`, `build` in `test` zeleni.

Po združitvi PR v `main` agent (GitHub Agentic Workflows, GitHub Copilot) primerja spremembe s specifikacijami in ADR. Navodila so v [`.github/workflows/compliance-review.md`](.github/workflows/compliance-review.md). Povzetek zapiše kot komentar v PR, ob odstopanju pa odpre issue. Agent ima samo pravice za branje, potrebuje GitHub Secret `COPILOT_GITHUB_TOKEN`. Po spremembi datoteke `.md` je treba ponovno ustvariti `.lock.yml` (tega ne urejamo ročno):

```bash
gh aw compile compliance-review
```

## Agentno programiranje

Za razvoj uporabljamo **Claude Code** (model Claude Opus 5.5). Zaženeš ga v korenu repozitorija z ukazom `claude`. Ob prvem zagonu potrdi zaupanje mapi, sicer pravila iz `.claude/settings.json` ne veljajo.

Agentne datoteke:

| Datoteka | Namen |
|---|---|
| [`AGENTS.md`](AGENTS.md) | ukazi (namestitev, zagon, lint, testi), struktura, konvencije, datoteke, ki jih agent ne sme spreminjati brez potrditve, varnostna pravila |
| [`CLAUDE.md`](CLAUDE.md) | uvozi `AGENTS.md` (`@AGENTS.md`) in doda navodila samo za Claude Code |
| [`.claude/skills/`](.claude/skills/) | postopki: `spec-flow`, `add-api-endpoint`, `add-frontend-page`, `write-tests`, `write-adr`, `create-pr` |
| [`.claude/settings.json`](.claude/settings.json) | dovoljeni, vprašani in prepovedani ukazi (`.env`, ključi, `rm -rf`, `git push --force`, `gh pr merge`) ter hooki |
| [`.claude/hooks/`](.claude/hooks/) | `guard-bash.sh` blokira nevarne ukaze, `format.sh` po vsaki spremembi požene `rustfmt` ali `eslint --fix` |
| [`.mcp.json`](.mcp.json) | MCP strežnika: `postgres` (samo branje lokalne baze) in `popravi` (lasten, uporablja aplikacijo prek API) |
| [`mcp-server/`](mcp-server/README.md) | lasten MCP strežnik v TypeScriptu: 5 orodij (kategorije, moja povpraševanja, ponudbe, objava povpraševanja, sprejem ponudbe) in 2 vira |
| [`docs/specs/`](docs/specs/) | specifikacije po toku spec → plan → tasks |
| [`.github/pull_request_template.md`](.github/pull_request_template.md) | predloga PR z razdelkom o uporabi agenta |

MCP strežnika bereta poverilnice iz okoljskih spremenljivk, v konfiguraciji ni gesel. Za `popravi` nastavi `POPRAVI_AGENT_EMAIL` in `POPRAVI_AGENT_PASSWORD` (glej [mcp-server/README.md](mcp-server/README.md)), za `postgres` pa naslov baze, npr.:

```bash
export POPRAVI_MCP_DATABASE_URL="postgres://popravi:<geslo iz .env>@localhost:5432/popravi"
```

Agent sam požene lint in teste. Za API teste rabi ločeno testno bazo na vratih 55432 (ukaz je v `AGENTS.md`). Agent commita, pusha feature vejo in odpre PR z `gh`, PR pa odobri in združi samo človek.

## Dokumentacija

Vsa dokumentacija je v mapi [docs](docs/):

- [01 Zasnova rešitve](docs/01-zasnova-resitve.md)
- [02 Funkcionalnosti in obseg](docs/02-funkcionalnosti-in-obseg.md)
- [03 Podatkovni model](docs/03-podatkovni-model.md)
- [04 Arhitektura in tehnološki sklad](docs/04-arhitektura-in-tehnoloski-sklad.md)
- [05 Uporabniške zgodbe](docs/05-uporabniske-zgodbe.md)
- [06 Wireframes](docs/06-wireframes.md)
- [Arhitekturne odločitve (ADR)](docs/adr/)
