# ADR-0014 — Modèle recette natif, versions immuables, catalogue, snapshots dans le lot

- **Statut** : Acceptée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §0, §4.1, §4.3, §5, I2, I13, I15, I21, I27 ; ADR-0007

## Contexte

Brewson stockait le BeerXML brut du lot et le réanalysait à chaque requête : les libellés des
étapes changeaient avec le parser, aucune recette n'existait hors d'un lot, et la recette
brassée n'était pas figée.

Brewlab doit importer deux formats imparfaits (BeerXML et BeerJSON Brewfather, §5.1),
éditer des recettes (I27), comparer des lots d'une même recette (I29) et garder intact ce
qui a été brassé. Il faut fixer avant M2 la forme interne d'une recette, son cycle de vie et
ce que le lot en garde.

## Options étudiées

| Sujet | Option | Pour | Contre |
|---|---|---|---|
| Forme interne | A. Fichier source réanalysé à la lecture (Brewson) | Rien à concevoir | Résultat dépendant du parser ; pas d'éditeur ; pièges Brewfather traités partout |
| | B. BeerJSON comme modèle interne | Standard documenté | Le BeerJSON Brewfather perd le hopstand, les sels de rinçage, l'IBU (§5.1) ; modèle très large, sémantique floue (`duration` des ajouts) |
| | **C. Modèle natif Rust, formats = adapters** | Types exacts (unités, usages de houblon, sels) ; un seul point de traduction par format | Modèle à maintenir ; export à écrire (hors phase 1) |
| Cycle de vie | Recette modifiable en place | Simple | Un lot brassé changerait après coup |
| | **Versions : `draft` modifiable, `published` figée** | Ce qui est brassé ne bouge plus ; diff entre versions (§9) | Une correction = une nouvelle version |
| Lien au catalogue | Référence obligatoire à l'ingrédient | Pas de duplication | Modifier le catalogue modifierait les recettes |
| | **Ligne autoportante + `ingredient_ref` optionnel** | Recette stable ; imports sans catalogue | Propriétés dupliquées |
| Stockage du contenu | Tables relationnelles par ligne | Requêtes SQL par ingrédient | Schéma lourd ; une version se lit toujours en entier |
| | **Document JSON versionné par version** | Lecture et écriture atomiques ; même sérialisation serveur / wasm | Pas de requête SQL dans les lignes (la comparaison passe par `brew-domain`) |

## Décision

**Option C, versions immuables, lignes autoportantes, contenu en document JSON.**

1. **Modèle natif** : `RecipeContent` et `DeclaredTargets` sont des types de `brew-domain`,
   quantités typées par les newtypes de `brew-core` (§0). BeerXML et BeerJSON ne sont que des
   adapters de `brew-import`.
2. **Source conservée** : un import garde les fichiers bruts et leurs `sha256` dans
   `ImportOrigin`, avec la version du parser et les avertissements. Un nouveau parser ne
   modifie jamais une version existante (§5.1).
3. **Versions** : `Recipe` regroupe des `RecipeVersion` numérotées (1, 2, …) par recette.
   Seul un `draft` se modifie ; `publish` est irréversible. Un import crée une version
   `published`. Une nouvelle version part de n'importe quelle version (`CopyOf`).
4. **Cibles déclarées séparées** du contenu (I15) : elles pilotent le lot ; les valeurs
   calculées (§6) ne sont jamais stockées dans la version, elles sont recalculées.
5. **Lignes autoportantes** : chaque ligne copie les propriétés de calcul de l'ingrédient et
   garde un `ingredient_ref` optionnel. Le catalogue n'est jamais relu pour calculer une
   recette. Un ingrédient référencé s'archive, il ne se supprime pas.
