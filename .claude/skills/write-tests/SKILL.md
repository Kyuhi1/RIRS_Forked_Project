---
name: write-tests
description: Pisanje testov po konvencijah projekta za backend (integracijski API testi v flow.rs, unit testi) in frontend (vitest). Uporabi po vsaki novi funkcionalnosti ali popravku, ali ko uporabnik prosi za teste uporabniške zgodbe.
---

# Testi

Vsak pogoj sprejemljivosti iz zgodbe (ali `spec.md`) dobi vsaj en test. Najprej naštej pogoje, nato piši teste.

## Backend API (`backend/api/tests/flow.rs`)
- Ime: `usNN_kaj_preverja`. Začetek: `let Some((s, db)) = setup().await else { return };`
- Prijava: `login(&s, "stranka@popravi.test", "demogeslo")`. Računi: `mojster@` (preverjen), `novi.mojster@` (nepreverjen), `admin@popravi.test` / `admingeslo`.
- Uporabi obstoječe pomočnike (`post_job`, `category`, `in_days`). Stanje, ki ga API ne zna nastaviti (npr. star datum), nastavi prek `db`.
- Preveri tudi negativne primere: napačna vloga, tuj vir, neveljaven vhod, napačno stanje.

## Backend unit
- Čiste funkcije testiraj v `#[cfg(test)] mod tests` na dnu istega modula.

## Frontend (`frontend/src/test/xxx.test.tsx`)
- `renderPage(<XxxPage />)` in `mockFetch({ '/pot': odgovor })` iz `test/utils.tsx`.
- Prijavljen uporabnik: `localStorage.setItem('popravi_user', JSON.stringify({...}))` in `popravi_token` pred renderjem.
- Elemente išči z `getByRole` / `getByLabelText`. Poslano telo preveri v `calls[i].init?.body`.
- `describe('US-NN ...')`, `it('...')` v slovenščini.

## Zagon
```bash
docker start popravi-test-db
cd backend && TEST_DATABASE_URL=postgres://popravi:popravi@localhost:55432/postgres cargo test --workspace
cd frontend && npm test
```
Če se izpiše »test preskočen«, baza ni bila dosegljiva in test ni tekel.
