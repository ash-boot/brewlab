---
name: new-adr
description: Rédiger une nouvelle ADR Brewlab (docs/adr/) pour une décision structurante — choix de technologie, de protocole, de modèle de données, de sécurité, ou toute décision qui contredit ou modifie une ADR existante. À utiliser avant d'écrire le code concerné.
---

# Nouvelle ADR

1. **Numéro** : le suivant de `ls docs/adr/`. Si la spec §16 (« À rédiger ») réserve déjà
   un numéro pour ce sujet, le reprendre.
2. **Fichier** : `docs/adr/NNNN-titre-en-minuscules-sans-accents.md`.
3. **Contenu**, en français, concis (tableaux plutôt que paragraphes) :

```markdown
# ADR-NNNN — Titre

- **Statut** : Proposée
- **Date** : AAAA-MM-JJ
- **Décideur** : Fabien
- **Source** : sections de `docs/spec.md`, ADR liées

## Contexte

Le problème, les contraintes, ce qui oblige à décider maintenant.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|

## Décision

**Option X.** Règles concrètes et vérifiables, numérotées.

## Conséquences

Ce qui devient obligatoire, ce qu'on accepte de perdre, comment on le vérifie (jalon, test).
```

4. **Statut** : toujours « Proposée ». Seul Fabien la passe à « Acceptée », à la fusion.
5. **Si l'ADR modifie une ADR existante** : ajouter `- **Modifie** : ADR-XXXX` dans l'en-tête,
   et une note de statut dans l'ADR modifiée (« portée réduite par ADR-NNNN, date »).
6. **Spec §16** : retirer la ligne de la table « À rédiger » et mettre à jour « Existantes ».
7. **Commit** : `docs(adr): ADR-NNNN <titre>`.
