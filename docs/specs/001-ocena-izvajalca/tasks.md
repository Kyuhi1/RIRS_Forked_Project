# 001 Ocena izvajalca: naloge

Plan: [plan.md](plan.md). Po vsaki nalogi: lint in testi za spremenjeni del, odkljukaj, commit (skill `create-pr`).

## Backend

- [x] **T1 Validacija in rok za urejanje.** Nov modul `service/src/reviews.rs` s `ReviewInput`, `ReviewDto`, `validate` in `can_edit`, dodan v `lib.rs`.
  Test: unit testi za `rating` 0, 6, 4.5, 1, 5; komentar 1000/1001 znakov in presledki; `can_edit` pri 6 d 23 h in točno 7 d. (AC2, AC5)
- [x] **T2 Preračun statistike izvajalca.** `providers::recompute_stats(db, provider_id)` za `avg_rating` in `completed_jobs`. Klic v `jobs::change_status` ob prehodu v `COMPLETED`.
  Test: `us07_completed_jobs_on_complete`. (AC4)
- [x] **T3 Oddaja ocene.** `reviews::create`, handler `create_review`, pot `POST /job-requests/{id}/review`, `ApiDoc`.
  Test: `us07_review_flow` in `us07_review_rules`. (AC1, AC2, AC3, AC4)
- [x] **T4 Branje ocene.** `reviews::get_for_job`, handler `job_review`, pot `GET /job-requests/{id}/review`.
  Test: lastnik in ocenjeni izvajalec dobita oceno, izvajalec, ki se z delom samo ujema, dobi 403, pred oceno je odgovor `null`. (AC1)
- [x] **T5 Popravek ocene.** `reviews::update`, handler `update_review`, pot `PUT /reviews/{id}`.
  Test: `us07_edit_window` in `us07_avg_rating`. (AC4, AC5)

## Frontend

- [x] **T6 Tip in obrazec.** `Review` v `lib/types.ts`, `components/ReviewForm.tsx` z izvoženim `reviewSchema`.
  Test: `reviewSchema` v `schemas.test.ts` (1–5, največ 1000 znakov). (AC2)
- [x] **T7 Prikaz in urejanje na strani dela.** `components/ReviewCard.tsx`, vključitev v `JobPage.tsx` (obrazec pri `COMPLETED`, kartica pri `REVIEWED`, "Uredi" glede na `can_edit`).
  Test: `review.test.tsx` (obrazec pošlje `rating` in `comment`, napaka strežnika pri polju, "Uredi" samo pri `can_edit`). (AC1, AC2, AC5)

## Zaključek

- [ ] **T8 Preverjanje in PR.** Celoten lint, testi in build (frontend in backend). Ročni preizkus v brskalniku z demo računi (oddaja, popravek, prikaz pri izvajalcu). Posodobitev `docs/07-pregled-projekta.md` (F7 narejeno). Push in PR (skill `create-pr`).

## Pokritost kriterijev

| Kriterij | Naloge |
|---|---|
| AC1 | T3, T4, T7 |
| AC2 | T1, T3, T6, T7 |
| AC3 | T3 |
| AC4 | T2, T3, T5 |
| AC5 | T1, T5, T7 |
