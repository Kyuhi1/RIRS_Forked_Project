---
name: add-frontend-page
description: Dodajanje nove strani ali komponente v React frontend. Uporabi, ko funkcionalnost potrebuje nov pogled, obrazec ali gumb za stranko, izvajalca ali administratorja.
---

# Nova stran ali komponenta

1. Poglej wireframe v `docs/06-wireframes.md` in preveri, da končna točka na backendu obstaja (sicer `add-api-endpoint`).
2. Tip odgovora dodaj v `frontend/src/lib/types.ts`.
3. Stran: `frontend/src/pages/XxxPage.tsx`. Za zgled vzemi `MyQuotesPage.tsx` (`useQuery` + `api<T>()`, stanje nalaganja, prazno stanje).
   Del obstoječe strani (npr. na `JobPage`) daj v `components/` in ga prikaži glede na vlogo in status.
4. Obrazec: zod shemo izvozi iz datoteke obrazca (zgled `QuoteForm.tsx`), z istimi omejitvami kot backend. Napako strežnika prikaži z `applyServerError` iz `lib/forms.ts`. Vsak vnos ima `<label htmlFor>`.
5. Pot v `App.tsx` z `RequireRole`, po potrebi `NavLink` v meniju. Javna stran (brez prijave, npr. `/mojstri/:id`) je brez `RequireRole`, njena končna točka na backendu pa brez `CurrentUser`.
6. Testi: skill `write-tests`.
