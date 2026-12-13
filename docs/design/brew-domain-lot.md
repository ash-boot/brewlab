# `brew-domain` : modèle, cycle de vie du lot, exécution des étapes — note de conception

- **Statut** : Validée (2026-12-06), révisée le 2026-12-13 (mise en fût)
- **Jalon** : M1
- **Références** : spec §3.2, §4, §7, §14 (I14), §15 (M1) ; ADR-0014, ADR-0015

## Responsabilités

| Fait (M1) | Ne fait pas |
|---|---|
| Types du modèle (§4) : identifiants, recette, catalogue, lot, étapes, mesures | I/O : ni base, ni horloge, ni réseau. `now` est toujours un paramètre |
| Machine à états du lot (§7.1) : décider si une transition est permise et ce qu'elle change | Appliquer les effets (écrire les snapshots, arrêter le suivi) : `brew-server` (M3) |
| Ce que chaque statut autorise (mesures, étapes, notes, suppression) | Matérialiser le plan depuis la recette : M3, avec les calculs de M2 |
| État d'une étape dérivé de ses `StepEvent` (§7.3) | Calculs (§6) : M2 ; plan de fermentation : M5 ; comparaison : M6 |

`brew-domain` est `std`, compilé aussi en wasm (M4) : aucune dépendance qui l'empêche.

## Interfaces

### Modèle (`model` ; lot, plan, mesures et notes dans `batch`)

- Identifiants : un newtype par entité autour d'un `Uuid` v7 (`BatchId`, `StepId`,
  `RecipeVersionId`…), jamais interchangeables. Générés par le client, pas par le domaine.
- Instants : `Timestamp` (UTC), crate `time` (décision 1), borné aux années 0000 à 9999
  (celles que RFC 3339 sait écrire) ; addition vérifiée (`checked_add`), jamais de panique.
- Recettes (ADR-0014) : `Recipe`, `RecipeVersion { state: Draft | Published, content,
  declared, origin }`, `RecipeContent` et ses lignes (§4.1), quantités en newtypes de
  `brew-core`. Le détail des lignes peut s'affiner en M2 au contact des fixtures.
- Lot : `Batch`, `PlannedStep { id, parent, group, kind, order, label, planned, actual }`,
  `StepGroup` ∈ Eau, Empâtage, Pré-ébullition, Ébullition, Hopstand, Post-ébullition,
  Fermentation.
- Mesures : `MeasurementValue::Gravity(Sg) | Temperature(Celsius) | Ph(f64) |
  Pressure(Bar) | Volume(Liters) | Mass(Kilograms)` : le type de la valeur suit le `kind`,
  une SG ne peut pas porter des °C.
- Notes : `Note { id, batch_id, kind: NoteKind, step | phase, occurred_at, content }`,
  `NoteKind` ∈ `General`, `Tasting`. Une note de dégustation est un texte libre, permis dans
  tout statut comme les autres notes ; elle sera listée par lot dans la comparaison (M6).

### Cycle de vie du lot (`batch::lifecycle`)

```rust
pub enum BatchStatus { Planned, Brewday, Fermentation, Conditioning, Finished, Abandoned }

pub enum Command {
    StartBrewday, StartFermentation, StartConditioning, Finish,
    Abandon { reason: String },
    UndoLast,
}

pub struct Lifecycle { status, history: Vec<TransitionRecord>, /* dates du §4.3 */ }

pub fn decide(lc: &Lifecycle, cmd: Command, ctx: &Context) -> Result<Decision, LifecycleError>;
pub fn allows(status: BatchStatus, op: Operation) -> bool;
pub fn can_delete(status: BatchStatus) -> bool;            // Planned seulement
pub fn check_delete(status: BatchStatus) -> Result<(), LifecycleError>;
```

- `Context` : ce que le serveur sait et que le domaine ne peut pas lire : `now`, profil
  d'équipement choisi, horodatage de la coche « Ensemencement », présence de données de
  brassage.
- `Decision` : le nouveau `Lifecycle` et la liste des `Effect` à appliquer par le serveur :

  | Commande | Effets |
  |---|---|
  | `start_brewday` | `SnapshotAndMaterialize`, `RecordSoftwareVersions` |
  | `start_fermentation` | `GenerateFermentationPlan`, `ProposeFermentationTracking` |
  | `start_conditioning` | `StopFermentationTracking`, `CloseBatchAlarms`, `ReleaseSensorsAndFermenter` |
  | `abandon` | `StopFermentationTracking`, `CloseBatchAlarms`, `ReleaseSensorsAndFermenter`, `CancelStepDeadlines` |
  | annuler `start_brewday` | `RecordCorrection`, `DiscardSnapshotsAndPlan` |
  | annuler `start_fermentation` | `RecordCorrection`, `StopFermentationTracking`, `DiscardFermentationPlan` |
  | annuler `abandon` | `RecordCorrection`, `RescheduleStepDeadlines`, `ProposeFermentationTracking` si retour en fermentation |
  | annuler `start_conditioning` | `RecordCorrection`, `ProposeFermentationTracking` |
  | annuler `finish` | `RecordCorrection` |
