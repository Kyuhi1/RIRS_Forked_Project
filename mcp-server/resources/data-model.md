# Popravi.si: podatkovni model za agenta

Agent je prijavljen kot **stranka** (`CUSTOMER`). Vidi samo svoja povpraševanja in ponudbe zanje.
Podroben opis je v `docs/03-podatkovni-model.md`, pravila statusov v `backend/service/src/workflow.rs`.

## Entitete

- **service_categories**: `id`, `name`, `slug`, `is_active`. Povpraševanje mora imeti aktivno kategorijo (orodje `list_categories`).
- **job_requests** (povpraševanje): `id`, `category_id`, `title` (5–150 znakov), `description` (vsaj 20 znakov),
  `city`, `postal_code` (4 števke), `address_line` (do 200 znakov, vidi ga samo izbrani mojster),
  `preferred_from`/`preferred_to` (datum `YYYY-MM-DD`), `budget_min`/`budget_max` (0–100.000 €, min ≤ max),
  `status`, `accepted_quote_id`, `expires_at` (14 dni po objavi).
- **quotes** (ponudba mojstra): `id`, `job_request_id`, `provider_id`, `provider_name`, `provider_avg_rating`,
  `provider_completed_jobs`, `price` (€), `estimated_hours`, `earliest_start`, `message`, `status`.
- **provider_profiles**: javni del je naziv, opis, kraj, kategorije, `avg_rating` (povprečje neskritih ocen) in `completed_jobs`.
- **reviews**: ena ocena (1–5) na zaključeno delo, odda jo stranka.

## Statusi povpraševanja

| Prehod | Kdo |
|---|---|
| → `OPEN` | stranka objavi (`create_job_request`) |
| `OPEN` → `QUOTED` | prva ponudba mojstra |
| `QUOTED` → `ACCEPTED` | stranka sprejme ponudbo (`accept_quote`), ostale ponudbe postanejo `REJECTED` |
| `OPEN`/`QUOTED` → `CANCELLED` | stranka prekliče z razlogom |
| `OPEN`/`QUOTED` → `EXPIRED` | sistem po 14 dneh |
| `ACCEPTED` → `IN_PROGRESS` → `COMPLETED` | izbrani mojster |
| `COMPLETED` → `REVIEWED` | stranka odda oceno |

Statusi ponudbe: `PENDING`, `ACCEPTED`, `REJECTED`, `WITHDRAWN`. Sprejeti je mogoče samo `PENDING` ponudbo na povpraševanju v statusu `QUOTED`.

## Napake API

Napaka ima `code`, `message` (slovensko) in pri napaki vnosa `field`.
`400` napačen vnos, `403` ni dovoljeno, `404` ne obstaja, `409` napačen status (npr. ponudba že sprejeta).
