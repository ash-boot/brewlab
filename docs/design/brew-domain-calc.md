# `brew-domain::calc` : calculs de recette — note de conception

- **Statut** : Validée (2026-12-13), précisions d'implémentation comprises
- **Jalon** : M2
- **Références** : ADR-0017 (formules) ; spec §4.3, §6, §15 (M2) ; `brew-import.md`

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Calculer OG, FG, ABV, couleur, IBU, volumes, frappe, rendements | Changer une recette ou une cible déclarée |
| Comparer valeurs calculées et déclarées | Décider d'un refus : l'écart est un signal |
| Choisir la cible du lot : déclarée, sinon calculée | Enregistrer le lot : `brew-server` (M3) |
| Dire pourquoi un calcul est impossible | Inventer une donnée absente |

Hors périmètre : carbonatation (M6), mise à l'échelle (M6).

## Interfaces

Une fonction par formule, et une fonction qui les enchaîne pour une recette :

```rust
pub fn recipe(content: &RecipeContent, params: &CalcParams) -> RecipeCalc;

pub struct RecipeCalc {                       // chaque calcul réussit ou échoue seul
    pub og: Result<Sg, CalcError>,
    pub fg: Result<Sg, CalcError>,
    pub abv: Result<Percent, CalcError>,
    pub color: Result<Ebc, CalcError>,
    pub ibu: Result<IbuEstimate, CalcError>,  // valeur + Calibrated | Uncalibrated
    pub pre_boil_volume: Result<Liters, CalcError>,
    pub sparge_volume: Result<Liters, CalcError>,
    pub strike_temp: Result<Celsius, CalcError>,
}

pub struct CalcParams {
    pub efficiency: Option<Percent>,
    pub trub_loss: Liters,
    pub evaporation: Option<LitersPerHour>,
    pub boil_volume: Option<Liters>,          // déclaré par un fichier importé
    pub dead_space: Option<Liters>,
    pub grain_absorption: Option<LitersPerKg>,
    pub cooling_shrinkage: Percent,
    pub mash_tun: Option<MashTun>,            // masse, capacité thermique, température
}

pub fn gaps(declared: &DeclaredTargets, calc: &RecipeCalc) -> Vec<Gap>;
pub fn resolve(declared: &DeclaredTargets, calc: &RecipeCalc, params: &CalcParams)
    -> ResolvedTargets;

pub fn mash_yield(measured: &Extract, content: &RecipeContent) -> Result<Percent, CalcError>;
pub fn brewhouse_yield(measured: &Extract, content: &RecipeContent, trub_loss: Liters)
    -> Result<Percent, CalcError>;
pub fn apparent_attenuation(og: Sg, fg: Sg) -> Result<Percent, CalcError>;
```

| Type | Contenu |
|---|---|
| `CalcError` | `Missing(donnée)` ou `OutOfRange(donnée)` ; `code()` stable |
| `Gap` | Grandeur, déclarée, calculée, `significant` si le seuil de la spec §6 est dépassé |
| `ResolvedTargets` | Chaque cible avec sa source : `Declared` ou `Calculated` ; IBU calibrée ou non |
| `Extract` | Volume et densité mesurés, à 20 °C |

### D'où viennent les paramètres

| Paramètre | Aperçu d'import | Recette, éditeur, lot |
|---|---|---|
| Efficacité | Recette importée | `EquipmentProfile` |
| Trub, évaporation, volume mort | Bloc `EQUIPMENT` ; trub absent → 0 | `EquipmentProfile` |
| Volume avant ébullition | `BOIL_SIZE` | Calculé |
| Absorption, cuve | Absentes : pas de rinçage calculé, frappe sans cuve | `EquipmentProfile` |
| Contraction | 4 % | `EquipmentProfile` (4 % par défaut) |

## Flux

```
RecipeContent + CalcParams ─▶ extrait ─▶ OG ─▶ FG ─▶ ABV
                          ├─▶ volumes ─▶ densité avant ébullition ─▶ IBU
                          ├─▶ couleur
                          └─▶ rinçage, frappe
RecipeCalc + DeclaredTargets ─▶ gaps() : aperçu et fiche recette
                             └▶ resolve() : cibles figées du lot (M3)
```

Modules : `gravity`, `color`, `ibu`, `water`, `mash`, `efficiency`, `targets`.

### Modèle d'IBU provisoire

L'ADR-0017 laisse la calibration ouverte. En attendant, le modèle prend la meilleure piste :

