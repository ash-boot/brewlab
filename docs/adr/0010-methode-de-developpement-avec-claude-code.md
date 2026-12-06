# ADR-0010 — Méthode de développement avec Claude Code

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §8 [DÉCIDÉ] ; confirmée en interview (`docs/spec.md` I1)
- **Remplace** : le « mode tutoriel » antérieur (Fabien écrit le code, Claude explique et relit)

## Contexte

Objectif secondaire du projet : **monter en compétences sur l'architecture**, pas sur
l'écriture de code. Le projet couvre beaucoup de technologies (axum, sqlx, Leptos, wasm,
embassy, MQTT, KiCad) ; écrire soi-même tout le code ferait de l'apprentissage de la syntaxe
le goulot d'étranglement.

Mais déléguer l'écriture pose un problème de confiance, aggravé par la présence de 230 V : on
ne peut pas valider ce qu'on ne comprend pas, et relire tout le code n'est ni réaliste ni le
but.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Fabien écrit le code, Claude explique et relit** (mode tutoriel) | Apprentissage de la programmation | Lent ; l'objectif visé est l'architecture, pas la syntaxe |
| **B. Claude écrit, Fabien relit chaque ligne** | Contrôle total | Infaisable à ce volume ; la relecture ligne à ligne donne une fausse assurance sur la sûreté |
| **C. Claude écrit tout, Fabien est architecte et valideur** | Fabien décide (ADR), comprend chaque logique (notes de conception), valide par les tests et les essais, pas par la lecture | Demande une discipline documentaire et des garde-fous outillés |

## Décision

**Option C.** Claude Code écrit **tout le code**. Fabien est **architecte et valideur** : il ne
relit pas chaque ligne, mais il comprend chaque logique et valide les décisions et la sécurité.

| Zone | Qui écrit | Ce que Fabien valide |
|---|---|---|
| Échafaudage, CI, API, UI, parser, migrations | Claude Code | Le plan (plan mode) et le résultat fonctionnel ; tests et revue par sous-agent |
| `brew-domain`, `brew-proto` | Claude Code | Les ADR et le modèle (schémas, machine à états, contrat MQTT) |
| `brew-core` (PID, bornes) et code de sécurité des firmwares | Claude Code | La note de conception de chaque mécanisme, la revue du `safety-reviewer`, les essais d'injection de défauts (ADR-0008) |
| Schéma de puissance 230 V et protections matérielles | Conçu avec Claude | Validation complète par Fabien, indépendamment du code |

**Comprendre sans écrire** :

- une ADR par décision structurante (contexte, options, décision, conséquences) ;
- une note de conception par composant (`docs/design/<composant>.md`) **avant** son
  implémentation : responsabilités, flux, diagramme, états, cas de panne ; le code est ensuite
  vérifié contre elle ;
- explications sur pièce à la demande (« comment la `control_task` réagit à une sonde
  débranchée, avec les lignes concernées »).

**Outillage** :

- `CLAUDE.md` court (commandes, règles d'architecture, workflow), plus un `firmware/CLAUDE.md` ;
- hooks : `cargo fmt` après chaque édition ; `clippy` + tests avant la fin d'une tâche ; garde
  git (pas de `--no-verify`, pas de push, pas de fusion) ; signalement de toute modification
  des dossiers `safety/` ;
- permissions : lecture de `.env` et des secrets interdite ; flash d'un contrôleur interdit
  (toujours manuel) ;
- skills projet : `design-system`, `proto-change`, `new-adr`, `design-note` ;
- sous-agents : `safety-reviewer`, `security-reviewer`, `architecture-reviewer` ;
  `/code-review` avant chaque commit ;
- routine : note de conception → plan mode → tranche verticale + tests → revue → commit →
  `/clear`.

**Git** : Conventional Commits (scopes du `docs/analyse-migration.md` §9), une branche par
travail, jamais de commit sur `main` ; push, fusion et tags réservés à Fabien.

## Conséquences

- Aucun composant n'est codé sans note de conception validée ; aucune décision structurante
  n'est prise dans une PR sans ADR.
- La sécurité n'est **jamais** validée par la lecture du code, mais par l'analyse de risques,
  les essais consignés et les protections matérielles (ADR-0008).
- Les tests deviennent la spécification exécutable : chaque jalon se termine par un scénario
  de bout en bout (spec §15).
- Coût documentaire réel (ADR, notes, essais) : c'est le support d'apprentissage, pas un
  surcoût.
- Risque : un code qui passe les tests mais diverge de la note de conception. Mesure :
  revue par `architecture-reviewer` contre les ADR et les notes.
- Le design system ne va pas dans `CLAUDE.md` : il est chargé à la demande via la skill
  `design-system`.
