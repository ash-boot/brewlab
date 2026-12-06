#!/usr/bin/env bash
# Hook PostToolUse (Edit, Write, MultiEdit) — ADR-0010 :
#  - formate un fichier .rs modifié avec la toolchain de son workspace ;
#  - signale toute modification d'un dossier safety/ (code de sécurité).
input=$(cat)
f=$(jq -r '.tool_input.file_path // ""' <<<"$input")
[ -n "$f" ] || exit 0

if [[ "$f" == *.rs && -f "$f" ]]; then
  # rustfmt lancé depuis le dossier du fichier : rustup y trouve le bon rust-toolchain.toml.
  (cd "$(dirname "$f")" && rustfmt --edition 2024 "$f" >/dev/null 2>&1) || true
fi

if [[ "$f" == */safety/* ]]; then
  msg="Code de sécurité modifié : $f. Avant tout flash d'un appareil relié à la puissance : (1) mettre à jour la note de conception et l'analyse de risques, (2) faire relire par le sous-agent safety-reviewer, (3) rejouer les essais concernés (ADR-0008, ADR-0010). Signale-le à Fabien dans ta réponse."
  jq -n --arg m "$msg" '{systemMessage: $m, hookSpecificOutput: {hookEventName: "PostToolUse", additionalContext: $m}}'
fi
exit 0
