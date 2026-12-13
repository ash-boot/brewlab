# ADR-0017 — Formules de calcul et cibles déclarées pilotes

- **Statut** : Acceptée
- **Date** : 2026-12-06, révisée le 2026-12-13
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §4.2, §4.3, §5.1, §6, §17, I15, I28 ; ADR-0014, ADR-0016

## Contexte

Une recette importée contient des cibles **déclarées** par Brewfather (OG, IBU, couleur…).
Brewlab sait aussi les **calculer**. Le calcul sert à trois endroits :

- à l'import, pour repérer une recette mal lue ;
- dans l'éditeur (M6), pour concevoir une recette sans Brewfather ;
- au lot, pour les volumes, la frappe et les rendements.

Cette ADR fixe les formules, et dit quelle valeur pilote le lot.

Les formules ont été comparées aux fixtures :

| Calcul | Résultat |
|---|---|
| OG | Écart ≤ 0,0001 sur NEIPA et Blonde, conforme à l'arrondi sur APA ; Citra : +0,0016 |
| FG | Conforme sur les 3 exports Brewfather |
| ABV | Exact sur les 3 exports, si OG et FG sont d'abord arrondies à 3 décimales |
| Couleur | Écart ≤ 1 % sur les 3 exports ; Citra : −2 % |
| Volume pré-ébullition | Exact sur les 3 exports, avec 4 % de contraction |
| Eau d'empâtage | Exact : masse de grain × ratio + volume mort |
| Frappe | Citra : 73,5 °C sans cuve, pour 73,2 °C déclarés |
| IBU | **Non résolu** : Brewfather ne publie pas sa formule de hopstand |

Pour l'IBU, une piste existe : Tinseth ralenti par la température, + 10 % pour les pellets,
volume en fermenteur, densité pré-ébullition. Un facteur unique d'environ 0,2 donne alors les
trois IBU à ±15 %. Trois recettes ne suffisent pas à le prouver.

## Options étudiées

Pilotage du lot :

| Option | Pour | Contre |
|---|---|---|
| **A. Cibles déclarées** (I15) | Le lot suit la recette conçue par Fabien ; une formule imparfaite ne change rien | Deux valeurs à afficher |
| B. Valeurs calculées | Une seule valeur | Toute imprécision change le lot |

IBU du hopstand :

| Option | Pour | Contre |
|---|---|---|
| A. Compté nul | Simple | NEIPA : 0 pour 6,6 déclarés |
| B. Compté comme de l'ébullition | Simple | NEIPA : environ 26 pour 6,6 |
| **C. Tinseth corrigé par la température, calibré sur Brewfather** | L'écart avec Brewfather reste un signal utile | Relevés à faire dans Brewfather |
| D. Refroidissement modélisé (mIBU, SMPH) | Plus physique | Plus de paramètres ; écart permanent avec Brewfather |

## Décision

**Les cibles déclarées pilotent le lot. Le hopstand suit l'option C.**

### 1. Cibles et provenance

- OG, FG, ABV, IBU, couleur et efficacité du lot viennent de `DeclaredTargets`.
- Si une cible déclarée manque, la valeur calculée la remplace.
- `start_brewday` fige les cibles dans le lot (`targets_snapshot`). Chaque cible garde sa
  provenance : `declared` ou `calculated`.
- Une IBU calculée porte aussi l'état `calibrated` ou `uncalibrated`.
- Les volumes et la frappe sont toujours calculés.

### 2. Module `brew-domain::calc`

- Fonctions pures, sans horloge ni entrée-sortie. Le même code tourne au serveur et en wasm.
- Entrées et sorties typées par `brew-core`. Calcul interne en `f64`.
- Arrondi à l'affichage seulement.
- Un calcul impossible (volume nul, par exemple) renvoie une erreur typée `CalcError`, jamais
  `NaN` ni une valeur inventée.

### 3. Paramètres

Chaque calcul reçoit ses paramètres dans `CalcParams`. Ils viennent :

- à l'import, du fichier lui-même (bloc `EQUIPMENT`), pour juger la fidélité à Brewfather ;
- ailleurs, de l'`EquipmentProfile` choisi.

