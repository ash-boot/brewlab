---
name: design-note
description: Rédiger la note de conception d'un composant Brewlab (docs/design/<composant>.md) avant son implémentation — crate, module, tâche firmware, mécanisme de sécurité. Obligatoire avant de coder un nouveau composant (ADR-0010).
---

# Note de conception

Elle permet à Fabien de comprendre et valider la logique **sans lire le code** ; le code est
ensuite vérifié contre elle. Fichier : `docs/design/<composant>.md`. En français, concise,
au plus 2 à 3 pages.

## Plan

```markdown
# <Composant> — note de conception

- **Statut** : Proposée | Validée (date)
- **Jalon** : Mx
- **Références** : sections de la spec, ADR

## Responsabilités
Ce que le composant fait, et surtout ce qu'il ne fait pas.

## Interfaces
Types et fonctions publics, messages, routes : signatures, pas d'implémentation.

## Flux
Diagramme (texte ou mermaid) du chemin des données, de l'entrée à la sortie.

## États
Machine à états ou cycle de vie, si le composant en a un : états, transitions, invariants.

## Cas de panne
| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|

## Tests
Propriétés et scénarios qui prouvent le comportement (critère du jalon, spec §15).

## Questions ouvertes
Ce que Fabien doit trancher avant l'implémentation.
```

## Règles

- Rédigée **avant** le code ; aucune implémentation tant qu'elle n'est pas validée.
- Code de sécurité (`safety/`) : la note décrit chaque barrière, sa détection et sa réaction,
  et renvoie à l'analyse de risques (ADR-0008).
- Si l'implémentation diverge de la note : mettre la note à jour dans la même PR, et le
  signaler à Fabien.
- Commit : `docs(<scope>): note de conception <composant>`.