6. **Contenu stocké en JSON** dans la table des versions, avec un champ `schema` entier.
   Toute évolution incompatible du format incrémente `schema` et s'accompagne d'une migration
   de données forward-only testée sur une copie de la base (ADR-0013). Répartition :

   | Où | Quoi |
   |---|---|
   | Colonne JSON `content` (`RecipeContent`) | Fermentables, houblons, levures, misc, eau source, empâtage (paliers, volume et température de frappe déclarés), ébullition, étapes de fermentation, carbonatation cible, `schema` |
   | Colonne JSON `declared` (`DeclaredTargets`) | Cibles déclarées (OG, FG, ABV, IBU, couleur…) : lues avec le contenu, mais distinctes car elles pilotent le lot (I15) |
   | Colonnes SQL | `Recipe` (nom, nom normalisé, style) ; version (numéro, état, date) ; `ImportOrigin` (fichiers bruts, `sha256`, version du parser, avertissements) : tout ce qui est cherché, indexé ou contraint en SQL |
   | Tables à part | Catalogue, lots, étapes, mesures, événements (§4.3) |

   Les snapshots du lot (règle 7) sont des colonnes JSON du même format.
7. **Lot** : il ne référence qu'une version `published`. À `start_brewday`, il copie la
   recette, le profil d'équipement et le profil d'eau (`*_snapshot`). Le lot se suffit
   ensuite à lui-même : le profil d'équipement et le profil d'eau restent modifiables sans
   effet sur lui, et la recette affichée dans le lot est la copie.
8. **Écarts de brassage** (I13) : portés par les `actual` des `PlannedStep`, jamais par la
   recette ni par le snapshot.

### Pourquoi le JSON plutôt que des tables par ligne

Dans les deux cas, tout est dans SQLite. Les tables auraient la forme `recipe_fermentable`,
`recipe_hop`, `recipe_misc`, `recipe_mash_step`… avec une ligne par ingrédient.

| Critère | JSON | Tables |
|---|---|---|
| Usage réel : lire ou copier une version entière | 1 requête, sérialisation serde directe | 6 à 8 jointures et une correspondance tables ↔ structures à écrire et à maintenir |
| Même format base / API / wasm / snapshot | Oui, le type Rust tel quel | Non : traduction à chaque frontière |
| Enums à variantes (usage du houblon, quantité de misc) | Natifs | Colonnes nullables et contraintes `CHECK` par variante |
| Immuabilité d'une version publiée | Une colonne jamais réécrite | À garantir sur une dizaine de tables liées |
| Snapshot du lot | Copie d'une colonne | Schéma dupliqué, ou du JSON quand même |
| Ajout d'un champ (M2, M6) | `#[serde(default)]`, sans migration | Migration SQL |
| Requête dans les ingrédients (« recettes avec du Citra ») | Filtre en Rust (quelques dizaines de recettes) ou `json_each` | SQL direct |
| Contrôle par la base (types, `NOT NULL`) | Aucun : reporté sur serde et les constructeurs de `brew-core`, à la lecture | Oui |
| Changement incompatible du format | Migration de données qui réécrit les documents (champ `schema`) | Migration SQL, plus lisible |
| Inspection à la main dans `sqlite3` | `json_extract` | Directe |

Les avantages des tables portent sur des requêtes que Brewlab ne fait pas. Le JSON colle à
l'usage : une recette figée, lue et copiée d'un bloc.

## Conséquences

- `brew-import` (M2) produit un `RecipeContent` ou des erreurs ; aucune autre crate ne lit
  du BeerXML ou du BeerJSON.
- L'API refuse toute modification d'une version `published` (`409`) ; l'éditeur (M6) crée une
  version `draft`.
- La copie de la recette dans le lot double une donnée déjà immuable : coût accepté (quelques
  Ko par lot) pour qu'un lot reste lisible même après une migration du format.
- La comparaison des lots (§9) lit les snapshots et les `actual`, jamais la version courante.
- sqlx ne vérifie à la compilation que la colonne, pas la structure du JSON : un test
  d'aller-retour de sérialisation sur les fixtures devient obligatoire (M2).
- Lecture tolérante (`serde(default)` pour tout champ ajouté) ; un renommage ou un changement
  de variante passe par une migration de données (règle 6).
- À reconsidérer, par une nouvelle ADR, si une fonction doit interroger en masse les
  ingrédients de toutes les recettes (gestion de stock, par exemple).
- Vérification : tests de `brew-domain` (une version `published` refuse toute modification) ;
  sérialisation aller-retour du contenu (M2, sur les fixtures) ; test d'API M3 (réimport =
  « déjà importée »).