| Élément | Choix provisoire |
|---|---|
| Volume | En fermenteur |
| Densité | Avant ébullition, à froid ; à défaut l'OG |
| Forme | Pellet × 1,10 ; autres formes × 1 |
| Hopstand | k ralentit l'extraction |
| k(T) | Loi de Malowicki, énergie d'activation 98,6 kJ/mol : 0,42 à 90 °C, 0,17 à 80 °C, 0,06 à 70 °C |
| Température absente | 80 °C, pour le calcul seul |

Aucune de ces valeurs n'est ajustée sur les recettes, et le résultat tient déjà dans ±15 % :

| Recette | Calculée | Déclarée | Écart |
|---|---|---|---|
| NEIPA | 6,3 | 6,6 | −5 % |
| Blonde | 20,0 | 20,4 | −2 % |
| APA | 45,3 | 48,8 | −7 % |
| Citra (hors Brewfather) | 65,4 | 74 | −12 % |

L'IBU reste marquée `Uncalibrated` jusqu'aux relevés. Les constantes sont réunies dans une seule
structure `IbuModel` : la calibration ne changera qu'elle, ou la forme de k(T).

## États

Aucun : fonctions pures.

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Volume en fermenteur nul | Contrôle d'entrée | `OutOfRange` ; jamais de division par zéro | unitaire |
| Recette sans grain | Somme nulle | OG 1,000 ; couleur 0 ; rinçage et frappe : `Missing` | unitaire |
| Aucune levure, ou atténuation absente | Absence | FG et ABV : `Missing` ; l'OG reste calculée | unitaire |
| Évaporation absente | Absence | Volume pré-ébullition : `Missing` ; IBU calculée avec `BOIL_SIZE`, sinon l'OG | unitaire |
| Eau d'empâtage supérieure à l'eau totale | Comparaison | Rinçage 0 | unitaire |
| Quantités énormes | Bornes de `brew-core` | `OutOfRange` ; jamais `NaN` ni infini | proptest |
| FG mesurée supérieure à l'OG, ou OG égale à 1 | Contrôle d'entrée | Atténuation : `OutOfRange` | unitaire |

## Tests

| Critère M2 | Forme |
|---|---|
| Tolérances du §6 | Les 4 fixtures, un test par grandeur |
| Frappe Citra | 73,5 °C sans cuve, pour 73,2 ± 0,5 °C |
| OG avec sucre | Calcul à la main (hypothèse de l'ADR-0017) |
| Rendements | Jeu calculé à la main |
| Propriétés de l'ADR-0017 | proptest : sens de variation, FG entre 1 et OG, rinçage ≥ 0 |
| Aucun calcul ne panique | proptest sur des recettes quelconques |
| Aperçu | `brew-cli import --dry-run` ajoute `calculated` et `gaps` ; instantanés revalidés par Fabien |

Valeurs déjà vérifiées hors code : OG à 0,0016 près, couleur à 2,4 %, ABV à 0,09 point, volume
pré-ébullition exact au centilitre.

## Changements ailleurs

| Où | Changement |
|---|---|
| `EquipmentProfile` | `cooling_shrinkage`, 4 % par défaut (ADR-0017) |
| `Batch` | `targets_snapshot: Option<ResolvedTargets>` (ADR-0017) |
| `brew-import` | Sans bloc `EQUIPMENT`, reprendre `RECIPE/BOIL_SIZE` (Citra : 25 L). `PARSER_VERSION` passe à 2 |

## Décisions (Fabien, 2026-12-13)

| # | Question | Décision |
|---|---|---|
| 1 | Plusieurs levures | Atténuation la plus élevée : elle fixe la fin de fermentation |
| 2 | Modèle d'IBU avant les relevés | Utilisé, marqué « non calibrée » |
| 3 | Houblon en premier moût | Comme une ébullition de durée totale, sans majoration |

## Précisions d'implémentation (validées le 2026-12-19)

| Point | Choix |
|---|---|
| `resolve()` reçoit aussi `CalcParams` | L'efficacité du lot vient du profil quand la recette n'en déclare pas |
| ABV du lot non déclaré | Calculé sur les OG et FG retenues, pour que les trois valeurs soient cohérentes |
| Frappe au-dessus de 100 °C | `OutOfRange` : l'empâtage est trop épais pour atteindre le palier |
| FG mesurée sous 1,000 | Atténuation apparente bornée à 100 % |
| Rendement mesuré au-dessus de 100 % | `OutOfRange` : la mesure est fausse |
| `ParsedRecipe::calc_params()` | Ajouté à `brew-import` : paramètres tirés du fichier, pour l'aperçu |
