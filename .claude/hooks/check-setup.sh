#!/usr/bin/env bash
# Vérifie la configuration git du dépôt au démarrage d'une session Claude Code.
# Appelé par le hook SessionStart (.claude/settings.json).
# Sortie standard (code 0) : ajoutée au contexte de Claude, qui doit la relayer.
# Exécutable aussi à la main : bash .claude/hooks/check-setup.sh
set -u

cd "${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel 2>/dev/null || pwd)}" || exit 0

problems=()
warnings=()
fail() { problems+=("$1"); }
warn() { warnings+=("$1"); }

# 1. Outils nécessaires
for t in git prek cog jq rustup cargo cargo-deny; do
  command -v "$t" >/dev/null 2>&1 || fail "outil manquant : $t"
done

# 2. Dépôt git
if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "BREWLAB-SETUP : ce dossier n'est pas un dépôt git. Signale-le à Fab avant toute tâche."
  exit 0
fi

# 3. Hooks git installés par prek
hooks_path=$(git config --get core.hooksPath || true)
[ -n "$hooks_path" ] && warn "core.hooksPath est défini ($hooks_path) : vérifier que les hooks prek y sont installés"
hooks_dir=$(git rev-parse --git-path hooks)
for h in pre-commit commit-msg pre-push; do
  if [ ! -x "$hooks_dir/$h" ]; then
    fail "hook git absent : $h (lancer : prek install)"
  elif ! grep -q prek "$hooks_dir/$h"; then
    fail "hook $h présent mais non géré par prek (le remplacer via prek install)"
  fi
done

# 4. Fichiers de configuration
for f in .pre-commit-config.yaml cog.toml .gitignore .gitattributes \
         .claude/settings.json .claude/hooks/git-guard.sh; do
  [ -e "$f" ] || fail "fichier manquant : $f"
done
if [ -e .claude/hooks/git-guard.sh ] && [ ! -x .claude/hooks/git-guard.sh ]; then
  fail ".claude/hooks/git-guard.sh n'est pas exécutable (chmod +x)"
fi
if [ -e .pre-commit-config.yaml ]; then
  grep -q 'gitleaks/gitleaks' .pre-commit-config.yaml || fail "hook gitleaks absent de .pre-commit-config.yaml"
  grep -q 'cog verify'        .pre-commit-config.yaml || fail "hook « cog verify » absent de .pre-commit-config.yaml"
fi
for p in '.env' 'secrets/' '.claude/settings.local.json'; do
  grep -qxF "$p" .gitignore 2>/dev/null || fail ".gitignore ne contient pas la ligne : $p"
done

# 5. Identité et signature des commits
[ -n "$(git config --get user.email || true)" ] || fail "git user.email non défini"
[ "$(git config --get commit.gpgsign || true)" = "true" ] || fail "commit.gpgsign n'est pas à true"
[ "$(git config --get gpg.format || true)" = "ssh" ] || warn "gpg.format n'est pas « ssh »"
key=$(git config --get user.signingkey || true)
if [ -z "$key" ]; then
  fail "user.signingkey non défini"
else
  case "$key" in
    ssh-*|key::*) ;;                                   # clé fournie en ligne
    *) [ -e "${key/#\~/$HOME}" ] || fail "clé de signature introuvable : $key" ;;
  esac
fi

# 6. Secrets suivis par erreur
for s in .env; do
  git ls-files --error-unmatch "$s" >/dev/null 2>&1 && fail "$s est suivi par git : le retirer (git rm --cached $s) et changer les secrets qu'il contient"
done

# 7. Historique et branche courante
if git rev-parse HEAD >/dev/null 2>&1; then
  if command -v cog >/dev/null 2>&1 && ! cog check >/dev/null 2>&1; then
    fail "historique non conforme à Conventional Commits (voir : cog check)"
  fi
  [ "$(git branch --show-current)" = "main" ] && \
    warn "session démarrée sur main : créer une branche feat/… ou fix/… avant de modifier quoi que ce soit"
fi

# Rapport (lu par Claude)
if [ ${#problems[@]} -eq 0 ]; then
  echo "BREWLAB-SETUP : configuration git OK."
else
  echo "BREWLAB-SETUP : ${#problems[@]} problème(s) de configuration détecté(s) :"
  printf '  - %s\n' "${problems[@]}"
  echo "CONSIGNE : signale ces problèmes à Fab dans ton premier message, avant toute autre tâche."
  echo "Propose les corrections, mais n'en applique aucune sans son accord explicite."
fi
if [ ${#warnings[@]} -gt 0 ]; then
  echo "Avertissements :"
  printf '  - %s\n' "${warnings[@]}"
fi
exit 0