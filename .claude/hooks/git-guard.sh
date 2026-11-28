#!/usr/bin/env bash
# Bloque les commandes git qui contournent les règles du projet.
cmd=$(jq -r '.tool_input.command // ""')

deny() { echo "Bloqué par la politique git du projet : $1" >&2; exit 2; }

grep -Eq -- '--no-verify'                          <<<"$cmd" && deny "--no-verify"
grep -Eq -- 'git[^|;&]*commit[^|;&]*[[:space:]]-[a-zA-Z]*n' <<<"$cmd" && deny "commit -n"
grep -Eq -- '(^|[[:space:];&|])SKIP='              <<<"$cmd" && deny "SKIP="
grep -Eq -- 'core\.hooksPath'                      <<<"$cmd" && deny "modification de core.hooksPath"
grep -Eq -- 'git[[:space:]]+push'                  <<<"$cmd" && deny "git push (réservé à Fab)"
grep -Eq -- 'gh[[:space:]]+pr[[:space:]]+merge'    <<<"$cmd" && deny "fusion de PR (réservée à Fab)"
grep -Eq -- 'git[[:space:]]+reset[[:space:]]+--hard' <<<"$cmd" && deny "reset --hard"
exit 0