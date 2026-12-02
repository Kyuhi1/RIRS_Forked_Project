#!/usr/bin/env bash
# PreToolUse hook for Bash: blocks dangerous commands and access to secrets.
# Permission deny rules match only the command prefix, so this also catches
# e.g. "cd x && rm -rf y" or "cat backend/../.env". Exit code 2 = blocked,
# the message on stderr is shown to the agent.
cmd=$(node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{process.stdout.write(JSON.parse(s).tool_input?.command??"")}catch{}})')

block() { echo "Blokirano s .claude/hooks/guard-bash.sh: $1 (glej AGENTS.md, Varnostne omejitve)." >&2; exit 2; }

# secrets: .env files (except .env.example), private keys, Vercel project config
if echo "$cmd" | grep -Eq '\.env($|[^.a-zA-Z_]|\.(local|production|development|test)\b)'; then block "dostop do .env datoteke"; fi
if echo "$cmd" | grep -Eq '\.(pem|key)\b|id_rsa|id_ed25519|\.vercel/'; then block "dostop do zasebnih ključev ali .vercel"; fi
if echo "$cmd" | grep -Eq '(^|[^A-Za-z_])(printenv|env)([[:space:]]*$|[[:space:]]*\|)'; then block "izpis okoljskih spremenljivk"; fi

# destructive commands
if echo "$cmd" | grep -Eq 'rm[[:space:]]+(-[a-zA-Z]*[rR][a-zA-Z]*[fF]|-[a-zA-Z]*[fF][a-zA-Z]*[rR]|-r[[:space:]]+-f|-f[[:space:]]+-r|--recursive)'; then block "rm -rf"; fi
if echo "$cmd" | grep -Eq 'git[[:space:]]+push.*(--force|[[:space:]]-f\b|--force-with-lease|[[:space:]]\+)'; then block "git push --force"; fi
if echo "$cmd" | grep -Eq 'git[[:space:]]+(reset[[:space:]]+--hard|clean[[:space:]]+-[a-zA-Z]*f|checkout[[:space:]]+--[[:space:]]+\.|branch[[:space:]]+-D)'; then block "destruktiven git ukaz"; fi
if echo "$cmd" | grep -Eq 'docker([[:space:]]+|-)compose.*down.*(-v|--volumes)|docker[[:space:]]+volume[[:space:]]+(rm|prune)'; then block "brisanje Docker volumna z bazo"; fi
if echo "$cmd" | grep -Eq '(^|[;&|[:space:]])sudo[[:space:]]'; then block "sudo"; fi

# GitHub: the agent may commit, push a feature branch and open a PR, but only the user approves and merges
if echo "$cmd" | grep -Eq 'git[[:space:]]+push.*([[:space:]:]|^)(main|master)([[:space:]]|$)'; then block "push v main (main je zaščiten, sprememba gre prek PR)"; fi
if echo "$cmd" | grep -Eq 'git[[:space:]]+push' && [ "$(git -C "${CLAUDE_PROJECT_DIR:-.}" rev-parse --abbrev-ref HEAD 2>/dev/null)" = "main" ]; then block "push z veje main (najprej ustvari feature vejo)"; fi
# the repo is a GitHub fork, without --repo gh would open the PR in the other team's upstream repo
if echo "$cmd" | grep -Eq 'gh[[:space:]]+pr[[:space:]]+create' && ! echo "$cmd" | grep -q -- '--repo Kyuhi1/RIRS_Forked_Project'; then block "gh pr create brez --repo Kyuhi1/RIRS_Forked_Project (repozitorij je fork)"; fi
if echo "$cmd" | grep -Eq 'gh[[:space:]]+(pr[[:space:]]+(merge|review)|api)'; then block "odobritev ali združitev PR (to naredi uporabnik)"; fi
exit 0
