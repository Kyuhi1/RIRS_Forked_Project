# 002 Javni profil izvajalca: naloge

Plan: [plan.md](plan.md). Po vsaki nalogi: lint in testi za spremenjeni del, odkljukaj, commit (skill `create-pr`).

## Backend

- [ ] **T1 Javni profil.** V `service/src/providers.rs` dodaj `PublicProviderDto`, `public_profile` (VERIFIED in `is_active`, sicer 404) in `get_public`. Handler `public_provider`, pot `GET /providers/{id}` brez prijave, `ApiDoc`.
  Test: `us09_public_profile` (brez žetona 200 s polji iz AC1, ni `tax_number`, `service_postal_codes`, `phone`, `email`; `PENDING`, blokiran račun in neobstoječ profil 404). (AC1, AC3, AC4)
- [ ] **T2 Ocene na profilu.** `short_name`, `PublicReviewDto`, `PublicReviewPage` in `public_reviews` (samo neskrite, od najnovejše, 10 na stran, `total`). Handler `public_provider_reviews`, pot `GET /providers/{id}/reviews`.
  Test: unit `short_name`; `us09_public_reviews` (11 ocen, ena skrita, vrstni red, "Ana N.", `page = 0` kot 1, `page = 99` prazna, nepreverjen 404). (AC2)

## Frontend

- [ ] **T3 Stran javnega profila.** Tipi v `lib/types.ts`, `pages/ProviderPublicPage.tsx` na `/mojstri/:id` brez `RequireRole`, straničenje ocen, "Izvajalec še nima ocen.", "Profil ne obstaja." pri 404.
  Test: `provider-public.test.tsx` (polja in povprečje na 1 decimalko, prazen seznam, gumb "Naslednja" pri `total > 10`, 404). (AC1, AC2, AC3)
- [ ] **T4 Povezava "Profil".** V `QuotesTable.tsx` povezava na `/mojstri/{provider_id}` (WF-04).
  Test: v `pages.test.tsx` (US-05) povezava "Profil" kaže na pravi naslov. (AC1)

## Zaključek

- [ ] **T5 Preverjanje in PR.** Celoten lint, testi in build (frontend in backend). Ročni preizkus v brskalniku (profil brez prijave, ocene, povezava iz ponudbe). Posodobitev `docs/07-pregled-projekta.md` (F9 narejeno). Push in PR (skill `create-pr`).

## Pokritost kriterijev

| Kriterij | Naloge |
|---|---|
| AC1 | T1, T3, T4 |
| AC2 | T2, T3 |
| AC3 | T1, T3 |
| AC4 | T1 |
