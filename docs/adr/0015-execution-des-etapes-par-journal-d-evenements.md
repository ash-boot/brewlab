# ADR-0015 — Exécution des étapes par journal d'événements (`StepEvent`)

- **Statut** : Proposée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §4.3, §7.3, §11.1, §14, I14 ; ADR-0012

## Contexte

Le jour de brassage, Fabien démarre, met en pause, termine et coche des étapes depuis
l'iPhone, parfois hors réseau, et parfois depuis le PC en même temps. La file hors ligne (I14)
envoie ses requêtes plus tard, dans l'ordre de création, éventuellement plusieurs fois. Le
serveur doit pourtant savoir, à tout instant, quelles étapes tournent et quand envoyer le
push d'échéance.

Brewson ne stockait que `checked_at` ; ses minuteurs vivaient dans le navigateur et se
perdaient au rechargement.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| A. État mutable par étape (`status`, `started_at`, `elapsed`) modifié par `PATCH` | Lecture directe | Hors ligne : dernier écrit gagnant, pauses perdues ou comptées deux fois ; aucun historique |
| **B. Journal d'événements en ajout seul, état dérivé par une fonction pure** | Rejouable, idempotent, ordre d'arrivée indifférent ; historique gratuit (durées réelles, §9) | Chaque lecture recalcule (quelques événements par étape : négligeable) |
| C. CRDT générique | Fusion multi-appareils formelle | Démesuré pour un utilisateur ; dépendance lourde côté wasm |

## Décision

**Option B.**

1. **Événement** : `StepEvent { id, step_id, kind, client_ts, received_at }`, `kind` ∈
   `Started, Paused, Resumed, Ended, Checked, Unchecked`. `id` (UUIDv7) est créé par le
   client ; le même `id` reçu deux fois n'est enregistré qu'une fois (§11.1).
2. **Ajout seul** : un événement n'est jamais modifié ni supprimé. Une erreur se corrige par
   un événement inverse (`Unchecked`, `Resumed`).
3. **État dérivé** : `step_state(planned, events, now)` est une fonction pure de
   `brew-domain`, la même côté serveur et wasm. Elle trie les événements par
   `(client_ts, id)` : l'ordre d'arrivée ne compte pas, et deux horodatages égaux restent
   départagés de façon déterministe.
4. **Deux axes indépendants** : le minuteur (`Idle`, `Running`, `Paused`, `Ended`) et la coche
   (cochée ou non). Cocher n'arrête pas le minuteur ; le terminer ne coche pas.
5. **Fonction totale** : un événement sans effet dans l'état courant (`Paused` sur une étape
   arrêtée, `Started` deux fois) est ignoré par le calcul et signalé comme anomalie, jamais
   refusé par l'API. Refuser casserait la file hors ligne, dont l'ordre local peut différer
   de l'ordre fusionné.
6. **Décompte** : durée prévue − Σ intervalles actifs, calculé à l'instant `now` passé en
   paramètre (le domaine ne lit jamais l'horloge). Il peut devenir négatif (dépassement).
7. **Horodatage** : `client_ts` fait foi pour l'ordre et les durées. Écart
   `received_at − client_ts` > 5 min pour un événement émis en ligne → avertissement, sans
   correction.
8. **Gel** : le serveur refuse les événements d'étape d'un lot `terminé` ou `abandonné` ;
   le statut `planned` n'a pas encore d'étapes.

## Conséquences

- Pas de table d'état d'étape : l'API renvoie l'état dérivé ; l'ordonnanceur (M3) recalcule
  l'échéance d'une étape à chaque nouvel événement.
- Un `Pause` hors ligne arrivé après un `Ended` émis plus tard sur le PC est replacé à sa
  place chronologique ; le résultat ne dépend que des horloges des clients.
- Une horloge client fausse fausse les durées : risque accepté (iPhone et PC à l'heure
  réseau), rendu visible par l'avertissement de la règle 7.
- Vérification (M1) : propriété « toute permutation d'événements d'horodatages distincts
  donne le même état » ; tests des anomalies et du décompte à `now` fixé.
