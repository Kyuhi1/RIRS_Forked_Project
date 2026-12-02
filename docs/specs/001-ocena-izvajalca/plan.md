# 001 Ocena izvajalca: tehnični načrt

Specifikacija: [spec.md](spec.md)
Status: osnutek (čaka na pregled uporabnika)

## Izhodišče (preverjeno v kodi in bazi)

- Tabela `reviews` že obstaja (migracija `m20261107_000001_init`), z `UNIQUE(job_request_id)` in `CHECK (rating BETWEEN 1 AND 5)`. Entiteta `entity::review` obstaja. **Migracija ni potrebna.**
- `provider_profiles.avg_rating` je `NUMERIC(3,2)`, `completed_jobs` je `INTEGER`. Trenutno se nikjer ne posodabljata.
- Prehod `COMPLETED → REVIEWED` za `OwnerCustomer` je v `workflow.rs` že dovoljen. `jobs::change_status` ga zavrne, zato dobi ocena svojo končno točko.
- `jobs::access` vrne 404 za neobstoječe delo in 403 za uporabnika brez dostopa.
- Axum `Json<T>` pri napačnem tipu (npr. `rating: 4.5` v `i16`) vrne `422` brez polja. Spec zahteva `400` s poljem `rating`, zato je `rating` v vhodu `f64` in se preveri v service.

## API

| Metoda in pot | Kdo | Odgovor |
|---|---|---|
| `POST /api/v1/job-requests/{id}/review` | lastnik dela | `201 ReviewDto` |
| `GET /api/v1/job-requests/{id}/review` | lastnik, ocenjeni izvajalec, admin (drugi `403`) | `200 Option<ReviewDto>` |
| `PUT /api/v1/reviews/{id}` | avtor ocene | `200 ReviewDto` |

```
ReviewInput { rating: f64, comment: Option<String> }
ReviewDto   { id, job_request_id, rating: i16, comment: Option<String>,
              created_at, editable_until, can_edit: bool }
```

`can_edit` je `true` samo za avtorja pred iztekom roka. Frontend gumb "Uredi" prikaže glede na `can_edit`, zato pravila za rok ne podvaja (AC5).

## Spremembe po slojih

### Backend: `service/src/reviews.rs` (nov modul)

- `validate(input) -> AppResult<(i16, Option<String>)>`: `rating` mora biti celo število 1–5 (`400 rating`), komentar se obreže, prazen postane `None`, več kot 1000 znakov (`chars().count()`) je `400 comment`. Pravili 4, 5, 11.
- `can_edit(created_at, now) -> bool`: `now < created_at + 7 dni`. Ločena čista funkcija, da jo lahko testiram brez baze. Pravili 9, 10.
- `create(db, u, job_id, input)` v transakciji:
  1. `jobs::access(txn, u, job_id, lock = true)`, kar da 404 ali 403,
  2. če `!is_owner`, vrne `403` (izvajalec, admin, Pravilo 3),
  3. `validate` (400),
  4. če `status != COMPLETED`, vrne `409` (Pravilo 2),
  5. če ocena za delo že obstaja, vrne `409` (Pravilo 6),
  6. vstavi `review` (`provider_id` iz sprejete ponudbe),
  7. `workflow::apply(.., REVIEWED, OwnerCustomer, ..)` za status in zgodovino (Pravilo 1),
  8. `providers::recompute_stats(txn, provider_id)` (Pravilo 7).
- `get_for_job(db, u, job_id)`: `jobs::access`, nato `403`, če uporabnik ni lastnik, ocenjeni izvajalec ali admin. `jobs::access` pusti zraven tudi izvajalce, ki se z delom samo ujemajo, ti pa ocene ne smejo videti. Vrne oceno ali `None`.
- `update(db, u, review_id, input)` v transakciji: ocena ne obstaja `404`, ni avtor `403`, rok potekel `403`, nato `validate` (`400`), posodobi in `recompute_stats` (Pravila 9–11).

