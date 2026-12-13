# ADR-0016 — Import Brewfather : BeerXML principal, BeerJSON apparié

- **Statut** : Acceptée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §4.1, §5.1, I2, I3, I21 ; ADR-0014

## Contexte

Les recettes arrivent de Brewfather, qui exporte en BeerXML 1.0 et en BeerJSON 2.06. Aucun
des deux formats n'est complet. Constats sur `fixtures/recipes/` (NEIPA, Blonde, APA, Citra) :

| Information | BeerXML Brewfather | BeerJSON Brewfather |
|---|---|---|
| Hopstand (durée, température) | `USE=Aroma`, `TIME`, `TEMPERATURE` | Perdu : `add_to_boil` avec la durée du hopstand |
| Sels de rinçage | `MISC/USE=Sparge` | Perdu : tout en `add_to_mash` |
| IBU déclarée | `IBU` | `ibu_estimate` sans valeur |
| Équipement, volume d'empâtage, températures de levure | Présents | Absents |
| Profil d'eau source | Absent | `water_additions[0]` (Perreux : Ca 104 mg/L) |
| Étapes de fermentation | `PRIMARY_*`, `SECONDARY_*`, `TERTIARY_*` (APA : 3 étapes) | `fermentation_steps` |
| Dry hop | `TIME` en minutes = jour d'ajout × 1 440 (I3) | `duration` en jours = jour d'ajout |
| Encodage | UTF-8 (Brewfather), ISO-8859-1 (Citra), entités `&#32;` | UTF-8 |

Sémantique BeerJSON : `timing.time` est l'instant d'ajout, `timing.duration` la durée de
contact. Brewfather met le jour d'ajout dans `duration` : la sémantique du standard n'est pas
respectée, d'où la règle 6.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| A. BeerXML seul | Un fichier, le plus complet | Pas d'eau source : à ressaisir à chaque recette |
| B. BeerJSON seul | Format moderne, unités explicites | Perd hopstand, rinçage, IBU : recette fausse au brassage |
| **C. BeerXML principal + BeerJSON complément apparié** | Tout ce que Brewfather sait, chaque champ pris là où il est juste | Deux fichiers à fournir ; règles d'appariement à tenir |
| D. Fusion champ par champ, le « meilleur » des deux | Exhaustif | Règles opaques, divergences silencieuses |

Choix du parser XML :

| Option | Pour | Contre |
|---|---|---|
| `quick-xml` (flux) | Rapide, encodages via `encoding_rs` | Code d'extraction verbeux pour un fichier de 12 Ko |
| **`roxmltree` (DOM, lecture seule)** | API simple, aucune dépendance, positions d'erreur | UTF-8 seul : décodage préalable nécessaire |
| `serde-xml-rs` | Dérivation directe | Mal adapté aux nombres suffixés et aux champs facultatifs de BeerXML |

## Décision

**Option C, parser `roxmltree` + `serde_json`, dans `brew-import` seul.**

1. **Rôles** : le BeerXML (`principal`) fournit tout le contenu et les cibles déclarées. Le
   BeerJSON (`complement`, facultatif) n'apporte que `water_additions[0]` (eau source,
   `WaterOrigin::BeerJson`) et `fermentation_steps` s'il en a strictement plus que le BeerXML.
2. **Appariement** : même nom normalisé (§5.1) **et** même liste de fermentables (même
   nombre, noms normalisés égaux, masses à 1 g près, ordre indifférent). Sinon : refus, aucun
   brouillon créé. Un BeerJSON seul, sans BeerXML, est refusé (option B écartée).
3. **Divergences** sur un champ présent des deux côtés (houblons, OG, FG, ABV, levure) :
   avertissement non bloquant `ComplementMismatch { field, principal, complement }`. Le
   BeerXML garde toujours la valeur.
4. **Détection** : BeerXML Brewfather si `<BREWER>Brewfather</BREWER>` ou un élément `BF_*` ;
   sinon BeerXML générique. BeerJSON par la clé racine `beerjson`. Plusieurs `RECIPE` → une
   proposition par recette ; l'appariement se fait recette par recette, par nom.
5. **Encodage** : décodage selon le prologue XML, UTF-8 ou ISO-8859-1 (conversion
   octet → caractère, sans dépendance). Tout autre encodage déclaré → erreur
   `UnsupportedEncoding`. Fins de ligne normalisées en `\n`, entités décodées par `roxmltree`.
6. **Dry hop** : Brewfather (XML et JSON) → `DayOfAddition` ; BeerXML générique →
   `ContactTime(TIME / 1 440)` ; BeerJSON non-Brewfather : hors périmètre (refus).
7. **Correspondances** : table du §5.1, appliquée telle quelle ; elle fait partie du contrat
   testé. Tout champ ignoré qui porte une valeur non vide est listé en avertissement
   `IgnoredField` (rien ne disparaît en silence).
8. **Erreurs et avertissements** : une erreur (champ obligatoire absent, nombre illisible,
   unité inattendue) refuse l'import avec le chemin de l'élément (`RECIPE[0]/HOPS/HOP[2]/ALPHA`).
   Un avertissement est typé (`enum ImportWarning`), sérialisé dans `ImportOrigin.warnings`.
9. **Pureté** : `brew-import` expose `parse(principal: &[u8], complement: Option<&[u8]>)
   -> Result<Vec<ImportProposal>, ImportError>`. Ni horloge, ni base, ni réseau. Les `sha256`
   portent sur les octets bruts reçus ; `parser_version` est une constante incrémentée à
   chaque changement de sortie.
10. **Instantanés** : `brew-cli import --dry-run <principal> [complement]` imprime la
    proposition (contenu, cibles déclarées et calculées, avertissements) en JSON stable ; les
    tests `insta` en gardent un instantané par fixture, validé par Fabien.

## Conséquences

- Fabien exporte les deux formats depuis Brewfather pour profiter de l'eau source ; sans
  BeerJSON, l'eau source reste vide (saisie au lot ou dans la recette).
- Une recette éditée dans Brewfather entre les deux exports (fermentables changés) est
  refusée : c'est voulu, l'erreur dit pourquoi.
- Le BeerJSON d'autres outils n'est pas importé en phase 1 ; à rouvrir par une ADR si besoin.
- Le changement d'une correspondance modifie les instantanés : la revue `insta` le rend
  visible, et `parser_version` augmente (une version existante n'est jamais reparsée, §5.1).
- Dépendance ajoutée : `roxmltree` (MIT/Apache-2.0), vérifiée par `cargo deny`.
- Vérification (M2) : instantanés des 4 fixtures BeerXML, des 2 paires appariées ; NEIPA +
  BeerJSON Blonde refusé ; APA → 3 étapes de fermentation ; Citra ISO-8859-1 décodé ;
  aller-retour serde du `RecipeContent` produit (ADR-0014).
