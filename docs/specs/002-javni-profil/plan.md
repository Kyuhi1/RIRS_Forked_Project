# 002 Javni profil izvajalca: tehnični načrt

Specifikacija: [spec.md](spec.md)
Status: potrjeno

## Izhodišče (preverjeno v kodi in bazi)

- Vsi podatki že obstajajo: `provider_profiles` (naziv, opis, kraj, `avg_rating`, `completed_jobs`), `provider_categories`, `reviews` (`is_hidden`, `created_at`), `users.full_name` in `users.is_active`. **Migracija ni potrebna.**
- `avg_rating` in `completed_jobs` se od US-07 dalje preračunata ob vsaki oceni (`providers::recompute_stats`).
- `quotes.provider_id` in `reviews.provider_id` kažeta na `provider_profiles.id`, zato je v URL-ju `provider_profiles.id`. Frontend ga ima pri ponudbi že v `Quote.provider_id`.
- Javne končne točke že obstajajo (`/categories`, `/auth/login`): handler brez `CurrentUser`.
- Straničenje: `jobs::matching` ima `page.max(1)` in odgovor `{ items, page, page_size, total }`. Sledim istemu vzorcu, `page_size = 10`.
- Axum 0.8 statično pot `/providers/me` prednostno ujame pred `/providers/{id}`, zato se poti ne križata.

## API

| Metoda in pot | Kdo | Odgovor |
|---|---|---|
| `GET /api/v1/providers/{id}` | vsi, tudi brez prijave | `200 PublicProviderDto`, sicer `404` |
| `GET /api/v1/providers/{id}/reviews?page=N` | vsi, tudi brez prijave | `200 PublicReviewPage`, sicer `404` |

```
PublicProviderDto { id, business_name, description, service_city,
                    category_names: Vec<String>, avg_rating: f64, completed_jobs: i32 }
PublicReviewDto   { id, rating: i16, comment: Option<String>, created_at, customer_name }
PublicReviewPage  { items: Vec<PublicReviewDto>, page, page_size, total }
```

Ločen DTO namesto obstoječega `ProviderProfileDto`, ker ta vsebuje `tax_number` in `service_postal_codes` (pravilo 3). Telefon in e-pošta sta v `users` in se ne berejo.

## Spremembe po slojih

### Backend: `service/src/providers.rs`

- `public_profile(db, id) -> AppResult<provider_profile::Model>`: profil z `id`, `verification_status = VERIFIED` in uporabnikom z `is_active = true`, sicer `AppError::not_found()`. Isti pogoj za obe končni točki (pravilo 2).
- `get_public(db, id) -> PublicProviderDto` (pravila 1, 3, 6).
- `public_reviews(db, id, page) -> PublicReviewPage`: `public_profile`, nato `reviews` z `provider_id = id AND NOT is_hidden`, `ORDER BY created_at DESC, id`, `LIMIT 10 OFFSET (page-1)*10`, `total` s `COUNT(*)`, ime stranke iz `users` (pravili 4, 5).
- `short_name(full_name) -> String`: "Ana Novak" → "Ana N.", "Ana" → "Ana", odvečni presledki se ignorirajo. Čista funkcija, testirana brez baze (pravilo 5).

### Backend: `api/`

- `handlers.rs`: `public_provider` in `public_provider_reviews` (brez `CurrentUser`, `PageQuery` že obstaja).
- `lib.rs`: poti `/providers/{id}` in `/providers/{id}/reviews`, dodani v `ApiDoc`.

### Frontend

- `lib/types.ts`: `PublicProvider`, `PublicReview`, `PublicReviewPage`.
- `pages/ProviderPublicPage.tsx` na poti `/mojstri/:id`, **brez** `RequireRole`:
  - glava: naziv, kraj, kategorije, opis, ★ povprečje na 1 decimalko (`toFixed(1)` z vejico, kot v `QuotesTable`), število opravljenih del,
  - ocene: zvezdice, komentar, "Ana N.", datum; gumba "Prejšnja" in "Naslednja" glede na `page` in `total`,
  - brez ocen: "Izvajalec še nima ocen." (pravilo 7),
  - `404`: "Profil ne obstaja."
- `components/QuotesTable.tsx`: povezava "Profil" na `/mojstri/{provider_id}` (WF-04).
- `App.tsx`: nova pot.

## Testi (skill `write-tests`)

| Test | Kriteriji |
|---|---|
| unit `providers::short_name` ("Ana Novak", "Ana", " Ana  Marija  Novak ") | AC2 |
| `us09_public_profile`: brez žetona `200` s polji iz AC1, v odgovoru ni `tax_number`, `service_postal_codes`, `phone`, `email`; `PENDING` `404`, blokiran račun `404`, neobstoječ `404` | AC1, AC3, AC4 |
| `us09_public_reviews`: 11 ocen (ena od njih nato skrita) → stran 1 ima 10, najnovejša prva, ime "Ana N.", stran 2 ima 0 ali 1 glede na skrito, `total` brez skrite, `page = 0` kot 1, `page = 99` prazna | AC2 |
| frontend `provider-public.test.tsx`: prikaz polj in povprečja na 1 decimalko, "Izvajalec še nima ocen.", gumb "Naslednja" pri `total > 10`, `404` sporočilo; `QuotesTable` ima povezavo "Profil" | AC1, AC2, AC3 |

## Skilli

`add-api-endpoint` (2 končni točki), `add-frontend-page` (nova stran), `write-tests`, `create-pr`.

## Tveganja

- `reviews.provider_id` nima indeksa. Pri trenutni količini podatkov to ni težava; indeks bi bil nova migracija, ki zahteva tvojo potrditev, zato ga ne dodajam.
- Test z 11 ocenami rabi 11 zaključenih del, kar podaljša test (obstoječa pomožna funkcija `job_in_status` to že zna).
- Ker je pot javna, mora `public_profile` vedno preveriti status in `is_active`, sicer bi se razkril nepreverjen profil. To pokrivata testa za `404`.
- ADR ni potreben, plan sledi obstoječim vzorcem.