`EquipmentProfile` gagne un champ : `cooling_shrinkage` (contraction, 4 % par défaut).

### 4. Densités et alcool

| Calcul | Formule |
|---|---|
| OG | 1 + 385,7 × (E_empâtés × efficacité / V_ferm + E_ajoutés / (V_ferm + trub)) / 1 000 |
| FG | 1 + (OG − 1) × (1 − atténuation apparente de la levure) |
| ABV | (OG − FG) × 131,25 |
| Atténuation apparente | (OG − FG) / (OG − 1) |

La FG et l'ABV sont des estimations : l'atténuation réelle dépend du moût.

Termes de l'OG :

| Terme | Sens |
|---|---|
| E | Extrait potentiel en kg : somme des masse × rendement de chaque fermentable |
| Rendement | Part du fermentable transformable en extrait (`yield_pct`). Propre à chaque grain |
| Efficacité | Part de l'extrait des grains qui arrive en fermenteur. Propre à l'installation |
| E_empâtés | Types `Grain` et `Adjunct` |
| E_ajoutés | Types `Sugar`, `Extract` et `DryExtract`. Ils évitent l'empâtage et ses pertes |
| 385,7 | Points de densité pour 1 kg d'extrait dans 1 L (46,21 ppg) |

Le trub retire du moût sans changer sa densité. Les sucres se diluent donc dans tout le volume
après ébullition (V_ferm + trub). Pour les grains, l'efficacité compte déjà cette perte.

Exemple, NEIPA (22 L, efficacité 71,9 %) :

| Grain | Masse | Rendement | Extrait |
|---|---|---|---|
| Maris Otter | 4,5 kg | 81 % | 3,645 kg |
| Blé | 1,3 kg | 81 % | 1,053 kg |
| Flocons d'avoine | 0,7 kg | 85 % | 0,595 kg |
| **Total** | 6,5 kg | | **5,293 kg** |

OG = 1 + 385,7 × 5,293 × 0,719 / 22 / 1 000 = **1,0667**, comme dans le BeerJSON.

### 5. Couleur

| Étape | Formule |
|---|---|
| MCU | 8,3454 × Σ (masse en kg × couleur en °L) / (V_ferm + trub) en L |
| SRM (Morey) | 1,4922 × MCU^0,6859 |
| EBC | SRM × 1,97 |

La couleur des grains est stockée en EBC. Elle est convertie par °L = EBC / 1,97.

### 6. IBU

| Ajout | Formule |
|---|---|
| Ébullition | masse (g) × alpha (%) × 10 / volume (L) × utilisation × facteur de forme |
| Utilisation (Tinseth) | 1,65 × 0,000125^(densité − 1) × (1 − e^(−0,04 × minutes)) / 4,15 |
| Hopstand | Même calcul, réduit par un facteur de température k(T) |
| Premier moût | Comme une ébullition de durée totale ; convention à vérifier |
| Dry hop | 0 |

k(T) vaut 1 à 100 °C, par convention, et baisse avec la température. Deux formes sont possibles :

| Forme | Effet |
|---|---|
| k multiplie le résultat | Même réduction quelle que soit la durée |
| k ralentit l'extraction (0,04 devient 0,04 × k) | Les hopstands longs comptent davantage |

La calibration choisit la forme. Elle se fait dans cet ordre, une inconnue à la fois :

1. **Ébullition** : volume, densité de référence et facteur de forme (pellet ou cône).
2. **Hopstand** : forme et valeurs de k(T), température par défaut.

La température par défaut sert au calcul seul. Elle n'est jamais écrite dans la recette.
D'ici là, l'IBU calculée est marquée `uncalibrated`.

### 7. Volumes et eau

| Calcul | Formule |
|---|---|
| Après ébullition, à froid | V_ferm + trub |
| Pré-ébullition | (V_ferm + trub) / (1 − contraction) + évaporation × durée |
| Eau totale | Pré-ébullition + absorption × grain + volume mort |
| Rinçage | Eau totale − eau d'empâtage, au minimum 0 |

