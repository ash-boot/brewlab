# Ordonnanceur (`brew-domain::schedule`, `brew-server::scheduler`) — note de conception

- **Statut** : Proposée
- **Jalon** : M3

## Documents de référence

[spec]: ../spec.md
[adr15]: ../adr/0015-execution-des-etapes-par-journal-d-evenements.md
[adr13]: ../adr/0013-sqlite-wal-sqlx-migrations-forward-only.md
[steps]: ../../crates/brew-domain/src/steps.rs
[lifecycle]: ../../crates/brew-domain/src/batch/lifecycle.rs
[batch]: ../../crates/brew-domain/src/batch/mod.rs

| Sujet | Document |
|---|---|
| Échéances et rappel à t − 60 s | [spec §7.3](../spec.md#73-exécution-des-étapes) |
| Déclencheurs de notification | [spec §11.4](../spec.md#114-web-push) |
| Critère du jalon : push à t + 60 min, échéance conservée au redémarrage | [spec §15, M3](../spec.md#15-jalons) |
| État d'une étape, décompte | [ADR-0015][adr15] (règles 3 à 6) ; [`step_state`][steps] |
| Effets `CancelStepDeadlines`, `RescheduleStepDeadlines` | [`lifecycle.rs`][lifecycle] ; [`brew-domain-lot.md`](brew-domain-lot.md) |
| Étapes, ajouts, `before_end` | [`brew-domain-plan.md`](brew-domain-plan.md#ébullition) ; [`PlannedStep`][batch] |
| Envoi, horloge, démarrage du serveur | [`brew-server.md`](brew-server.md#découpage) |
| Tables, transactions | [`stockage.md`](stockage.md) |

| Bibliothèque | Usage |
|---|---|
| [tokio::time](https://docs.rs/tokio/latest/tokio/time/) | Attente jusqu'à l'échéance |
| [tokio::sync::Notify](https://docs.rs/tokio/latest/tokio/sync/struct.Notify.html) | Réveil quand un lot change |

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Calculer les échéances des étapes en cours | Stocker un état d'étape : il est dérivé ([ADR-0015][adr15]) |
| Envoyer chaque notification une seule fois, même après un redémarrage | Garantir la lecture : un envoi réussi ne prouve rien (spec §11.4) |
| Reprendre les échéances au démarrage | Web Push réel (M4) ; fin de segment de fermentation, alarmes (M5) |

Deux parties : une fonction pure qui calcule les échéances, et une tâche du serveur qui attend et
envoie.

## Interfaces

### Domaine (`brew-domain::schedule`)

```rust
pub fn deadlines(steps: &[PlannedStep], events: &[StepEvent], now: Timestamp) -> Vec<Deadline>;

pub struct Deadline {
    pub key: DeadlineKey,          // clé de déduplication
    pub step_id: StepId,
    pub kind: DeadlineKind,        // Warning | Due | Addition
    pub at: Timestamp,
}

pub struct DeadlineKey {
    pub step_id: StepId,
    pub kind: DeadlineKind,
    pub run: StepEventId,          // dernier Started ou Resumed de l'étape minutée
}
```

| `DeadlineKind` | Quand | Condition |
|---|---|---|
| `Warning` | Fin − 60 s | Durée prévue > 5 min (spec §7.3) |
| `Due` | Fin : `now + remaining` | Minuteur `Running` |
| `Addition` | Fin du parent − `before_end` | Enfant d'une étape `Running` (ébullition, hopstand) |

- Seuls les minuteurs `Running` produisent des échéances. `Idle`, `Paused` ou `Ended` : aucune.
- `run` change à chaque reprise. Après une pause, les échéances ont donc une nouvelle clé et
  repartent. Sans pause, la clé reste la même au redémarrage du serveur.
- Une étape cochée ne change rien : coche et minuteur sont indépendants ([ADR-0015][adr15],
  règle 4).

### Serveur (`brew-server`)

```rust
trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
    async fn sleep_until(&self, at: Timestamp);
}

trait Notifier: Send + Sync {
    async fn send(&self, n: &Notification) -> Result<(), NotifyError>;
}

pub struct Notification {
    pub title: String,             // « Fin du palier Saccharification »
    pub body: String,              // « 66 °C, 60 min »
    pub url: String,               // /batches/{id}
    pub tag: String,               // clé : remplace une notification de même tag
}

pub struct SchedulerHandle;        // batch_changed(batch_id) : réveille la tâche
```

| Mise en œuvre | Usage |
|---|---|
| `SystemClock` | Production |
| `FakeClock` | Tests : `advance(durée)` réveille les attentes |
| `LogNotifier` | M3 : écrit la notification au journal |
| `FakeNotifier` | Tests : garde la liste des envois |
| `WebPushNotifier` | M4 (ADR-0021) |

### Stockage

Nouvelle table, ajoutée à [`stockage.md`](stockage.md) :

| Table | Colonnes | Contraintes |
|---|---|---|
| `sent_notifications` | `key` (`step_id`, `kind`, `run`), `batch_id`, `due_at`, `sent_at` | `key` clé primaire ; ajout seul |

## Flux

```
start_brewday, événement d'étape, transition ─▶ commit ─▶ batch_changed(lot)
                                                              │
démarrage du serveur ─▶ lots en brassage, fermentation, garde │
                                                              ▼
                     relire étapes + événements ─▶ deadlines() ─▶ moins celles déjà envoyées
                                                              │
                              attendre la plus proche (60 s au plus) ─▶ envoyer ─▶ sent_notifications
```

1. La tâche garde en mémoire les échéances à venir de chaque lot actif.
2. `batch_changed` recalcule celles du lot, à partir de la base.
3. Au réveil, toute échéance passée et non envoyée part, puis sa clé est enregistrée.
4. L'attente dure 60 s au plus. Un changement d'heure du système est donc rattrapé en une minute.

Les effets `CancelStepDeadlines` (abandon) et `RescheduleStepDeadlines` (annulation d'une
transition) se réduisent à `batch_changed` : le recalcul suit le nouveau statut.

## États

| Lot | Échéances |
|---|---|
| `planned` | Aucune : pas encore d'étapes |
| `brewday`, `fermentation`, `garde` | Calculées |
| `terminé`, `abandonné` | Aucune |

## Cas de panne

| Panne | Détection | Comportement | Test |
|---|---|---|---|
| Redémarrage en plein palier | Démarrage | Échéances recalculées depuis les événements ; rien n'est renvoyé deux fois | intégration |
| Échéance passée pendant l'arrêt | `at` < `now` au démarrage | Envoyée si le retard est de 15 min au plus, avec « en retard » ; sinon journalisée seulement (question 1) | intégration |
| Échec d'envoi | `Err` du `Notifier` | Clé non enregistrée ; nouvel essai à chaque réveil, 3 au plus, puis journalisé | intégration |
| Événement hors ligne arrivé en retard | Recalcul | Nouvelle échéance selon `client_ts` ; une échéance déjà passée suit la règle du retard | unitaire |
| Pause puis reprise | Nouveau `run` | Échéances décalées d'autant | unitaire |
| Horloge du système qui saute | Réveil toutes les 60 s | Échéances rattrapées en une minute | — |
| Base indisponible | Erreur `store` | Réessai au réveil suivant, journalisé | — |
| Panique de la tâche | Superviseur | Tâche relancée, journalisée ; l'API continue | intégration |

## Tests

| Critère | Forme |
|---|---|
| M3 : palier 66 °C démarré à t, rappel à t + 59 min, fin à t + 60 min | Intégration, `FakeClock`, `FakeNotifier` |
| M3 : redémarrage à t + 30 min → fin toujours à t + 60 min, rappel non doublé | Intégration : nouvel ordonnanceur sur la même base |
| Pause de 5 min → fin à t + 65 min | Unitaire (`deadlines`) |
| Ajout de houblon à 15 min de la fin d'une ébullition de 60 min → t + 45 min | Unitaire |
| Abandon du lot → plus aucun envoi | Intégration |
| `deadlines` : mêmes entrées → mêmes échéances ; ordre des événements indifférent | proptest |
| Aucune échéance sans minuteur `Running` | proptest |

## Changements ailleurs

| Où | Changement |
|---|---|
| `brew-domain` | Module `schedule` |
| [`brew-domain-plan.md`](brew-domain-plan.md#hopstand-si-la-recette-en-a) | Enfants du hopstand : `before_end` = leur durée, pour que l'ordonnanceur les traite comme les ajouts d'ébullition |
| [`stockage.md`](stockage.md) | Table `sent_notifications` |

## Questions ouvertes

| # | Question | Proposition |
|---|---|---|
| 1 | Échéance passée pendant un arrêt du serveur | Envoyée si le retard est de 15 min au plus, marquée « en retard » ; sinon journalisée seulement |
| 2 | Rappels des étapes de fermentation datées (dry hop à J+n) | Pas en M3 : à décider en M5c, avec l'heure du rappel |
| 3 | Rappel à t − 60 s pour les ajouts de houblon | Non : la notification de l'ajout suffit |
