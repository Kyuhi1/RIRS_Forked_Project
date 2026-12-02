---
name: write-adr
description: Zapis arhitekturne odločitve (ADR) v docs/adr/. Uporabi, ko izbiraš knjižnico ali pristop, ki ga bo drago spremeniti, ali ko uporabnik reče "zapiši ADR".
---

# Nov ADR

1. Preberi seznam v `docs/adr/` in preveri, da odločitev še ne obstaja ali ni v nasprotju s sprejeto.
2. Datoteka: naslednja številka, `NNNN-kratek-opis.md` (male črke, brez šumnikov).
3. Kopiraj `docs/adr/adr-template.md` in izpolni: kontekst (2–3 stavki), vsaj dve možnosti, odločitev z razlogom, dobre in slabe posledice. Zgled: `0005-pravila-za-statuse-v-backendu.md`.
4. Status `predlagano`. Na `sprejeto` ga spremeni uporabnik po pregledu.
5. Starega ADR-ja ne urejaj, ker so sprejeti ADR-ji zgodovinski zapis. Vprašaj, ali mu dodaš »nadomeščeno z«.
