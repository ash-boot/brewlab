# `brew-import` : lecture des recettes — note de conception

- **Statut** : Validée (2026-12-13) ; précisions d'implémentation en fin de note, à valider
- **Jalon** : M2
- **Références** : spec §4.1, §5.1, §15 (M2) ; ADR-0014, ADR-0016, ADR-0017

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Lire un BeerXML (Brewfather ou générique) et, en option, le BeerJSON apparié | Lire un BeerJSON seul |
| Traduire la recette dans les types de `brew-domain` | Calculer OG, IBU, volumes : `brew-domain::calc` |
| Vérifier que les deux fichiers décrivent la même recette | Comparer aux recettes déjà en base : `brew-server` (M3) |
| Signaler ce qui est ignoré, inconnu ou divergent | Corriger ou deviner une valeur |

Aucune horloge, base ni réseau. Mêmes fichiers → même résultat.

## Interfaces

```rust
pub const PARSER_VERSION: &str = "1";   // augmente à chaque changement de sortie

/// Octets reçus : décodage, empreintes, puis lecture.
pub fn parse(principal: &[u8], complement: Option<&[u8]>)
    -> Result<Vec<ImportProposal>, ImportError>;

/// Texte déjà décodé, tel que stocké dans `ImportOrigin.raw` (`brew-cli reparse`).
pub fn parse_text(principal: &str, complement: Option<&str>)
    -> Result<Vec<ParsedRecipe>, ImportError>;

pub struct ImportProposal { pub recipe: ParsedRecipe, pub origin: ImportOrigin }

pub struct ParsedRecipe {
    pub name: String,
    pub normalized_name: String,
    pub style: Option<String>,
    pub source_tool: SourceTool,                   // Brewfather ou générique
    pub content: RecipeContent,
    pub declared: DeclaredTargets,
    pub source_equipment: Option<SourceEquipment>, // pour les calculs de l'aperçu seulement
    pub warnings: Vec<ImportWarning>,
}
```

| Type | Contenu |
|---|---|
| `SourceEquipment` | Volume avant ébullition, trub, volume mort, évaporation en L/h. Jamais un `EquipmentProfile` |
| `ImportError` | `code()` stable (`import.missing_field`…) et chemin de l'élément : `RECIPE[0]/HOPS/HOP[2]/ALPHA` |
| `ImportWarning` | Voir « Avertissements » |

Pourquoi `parse_text` : `raw` est stocké en texte. Le prologue de Citra annonce ISO-8859-1,
mais le texte stocké est déjà décodé. Le décoder une seconde fois abîmerait les accents.

### Changements dans `brew-domain`

| Type | Changement | Raison |
|---|---|---|
| `ImportWarning` | Nouveau ; `ImportOrigin.warnings` l'utilise à la place de `String` | Avertissements typés (ADR-0016) |
| `normalize_name()` | Nouveau : minuscules, sans accents ni ponctuation | Sert à l'import et au rapprochement (M3) |
| `MiscUse::FirstWort` | Nouveau | Usage prévu par la table legacy §5.6, absent du modèle |
| `RecipeContent.notes` | Nouveau, facultatif | Décision 1 |

Rien n'est encore stocké en base : `CONTENT_SCHEMA` reste à 1.

### Dépendances ajoutées

| Crate | Usage |
|---|---|
| `roxmltree` | Lecture du XML (ADR-0016) |
| `sha2` | Empreinte des fichiers |
| `unicode-normalization` | Retrait des accents |
| `insta` (tests) | Instantanés |

## Flux

```
principal (octets) ─▶ décodage ─▶ XML ─▶ Brewfather ou générique ? ─▶ recettes ─┐
complement (octets) ─▶ JSON ─▶ même recette ? ─ non ─▶ refus                    │
                                     └─ oui ─▶ eau source, étapes de ferm. ─────┤
                                                                                ▼
                         brew-cli (aperçu JSON) / brew-server (M3) ◀── ImportProposal
```

Modules : `decode`, `beerxml`, `beerjson`, `pairing`, `mapping`. Le trait d'export viendra avec
l'export (hors phase 1).

### Règles de lecture

La table de la spec §5.1 s'applique. Les fixtures imposent ces précisions :

| Sujet | Règle |
|---|---|
| Origine Brewfather | `BREWER` **ou** un élément `BF_*` : l'APA porte `BREWER=Fabien` |
| Nombres | Point décimal, unité facultative en suffixe. Unité inattendue → erreur |
| Quantité d'un divers ou d'une levure | `DISPLAY_AMOUNT` d'abord (`0.5 items`, `2 pkg`, `4.93 ml`). Sinon `AMOUNT`, en kg ou en L selon `AMOUNT_IS_WEIGHT` |
| Sels et acides | Reconnus par leur nom (`Gypsum (CaSO4)`…). Sinon `Unknown{name}` et avertissement : « Antioxin SBT » dans la NEIPA |
| Divers, `USE` | `Whirlpool` → `Hopstand` ; `First Wort` → `FirstWort` ; les autres portent le même nom |
| `USE` inconnu | Erreur : on ne devine pas quand ajouter un ingrédient |
| Évaporation | `EVAP_RATE` est en % par heure de `BOIL_SIZE`. Conversion : APA 4,5 L/h, NEIPA et Blonde 3,0 L/h |
| Dry hop | Brewfather : jour d'ajout. Générique : durée de contact |
| OG, FG, ABV | `OG` d'abord, sinon `EST_OG` (seul présent dans Citra) ; de même pour la FG et l'ABV |

### Appariement

1. Même nom normalisé.
2. Mêmes fermentables : même nombre, mêmes noms normalisés, masses à 1 g près, ordre libre.
3. Sinon : refus, avec la première différence trouvée.
4. Fichier à plusieurs recettes : chaque recette BeerJSON doit trouver la sienne. Deux recettes
   de même nom → refus.

