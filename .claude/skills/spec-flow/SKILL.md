---
name: spec-flow
description: Razvoj nove uporabniške zgodbe po specifikacijskem toku (spec.md, plan.md, tasks.md v docs/specs/NNN-ime/). Uporabi, ko uporabnik začne novo funkcionalnost ali reče "naredi spec", "naredi plan" ali "razdeli na naloge".
---

# Spec → plan → tasks

Mapa: `docs/specs/NNN-ime/` (naslednja številka, npr. `001-ocena-izvajalca`). En korak naenkrat, po vsakem počakaj na pregled uporabnika.

1. **spec.md** (kaj in zakaj, brez tehnologije):
   zgodba iz `docs/05-uporabniske-zgodbe.md`, pravila v obliki »KO …, sistem MORA …«, sprejemni kriteriji (oštevilčeni, preverljivi), robni primeri, izven obsega, odprta vprašanja.
   Vrednosti, ki jih ni v zgodbi, ne izmisli: zapiši jih kot odprto vprašanje in vprašaj uporabnika.
2. **plan.md** (kako): spremembe po slojih (migracija, entity, service, api, frontend), nove končne točke, katere skille boš uporabil, tveganja. Preden ga napišeš, preveri obstoječo kodo in shemo (MCP `postgres`).
3. **tasks.md**: kratke naloge s potrditvenimi polji `- [ ]`, vsaka s testom, v vrstnem redu izvedbe. Vsak sprejemni kriterij mora biti pokrit z nalogo.
4. **Implementacija:** naloge po vrsti, po vsaki odkljukaj `- [x]`, poženi lint in teste in commitaj (skill `create-pr`).
5. **PR:** ko so vse naloge končane, pushaj in odpri PR (skill `create-pr`). PR odobri uporabnik.
