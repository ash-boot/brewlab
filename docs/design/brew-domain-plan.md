# `brew-domain::plan` : plan du lot — note de conception

- **Statut** : Validée (2026-12-19)
- **Jalon** : M3
- **Références** : spec §4.3, §7.1, §7.2, §8.1, I3, I13 ; ADR-0014 (règles 7 et 8), ADR-0015,
  ADR-0017 ; `brew-domain-lot.md`, `brew-domain-calc.md`, `stockage.md` ; `legacy/SPEC.md`
  §5.5 et §5.6 (référence UX)

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Transformer la copie de la recette en étapes du lot, à `start_brewday` | Écrire en base, envoyer une notification |
| Placer chaque ingrédient, mesure et changement de température dans son groupe | Calculer : il lit le résultat de `calc` |
| Générer le plan de fermentation à `start_fermentation` | Évaluer les conditions de sortie des segments (M5b) |
| Signaler ce qui manque ou a été interprété | Deviner une donnée absente |

Fonctions pures : le serveur et la PWA (wasm) produisent le même plan.

## Interfaces

```rust
pub struct PlanInput<'a> {
    pub batch_id: BatchId,
    pub recipe: &'a RecipeContent,         // recipe_snapshot
    pub calc: &'a RecipeCalc,              // calculé avec le profil d'équipement du lot
    pub targets: &'a ResolvedTargets,      // targets_snapshot
}

pub fn brewday(input: &PlanInput) -> BrewdayPlan;

pub struct BrewdayPlan {
    pub steps: Vec<PlannedStep>,           // ordre d'affichage
    pub warnings: Vec<PlanWarning>,
}

pub fn fermentation(recipe: &RecipeContent) -> Vec<Segment>;

pub struct Segment {
    pub name: String,
    pub setpoint: Celsius,
    pub exit: SegmentExit,                 // Duration(Days) | GravityBelow(Sg)
                                           // | GravityStable(StabilityRule) | Manual
    pub exit_timeout: Option<Days>,
    pub pressure_alarm: Option<Bar>,
}
```

| `PlanWarning` | Cas |
|---|---|
| `HopstandTempMissing { step }` | Hopstand sans température : à saisir au démarrage du lot |
| `DryHopInterpreted { step }` | `ContactTime` converti en jour d'ajout : « interprété, à confirmer » |
| `DryHopUnscheduled { step }` | `ContactTime` sans étape de fermentation : pas de jour possible |
| `TargetUnavailable { step, error }` | Cible incalculable (rinçage sans absorption…) : l'étape existe, sans cible |

## Étapes produites

`order` numérote les étapes dans leur groupe. Une étape rattachée à une autre (`parent_id`) est un
ajout pendant celle-ci. Une ligne `—` dans la colonne cible : l'étape n'en a pas.

### Eau

| Étape | Genre | Cible |
|---|---|---|
| Profil d'eau source, si la recette en a un | `Water` | — (le profil est dans le snapshot) |
| Un sel ou un acide d'empâtage par ligne | `Water` | Ingrédient, quantité |
| Un sel ou un acide de rinçage par ligne | `Water` | Ingrédient, quantité ; libellé « (rinçage) » |

Les quantités réellement ajoutées vont dans `actual` (I13).

### Empâtage

| Étape | Genre | Cible |
|---|---|---|
| Frappe | `Strike` (nouveau) | Volume d'empâtage déclaré ; température calculée, sinon déclarée |
| Un palier par `MashStep` | `MashRest` | Température, durée (minuteur) |
| ↳ Divers ajoutés à l'empâtage, hors sels | `Addition` | Ingrédient, quantité ; rattachés au premier palier |
| Rinçage | `Sparge` | Volume calculé |

### Pré-ébullition

| Étape | Genre | Cible |
|---|---|---|
| Volume avant ébullition | `Measure(Volume)` | Calculé |
| Densité avant ébullition | `Measure(Gravity)` | Calculée |
| Premier moût, s'il y a des ajouts | `FirstWort` | — |
| ↳ Houblons et divers au premier moût | `Addition` | Ingrédient, quantité |

### Ébullition

| Étape | Genre | Cible |
|---|---|---|
| Début d'ébullition | `BoilStart` | Durée d'ébullition (minuteur) |
| ↳ Houblons et divers d'ébullition, du plus long au plus court | `Addition` | Ingrédient, quantité, minutes avant la fin |
| ↳ Divers à l'extinction | `Addition` | Ingrédient, quantité, 0 min |
| Volume en fin d'ébullition | `Measure(Volume)` | Calculé, à chaud |

### Hopstand (si la recette en a)

