# 001 Ocena izvajalca

Status: osnutek (čaka na potrditev uporabnika)
Zgodba: US-07 (F7), `docs/05-uporabniske-zgodbe.md`
Vloga: stranka

## Namen

Kot stranka želim po končanem delu oceniti mojstra, da drugi vedo, kakšne izkušnje sem imela.

Ocena je osnova za povprečno oceno izvajalca, ki jo stranka vidi pri primerjavi ponudb (WF-04), in kasneje za javni profil (US-09) in iskanje (US-14).

## Definicije

- **Ocena**: zapis v tabeli `reviews` (že obstaja v shemi), z `rating` 1–5 in neobveznim `comment`.
- **Lastnik dela**: stranka, ki je objavila povpraševanje (`job_requests.customer_id`).
- **Ocenjeni izvajalec**: izvajalec, čigar ponudba je bila sprejeta (`job_requests.accepted_quote_id`).
- **Rok za urejanje**: 7 dni od `reviews.created_at`.

## Pravila

1. KO lastnik dela odda oceno za delo s statusom `COMPLETED`, sistem MORA shraniti oceno, delo prestaviti v status `REVIEWED` z zapisom v zgodovino statusov in vrniti `201`.
2. ČE delo ni v statusu `COMPLETED`, POTEM sistem MORA oddajo zavrniti s `409`.
3. ČE oceno odda kdorkoli drug kot lastnik dela (druga stranka, izvajalec, administrator), POTEM sistem MORA vrniti `403`. ČE delo ne obstaja, POTEM sistem MORA vrniti `404`.
4. ČE `rating` ni celo število od 1 do 5, POTEM sistem MORA vrniti `400` s poljem `rating`.
5. ČE ima `comment` več kot 1000 znakov, POTEM sistem MORA vrniti `400` s poljem `comment`. Prazen komentar ali komentar samo s presledki se shrani kot `NULL`.
6. ČE za delo že obstaja ocena, POTEM sistem MORA novo oddajo zavrniti s `409`.
7. KO je ocena oddana ali popravljena, sistem MORA izvajalcu ponovno izračunati `avg_rating` (povprečje neskritih ocen, 2 decimalki) in `completed_jobs` (dela v statusu `COMPLETED` ali `REVIEWED`).
8. KO izvajalec delo zaključi (prehod v `COMPLETED`), sistem MORA izvajalcu ponovno izračunati `completed_jobs`, da se šteje tudi delo, ki še ni ocenjeno.
9. DOKLER ni minilo 7 dni od prve oddaje, sistem MORA lastniku dovoliti popravek ocene in komentarja in vrniti `200`. Delo ostane v statusu `REVIEWED`.
10. ČE je od oddaje minilo 7 dni ali več, POTEM sistem MORA popravek zavrniti s `403`, frontend pa gumba "Uredi" ne prikaže.
11. Pri popravku veljata pravili 4 in 5 (validacija). ČE oceno popravlja kdorkoli drug kot lastnik, POTEM sistem MORA vrniti `403`. ČE ocena ne obstaja, POTEM sistem MORA vrniti `404`.

## Sprejemni kriteriji

| # | Kriterij | Pravilo |
|---|---|---|
| AC1 | Oceno je mogoče oddati samo za delo s statusom `COMPLETED`, ki pripada stranki. | 1, 2, 3 |
| AC2 | Ocena je celo število od 1 do 5, komentar je neobvezen in ima največ 1000 znakov. | 4, 5 |
| AC3 | Na eno delo je mogoča samo ena ocena. Po oddaji gre delo v status `REVIEWED`. | 1, 6 |
| AC4 | Po oddaji se izvajalcu ponovno izračunata `avg_rating` in `completed_jobs`. | 7, 8 |
| AC5 | Stranka lahko oceno popravi 7 dni po oddaji, potem je gumb "Uredi" skrit in backend vrne `403`. | 9, 10, 11 |

## Robni primeri

| Vhod | Pričakovan izhod |
|---|---|
| `rating = 0`, `6` ali `4.5` | `400`, polje `rating` |
| komentar s 1000 znaki | shranjen |
| komentar s 1001 znakom | `400`, polje `comment` |
| komentar `"   "` | shranjen kot `NULL` |
| delo `IN_PROGRESS` | `409` |
| druga oddaja za isto delo | `409` |
| izvajalec poskusi oddati oceno za svoje delo | `403` |
| stranka B oceni delo stranke A | `403` |
| neobstoječe delo | `404` |
| popravek 6 dni in 23 ur po oddaji | `200` |
| popravek točno 7 dni po oddaji | `403` |
| popravek z `rating = 6` | `400`, polje `rating` |
| izvajalec ali druga stranka popravlja oceno | `403` |
| popravek neobstoječe ocene | `404` |
| izvajalec zaključi delo, ki še ni ocenjeno | `completed_jobs` +1, `avg_rating` nespremenjen |
| izvajalec s 3 ocenami (5, 4, 4) | `avg_rating = 4.33` |

## Uporabniški vmesnik

- Na strani dela (`JobPage`, WF-05) lastnik pri statusu `COMPLETED` vidi obrazec za oceno: izbira od 1 do 5 zvezdic in neobvezen komentar (največ 1000 znakov).
- Po oddaji stran prikaže oceno (zvezdice in komentar). Lastnik ima gumb "Uredi", dokler ni minilo 7 dni.
- Oceno na strani dela vidi tudi ocenjeni izvajalec, brez možnosti urejanja.

## Izven obsega

- Odgovor izvajalca na oceno (`provider_reply`).
- Skrivanje ocen (US-13) in javni profil z ocenami (US-09).
- Brisanje ocene.
- Obvestila po e-pošti.

## Odločitve (odprta vprašanja, odgovoril uporabnik)

1. `completed_jobs` = število del izvajalca s statusom `COMPLETED` ali `REVIEWED`.
2. `avg_rating` = povprečje ocen izvajalca z `is_hidden = false`. Brez ocen je `0`.
3. `avg_rating` se v bazi zaokroži na 2 decimalki, na zaslonu se prikaže na 1 decimalko.
4. Rok za urejanje teče od prve oddaje (`created_at`). Popravek roka ne podaljša.
