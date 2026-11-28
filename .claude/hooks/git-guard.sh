#!/usr/bin/env bash
# Bloque les commandes git qui contournent les règles du projet (hook PreToolUse sur Bash).
# Code 2 = commande bloquée ; le message sur stderr est renvoyé à Claude.
cmd=$(jq -r '.tool_input.command // ""')

deny() { echo "Bloqué par la politique git du projet : $1" >&2; exit 2; }

grep -Eq -- '--no-verify'                                    <<<"$cmd" && deny "--no-verify"
grep -Eq -- 'git[^|;&]*commit[^|;&]*[[:space:]]-[a-zA-Z]*n'  <<<"$cmd" && deny "commit -n (contourne les hooks)"
grep -Eq -- '(^|[[:space:];&|])SKIP='                        <<<"$cmd" && deny "SKIP= (désactive un hook)"
grep -Eq -- 'core\.hooksPath'                                <<<"$cmd" && deny "modification de core.hooksPath"
grep -Eq -- 'git[[:space:]]+push'                            <<<"$cmd" && deny "git push (réservé à Fab)"
grep -Eq -- 'gh[[:space:]]+pr[[:space:]]+merge'              <<<"$cmd" && deny "fusion de PR (réservée à Fab)"
grep -Eq -- 'git[[:space:]]+reset[[:space:]]+--hard'         <<<"$cmd" && deny "reset --hard"
exit 0