Vrstni red je 404 → 403 → 400 → 409, kot v skillu `add-api-endpoint`.

### Backend: `service/src/providers.rs`

- `recompute_stats(db, provider_id)`: en SQL `UPDATE provider_profiles SET avg_rating = ..., completed_jobs = ...`:
  - `avg_rating = COALESCE(ROUND(AVG(rating) FILTER (WHERE NOT is_hidden), 2), 0)` iz `reviews` izvajalca,
  - `completed_jobs` = število `job_requests` s statusom `COMPLETED` ali `REVIEWED`, katerih `accepted_quote_id` kaže na ponudbo izvajalca.

### Backend: `service/src/jobs.rs`

- V `change_status` po prehodu v `COMPLETED` pokliči `recompute_stats` za izvajalca (Pravilo 8).

### Backend: `api/`

- `handlers.rs`: `create_review`, `job_review`, `update_review` z `#[utoipa::path]`.
- `lib.rs`: poti in `paths(...)` v `ApiDoc`.

### Frontend

- `lib/types.ts`: `Review`.
- `components/ReviewForm.tsx`: izbira 1–5 zvezdic (radio gumbi z `<label>`), komentar (`textarea`, največ 1000), izvozi `reviewSchema` (zod). Isti obrazec za oddajo in popravek.
- `components/ReviewCard.tsx`: prikaz zvezdic in komentarja, gumb "Uredi", če `can_edit`.
- `pages/JobPage.tsx`: `useQuery(['review', id])` na `GET /job-requests/{id}/review`.
  - Lastnik + `COMPLETED`: `ReviewForm`.
  - `REVIEWED`: `ReviewCard` (lastnik in izvajalec). Ob "Uredi" `ReviewForm` z začetnimi vrednostmi.
  - Po uspehu `invalidateQueries` za `job`, `review` in zgodovino.
- Prikaz `avg_rating` na 1 decimalko že obstaja v `QuotesTable.tsx` (`toFixed(1)`), sprememba ni potrebna.

## Testi (skill `write-tests`)

| Test | Kriteriji |
|---|---|
| unit `reviews::validate` (0, 6, 4.5, 1000/1001 znakov, presledki) | AC2 |
| unit `reviews::can_edit` (6 d 23 h, točno 7 d) | AC5 |
| `us07_review_flow`: polni potek do `COMPLETED`, oddaja `201`, status `REVIEWED`, zgodovina, `avg_rating`, `completed_jobs` | AC1, AC3, AC4 |
| `us07_review_rules`: `IN_PROGRESS` 409, druga oddaja 409, izvajalec 403, druga stranka 403, admin 403, neobstoječe 404, `rating = 6` 400 | AC1, AC2, AC3 |
| `us07_completed_jobs_on_complete`: po `COMPLETED` brez ocene je `completed_jobs = 1`, `avg_rating = 0` | AC4 |
| `us07_edit_window`: popravek `200`, `created_at` v bazi premaknjen na −7 d, popravek `403`, tuj uporabnik 403, neobstoječa 404 | AC5 |
| `us07_avg_rating`: 3 ocene (5, 4, 4) in povprečje 4.33 | AC4 |
| frontend `review.test.tsx`: obrazec pri `COMPLETED`, pošlje `rating` in `comment`, napaka strežnika pri polju, "Uredi" samo pri `can_edit` | AC2, AC5 |

## Skilli

`add-api-endpoint` (3 končne točke), `add-frontend-page` (komponenti na `JobPage`), `write-tests`, `create-pr`.

## Tveganja

- Vzporedna oddaja dveh ocen: `UNIQUE(job_request_id)` in zaklep vrstice v `jobs::access(lock = true)` preprečita dvojno oceno.
- Test z zamaknjenim `created_at` je odvisen od ure strežnika, zato se čas nastavi relativno na `now()` v bazi.
- ADR ni potreben, ker plan sledi obstoječim vzorcem (ADR 0005 za statuse).