- `LifecycleError` porte un `code()` stable, repris tel quel dans les erreurs RFC 9457 (M3) :
  `batch.transition_not_allowed`, `batch.abandon_reason_required`,
  `batch.undo_unavailable`, `batch.equipment_required`, `batch.undo_has_brew_data`,
  `batch.delete_not_planned`.

### Étapes (`steps`)

```rust
pub enum StepEventKind { Started, Paused, Resumed, Ended, Checked, Unchecked }
pub enum Timer { Idle, Running { since }, Paused, Ended }

pub struct StepState {
    timer: Timer,
    checked: bool,
    checked_at: Option<Timestamp>, // date de la coche ; fournit `pitched_at`
    active: SignedDuration,              // Σ intervalles actifs jusqu'à `now`
    remaining: Option<SignedDuration>, // prévu − actif ; None sans durée prévue
    anomalies: Vec<Anomaly>,       // événements ignorés, avec leur id
}

pub fn step_state(planned: Option<Minutes>, events: &[StepEvent], now: Timestamp) -> StepState;
```

## États

### Lot

```mermaid
stateDiagram-v2
    [*] --> Planned
    Planned --> Brewday: start_brewday
    Brewday --> Fermentation: start_fermentation
    Fermentation --> Conditioning: start_conditioning
    Conditioning --> Finished: finish
    Planned --> Abandoned: abandon(motif)
    Brewday --> Abandoned: abandon(motif)
    Fermentation --> Abandoned: abandon(motif)
    Conditioning --> Abandoned: abandon(motif)
    Finished --> [*]
    Abandoned --> [*]
```

| Règle | Détail |
|---|---|
| Statut | Ne change que par `decide` ; toute autre paire (statut, commande) → `transition_not_allowed`, état inchangé |
| `start_brewday` | Exige un profil d'équipement (`equipment_required`) |
| `start_fermentation` | `pitched_at` = coche « Ensemencement » si elle tombe entre le début du brassage et `now` (horloge du client), sinon `now` |
| `abandon` | Motif non vide après suppression des espaces ; refusé depuis `Finished` et `Abandoned` |
| `undo_last` | Annule la dernière entrée de l'historique si c'est une transition avant ; refusé si l'historique est vide, si sa dernière entrée est déjà une annulation, ou si elle n'aboutit pas au statut courant (donnée stockée incohérente) (un seul niveau, I23). Une nouvelle transition avant rouvre la possibilité |
| Annuler `start_brewday` | Refusé s'il existe des données de brassage (`undo_has_brew_data`) : sinon un lot `planned`, supprimable, perdrait des données |
| Annuler `abandon` | Statut précédent restauré, motif et date effacés ; suivi, capteurs et fermenteur **non** rattachés (proposés, comme après `start_fermentation`) |
| `start_conditioning` | Mise en fût (spec I34) : pose `packaged_at`, libère le fermenteur et les capteurs |
| Annuler `start_conditioning` / `start_fermentation` | Statut restauré, date posée par la transition effacée (`packaged_at`, `pitched_at`) ; capteurs et fermenteur non rattachés |
| Annuler `finish` | Statut restauré ; `packaged_at` conservé |
| Toute annulation | `Effect::RecordCorrection` (journal, §4.3) |

Opérations par statut (`allows`) :

| Opération | Planned | Brewday | Fermentation | Conditioning | Finished | Abandoned |
|---|---|---|---|---|---|---|
| Événement d'étape, `actual`, mesure | — | ✓ | ✓ | ✓ | — | — |
| Note (`General` ou `Tasting`) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Suppression du lot | ✓ | — | — | — | — | — |

### Étape

Minuteur, événements triés par `(client_ts, id)` :