- Évaporation en L/h, durée en h, absorption en L/kg.
- **Trub** : moût laissé dans la bouilloire.
- **Volume mort** : liquide laissé dans la cuve d'empâtage, jamais récupéré.
- Chaque perte est comptée une seule fois.

### 8. Frappe

T_eau = T_palier + (0,41 / r) × (T_palier − T_grain)
+ m_cuve × c_cuve × (T_palier − T_cuve) / (V_eau × 4 186)

- V_eau : toute l'eau d'empâtage, volume mort compris, en L. r = V_eau / masse de grain, en L/kg.
- m_cuve en kg, c_cuve en J/(kg·K).
- T_cuve : température de la cuve avant l'eau. Par défaut, celle du grain. Cuve préchauffée
  au palier : le terme de cuve est nul.
- Sans masse de cuve dans le fichier importé, ce terme est aussi nul.
- La formule vaut pour la première infusion seulement.

### 9. Rendements mesurés

Extrait mesuré (kg) = volume (L) × SG × °P / 100. Volume et densité sont ramenés à 20 °C.
La conversion SG → °P est celle de `brew-core`.

| Rendement | Extrait mesuré | Divisé par |
|---|---|---|
| Empâtage | Avant ébullition | E_empâtés |
| Brassage | En fermenteur, moins la part des sucres ajoutés | E_empâtés |

Part des sucres ajoutés = E_ajoutés × V_ferm / (V_ferm + trub). Le rendement de brassage mesuré
se compare ainsi directement à l'efficacité du §4.

### 10. Tolérances

Les critères d'acceptation sont ceux de la spec (§6). L'écart calculé / déclaré est signalé,
sans bloquer, au-delà de : OG et FG ±0,003, IBU ±15 %, couleur ±20 %. Ces seuils mesurent la
fidélité à Brewfather, pas la précision d'un laboratoire.

### 11. Hors périmètre

La carbonatation aura son ADR en M6 (ADR-0026).

## Conséquences

**Relevés à faire par Fabien dans Brewfather**

Recette de test : un seul houblon pellet (10 % alpha, 50 g), 22 L, sans autre ajout.

| But | Relevé |
|---|---|
| Ébullition | IBU à 60 min et à 15 min |
| Facteur de forme | IBU à 60 min, houblon en cônes |
| Volume de référence | IBU à 60 min, pertes de trub portées à 5 L |
| Densité de référence | IBU à 60 min, masse de grain doublée |
| Hopstand, température | IBU pour 20 min : sans température, puis à 90, 80 et 70 °C |
| Hopstand, durée | IBU à 80 °C pour 10 et 40 min |
| Réglage | Température de hopstand par défaut |
| Contrôle | IBU par ligne de NEIPA, Blonde et APA |
| Sucres | OG avant et après 500 g de sucre, en export BeerJSON (4 décimales) |

- L'IBU reste `uncalibrated` sans ces relevés. Les autres calculs peuvent avancer.
- Aucune fixture ne contient de sucre. La formule des sucres reste une hypothèse jusqu'au relevé.
- Un `Adjunct` sucré (miel, fruits) est compté comme empâté : son OG sera sous-estimée.
- `Batch` gagne `targets_snapshot`, `EquipmentProfile` gagne `cooling_shrinkage`.
- Changer une formule modifie les instantanés `insta` : la revue le voit.

**Vérification (M2)**

- Un test par formule, et les tolérances sur les 4 fixtures.
- Frappe Citra : 73,2 ± 0,5 °C, sans cuve.
- Rendements : un jeu calculé à la main.
- Tests de propriétés :

| Calcul | Propriété |
|---|---|
| OG | Monte avec la masse, baisse avec le volume |
| FG | Reste entre 1 et l'OG |
| Couleur | Monte avec la couleur des grains |
| IBU | Monte avec l'alpha, la durée et la température du hopstand |
| Pré-ébullition | Monte avec la durée d'ébullition |
| Rinçage | Jamais négatif |
| Frappe | Baisse quand la cuve est plus chaude |
