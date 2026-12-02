---
name: add-api-endpoint
description: Dodajanje nove REST končne točke v backend (Rust, Axum). Uporabi, ko funkcionalnost potrebuje nov GET/POST/PUT pod /api/v1.
---

# Nova API končna točka

Vedno sem pozabil kakšen korak (najpogosteje `ApiDoc`), zato po vrsti:

1. **Service:** funkcija v `backend/service/src/<modul>.rs`, ki vrne `AppResult<XxxDto>`. Nov modul dodaj v `service/src/lib.rs`.
   Preverjanja v tem vrstnem redu: vir obstaja (404) → vloga ali tuj vir (403) → polja (400) → stanje (409). Za povpraševanje uporabi `jobs::access`.
2. **DTO:** `XxxDto` (Serialize) in `XxxInput` (Deserialize), oba z `ToSchema`.
3. **Handler:** v `backend/api/src/handlers.rs`, samo pokliče service. Kopiraj obliko sosednjega handlerja z `#[utoipa::path]`.
4. **Router:** dodaj `.route(...)` in `handlers::ime` v `paths(...)` v `backend/api/src/lib.rs`.
5. **Tip na frontendu:** isti DTO v `frontend/src/lib/types.ts`.
6. **Testi:** skill `write-tests`.

Nov stolpec ali tabela pomeni novo migracijo: najprej vprašaj uporabnika.
