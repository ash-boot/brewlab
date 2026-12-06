# ADR-0007 — Repartir de zéro, reprendre le design UX de Brewson

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §3.1 [DÉCIDÉ], analyse détaillée §3.2–§3.6

## Contexte

Brewson est un projet antérieur de suivi de brassage (FastAPI/SQLModel + SvelteKit), jamais
utilisé en conditions réelles. Ses documents (`SPEC.md`, `DESIGN_SYSTEM.md` v26, `CLAUDE.md`)
sont conservés en lecture seule dans `legacy/`.

Constats de l'analyse :

- le backend Python et le frontend Svelte sont incompatibles avec ADR-0001 (Rust partout) ;
- la base de code n'est pas maîtrisée et ses décisions d'architecture ne sont pas documentées ;
- plusieurs décisions contredisent les objectifs de Brewlab : pas d'entité recette (pas de
  reproductibilité), XML brut re-parsé à chaque requête, clés d'étapes indexées, timers en
  `localStorage`, JWT côté client, IDs auto-incrémentés (§3.3–§3.4 de l'analyse) ;
- en revanche, son design UX/UI est abouti (26 itérations) et pensé pour l'usage réel
  (mains mouillées, mobile, 2 clics par mesure) ;
- aucune donnée n'existe à migrer.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Faire évoluer Brewson** | Fonctionnel tout de suite | Hors Rust ; modèle de données à refondre de toute façon ; dette non documentée |
| **B. Portage progressif** (réécrire module par module en gardant l'API et le modèle) | Continuité | Conserve un modèle de données identifié comme défaillant ; l'API contraint le nouveau modèle |
| **C. Repartir de zéro pour le code et le modèle, reprendre l'UX** | Modèle conçu pour la reproductibilité ; aucune contrainte de compatibilité ; capitalise sur la partie de valeur | Tout le code est à réécrire |

## Décision

**Option C.**

- **Code et modèle de données : repartir de zéro.** Le code Brewson n'est **pas** copié dans le
  dépôt. Le modèle et l'API de `SPEC.md` ne sont pas repris.
- **Le design UX/UI est la base du nouveau projet** :
  - `DESIGN_SYSTEM.md` presque entièrement (principes, tokens, table des états, règles de
    format, accessibilité, anti-patterns), corrigé → `docs/design-system.md` v27 ;
  - `SPEC.md` comme référence des **parcours et fonctionnalités** (Hero Batch, saisie en bottom
    sheet, checklist brewday, cibles vs réel, profil étalon — devenu le plan de fermentation) et des règles de parsing et de
    calcul, vérifiées sur pièce (`docs/spec.md` §5.1) ;
  - les « Décisions architecturales » du `CLAUDE.md` Brewson sont gardées ou révisées sous
    forme d'ADR.
- **Aucune migration de données.**

## Conséquences

- Le nouveau modèle (`docs/spec.md` §4) est libre de toute compatibilité : recettes versionnées
  et immuables, plan matérialisé, mesures génériques, UUIDv7.
- `legacy/` reste en lecture seule ; toute reprise passe par une décision explicite (spec,
  design system ou ADR), jamais par copie.
- Les règles de Brewson reprises sans vérification sont signalées [À VÉRIFIER] ; la vérification
  sur les fixtures a déjà invalidé l'hypothèse du bloc `FERMENTATION/FERMENTATION_STEP` en
  BeerXML (`docs/spec.md` §5.1).
- Décisions architecturales du `CLAUDE.md` Brewson :

| Brewson | Sort |
|---|---|
| `BatchEvent` ≠ `Reading` | **Gardée** (`BatchEvent` / `Measurement` / `Note`) |
| Toggle d'unités frontend-only, unités canoniques en base | **Gardée** (newtypes Rust ; conversions dans `brew-domain`, appelées par le wasm) |
| `target_og`/`target_fg` sur `Batch`, sans Recipe | **Révisée** : recette versionnée copiée dans le lot |
| Build statique servi par le backend sur le même port | **Gardée** (axum) |
| SQLite WAL | **Gardée** (spec, ADR à venir) |
| ABV calculé frontend uniquement | **Révisée** : calculs dans `brew-domain`, compilés pour serveur et wasm |
| Marqueurs d'événements en couche HTML au-dessus du graphique | **Gardée** (uPlot au lieu de Chart.js) |
