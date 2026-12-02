---
name: create-pr
description: Commit, push in odprtje pull requesta na GitHubu z gh CLI. Uporabi, ko je naloga ali cela funkcionalnost končana in testi uspejo, ali ko uporabnik reče "odpri PR".
---

# Commit, push in PR

PR odobri in združi samo uporabnik. `gh pr merge` in `gh pr review` sta blokirana.

1. Preveri vejo (`git status -sb`). Na `main` ne delaj: ustvari `git switch -c feature/<ime>`.
2. Poženi lint in teste (AGENTS.md). Če ne uspejo, popravi in ne commitaj.
3. Commit po končani nalogi: `git add <datoteke>` (ne `git add -A`, da ne zajameš tujih datotek), `git commit -m "feat: ..."`. En commit = ena naloga iz `tasks.md`.
4. Push: `git push -u origin HEAD`.
5. PR (če še ne obstaja, preveri z `gh pr view`): `gh pr create --repo Kyuhi1/RIRS_Forked_Project --base main --title "feat: US-NN ..." --body-file <datoteka>`.
   `--repo` je obvezen, ker je repozitorij fork in bi `gh` sicer odprl PR v repozitoriju druge ekipe.
   Telo izpolni po `.github/pull_request_template.md`. Razdelka o popravkih agenta ne izmisli: vprašaj uporabnika ali ga pusti za uporabnika.
6. `gh pr checks` in uporabniku sporoči povezavo do PR in stanje CI. Če CI pade, preberi log (`gh run view --log-failed`), popravi, commitaj in pushaj znova.
