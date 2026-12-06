# ADR-0017 — Formules de calcul et cibles déclarées pilotes

- **Statut** : Proposée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §4.2, §5.1, §6, §17, I15, I28 ; ADR-0014, ADR-0016

## Contexte

Brewlab affiche, à côté des cibles déclarées (I15), des valeurs calculées : à l'aperçu
d'import pour détecter un import infidèle, dans l'éditeur (M6) pour concevoir sans Brewfather,
et au lot (volumes, frappe, rendements). Le même code tourne au serveur et dans le navigateur
(wasm). Il faut fixer les formules, leurs constantes et ce qui pilote le lot.

Rétro-ingénierie sur les fixtures (script d'analyse, 2026-12-06) :

| Calcul | Hypothèse testée | Résultat |
|---|---|---|
| OG | Σ m × rendement × 385,7 × efficacité / volume en fermenteur | Brewfather : écart ≤ 0,0001 (APA, NEIPA, Blonde) ; Citra : +0,0016 |
| FG | 1 + (OG − 1) × (1 − atténuation) | NEIPA 1,0120, Blonde 1,0083, APA 1,0125 : conformes |
| Couleur | Morey sur le volume après ébullition (fermenteur + pertes trub) | APA 5,70 / 5,70 SRM ; NEIPA 4,26 / 4,30 ; Blonde 4,28 / 4,30 ; Citra −2 % |
| Volume pré-ébullition | (fermenteur + trub) / (1 − 4 %) + évaporation × durée | Exact sur les 3 exports Brewfather (contraction au refroidissement : 4 %) |
| Eau d'empâtage Brewfather | masse de grain × ratio + volume mort | Exact (ratio 2,7 ; NEIPA 3,0) |
| Frappe | Palmer, grain à 20 °C, sans cuve | Citra : 73,5 °C pour 73,2 °C déclarés |
| IBU, ébullition + hopstand | Tinseth sur 3 conventions de volume × 2 de densité | **Aucune combinaison** n'explique NEIPA, APA et Blonde ensemble |

La documentation Brewfather dit seulement qu'il applique à Tinseth « une correction
d'utilisation fonction de la température » pour le whirlpool, réglable (température par
défaut dans les réglages) ; la formule n'est pas publiée. Trois recettes ne suffisent pas à
la déduire : deux hopstands sans température (valeur par défaut inconnue) et un à 80 °C.

## Options étudiées

IBU du hopstand (le reste suit les méthodes du §6, confirmées ci-dessus) :

| Option | Pour | Contre |
|---|---|---|
| A. Tinseth, hopstand compté nul | Trivial | NEIPA : 0 pour 6,6 déclarés, hors ±15 % |
| B. Tinseth, hopstand compté comme ébullition | Trivial | NEIPA : ≈ 26 pour 6,6, quatre fois trop |
| **C. Tinseth × facteur de température k(T), constantes calibrées sur Brewfather** | Suit Brewfather, donc l'écart calculé / déclaré reste un signal utile | Calibration à faire sur des exports dédiés |
| D. mIBU ou SMPH (Hall) : refroidissement modélisé | Plus physique | Paramètres en plus (vitesse de refroidissement), ne colle pas à Brewfather : écarts permanents |

Pilotage du lot :

| Option | Pour | Contre |
|---|---|---|
| **Cibles déclarées pilotes, calculées affichées à côté** (I15) | La recette brassée est celle que Fabien a conçue ; une formule imparfaite n'a pas d'effet | Deux valeurs à afficher |
| Valeurs calculées pilotes | Une seule vérité | Toute imprécision (hopstand) change le lot |

## Décision

**Option C ; les cibles déclarées pilotent le lot.**

1. **Pilotage** : OG, FG, ABV, IBU, couleur et rendement du lot viennent de
   `DeclaredTargets`. Une cible déclarée absente est remplacée par la calculée, signalée
   « calculée ». Les volumes (pré-ébullition, rinçage) et la frappe sont toujours calculés
   (§5.1 : le rinçage n'est jamais lu).
2. **Module** : `brew-domain::calc`, fonctions pures sur `f64`, entrées et sorties typées par
   les newtypes de `brew-core`, sans horloge ni I/O ; compilé tel quel en wasm (M6). Arrondi à
   l'affichage seulement.
3. **Paramètres explicites** : chaque calcul reçoit une structure `CalcParams` (efficacité,
   pertes trub, évaporation, volume mort, absorption, contraction, cuve). Deux sources :
   - aperçu d'import : la recette et le bloc `EQUIPMENT` du fichier, pour juger la fidélité
     de l'import à ce que Brewfather a calculé (ADR-0016 ne change pas : ce bloc ne devient
     jamais un `EquipmentProfile`) ;
   - fiche recette, éditeur, lot : l'`EquipmentProfile` choisi.
