---
name: create-pr
description: Commit, push in odprtje pull requesta na GitHubu z gh CLI. Uporabi, ko je naloga ali cela funkcionalnost končana in testi uspejo, ali ko uporabnik reče "odpri PR".
---

# Commit, push in PR

PR odobri in združi samo uporabnik. `gh pr merge` in `gh pr review` sta blokirana.

1. Preveri vejo (`git status -sb`). Na `main` ne delaj: ustvari `git switch -c feature/<ime>`.
2. Poženi lint in teste (AGENTS.md). Če ne uspejo, popravi in ne commitaj. Če si spremenil `.github/workflows/compliance-review.md`, poženi še `gh aw compile compliance-review`.
3. Napiši, kaj si implementiral, in počakaj, da uporabnik pregleda spremembe. Brez njegove potrditve ne commitaj.
4. Commit: `git add <datoteke>` (ne `git add -A`, da ne zajameš tujih datotek), `git commit -m "feat: ..."`. En commit = ena naloga iz `tasks.md`.
5. Push: `git push -u origin HEAD`.
6. PR (če še ne obstaja, preveri z `gh pr view`): `gh pr create --repo Kyuhi1/RIRS_Forked_Project --base main --title "feat: US-NN ..." --body-file <datoteka>`.
   `--repo` je obvezen, ker je repozitorij fork in bi `gh` sicer odprl PR v repozitoriju druge ekipe.
   Telo pripravi pred pushem in v celoti izpolni po `.github/pull_request_template.md`. Ne uporabi `--web`, ker odpre prazno predlogo. Razdelka o popravkih agenta ne izmisli: vprašaj uporabnika ali ga pusti za uporabnika.
7. `gh pr checks` in uporabniku sporoči povezavo do PR in stanje CI. Če CI pade, preberi log (`gh run view --log-failed`), popravi in nadaljuj od koraka 3.
