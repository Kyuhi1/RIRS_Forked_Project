# AGENTS.md

Popravi.si: stranka objavi povpraševanje, mojstri oddajo ponudbe, stranka eno sprejme. Vloge: `CUSTOMER`, `PROVIDER`, `ADMIN`.
Besedila in napake so v slovenščini, imena v kodi v angleščini.

## Ukazi

| | Frontend (`frontend/`) | Backend (`backend/`) |
|---|---|---|
| namestitev | `npm ci` | `cargo build --workspace` |
| zagon | `npm run dev` | `cargo run -p api` |
| lint | `npm run lint` | `cargo fmt --all -- --check` in `cargo clippy --workspace --all-targets -- -D warnings` |
| testi | `npm test` | `TEST_DATABASE_URL=postgres://popravi:popravi@localhost:55432/postgres cargo test --workspace` |

- Testna baza: `docker start popravi-test-db || docker run -d --name popravi-test-db -e POSTGRES_USER=popravi -e POSTGRES_PASSWORD=popravi -p 55432:5432 postgres:18`
- MCP strežnik (`mcp-server/`): `npm ci`, `npm run build`, lint `npm run lint`, testi `npm test`.
- E2E testi (Playwright, `frontend/e2e/`): testna baza z `docker exec popravi-test-db createdb -U popravi popravi_e2e`, nato v `frontend/` `npx playwright install chromium` in `npm run e2e`. Backend in frontend zažene sam na portih 8090 in 5190.
- Razvojna baza: `docker compose up -d db`. Cela aplikacija: `docker compose up --build`.
- Če `cargo` ni najden: `export PATH=/opt/homebrew/opt/rustup/bin:$PATH`.

## Struktura

- `backend/api/` handlerji in router (`src/lib.rs`), API testi (`tests/flow.rs`)
- `backend/service/` poslovna logika, `workflow.rs` = pravila statusov dela
- `backend/entity/` modeli, `backend/migration/` migracije
- `frontend/src/pages/` strani, `components/` komponente, `lib/` API klic, tipi, zod sheme, `test/` testi
- `mcp-server/` MCP strežnik za uporabo aplikacije (TypeScript), opis v `mcp-server/README.md`
- `docs/` dokumentacija, `docs/specs/` specifikacije novih funkcionalnosti

## Dokumentacija

- `docs/05-uporabniske-zgodbe.md`: preberi pred novo funkcionalnostjo, ker so pogoji sprejemljivosti osnova za teste.
- `docs/03-podatkovni-model.md`: pred spremembo baze.
- `docs/adr/`: pred arhitekturno odločitvijo.
- `docs/06-wireframes.md`: pred spremembo UI.

## Konvencije

- Poimenovanje: strani `XxxPage.tsx`, komponente `PascalCase.tsx`, DTO-ji `XxxDto` / `XxxInput`, Rust funkcije `snake_case`, API testi `usNN_opis`, frontend testi `describe('US-NN ...')`. Poti URL in besedila so v slovenščini (`/povprasevanja`), API poti v angleščini (`/job-requests`).
- Handler samo pokliče funkcijo v `service`. Napake so `AppError`: vir ne obstaja 404, tuj vir 403 (kot `jobs::access`).
- Status dela spreminjaj samo prek `workflow.rs`, ker tam so pravila in zapis v zgodovino.
- Frontend kliče API samo prek `api<T>()` s TanStack Query, zod shema obrazca se izvozi iz iste datoteke kot obrazec (npr. `quoteSchema` v `QuoteForm.tsx`), napake strežnika prikaže `applyServerError` iz `lib/forms.ts`.
- Delo v veji `feature/...`, v `main` samo prek PR. Commit: `feat: ...`, `fix: ...`, `docs: ...`, `test: ...`.
- GitHub: commit po vsaki končani nalogi, ko uporabnik pregleda in potrdi spremembe, na koncu push in PR z `gh` (skill `create-pr`). PR odobri in združi samo uporabnik.
- Postopki so v skillih: `spec-flow`, `add-api-endpoint`, `add-frontend-page`, `write-tests`, `write-adr`, `create-pr`.

## Pred oddajo

Sam poženi lint in teste za spremenjeni del in napiši rezultat. Če se izpiše »test preskočen«, test ni tekel, ker baza ni bila dosegljiva. Testov ne spreminjaj, da bi prešli. Popravi kodo.

## Brez potrditve uporabnika ne spreminjaj

- migracij v `backend/migration/`, ker so že v produkcijski bazi,
- `.github/workflows/`, ker push v `main` sproži deploy,
- `.env*`, `docker-compose.yml`, Dockerfile-ov, ker vsebujejo skrivnosti in nastavitve okolja,
- `.claude/` in `.mcp.json`, ker so to omejitve agenta,
- odvisnosti v `package.json` in `Cargo.toml`.

## Varnost

- `.env`, ključi in `frontend/.vercel/` so zaprti za branje.
- Hook `guard-bash.sh` blokira `rm -rf`, `git push --force`, `git reset --hard`, `docker compose down -v` in `sudo`.
- Agent sme commitati, pushati feature vejo in odpreti PR. Push v `main`, `gh pr merge`, `gh pr review` in `gh api` so blokirani, ker odobritev in združitev PR opravi uporabnik.
- Hook `format.sh` po urejanju požene `rustfmt` ali `eslint --fix`.
- MCP `postgres` bere lokalno bazo (samo branje), naslov je v okoljski spremenljivki `POPRAVI_MCP_DATABASE_URL`.
- MCP `popravi` uporablja aplikacijo prek API kot stranka (račun agenta iz `POPRAVI_AGENT_EMAIL` in `POPRAVI_AGENT_PASSWORD`). Uporabi ga, ko moraš preveriti delovanje v aplikaciji. `accept_quote` je nepovraten, pred klicem vprašaj uporabnika.