| État \ événement | `Started` | `Paused` | `Resumed` | `Ended` |
|---|---|---|---|---|
| `Idle` | `Running` | anomalie | anomalie | `Ended` (étape faite sans minuteur) |
| `Running` | anomalie | `Paused` | anomalie | `Ended` |
| `Paused` | anomalie | anomalie | `Running` | `Ended` |
| `Ended` | anomalie | anomalie | `Running` (reprise d'une fin par erreur) | anomalie |

Coche : `Checked` / `Unchecked` posent la coche, quel que soit le minuteur ; un doublon est
une anomalie sans effet.

## Flux

```
PWA (en ligne ou file hors ligne) ─POST /steps/{id}/events─▶ brew-server
   brew-server : statut du lot → allows() ? → insère si id nouveau
              → events de l'étape ─▶ step_state(planned, events, now) ─▶ SSE step_event
                                                                    └─▶ ordonnanceur (échéance)
PWA : même step_state() en wasm sur son cache, pour l'affichage hors ligne
```

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Événement rejoué par la file hors ligne | `id` déjà connu | ignoré (côté serveur, M3) ; `step_state` dédoublonne aussi par `id` | propriété |
| Événements arrivés dans le désordre | — | tri par `(client_ts, id)` | propriété de permutation |
| Événement incohérent (`Paused` sur `Idle`) | table ci-dessus | ignoré, `Anomaly` renvoyée | unitaire |
| Événement sur un lot figé | `allows` | refus `409` (M3) | unitaire `allows` |
| Double `undo_last` | historique | `undo_unavailable` | unitaire + propriété |
| Abandon sans motif ou motif blanc | `decide` | `abandon_reason_required` | unitaire + propriété |
| Suppression hors `planned` | `can_delete` | `delete_not_planned` | unitaire |

## Tests

| Critère M1 (§15) | Forme |
|---|---|
| Aucune séquence de transitions ne sort du §7.1 | proptest : suites aléatoires de commandes (motifs vides ou non, contextes variés) depuis `Planned` ; après chaque commande, soit l'arête prise est dans la table du §7.1 (ou l'inverse exact de la précédente pour `undo_last`), soit erreur et état inchangé |
| Permutation de `StepEvent` d'horodatages distincts → même état | proptest : suite aléatoire, mélangée, `step_state` identique |
| `undo_last` refusé au-delà de la dernière transition | proptest : deux `undo_last` de suite → le second échoue ; unitaire sur historique vide |
| `abandon` refusé sans motif ou depuis un état terminal | unitaire + proptest (motifs faits d'espaces) |
| Suppression refusée hors `planned` | unitaire sur les six statuts |

S'y ajoutent : décompte à `now` fixé (pauses, dépassement négatif), reprise après `Ended`,
préséance de la coche « Ensemencement » pour `pitched_at`.

## Décisions (Fabien, 2026-12-06)

| # | Question | Décision |
|---|---|---|
| 1 | Crate de date | `time` : prise en charge native par sqlx, `serde` RFC 3339, compile en wasm |
| 2 | `Resumed` après `Ended` (fin par erreur) | Autorisé ; l'intervalle entre `Ended` et `Resumed` n'est pas compté |
| 3 | Annuler `start_brewday` avec des données de brassage | Refusé (`undo_has_brew_data`) ; on abandonne le lot |
| 4 | Mesures en `planned` | Refusées : l'eau est saisie dans le profil d'eau |
| 5 | Mesures et étapes en `Finished` | Figées comme en `Abandoned` ; notes seules. Un oubli passe par `undo_last` de `finish` |

Reportées dans la spec (§7.1, §7.3).

## Révision (2026-12-06, validée)

Écarts entre la note validée et l'implémentation, issus du code et de sa revue :

| Point | Changement |
|---|---|
| Effets | Liste complète par commande (tableau « Cycle de vie ») ; ajout de `RecordSoftwareVersions`, `CancelStepDeadlines`, `RescheduleStepDeadlines`, `DiscardSnapshotsAndPlan`, `DiscardFermentationPlan` |
| Annuler `start_fermentation` | Arrête le suivi et efface le plan de fermentation (un nouveau `start_fermentation` le régénère) |
| `StepState.checked_at` | Ajouté : fournit `pitched_at` au serveur |
| `check_delete` | Ajouté : renvoie l'erreur `delete_not_planned` |
| `pitched_at` borné | Coche hors de [début du brassage, `now`] ignorée |
| `undo_last` | Refusé si l'historique n'aboutit pas au statut courant |
| `Timestamp` | Années 0000 à 9999, `checked_add` |
| Nombres du modèle | Tous typés (`Percent`, `Ph`, `Days`…, voir la note `brew-core`) |
| Modules | Lot, plan, mesures et notes dans `batch` plutôt que `model` |

## Révision (2026-12-13) : mise en fût

Fabien met la bière en fût au passage en garde (spec I34). `packaged_at` était posé à `finish` :
il l'est maintenant à `start_conditioning`, qui libère aussi le fermenteur et ses capteurs.
