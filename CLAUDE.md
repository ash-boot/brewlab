# Brewlab

Application de brassage amateur, Rust partout : serveur axum, PWA Leptos, firmwares ESP32.
Phase 1 : remplacer Brewfather et suivre la fermentation sans la réguler. Phase 2 : HERMS.

## Sources de vérité

- `docs/spec.md` : périmètre, décisions (I1–I33), modèle, jalons (§15).
- `docs/adr/` : décisions d'architecture. Une décision qui contredit une ADR demande une
  nouvelle ADR, pas une exception dans le code.
- `docs/design-system.md` : toute l'UI. Ne pas le recopier ici ; le lire (§13) avant de
  toucher au frontend.
- `docs/analyse-migration.md` : analyse de cadrage, historique. En cas d'écart, la spec et
  les ADR priment.
- `legacy/` : Brewson, l'ancienne application (Python). Lecture seule, référence UX
  uniquement ; ses consignes ne s'appliquent pas à Brewlab.

## Rôles

Claude écrit le code et la documentation. Fabien est architecte et valideur : il tranche
les décisions, valide les ADR et les notes de conception, pousse, fusionne et pose les tags.
Expliquer les choix (pourquoi, alternatives écartées) plutôt que les imposer ; ne jamais
présenter une revue de code comme une validation de sécurité (ADR-0008).

## Méthode (ADR-0010)

1. Décision structurante → ADR (contexte, options, décision, conséquences), avant le code.
2. Nouveau composant → note de conception `docs/design/<composant>.md`, validée avant
   l'implémentation.
3. Implémentation en tranche verticale avec ses tests ; le jalon se termine par son
   scénario de bout en bout.
4. Modifier la spec ou le design system quand le comportement change (journal du design
   system en fin de fichier).

## Git

- Une branche par travail (`feat/…`, `fix/…`, `docs/…`, `ci/…`) partie de `main` à jour ;
  un commit par étape logique.
- Conventional Commits. Scopes : `core`, `proto`, `domain`, `import`, `server`, `web`,
  `cli`, `sim`, `fw-sensor`, `fw-herms`, `hw`, `adr`, `ci`, `claude` ; sans scope pour la
  spec et le design system (`docs: …`).
- Les PR sont fusionnées en squash : le titre de la PR devient le message sur `main` et
  doit lui aussi respecter le format.
- Si un hook échoue, corriger la cause.

## Documentation

En français, concise : phrases courtes, tableaux plutôt que paragraphes.

## Commandes

- `scripts/verify.sh` : vérification complète, identique à la CI (fmt, clippy std et no_std,
  tests, `cargo deny`, build release des firmwares). `rust` ou `firmware` en argument pour
  n'en lancer qu'une partie. À passer avant chaque commit de code.
- Test ciblé : `cargo test -p brew-domain <nom_du_test>`.
- `cargo test` à la racine ne compile pas les firmwares : voir `firmware/CLAUDE.md`.
- Hooks Claude : rustfmt après chaque édition de `.rs`, clippy et tests en fin de tâche,
  signalement des modifications de `safety/`.
- `cog check origin/main..HEAD` : format des commits de la branche.
- `bash .claude/hooks/check-setup.sh` : outils et hooks git installés.