Le BeerJSON n'apporte que l'eau source, et ses étapes de fermentation s'il en a davantage.

### Avertissements

Aucun n'empêche l'import.

| Avertissement | Exemple |
|---|---|
| `UnknownWaterAgent { name }` | Antioxin SBT |
| `HopstandTempMissing { hop }` | Superdelic (NEIPA) |
| `ComplementMismatch { field, principal, complement }` | Alpha différent entre les deux fichiers |
| `UnsupportedFlag { path }` | `NOT_FERMENTABLE=true`, `ADD_AFTER_BOIL=true` |
| `AssumedUnit { path, unit }` | Couleur de Citra sans unité (décision 4) |
| `IgnoredField { path, count, sample }` | `HOPS/HOP/ORIGIN`, 3 fois (décision 2) |

## États

Aucun : `brew-import` est une fonction. L'aperçu (`import_draft`, 24 h) appartient au serveur.

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Fichier vide, tronqué, ou ni XML ni JSON | Lecture | `Malformed`, avec la position si connue | unitaire |
| BeerJSON donné comme principal | Clé `beerjson` | `ComplementOnly` : « fournir le BeerXML » | unitaire |
| Encodage autre qu'UTF-8 ou ISO-8859-1 | Prologue | `UnsupportedEncoding` | unitaire |
| Octets invalides en UTF-8 | Décodage | `Malformed` ; aucun caractère remplacé | unitaire |
| XML avec DTD (bombe d'entités) | `roxmltree` les refuse par défaut | `Malformed` | unitaire |
| Champ obligatoire absent | Lecture | `MissingField` et chemin | unitaire |
| Nombre illisible, `NaN`, négatif ou hors domaine | Newtypes de `brew-core` | `InvalidValue` et chemin | unitaire |
| Fichiers de deux recettes différentes | Appariement | `PairingMismatch` | NEIPA + Blonde |
| Aucune recette dans le fichier | Comptage | `NoRecipe` | unitaire |
| Fichier énorme | Taille | Limite posée par le serveur (M3) | M3 |

Une seule recette en erreur refuse tout le fichier : pas d'import partiel.

## Tests

| Critère M2 (§15) | Forme |
|---|---|
| Recette bien lue | Un instantané `insta` par BeerXML (4) et par paire (NEIPA, Blonde), **validé par Fabien** |
| NEIPA | Hopstand Superdelic 80 g ; sels de rinçage en `Sparge` ; dry hops J1 et J10 ; Ca 104 mg/L |
| Blonde | Hopstands 20 min à 80 °C ; Whirlfloc `Count(0.5)` |
| Citra | Accents corrects ; couleurs en EBC ; dry hop `ContactTime(4 j)` ; frappe 73,2 °C |
| APA | Origine Brewfather malgré `BREWER=Fabien` ; 3 étapes de fermentation |
| NEIPA + Blonde | Refusé |

S'y ajoutent :

- des octets aléatoires ne provoquent jamais de panique (proptest) ;
- l'ordre des fermentables ne change pas l'appariement (proptest) ;
- `parse_text` sur `raw` redonne la même recette que `parse` ;
- le contenu survit à un aller-retour JSON.

Outil : `brew-cli import --dry-run <principal> [complement]` imprime la proposition en JSON. Les
fichiers bruts n'y figurent pas, seulement leur empreinte. Les valeurs calculées s'y ajouteront
avec `brew-domain::calc`, qui aura sa propre note.

## Point à reprendre en M3

Un fichier à plusieurs recettes donne la même empreinte à chacune. « Déjà importée » devra donc
comparer l'empreinte **et** le nom normalisé.

## Décisions (Fabien, 2026-12-13)

| # | Question | Décision |
|---|---|---|
| 1 | Notes de la recette (`NOTES`) | Gardées dans `RecipeContent.notes` |
| 2 | Champs ignorés, nombreux dans chaque fichier | Un avertissement par champ, avec le nombre d'occurrences. L'interface les replie sous les avertissements importants |
| 3 | `AGE` et `AGE_TEMP` (Citra : 30 jours à 18 °C) | Garde après embouteillage : pas une étape de fermentation. Avertissement `IgnoredField` ; spec §5.1 corrigée |
| 4 | Couleur déclarée sans unité (Citra : 11) | Unité des `DISPLAY_COLOR` du fichier, sinon SRM, avec avertissement. Le calcul donne 10,7 EBC pour Citra |

## Précisions d'implémentation (2026-12-13, à valider)

| Point | Choix |
|---|---|
| `ParsedRecipe.source_tool` | Ajouté : l'origine se détermine recette par recette |
| BeerJSON avec un BeerXML générique | Refusé : seul Brewfather exporte les deux formats d'une même recette |
| `FORM` d'un houblon absent | Erreur : le facteur de forme compte dans l'IBU (ADR-0017) |
| `TYPE` d'un divers sans équivalent (`Flavor`) | Rangé dans `Other`, signalé par `IgnoredField` |
| Quantité affichée en cuillères, onces ou livres | `AMOUNT` (kg ou L) est utilisé. Unité inconnue → erreur |
| Étape de fermentation sans température | Non reprise ; sa durée est signalée par `IgnoredField` |
| Noms des étapes | « Primaire », « Secondaire », « Tertiaire » ; le BeerJSON garde les siens |
| Densités comparées entre les deux fichiers | Écart admis de 0,0005 : le BeerXML arrondit à 3 décimales |
| `serde_json`, option `float_roundtrip` | Activée : sans elle, un nombre stocké pouvait changer à la relecture |