4. **Formules** :

   | Calcul | Formule |
   |---|---|
   | OG | 1 + Σ (m_kg × rendement × 385,7 × efficacité) / V_fermenteur / 1 000 (385,7 = 46,21 ppg en L·pt/kg) |
   | FG | 1 + (OG − 1) × (1 − atténuation de la levure) |
   | ABV | (OG − FG) × 131,25 |
   | Couleur | Morey : SRM = 1,4922 × MCU^0,6859, MCU sur V_après = V_fermenteur + trub ; EBC = SRM × 1,97 |
   | IBU, ébullition | Tinseth ; volume et densité de référence fixés par la calibration (règle 5) |
   | IBU, hopstand | Tinseth(t) × k(T), k(100 °C) = 1, décroissante ; forme de départ : rapport d'Arrhenius (Malowicki) ; température absente → `default_hopstand_temp` (paramètre, calcul seul, jamais écrit dans la recette) |
   | IBU, premier moût / dry hop | Premier moût : ébullition de la durée totale (aucune fixture n'en contient) ; dry hop : 0 |
   | Pré-ébullition | (V_fermenteur + trub) / (1 − contraction) + évaporation × durée |
   | Eau totale / rinçage | Pré-ébullition + absorption × grain + volume mort ; rinçage = totale − empâtage |
   | Frappe | Palmer : T_w = (0,41 / r)(T_palier − T_grain) + T_palier, r en L/kg ; puis + m_cuve × c_cuve × (T_palier − T_grain) / (V_eau × 4 186) |
   | Rendements | Extrait mesuré (V × SG × °P / 100) ÷ extrait potentiel Σ m × rendement |
   | Atténuation apparente | (OG − FG) / (OG − 1) |
   | Carbonatation | Ajustement polynomial de la table Zahm & Nagel, pression d'équilibre f(T, vol. CO₂) |

5. **Calibration IBU** : la référence est l'IBU par ligne affichée par Brewfather sur des
   variantes d'une recette de test (voir Conséquences). Elle fixe : volume et densité de
   référence de Tinseth, k(T), `default_hopstand_temp`. Constantes nommées, sourcées en
   commentaire, figées par des tests sur les fixtures.
6. **Tolérances** : celles du §6, testées sur les fixtures. Écart affiché calculé vs déclaré
   (non bloquant) : OG ±0,003, FG ±0,003, IBU ±15 %, couleur ±20 %.
7. **Modèle** : `EquipmentProfile` gagne `cooling_shrinkage` (défaut 4 %), requis par la
   formule de pré-ébullition. Champ ajouté avec `serde(default)` (ADR-0014).

## Conséquences

- Fabien fournit, avant le code de l'IBU, l'IBU par ligne affichée dans Brewfather pour :
  NEIPA, Blonde, APA telles quelles ; une recette de test à un seul houblon (10 % α, 50 g,
  22 L) en ébullition 60 et 15 min, puis en hopstand 20 min sans température, à 90, 80 et
  70 °C, et à 80 °C pendant 10 et 40 min ; la température de whirlpool par défaut de ses
  réglages. Sans ces valeurs, l'IBU calculée reste marquée « non calibrée » et le critère
  ±15 % du hopstand n'est pas vérifiable en M2.
- Une formule imparfaite n'a pas d'effet sur le brassage (cibles déclarées) : seul l'écart
  affiché en souffre.
- Le calcul est un contrat : changer une formule ou une constante modifie les instantanés
  `insta` d'import, ce qui le rend visible en revue.
- Corrections de la spec : formule de la FG (§6), contraction au refroidissement dans le
  profil d'équipement (§4.2), points ouverts du §17 sur l'IBU, l'absorption et le volume mort.
- L'absorption du grain n'est pas déduite de Brewfather : c'est un paramètre du profil
  d'équipement de Fabien, comparé ensuite aux volumes mesurés (rendements, §9).
- Vérification (M2) : tests unitaires par formule ; tests des tolérances sur les 4 fixtures ;
  frappe Citra 73,2 ± 0,5 °C ; rendements sur un jeu calculé à la main. Carbonatation : M6.
