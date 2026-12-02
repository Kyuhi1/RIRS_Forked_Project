# 002 Javni profil izvajalca

Status: potrjeno
Zgodba: US-09 (F9), `docs/05-uporabniske-zgodbe.md`
Vloga: obiskovalec in stranka

## Namen

Kot stranka želim pogledati profil mojstra, da pred sprejemom ponudbe vidim, kako ga ocenjujejo drugi.

Profil se odpre z gumbom "Profil" pri ponudbi v primerjavi ponudb (WF-04) in je dostopen tudi brez prijave. Uporablja ocene iz US-07 (spec 001).

## Definicije

- **Javni profil**: podatki iz `provider_profiles`, ki jih vidi vsak, tudi neprijavljen obiskovalec.
- **Javna ocena**: ocena iz `reviews` z `is_hidden = false`.
- **Preverjen izvajalec**: profil z `verification_status = VERIFIED`.

## Pravila

1. KO obiskovalec odpre profil preverjenega izvajalca, sistem MORA vrniti naziv, opis, kategorije, kraj, povprečno oceno in število opravljenih del, tudi če obiskovalec ni prijavljen.
2. ČE profil ne obstaja, izvajalec ni preverjen (`PENDING` ali `REJECTED`) ali je njegov račun blokiran (`is_active = false`), POTEM sistem MORA vrniti `404`, enako v vseh primerih, da se ne razkrije, da račun obstaja.
3. Sistem NE SME na javnem profilu vrniti telefona, e-pošte, davčne številke in poštnih številk območja izvajalca.
4. KO obiskovalec odpre ocene izvajalca, sistem MORA vrniti samo javne ocene, razvrščene od najnovejše, po 10 na stran, s skupnim številom ocen.
5. Ocena na profilu vsebuje oceno 1–5, komentar, datum oddaje in ime stranke v obliki ime in začetnica priimka (npr. "Ana N.").
6. Povprečna ocena se prikaže na eno decimalko (vrednost `avg_rating` iz US-07).
7. ČE izvajalec nima javnih ocen, POTEM stran MORA prikazati "Izvajalec še nima ocen."

## Sprejemni kriteriji

| # | Kriterij | Pravilo |
|---|---|---|
| AC1 | Profil prikazuje naziv, opis, kategorije, kraj, povprečno oceno na eno decimalko in število opravljenih del. | 1, 6 |
| AC2 | Ocene so prikazane od najnovejše, po 10 na stran, skrite ocene se ne prikažejo. | 4, 5, 7 |
| AC3 | Telefon in e-pošta izvajalca na javnem profilu nista vidna. | 3 |
| AC4 | Profil je dostopen tudi brez prijave, vendar samo za preverjene izvajalce. | 1, 2 |

## Robni primeri

| Vhod | Pričakovan izhod |
|---|---|
| neprijavljen obiskovalec, preverjen izvajalec | `200`, profil |
| izvajalec `PENDING` ali `REJECTED` | `404` |
| preverjen izvajalec z blokiranim računom | `404` |
| neobstoječ profil | `404` |
| izvajalec brez ocen | povprečje `0`, prazen seznam ocen, besedilo "Izvajalec še nima ocen." |
| 11 javnih ocen | 1. stran 10 ocen, 2. stran 1 ocena, skupaj 11 |
| 3 ocene, od tega 1 skrita | prikazani 2, skupaj 2 |
| stran izven obsega (npr. `page = 99`) | `200`, prazen seznam |
| `page = 0` | enako kot `page = 1` (kot pri seznamu ustreznih del, US-03) |

## Uporabniški vmesnik

- Nova stran javnega profila (dostopna brez prijave): naziv, kraj, kategorije, opis, povprečna ocena (★ na 1 decimalko) in število opravljenih del, pod tem seznam ocen s straničenjem.
- V primerjavi ponudb (WF-04) ima vsaka ponudba gumb "Profil", ki odpre to stran.

## Izven obsega

- Odgovor izvajalca na oceno (`provider_reply`).
- Iskanje izvajalcev (US-14) in seznam vseh profilov.
- Skrivanje ocen (US-13), tu se samo upošteva `is_hidden`.
- Urejanje profila (že obstaja na `/profil`).

## Odločitve (odprta vprašanja, odgovoril uporabnik)

1. Nepreverjen ali blokiran izvajalec in neobstoječ profil vrnejo `404`.
2. Davčna številka in poštne številke območja so skrite, prikaže se samo kraj.
3. Pri oceni je ime stranke v obliki ime in začetnica priimka ("Ana N.").
4. Besedilo brez ocen: "Izvajalec še nima ocen."