| Étape | Genre | Cible |
|---|---|---|
| Hopstand | `Hopstand` | Durée la plus longue ; température commune, sinon aucune |
| ↳ Un houblon ou divers par ligne, du plus long au plus court | `Addition` | Ingrédient, quantité, durée (aussi dans `before_end`, pour l'[ordonnanceur](ordonnanceur.md)), température ou `HopstandTempMissing` |

### Post-ébullition

| Étape | Genre | Cible |
|---|---|---|
| Refroidissement | `Chill` | Température d'ensemencement |
| OG | `Measure(Gravity)` | Cible du lot |
| Volume en fermenteur | `Measure(Volume)` | Volume de la recette |
| Température d'ensemencement | `Measure(Temperature)` | `pitch_temp` de la levure |
| Ensemencement | `Pitch` | Levures ; sa coche date `pitched_at` (spec §7.1) |

### Fermentation

Les jours sont comptés depuis l'ensemencement (« J+3 »). La date s'affiche une fois `pitched_at`
connu.

| Étape | Genre | Jour |
|---|---|---|
| Un changement par étape de fermentation après la première | `FermentationChange` | Somme des durées précédentes ; cible : la température |
| Un dry hop par ligne | `DryHop` | `DayOfAddition(d)` → J+d ; `ContactTime(c)` → fin de la première étape − c, avec `DryHopInterpreted` |
| Divers en primaire | `Addition` | J+0 |
| Divers en secondaire | `Addition` | Début de la deuxième étape, sinon aucun |
| FG | `Measure(Gravity)` | Fin de la dernière étape ; cible du lot |
| Divers à la mise en fût | `Addition` | — : « à la mise en fût » |
| Volume conditionné | `Measure(Volume)` | — |

Ces mesures couvrent toutes celles dont la comparaison a besoin (spec §7.2, §9). Les
températures réelles des paliers et de la frappe vont dans leur `actual`.

## Plan de fermentation (spec §8.1)

| Recette | Segments |
|---|---|
| Étapes de fermentation | Un segment par étape : nom, consigne, sortie `Duration` |
| Aucune étape | Un segment « Primaire » à la `pitch_temp` de la levure, sortie `GravityStable` |
| Aucune étape et aucune `pitch_temp` | Aucun segment : le plan est à saisir (`FermentationPlanEmpty`) |

Le plan généré est la version 1, d'origine `generated`. La spec prévoit aussi `GravityStable` pour
un premier segment sans durée imposée. Or l'import écarte toute étape sans durée : ce cas ne
se présente pas en M3.

## Changements ailleurs

| Où | Changement |
|---|---|
| `StepKind` | `Strike` ajouté |
| `StepTargets` | `volume: Option<Liters>`, `gravity: Option<Sg>`, `day: Option<Days>`, `before_end: Option<Minutes>` (ajout pendant une étape minutée) |
| `RecipeCalc` | `pre_boil_gravity` et `post_boil_volume` exposés : déjà calculés en interne |
| `StepTargets.amount` | Inchangé : quantité d'un ingrédient seulement |

## Identifiants des étapes

Chaque étape a un identifiant stable (spec §7.2), connu du serveur et de la PWA.

| Option | Pour | Contre |
|---|---|---|
| **A. UUIDv5 dérivé** : `batch_id` + clé de l'étape (`mash/1`, `boil/hop/2`) | Même plan, mêmes identifiants des deux côtés : la PWA peut cocher hors ligne une étape d'un lot démarré ailleurs ; régénérer après une annulation donne les mêmes identifiants | Exception à la règle « UUIDv7 créés par le client » (spec §0) |
| B. UUIDv7 tirés par le serveur à `start_brewday` | Règle générale respectée | La PWA doit relire le plan avant de cocher ; un `start_brewday` hors ligne est impossible |

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Recette sans palier | `mash.steps` vide | Pas de palier ; frappe sans température | unitaire |
| Recette sans houblon de hopstand | Aucun `Hopstand` | Pas de groupe Hopstand | unitaire |
| Durée d'ajout supérieure à l'ébullition | Comparaison | Ajout au début de l'ébullition, `before_end` = durée d'ébullition | unitaire |
| Dry hop `ContactTime` plus long que la primaire | Jour négatif | J+0, `DryHopInterpreted` | unitaire |
| Calcul impossible | `Err` dans `RecipeCalc` | Étape sans cible, `TargetUnavailable` | unitaire |
| Recette vide | Listes vides | Plan minimal : début d'ébullition, refroidissement, mesures, ensemencement | proptest |

## Tests

| Critère | Forme |
|---|---|
| NEIPA (critère M3) : 4 sels de rinçage, hopstand Superdelic 80 g 10 min sans température, dry hops J1 et J10 | Instantané `insta` du plan, validé par Fabien |
| Blonde, APA, Citra | Instantanés : hopstand 80 °C, 3 étapes de fermentation (APA), dry hop interprété (Citra) |
| Chaque ligne de la recette apparaît exactement une fois dans le plan | proptest |
| Mêmes entrées → même plan, mêmes identifiants | proptest |
| Ordre des ajouts : durée décroissante | proptest |
| Plan de fermentation APA : 18 °C 2 j, 24 °C 10 j, 2 °C 3 j | unitaire |

## Décisions (Fabien, 2026-12-19)

| # | Question | Décision |
|---|---|---|
| 1 | Identifiants des étapes | UUIDv5 dérivé du lot et de la clé de l'étape ; exception écrite dans la spec §0 |
| 2 | Température de rinçage | Aucune cible ; un champ du profil d'équipement plus tard si besoin |
| 3 | Groupe Fermentation | Créé dès `start_brewday`, en jours relatifs à l'ensemencement |
