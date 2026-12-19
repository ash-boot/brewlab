# Brewlab — Spécification

> Statut : **v1.3 — validée par Fabien** (2026-12-13). v1.2, recentrage : la fermentation est
> observée, plus régulée ; Brewlab remplace Brewfather (phase 1), puis pilote le HERMS (phase 2).
> v1.3 : mise en fût au passage en garde, densité stable précisée, saisies tardives, M5 découpé.
>
> Sources : `docs/analyse-migration.md` (« l'analyse »), `legacy/`, interviews.
> **[DÉCIDÉ]** = repris de l'analyse sans rediscussion ; **Ix** = décision d'interview (§2) ;
> **[À VÉRIFIER — Mx]** = hypothèse à confirmer au jalon indiqué.
>
> Documents compagnons : `docs/design-system.md` (v31), `docs/protocol.md` (contrat MQTT, §11.3),
> `docs/safety/` (phase 2).

---

## 0. Conventions

- **Unités canoniques** (stockage, calculs, protocole) : SG, °C, bar, L, kg (fermentables),
  g (houblons, sels, misc solides), mL (liquides), min, EBC, IBU, mg/L, volumes de CO₂.
  Newtypes Rust dans `brew-core`. Aucune colonne « unité » en base ; °P, °F, psi, gal, SRM
  sont des conversions d'affichage. Les pressions sont **relatives** (manomètre).
- **Temps** : UTC en base, affichage Europe/Paris. Durées métier relatives (jours depuis
  l'ensemencement, minutes depuis le début d'étape).
- **Identifiants** : UUIDv7 générés par le client à toute création (clé d'idempotence).
  Exception : les étapes du plan ont un UUIDv5 dérivé du lot et de leur clé, pour que serveur
  et PWA calculent les mêmes (`docs/design/brew-domain-plan.md`).
- **Vocabulaire** : *lot* = `Batch` ; *plan* = les `PlannedStep` d'un lot ; *plan de
  fermentation* = `FermentationPlan`.

---

## 1. Périmètre

### 1.1 Phase 1 — remplacer Brewfather (M0–M6)

1. **Recettes** : import Brewfather (BeerXML + BeerJSON appariés) et BeerXML générique ;
   éditeur ; catalogue d'ingrédients ; versions immuables une fois brassées.
2. **Calculs** : OG, FG, ABV, IBU, couleur, volumes, frappe, rendements, carbonatation.
3. **Lots** de `planned` à `terminé` (ou `abandonné`) : plan de brassage, checklist avec décomptes côté serveur,
   mesures, notes, prévu vs réalisé.
4. **Suivi de fermentation automatisé** : iSpindel + sonde dans le doigt de gant du Brewbuilt
   X3, plan de fermentation guidé, alarmes d'écart (§8).
5. **Eau** : profil d'eau et minéraux saisis et tracés, sans calcul.
6. **Comparaison des lots** d'une même recette (§9).
7. PWA installable (iPhone + PC), hors ligne en ajout seul, temps réel SSE, Web Push,
   `/metrics` pour Prometheus. Interface adaptative iPhone / PC (§14).

### 1.2 Phase 2 — HERMS (M7–M9)

Topologie, analyse de risques, schéma de puissance, simulation, firmware de régulation (§10).

### 1.3 Hors périmètre

| Exclu | Raison / moment |
|---|---|
| Régulation de la fermentation | STC-1000 + groupe glycol, autonomes (I25) |
| Pilotage ou surveillance du frigo | Sert uniquement à carbonater en fût (I26) |
| Calculs d'eau (profil résultant, pH, ajouts automatiques) | Après la phase 1 (I28) |
| Reprise de l'historique des lots Brewfather, API Brewfather | I27 |
| Gestion du stock | Futur ; `ingredient_ref` le permet |
| Export BeerXML/BeerJSON | Trait prévu dans `brew-import`, implémenté plus tard |
| Pilotage de la vanne de spunding | Pression mesurée seulement (I8) |
| Pilotage de la B40 | Décidé avec la topologie HERMS (M7) |
| ntfy, e-mail, SMS | Web Push seul (I11) |
| OTA, secure boot, chiffrement flash | Flash USB manuel |
| Zigbee / 802.15.4 | Projet séparé (coexistence Wi-Fi impossible dans esp-radio) |
| Multi-utilisateur, exposition publique | Mono-utilisateur, VPN |
| Correction alcool du réfractomètre | Le type de source existe, la correction est future |

---

## 2. Décisions d'interview

| # | Sujet | Décision |
|---|---|---|
| I1 | Rôles | Claude Code écrit tout le code ; Fabien est architecte et valideur |
| I2 | Import Brewfather | BeerXML = source principale ; le BeerJSON n'apporte que le profil d'eau source et, s'il en a plus, les étapes de fermentation. Les deux fichiers bruts sont conservés |
| I3 | Dry hop Brewfather | La valeur est le **jour d'ajout** compté depuis l'ensemencement |
| I4 | MCU | ESP32-C6 (nœud capteur, contrôleur HERMS) |
| I8 | Pression | Mesurée seulement (télémétrie + seuil d'alarme), si un capteur est installé |
| I9 | HERMS | Topologie décidée en M7 |
| I10 | Auth | Mot de passe local et cookie de session propre ; OIDC face à Authentik avant M7 (ADR-0018) |
| I11 | Notifications | Web Push seul |
| I12 | Télémétrie | Brut conservé indéfiniment pour ce qui est rattaché à un lot ; sinon brut 30 j puis agrégats 5 min |
| I13 | Écarts brewday | Valeurs réelles portées par le `PlannedStep` ; la version de recette reste immuable |
| I14 | Hors ligne | File d'envoi limitée aux ajouts (mesures, notes, événements, exécution d'étapes) |
| I15 | Cibles | Les valeurs **déclarées** par la recette pilotent le lot ; les calculées sont affichées à côté |
| I16 | Frontend | Leptos CSR |
| I19 | iSpindel | Angle brut stocké, SG recalculée par Brewlab avec une calibration datée |
| I21 | Réimport | Même nom normalisé → « nouvelle version de X » ; hash identique → « déjà importée » |
| I23 | Retour de statut | Annulation de la dernière transition seulement, journalisée |
| I24 | « Densité stable » | Moyenne glissante 6 h, max − min ≤ 0,001 sur 48 h, avec assez de points et une baisse suffisante depuis l'OG (§8.1) ; paramétrable par segment |
| I25 | Fermentation | Brewbuilt X3 refroidi par un Jointech G20, régulé par un STC-1000 hors Brewlab. Brewlab observe et guide ; **aucun actionneur de fermentation** |
| I26 | Frigo | Carbonatation en fût uniquement ; ni piloté ni surveillé |
| I27 | Remplacer Brewfather | Éditeur, catalogue, carbonatation ; pas de reprise d'historique |
| I28 | Eau | Profil et minéraux saisis et tracés ; aucun calcul en phase 1 |
| I29 | Comparaison | Lots d'une même recette comparés : rendements, températures, durées, densités, écarts |
| I30 | Étapes de fermentation | Le serveur détecte la condition et notifie ; Fabien règle le STC-1000 et confirme ; le plan n'avance qu'à la confirmation |
| I31 | Plateformes | iPhone (web app installée, iOS ≥ 18.4) ; PC : Firefox et Brave |
| I32 | Mise en page | Adaptative selon la largeur de fenêtre (classes Material 3), interaction selon le pointeur |
| I33 | Supervision | Principes ISA-101 (affichage normal neutre, couleur réservée à l'anormal) et gestion des alarmes ISA-18.2 (priorité par conséquence et délai, rationalisation) |
| I34 | Mise en fût | Au passage en garde : la bière quitte le fermenteur, carbonate en fût au frigo, puis garde en fût |

Les numéros I5–I7, I17, I18, I20 et I22 (régulation de la fermentation) sont caducs.

---

## 3. Architecture

### 3.1 Vue d'ensemble

```
 iPhone / PC (PWA Leptos, wasm)                      Prometheus
        │  HTTPS (Traefik interne)  ▲ SSE   ▲ Web Push      │ /metrics
        ▼                           │       │               │
 ┌──────────────────────── brew-server (axum) ─────────────────────────┐
 │ http │ sse │ push │ mqtt │ scheduler │ sqlx/SQLite                  │
 │        brew-domain (règles, machine à états, calculs, suivi)        │
 └───────────────────────────────┬─────────────────────────────────────┘
                                 │ MQTT TLS (Mosquitto, ACL par appareil)
              ┌──────────────────┼────────────────────┐
              ▼                  ▼                    ▼
        sensor-node         iSpindel           herms-controller (phase 2)
   (ESP32-C6, DS18B20
    doigt de gant X3)
```

- **Phase 1** : les appareils ne font que publier ; le serveur évalue le suivi.
- **Phase 2** : la régulation et les sécurités du HERMS tournent sur le contrôleur, qui ne
  reçoit du serveur que des consignes et des programmes (ADR-0002 [DÉCIDÉ]).

### 3.2 Crates

| Crate | Cible | Responsabilité | Phase |
|---|---|---|---|
| `brew-core` | `no_std` | Unités, conversions, détection de défaut de sonde ; en phase 2 : PID, exécuteur de programme, bornes de sécurité (`safety/`) | 1, 2 |
| `brew-proto` | `no_std` (+ `std`) | Messages MQTT, topics, `PROTOCOL_VERSION`, golden files | 1 |
| `brew-domain` | `std`, pur | Recettes, catalogue, lots, machine à états, plan, calculs, suivi de fermentation, comparaison | 1 |
| `brew-import` | `std` | Adapters BeerXML / BeerJSON, appariement, avertissements ; trait d'export | 1 |
| `brew-server` | `std` | axum, sqlx, rumqttc, ordonnanceur, Web Push, authentification, `/metrics` | 1 |
| `brew-web` | wasm32 | Leptos CSR, file hors ligne IndexedDB, uPlot | 1 |
| `brew-cli` | `std` | Import, calculs, provisioning d'appareil, entrées Mosquitto (jamais de flash) | 1 |
| `firmware/sensor-node` | `no_std` | Lecture des sondes, publication MQTT (§8.4) | 1 |
| `brew-sim` | `std` | Modèles thermiques HLT + maische, boucle fermée avec l'exécuteur de `brew-core` | 2 |
| `firmware/herms-controller` | `no_std` | Régulation et sécurités HERMS | 2 |

Règle (hexagonale) : `brew-server` n'est qu'un ensemble d'adapters. Toute décision (« cette
transition est-elle permise ? », « cette condition est-elle atteinte ? ») est une fonction pure
de `brew-domain` ou `brew-core`, testable sans base ni réseau. L'`architecture-reviewer`
vérifie cette règle.

### 3.3 Déploiement

- `deploy/docker-compose.yml` : `brew-server` (sert aussi la PWA) + `mosquitto`. SQLite (WAL)
  sur un volume, sauvegarde `sqlite3 .backup` planifiée hors application.
- Traefik interne `brewlab.internal.danrez.fr` ; aucun routeur externe.
- Secrets montés en fichiers : clés VAPID, certificats MQTT ; client OIDC à partir de M7.
- Mosquitto : TLS, `password_file` + `acl_file` générés par `brew-cli device add`.

---

## 4. Modèle de données

Principes [DÉCIDÉ] : immutabilité de ce qui a été brassé ; prévu vs réalisé partout ;
traçabilité (source, instrument, calibration, versions logicielles) ; UUIDv7 ; UTC.

### 4.1 Recettes et catalogue

```
Recipe (id, name, normalized_name, style)
  └─ RecipeVersion (id, recipe_id, number, state: draft|published, created_at,
                    content: RecipeContent, declared: DeclaredTargets,
                    origin: Import(ImportOrigin) | Manual | CopyOf(version_id))
ImportOrigin (format, raw, sha256, raw_complement?, sha256_complement?,
              source_tool: Brewfather|Generic, parser_version, warnings[])
Ingredient (id, kind: Fermentable|Hop|Yeast|Misc, name, properties, origin: Import|Manual,
            archived)
WaterProfile (id, name, ions mg/L {Ca, Mg, Na, Cl, SO4, HCO3}, ph?, measured_at?,
              origin: BeerJson|Analysis|Manual)
```

- `RecipeContent` : fermentables, houblons, levures, misc, eau source (`WaterProfile`),
  empâtage, ébullition, fermentation, carbonatation cible (vol. CO₂), notes.
- **Lignes autoportantes** : chaque ligne copie les propriétés de calcul de l'ingrédient
  (couleur, rendement, alpha, forme, atténuation…) et garde un `ingredient_ref` optionnel.
  Modifier le catalogue ne change aucune recette existante.
- Houblon : `use: Boil{min} | FirstWort | Hopstand{min, temp_c?} | DryHop(DayOfAddition(j) |
  ContactTime(j))` ; la sémantique source est conservée, convertie à la matérialisation du plan.
- Misc : `kind: WaterAgent(SaltOrAcid) | Fining | Nutrient | Spice | Other`,
  `amount: Mass | Volume | Count`, `use: Mash | Sparge | Boil{min} | Flameout | Hopstand |
  Primary | Secondary | Bottling`.
- `SaltOrAcid` : gypse, CaCl₂, sel d'Epsom, bicarbonate, craie, NaCl, acide lactique,
  acide phosphorique (avec concentration), malt acide, `Unknown{name}` (avertissement).
- Seul un `draft` se modifie. Un lot ne référence qu'une version `published`, figée.

### 4.2 Matériel et capteurs

| Entité | Champs clés |
|---|---|
| `EquipmentProfile` | nom, rendement prévu, évaporation (L/h), pertes (trub, volume mort), absorption du grain (L/kg), contraction au refroidissement (défaut 4 %), masse et capacité thermique de la cuve d'empâtage, `version` |
| `Vessel` | nom, type (fermenteur, HLT, cuve d'empâtage, bouilloire), volume, pression max |
| `Device` | `device_id`, type (`sensor-node`, `herms`), révision de carte, firmware (version, commit), `protocol_version`, `last_seen` |
| `Sensor` | type (`temp_doigt_de_gant`, `pression`, `ispindel`…), appareil ou identifiant iSpindel |
| `SensorAssignment` | capteur ↔ cuve ↔ lot, `valid_from`, `valid_to` (rattache la télémétrie à un lot) |
| `SensorCalibration` | capteur, date, `Offset` \| `Polynomial{coeffs}` (iSpindel angle→SG) \| `TwoPoint`, points de référence |

### 4.3 Lot

```
Batch (id, name, status, recipe_version_id,
       recipe_snapshot, equipment_snapshot, water_snapshot,   -- copies figées
       targets_snapshot,   -- cibles figées, avec provenance : declared | calculated (ADR-0017)
       fermenter_id?, pitched_at?, packaged_at?, abandoned_at?, abandon_reason?,
       software: {server_version, firmware: [{device_id, version, commit, protocol}]})
PlannedStep (id, batch_id, parent_id?, group, kind, order, label,
             planned: StepTargets,       -- issu de la recette, jamais modifié
             actual:  StepActuals)       -- saisi : ingrédient, quantité, température, durée
StepEvent (id, step_id, kind: Started|Paused|Resumed|Ended|Checked|Unchecked,
           client_ts, received_at)       -- ajout seul
Measurement (id, batch_id, kind, value, measured_at, source, sensor_id?, calibration_id?,
             step_id? | phase?, deleted_at?)
Telemetry (sensor_id, ts, value, raw?)
FermentationPlan (batch_id, version, segments[], current, current_since, origin: generated|edited)
BatchEvent (id, batch_id, kind, occurred_at, notes, origin: user|system,
            evidence?)                 -- décision automatique : valeurs, calibration, condition
Note (id, batch_id, kind: General|Tasting, step_id? | phase?, occurred_at, content)
Correction (id, entity, entity_id, field, old, new, at, reason?)
Alarm (id, batch_id?, sensor_id?, code, priority, raised_at, cleared_at?, acked_at?,
       shelved_until?)
PushSubscription (id, endpoint, keys, created_at, last_ok_at?)
```

- Mesures : `kind` ∈ `Gravity, Temperature, Ph, Pressure, Volume, Mass` ; `source` ∈
  `Manual, Hydrometer, Refractometer, ISpindel, Sensor`.
- Écarts (I13) : remplacer Citra par Mosaic = renseigner `actual` du `PlannedStep` ; la recette
  n'est pas touchée. Les minéraux réellement ajoutés sont des `actual` des étapes d'eau.
- Suppression logique (`deleted_at`) + `Correction`, jamais physique. Une mesure ne se modifie
  pas : on la supprime avec un motif et on en saisit une autre.
- Un capteur n'est affecté qu'à un lot à la fois : fenêtres `SensorAssignment` sans
  chevauchement, garanti par la base.
- Notes de dégustation : `Note` de `kind = Tasting`, texte libre, possibles dans tout statut
  (dont `terminé`) ; pas de critères ni de score structurés en phase 1.
- La télémétrie n'est jamais recopiée en mesure ; un point peut être **épinglé** comme mesure
  (ex. OG lue à l'iSpindel).

---

## 5. Recettes

### 5.1 Import

1. `POST /imports` (multipart : `principal`, `complement?`). Détection : BeerXML Brewfather si
   `<BREWER>Brewfather</BREWER>` ou éléments `BF_*`, sinon générique ; BeerJSON par la clé
   `beerjson`. Plusieurs `RECIPE` → une proposition par recette.
2. Aperçu : contenu, cibles déclarées et calculées, avertissements, rapprochement. Rien n'est
   écrit hors `import_draft` (TTL 24 h).
3. `POST /imports/{id}/commit { recipe_id? }` crée la version (`published`) et propose
   d'ajouter au catalogue les ingrédients inconnus.

**Appariement (I2)** : même nom normalisé **et** mêmes fermentables (à 1 g près), sinon refus.
Le BeerJSON n'apporte que `water_additions[0]` (eau source) et `fermentation_steps` s'il en a
plus que le BeerXML. Divergences sur un champ commun : avertissement non bloquant. Raison : le
BeerJSON Brewfather perd le hopstand (compté en ébullition), la destination des sels de
rinçage, l'IBU, l'équipement, les températures de levure et le volume d'empâtage.

**Rapprochement (I21)** : `sha256` identique → « déjà importée » ; sinon nom normalisé
(minuscules, sans accents ni ponctuation) identique → « nouvelle version de X » par défaut.
Un changement de parser ne modifie jamais une version existante (`brew-cli reparse --diff`).

**Correspondances et pièges** (vérifiés sur `fixtures/recipes/`) :

| Source | Règle |
|---|---|
| `HOP/USE=Boil` / `First Wort` | `Boil{min}` / `FirstWort` |
| `HOP/USE=Aroma` ou `Whirlpool`, `TEMPERATURE`/`HOP_TEMP` | `Hopstand{min, temp_c?}` ; température absente → `None`, saisie au démarrage du lot (jamais extraite des `NOTES`) |
| `HOP/USE=Dry Hop`, `TIME` (min) | Brewfather : `DayOfAddition(TIME/1440)` (I3) ; générique : `ContactTime(TIME/1440)` |
| `MISC/TYPE=Water Agent` | `WaterAgent`, `use=Sparge` si `USE=Sparge`, sinon `Mash` |
| `MISC` autre | Table `USE` de la SPEC legacy §5.6 |
| `MASH_STEP[0]/INFUSE_AMOUNT`, `INFUSE_TEMP` | Volume d'empâtage et frappe déclarés ; `MASH/GRAIN_TEMP` remplace 20 °C dans le calcul |
| `PRIMARY_*`, `SECONDARY_*`, `TERTIARY_*` | Étapes de fermentation (durées nulles ignorées). `AGE` et `AGE_TEMP` (garde après embouteillage) : ignorés avec avertissement. Le bloc `FERMENTATION_STEP` n'existe dans aucun export Brewfather |
| `EQUIPMENT` | Conservé dans `ImportOrigin`, jamais utilisé comme `EquipmentProfile` |
| `YEAST/MIN_TEMPERATURE` | Cible d'ensemencement (absente → aucune) |
| `CARBONATION` | Carbonatation cible |
| Nombres suffixés (`7.22 %`, `1.067 SG`) | Lire le nombre en tête, valider l'unité |
| Couleur fermentable | °L, sauf `DISPLAY_COLOR` présent (son unité fait foi) |
| `EST_COLOR` sans unité | Unité des `DISPLAY_COLOR` du fichier, sinon SRM ; avertissement |
| `AMOUNT_IS_WEIGHT=false` avec `DISPLAY_AMOUNT="0.5 items"` | L'unité de `DISPLAY_AMOUNT` fait foi (g, ml, items, pkg) |
| Encodage ISO-8859-1, entités, `&#13;` | Décodage selon le prologue, fins de ligne normalisées |
| Volume de rinçage | Toujours calculé, jamais lu |

### 5.2 Éditeur

- Créer une recette, ou une nouvelle version (`draft`) à partir de n'importe quelle version.
- Ajout de lignes depuis le catalogue (propriétés copiées, modifiables sur la ligne) ou en
  saisie libre.
- Calculs du §6 recalculés à chaque modification, côté client (même code wasm que le serveur).
- Mise à l'échelle sur un `EquipmentProfile` et un volume cible [PROPOSÉ, à confirmer en M6] :

  | Change | Ne change pas |
  |---|---|
  | Grains : selon le volume et l'efficacité | Durées, températures, jours de dry hop |
  | Sucres, houblons, levures, divers, sels : selon le volume | Alpha, rendement, couleur, atténuation |
  | Volumes d'eau : recalculés (§6) | Cibles déclarées : OG, FG, couleur, IBU |

- `publish` fige la version. En ligne uniquement (hors file hors ligne).

### 5.3 Catalogue

Fermentables (couleur, rendement, type), houblons (alpha, forme), levures (atténuation, plage
de température), misc. Alimenté par les imports (proposition au commit) et la saisie manuelle ;
import d'un fichier d'ingrédients BeerXML possible. Archivage, jamais de suppression d'un
ingrédient référencé.

Ingrédient connu mais valeurs différentes à l'import (alpha d'une nouvelle récolte) : la recette
garde ses valeurs, l'aperçu signale l'écart, le catalogue ne change que si Fabien le demande.

---

## 6. Calculs (`brew-domain::calc`)

Formules complètes, unités et conventions : ADR-0017.

| Calcul | Méthode | Critère d'acceptation |
|---|---|---|
| OG | 1 + 385,7 × (extrait des grains × efficacité / fermenteur + extrait des sucres / (fermenteur + trub)) / 1 000 ; extrait = masse × rendement de chaque fermentable | ±0,002 de l'OG déclarée des fixtures |
| FG | 1 + (OG − 1) × (1 − atténuation apparente) | ±0,003 |
| ABV | `(OG − FG) × 131,25` | ±0,1 % |
| IBU | Tinseth ; hopstand : Tinseth corrigé par la température, calibré sur Brewfather ; marquée « non calibrée » avant calibration | ±15 % |
| Couleur | Morey sur le volume après ébullition, en EBC | ±5 % |
| Volumes | Pré-ébullition = (fermenteur + trub) / (1 − contraction) + évaporation × durée ; rinçage = eau totale − empâtage, au minimum 0 ; pertes : `EquipmentProfile` | Exact sur les exports Brewfather |
| Frappe | Palmer, puis correction par la capacité thermique et la température initiale de la cuve ; première infusion seulement | Citra, sans cuve : ±0,5 °C de 73,2 °C |
| Rendement d'empâtage / de brassage | Extrait mesuré (V × SG × °P / 100, pré-ébullition / fermenteur, sucres ajoutés déduits) ÷ extrait potentiel des grains | Exact sur un jeu de test calculé à la main |
| Atténuation apparente | (OG − FG) / (OG − 1) | Exact |
| Carbonatation | Pression d'équilibre f(température, vol. CO₂), ajustement de la table Zahm & Nagel ; sert au fût et à la soupape de spunding du X3 (ADR-0026, M6) | ±0,1 bar de la table |

Les critères ci-dessus testent le code sur les fixtures. L'écart ci-dessous est un signal pour
l'utilisateur, plus large car une recette importée peut venir d'un autre outil.

Écart calculé vs déclaré (non bloquant) : OG ±0,003, FG ±0,003, IBU ±15 %, couleur ±20 %,
affiché à l'aperçu d'import et sur la fiche recette.

---

## 7. Lot

### 7.1 Machine à états

```
planned ─start_brewday─▶ brewday ─start_fermentation─▶ fermentation ─start_conditioning─▶ garde ─finish─▶ terminé
   └──────────────────── abandon (toute phase non terminale) ──────────────────────────────────────▶ abandonné
```

| Transition | Préconditions | Effets |
|---|---|---|
| `start_brewday` | recette publiée, `EquipmentProfile` choisi | snapshots, matérialisation du plan, versions logicielles |
| `start_fermentation` | — | `pitched_at` = coche « Ensemencement » sinon maintenant ; `FermentationPlan` généré ; propose de démarrer le suivi (§8) |
| `start_conditioning` | — | mise en fût (I34) : `packaged_at` ; suivi de fermentation arrêté ; alarmes du lot closes ; capteurs et fermenteur libérés ; pression de carbonatation affichée pour la température du fût |
| `finish` | — | lot archivé ; la date est dans l'historique des transitions |
| `abandon` | motif non vide ; statut non terminal | `abandoned_at`, `abandon_reason` ; suivi de fermentation arrêté ; alarmes du lot closes ; affectations de capteurs et fermenteur libérés ; décomptes annulés |
| `undo_last` (I23) | dernière transition seulement, un seul niveau ; annuler `start_brewday` est refusé si le lot a des données de brassage (on l'abandonne) | état restauré, `Correction`. Après un `abandon` ou un `start_conditioning`, le suivi n'est pas relancé : il est proposé, comme après `start_fermentation` |

- Le statut ne change **que** par ces transitions.
- Plusieurs lots actifs possibles ; un fermenteur ne porte qu'un lot à la fois.
- `abandonné` garde tout l'historique (mesures, courbes, notes) : un brassin raté s'analyse.
  Les notes restent possibles ; les mesures et les étapes sont figées. Même règle pour
  `terminé` : une saisie oubliée passe par `undo_last` de `finish`.
- **Saisie tardive** : une saisie hors ligne arrivée après la clôture (`terminé`, `abandonné`)
  est acceptée si son horodatage précède la clôture. Sinon `409` : l'app propose de la
  supprimer, ou d'annuler la clôture puis de la renvoyer.
- `planned` n'accepte ni mesure ni événement d'étape (l'analyse d'eau va dans le profil
  d'eau) : un lot `planned` ne contient jamais de données de brassage.
- **Suppression d'un lot** : définitive, autorisée seulement en `planned` (aucune donnée de
  brassage). Au-delà, on abandonne le lot.

### 7.2 Plan

- Groupes et ordre de la SPEC legacy §5.5/§5.6 (Eau, Empâtage, Pré-ébullition, Ébullition,
  Hopstand, Post-ébullition) + **Fermentation** (ajouts, dry hops datés, changements d'étape).
- Le groupe Eau liste le profil source et chaque minéral prévu ; les quantités réelles vont
  dans `actual`.
- Le plan contient les **mesures nécessaires à la comparaison** (§9) : volume et densité
  pré-ébullition, volume fin d'ébullition, OG et volume en fermenteur, températures réelles
  des paliers et de la frappe, température d'ensemencement, FG, volume conditionné.
- Chaque étape a un UUID stable, dérivé du lot et de sa clé (§0).
- Dry hops : `DayOfAddition(d)` → « J+d » ; `ContactTime(c)` → « J+(fin de primaire − c) »,
  marqué « interprété, à confirmer ».
- Notes de groupe : `Note` avec `phase`.

### 7.3 Exécution des étapes

- L'état d'une étape (`idle`, `running`, `paused`, `ended`, `checked`) est **dérivé** de ses
  `StepEvent` ordonnés par `client_ts`, par une fonction pure partagée serveur / wasm.
- Décompte = durée prévue − Σ intervalles actifs. Coche et décompte sont indépendants.
- Une étape terminée par erreur se reprend (`Resumed` après `Ended`) ; l'intervalle entre les
  deux n'est pas compté (ADR-0015).
- L'ordonnanceur envoie un Web Push à l'échéance (et à t − 60 s si l'étape dure > 5 min).
- `received_at − client_ts > 5 min` pour un événement émis en ligne → avertissement ;
  l'horodatage client est conservé. `client_ts` en avance de plus de 5 min sur `received_at` :
  même avertissement, en ligne ou non.

---

## 8. Suivi de fermentation

La température est tenue par le STC-1000 et le G20, sans Brewlab (I25). Brewlab mesure,
compare au plan et prévient. Une panne de Brewlab ne fait perdre que des notifications.

### 8.1 Plan de fermentation

```
Segment { name, setpoint, exit: Duration(d) | GravityBelow(sg)
          | GravityStable{window_h: 48, delta: 0.001, smoothing_h: 6,
                          min_coverage: 0.8, max_gap_h: 2, min_drop: 0.5} | Manual,
          exit_timeout?, pressure_alarm_bar? }
```

- Généré depuis les étapes de fermentation de la recette (un segment par étape, sortie
  `Duration` ; `GravityStable` pour le premier si la recette n'impose pas de durée). Sans étape :
  un segment « Primaire » à la température d'ensemencement prévue, sortie `GravityStable`.
- Modifiable à tout moment, segments futurs seulement (nouvelle version, `BatchEvent`). Une
  rampe s'écrit comme une suite de paliers.
- Démarrage : à `start_fermentation`, sheet « Démarrer le suivi » (segments, capteurs à
  rattacher au lot).
- Les conditions sont évaluées par le serveur (fonction pure de `brew-domain`) à chaque point.
  iSpindel muet > 2 h : la condition de densité n'est pas évaluée, le segment continue.
- **Densité stable** : toutes ces conditions sont requises.

  | Condition | Raison |
  |---|---|
  | max − min ≤ 0,001 sur 48 h, après moyenne glissante de 6 h | Définition (I24) |
  | Au moins 80 % des heures de la fenêtre ont un point | Pas de conclusion sur des données trop rares |
  | Aucun trou de plus de 2 h ; sinon la fenêtre repart après le trou | La densité a pu bouger sans être vue |
  | Densité descendue d'au moins 50 % de la baisse prévue (OG mesurée, sinon cible, moins FG cible) | Avant le départ de la fermentation, ou avec un iSpindel bloqué, la densité est stable aussi |
- **Changement d'étape (I30)** : condition atteinte (ou `exit_timeout`) → Web Push « Régler le
  STC-1000 à X °C » ; le segment suivant ne commence qu'à la confirmation (PWA), qui crée un
  `BatchEvent`. Un `BatchEvent` système garde la preuve de la condition atteinte : densités,
  calibration, seuils (`evidence`).

### 8.2 Alarmes

Gestion selon ISA-18.2 (I33). Chaque alarme est **rationalisée** : cause, conséquence, action
attendue, délai de réaction. La priorité découle de la conséquence et du délai, jamais de
l'habitude ; les priorités hautes restent rares. Une alarme qui n'appelle aucune action n'existe
pas (c'est une information).

| Alarme | Conséquence si ignorée | Action attendue | Délai | Priorité |
|---|---|---|---|---|
| Doigt de gant à > 1 °C de la consigne du plan pendant 30 min, une fois la consigne atteinte | Arômes indésirables, levure stressée | Vérifier le réglage du STC-1000, la pompe et le niveau de glycol | < 2 h | Moyenne |
| Consigne d'un nouveau segment non atteinte 12 h après confirmation | Étape décalée | Vérifier le réglage du STC-1000 et le groupe froid | < 12 h | Moyenne |
| Sonde du doigt de gant défaillante (CRC répété ×3, 85,0 au démarrage, −127, hors −10…50 °C, variation > 2 °C/min) | Plus de détection d'écart | Vérifier le branchement de la sonde | < 12 h | Moyenne |
| Nœud capteur ou iSpindel muet > 30 min | Plus de détection d'écart ni de densité | Vérifier l'alimentation, le Wi-Fi, la batterie | < 12 h | Moyenne |
| Pression > seuil du segment | Dépassement de la pression visée | Vérifier la soupape de spunding | < 2 h | Moyenne |
| Batterie iSpindel < 20 % | Perte de l'iSpindel sous quelques jours | Recharger au prochain soutirage | jours | Basse |

- Priorités : **Haute** (sécurité, minutes — réservée au HERMS), **Moyenne** (qualité du lot,
  heures), **Basse** (maintenance, jours). Haute et Moyenne déclenchent un Web Push ; Basse est
  seulement affichée.
- États (ISA-18.2) : active non acquittée → active acquittée → revenue à la normale ;
  revenue à la normale **avant** acquittement : reste affichée jusqu'à l'acquittement.
- Une condition = une alarme (pas de doublons ni de répétitions) ; temporisations ci-dessus
  pour éviter les alarmes intempestives.
- **Mise en sourdine** (*shelving*) : explicite, motif saisi, 24 h maximum, journalisée
  (`BatchEvent`) ; l'alarme reste listée comme « en sourdine ».
- Seuils paramétrables par lot.

### 8.3 Courbes

Densité (iSpindel recalibrée, mesures manuelles), température du doigt de gant, consigne du
plan en escalier, cibles OG/FG, pression si disponible ; en jours depuis l'ensemencement.

### 8.4 Nœud capteur (`firmware/sensor-node`)

- ESP32-C6, embassy ; DS18B20 dans le doigt de gant du X3, calibrée au point de glace (offset) ;
  capteur de pression optionnel.
- Lecture toutes les 10 s, publication `telemetry` toutes les 30 s ; file bornée (512 points,
  environ 4 h pour une sonde) pendant les coupures, les plus anciens perdus en premier. File en
  RAM : perdue au redémarrage du nœud.
- Aucune sortie, aucune commande reçue. Watchdog matériel : redémarrage.
- Sans heure SNTP valide, les points ne sont pas horodatés et sont abandonnés.
- Configuration (identifiants, CA, `device_id`) écrite au provisioning par `brew-cli`.

---

## 9. Comparaison des lots (I29)

- Sélection de 2 lots ou plus d'une même `Recipe` (versions différentes signalées, avec le
  diff des recettes, ligne par ligne : ingrédient ajouté, retiré, modifié).
- Indicateurs calculés par `brew-domain::compare` (pur), réel vs prévu et écart entre lots :

| Domaine | Indicateurs |
|---|---|
| Rendements | Empâtage, brassage |
| Densités | OG, FG, ABV, atténuation apparente |
| Volumes | Pré-ébullition, fin d'ébullition, fermenteur, conditionné |
| Températures | Frappe, paliers (réel), ensemencement ; par segment de fermentation : min / moy / max |
| Durées | Paliers, ébullition, chaque segment de fermentation, jours jusqu'à densité stable |
| Ingrédients et eau | Substitutions et quantités réelles, profil d'eau et minéraux |
| Dégustation | Notes `Tasting` de chaque lot, datées en jours depuis l'ensemencement (texte, non calculé) |

- Les lots `abandonné` sont exclus par défaut ; une option les inclut, marqués comme tels.
- Une donnée absente s'affiche « — », jamais estimée.
- Vue : tableau (lots en colonnes) + courbes de densité et de température superposées, alignées
  sur l'ensemencement.

---

## 10. HERMS (phase 2)

- Topologie, rôle de la B40, pompes et sondes : ADR au jalon M7, après analyse de risques.
- Programme du contrôleur = `PlannedStep` du groupe Empâtage (consigne, durée, rampe).
- Régulation **sur le contrôleur** (ADR-0002) : PID cascade maische → consigne HLT ; SSR à
  passage par zéro ; PT100 + MAX31865. Persistance du programme, reprise après coupure, panne
  réseau sans effet.
- Bornes logicielles (`brew-core::safety`, même fonction côté serveur et contrôleur) : HLT
  ≤ 85 °C, maische ≤ 80 °C, pas de chauffe sans niveau d'eau ni débit.
- Protections matérielles et méthode de validation sans allègement (ADR-0008) : analyse de
  risques, schéma validé par Fabien, essais d'injection de défauts consignés dans
  `docs/safety/essais/` avant toute mise en puissance.
- Fin de palier : les paliers thermiques s'enchaînent ; ceux qui demandent une action humaine
  attendent une confirmation. [PROPOSÉ, à confirmer en M7]
- Protocole étendu : `cmd` / `ack` (§11.3).

---

## 11. Interfaces

### 11.1 API REST (`/api/v1`, JSON, cookie de session)

Créations idempotentes par `id` client : même `id` et contenu → `200` ; contenu différent → `409`.
Erreurs `application/problem+json` (RFC 9457) avec un `code` stable.

| Ressource | Routes |
|---|---|
| Santé | `GET /healthz` (hors `/api/v1`, sans authentification) |
| Session | `POST /auth/login`, `POST /auth/logout`, `GET /me` ; OIDC ajoutera `GET /auth/oidc/{login,callback}` |
| Jetons personnels (ADR-0018) | `GET/POST /tokens`, `DELETE /tokens/{id}` : session seulement |
| Imports | `POST /imports`, `GET /imports/{id}`, `POST /imports/{id}/commit` |
| Recettes | `GET/POST /recipes`, `GET /recipes/{id}`, `POST /recipes/{id}/versions` (draft), `GET/PUT /recipe-versions/{id}` (PUT : draft seulement), `POST /recipe-versions/{id}/publish`, `GET /recipe-versions/{id}/raw` |
| Catalogue | `GET/POST /ingredients`, `PUT /ingredients/{id}`, `POST /ingredients/import` |
| Équipement, cuves, eau | `GET/POST/PUT /equipment-profiles`, `GET/POST/PUT /vessels`, `GET/POST/PUT /water-profiles` |
| Lots | `GET /batches?status=&recipe=`, `POST /batches`, `GET/PATCH /batches/{id}` (`PATCH` : nom et profil d'équipement, `planned` seulement), `DELETE /batches/{id}` (`planned` seulement, sinon `409`), `POST /batches/{id}/transitions` |
| Plan | `GET /batches/{id}/steps`, `POST /steps/{id}/events`, `PATCH /steps/{id}/actuals` |
| Mesures, notes, événements | `GET/POST /batches/{id}/{measurements,notes,events}`, `DELETE /measurements/{id}` (logique) |
| Fermentation | `GET/PUT /batches/{id}/fermentation-plan`, `POST …/fermentation-plan/{start,confirm,stop}` |
| Comparaison | `GET /recipes/{id}/comparison?batches=` |
| Télémétrie | `GET /batches/{id}/telemetry?sensor=&from=&to=` |
| Appareils, capteurs | `GET /devices`, `GET /sensors`, `POST /sensors/{id}/calibrations`, `POST /batches/{id}/recalibrate`, `GET/POST /batches/{id}/sensor-assignments`, `PATCH /sensor-assignments/{id}` |
| Alarmes | `GET /alarms?active=`, `POST /alarms/{id}/ack`, `POST /alarms/{id}/shelve {reason, until}` |
| Push | `GET /push/vapid-key`, `POST/DELETE /push/subscriptions`, `POST /push/test` |
| Système | `GET /healthz`, `GET /metrics` (réseau interne) |

### 11.2 SSE (`GET /api/v1/stream`)

Événements : `telemetry` (agrégé 30 s), `device_status`, `alarm`, `step_event`,
`batch_updated`, `fermentation_progress`. À la reconnexion ou sur `visibilitychange`, le
client recharge l'état par REST.

### 11.3 MQTT (`brew-proto`, détail dans `docs/protocol.md`)

| Topic | Sens | QoS / retain | Contenu |
|---|---|---|---|
| `brewlab/v1/{device_id}/status` | appareil → | 1 / retain, LWT | `online` / `offline` |
| `brewlab/v1/{device_id}/hello` | appareil → | 1 / retain | firmware, commit, carte, `PROTOCOL_VERSION`, `boot_id` |
| `brewlab/v1/{device_id}/telemetry` | appareil → | 0 | points `(sensor, ts, value)` toutes les 30 s |
| `ispindel/{name}/#` | iSpindel → | — | angle, température, batterie, SG |
| `brewlab/v1/{device_id}/{state,cmd,ack}` | phase 2 | — | État, commandes idempotentes et expirables, acquittements |

Le serveur ignore un appareil de `PROTOCOL_VERSION` incompatible et le signale [DÉCIDÉ].
Golden files dans `brew-proto/tests/golden/` [DÉCIDÉ].

### 11.4 Web Push

Déclencheurs : échéance d'étape, condition de fin de segment atteinte, alarme de priorité
Moyenne ou Haute, fin du plan de fermentation. Charge utile Declarative Web Push (iOS ≥ 18.4)
avec repli standard (Firefox, Brave) ; souscription en 410 supprimée ; une souscription par
appareil.

- L'app affiche l'état des notifications de l'appareil : autorisées ou non, dernier envoi,
  dernière erreur. Un envoi réussi ne prouve pas que la notification a été vue.
- **Aucun bouton d'action** dans les notifications (non supportés sur iOS) : un tap ouvre l'URL
  cible (ex. le lot sur la confirmation d'étape).
- Réception : iPhone (web app installée) même app fermée — **canal d'alerte de référence** ;
  Brave seulement s'il tourne et si le réglage « Utiliser les services Google pour la
  messagerie push » est activé ; Firefox (Linux) seulement s'il est ouvert. En phase 2, une alarme de sécurité ne dépend jamais d'une
notification (buzzer local) [DÉCIDÉ].

---

## 12. Télémétrie et monitoring (I12)

- Tables `telemetry` (index `(sensor_id, ts)`) et `telemetry_5m` (min / moy / max / n).
- Tâche quotidienne : agrégation 5 min puis suppression du brut de plus de 30 jours **hors de
  toute fenêtre `SensorAssignment` d'un lot**.
- L'API choisit brut ou agrégé selon la plage (≤ 2 000 points).
- iSpindel : angle, température, batterie et SG appareil stockés ; la SG Brewlab est calculée
  à la lecture avec la calibration en vigueur. Recalibrer un lot = choisir une autre
  calibration pour sa fenêtre (`Correction`).
- `/metrics` : appareils en ligne, dernière télémétrie par capteur, alarmes actives, file de
  push, taille de la base. Aucune donnée de lot [DÉCIDÉ].

---

## 13. Sécurité

- **Auth (I10, ADR-0018)** : mot de passe local (Argon2id, 5 essais par 15 min) ; OIDC avant
  M7 ; session en base, cookie `__Host-brewlab` `HttpOnly; Secure; SameSite=Strict`, 90 jours glissants. CSRF :
  `SameSite=Strict` + vérification d'`Origin` hors `GET`. Shell PWA public, API sous session.
  `brew-cli` : jeton personnel haché, révocable (ADR-0018).
- **Réseau [DÉCIDÉ]** : VLAN IoT (appareils → broker uniquement) ; MQTT TLS ; un identifiant et
  une ACL par appareil (publication sur ses seuls topics) ; aucune exposition publique. CSP
  stricte sans `unsafe-inline`, avec `'wasm-unsafe-eval'`.
- **Sûreté de fonctionnement** : aucun 230 V piloté en phase 1. Phase 2 : ADR-0008 intégral,
  régime propre du code `safety/` (hook, `safety-reviewer`, essais rejoués).

---

## 14. PWA

Reprend l'analyse §6 (manifest, HTTPS interne, service worker écrit à la main, Wake Lock, safe
areas) et le design system (devient la skill `design-system`).

**Plateformes (I31)** :

| Plateforme | Usage | Contraintes |
|---|---|---|
| iPhone, iOS ≥ 18.4, web app installée | Brassage, mesures, alertes | Web Push et Wake Lock fiables à partir de 18.4 ; « Ouvrir en tant que web app » activé (iOS 26) ; pas de vibration ; son coupé en mode silencieux sauf session audio `playback` |
| PC, Brave (Chromium) | Recettes, comparaison, suivi | Installable comme app ; Web Push sous condition (§11.4) |
| PC, Firefox (Linux) | Idem, dans un onglet | Pas d'installation sous Linux ; Web Push navigateur ouvert seulement |

- **Mise en page adaptative (I32)** selon la largeur de fenêtre (compacte < 600 px, moyenne
  < 840, étendue < 1 200, large) et **interaction selon le pointeur** (tactile ou souris),
  jamais selon l'appareil détecté (design system §6.7).
- **Supervision (I33)** : affichage normal neutre, couleur réservée à l'anormal et aux
  alarmes (design system §1, §4).
- Nombres : `,` et `.` acceptés à la saisie, `.` à l'affichage (design system §8.4, §9).

- **Hors ligne (I14)** : la file IndexedDB n'accepte que `Measurement`, `Note`, `BatchEvent`,
  `StepEvent` et `PATCH …/actuals`, vidée dans l'ordre de création ; un `409` est affiché en
  conflit, jamais supprimé. Le reste (transitions, édition de recette, plan de fermentation)
  est désactivé hors ligne, avec la raison.
- Dernier état connu affiché hors ligne (lots actifs, plan, dernières mesures).
- États affichés : capteurs (à jour / en retard / muet / défaut), plan de fermentation (en
  cours / à confirmer), alarmes par priorité (design system §8.21) ; états du HERMS conçus en
  M7 selon les mêmes principes.
- Budget : wasm ≤ 1 Mo brotli [PROPOSÉ] ; au-delà, découpage du code par page, décidé en M4 ; Dashboard < 2 s sur iPhone en Wi-Fi local.

---

## 15. Jalons

Chaque jalon se termine par un scénario de vérification exécutable depuis un clone propre,
consigné dans la PR. Pas de jalon terminé sans scénario vert.

| # | Jalon | Vérification |
|---|---|---|
| **M0** | Échafaudage : workspaces, toolchains, CI, `deny.toml`, hooks, crates vides | `cargo test --workspace` vert ; build release de `firmware/sensor-node` pour `riscv32imac-unknown-none-elf` ; `cargo deny check` vert ; CI verte ; commit mal formé refusé ; édition dans `brew-core/src/safety/` signalée par le hook |
| **M1** | `brew-core` (unités) + `brew-domain` (modèle, machine à états, état des étapes) | Propriétés : SG ↔ °P et °C ↔ °F à 1e-6 ; aucune séquence de transitions ne sort du §7.1 ; une permutation de `StepEvent` d'horodatages distincts donne le même état ; `undo_last` refusé au-delà de la dernière transition ; `abandon` refusé sans motif ou depuis un état terminal ; suppression refusée hors `planned` |
| **M2** | `brew-import` + calculs | `brew-cli import --dry-run` sur chaque fixture → instantané `insta` validé par Fabien. NEIPA : 1 hopstand Superdelic 80 g, sels de rinçage en `Sparge`, dry hops J1/J10, eau source Perreux (Ca 104 mg/L). Blonde : Saaz/Amarillo hopstand 20 min à 80 °C, Whirlfloc `Count(0.5)`. Citra : couleurs EBC, dry hop `ContactTime(4 j)`, frappe 73,2 °C. Calculs dans les tolérances du §6. Appariement NEIPA + Blonde refusé. APA : 3 étapes de fermentation (primaire, secondaire, tertiaire) |
| **M3** | SQLite + API + ordonnanceur | Test d'API de bout en bout (base temporaire, utilisateur de test) : import NEIPA → réimport = « déjà importée » → lot → `start_brewday` → plan (paliers, rinçage, minéraux, hopstand, dry hops) → palier 66 °C démarré, push factice à t + 60 min (horloge injectée) → mesure rejouée 2 fois = 1 ligne → substitution en `actuals` → `start_fermentation` → plan de fermentation généré. Sauvegarde restaurée sur une base neuve : mêmes données ; redémarrage du serveur en plein palier → échéance conservée. Saisie tardive : acceptée avant la clôture, `409` après |
| **M4** | PWA : shell adaptatif, `tokens.css`, `/demo`, saisie de mesure, checklist, hors ligne, Web Push | Playwright WebKit, Firefox et Chromium à 375, 768, 1 280 et 1 920 px : densité saisie en ≤ 2 interactions depuis le Dashboard (clavier ouvert dès le tap sur iPhone, `Entrée` sur PC) ; navigation et feuilles conformes à la classe de fenêtre ; contrastes ≥ 4,5:1 vérifiés automatiquement sur `/demo` dans les deux thèmes. Sur iPhone : installation, connexion dans l'app, mode avion → 2 mesures + 1 coche → retour réseau → une seule fois côté serveur ; push reçu écran verrouillé (sinon ADR de repli) ; aucune violation CSP. Sur PC : push reçu dans Brave (réglage activé) et Firefox ouverts |
| **M5a** | Acquisition : `sensor-node`, iSpindel, stockage | Banc : DS18B20 publiée ; coupure Wi-Fi → points restitués à la reconnexion, dans l'ordre. Test d'ACL : le nœud ne publie que sur ses topics |
| **M5b** | Interprétation : calibration, plan guidé, alarmes | Courbe iSpindel enregistrée rejouée → `GravityStable` au bon moment ; densité plate à l'OG → jamais stable ; trou de 3 h → la fenêtre repart ; iSpindel muet → maintien ; sonde débranchée → alarme |
| **M5c** | Notifications, courbes, brassin réel | Push « régler le STC » → confirmation → segment suivant ; écart simulé > 1 °C 30 min → push. **Premier brassin réel suivi dans le X3**, après M5a et M5b ; volumes et frappe calculés comparés aux mesures |
| **M6** | Éditeur, catalogue, carbonatation, comparaison | Recette créée depuis le catalogue : calculs identiques wasm / serveur, publiée puis brassée sans Brewfather. Carbonatation à ±0,1 bar de la table Zahm & Nagel. Deux lots de test d'une même recette : rendements égaux au calcul à la main, courbes alignées sur l'ensemencement, données manquantes « — » |
| **M7** | HERMS : topologie (ADR), analyse de risques, schéma, `brew-sim`, régulation et bornes dans `brew-core` | Analyse et schéma signés par Fabien ; simulation : palier à ±0,5 °C, dépassement ≤ 1 °C, montée 66 → 75 °C à ±20 % du modèle ; programme NEIPA rejoué |
| **M8** | Firmware HERMS sur banc (LED à la place des SSR), protocole `cmd`/`ack` | Coupure Wi-Fi pendant un palier → régulation inchangée ; coupure d'alimentation → reprise au bon palier ; sonde débranchée → sorties coupées + buzzer ; consigne hors bornes → `Rejected` ; `control_task` bloquée → watchdog → sorties coupées. Résultats dans `docs/safety/essais/` |
| **M9** | Sécurités matérielles câblées, mise en puissance | Tous les essais d'injection de défauts passés et consignés **avant** la puissance ; essai en eau seule, cuve pleine, en présence ; brassin réel avec prévu / réalisé des paliers |

---

## 16. ADR

Existantes : 0001 à 0018 (`docs/adr/`). ADR-0002 et ADR-0008 ne concernent que le HERMS (ADR-0011).

À rédiger :

| ADR | Sujet | Jalon |
|---|---|---|
| 0019 | Hors ligne en ajout seul, idempotence par UUIDv7 (I14) | M4 |
| 0020 | Leptos CSR + uPlot | M4 |
| 0021 | Web Push seul (I11) ou repli | M4 |
| 0022 | Protocole MQTT v1 (télémétrie ; commandes en M8) | M5 |
| 0023 | ESP32-C6, esp-hal + embassy, flash USB (I4) | M5 |
| 0024 | Topologie HERMS et rôle de la B40 (I9) | M7 |
| 0025 | Régulation HERMS : cascade, modes, arbitrage des consignes | M7 |
| 0026 | Carbonatation : formule, unités, pression relative ou absolue | M6 |
| 0027 | OIDC face à Authentik (ADR-0018, règle 17) | M7 |

---

## 17. Points ouverts

| Point | À trancher / vérifier | Jalon |
|---|---|---|
| Modèle IBU de Brewfather (NEIPA 6,6 ; Blonde 20,4 à 80 °C) | Relevés sur une recette de test (ADR-0017, Conséquences) | M2 |
| OG avec sucre dans Brewfather (hypothèse : pas d'efficacité, dilution dans fermenteur + trub) | OG relevée avant et après ajout de 500 g de sucre (ADR-0017, Conséquences) | M2 |
| Web Push iOS en France (aucun blocage connu) ; connexion dans la PWA installée | Test sur l'iPhone | M4 |
| Bips Web Audio dans la web app installée sous iOS 26 (bug signalé) | Test sur l'iPhone | M4 |
| Position de la feuille de saisie au-dessus du clavier iOS 26 (`visualViewport`) | Test sur l'iPhone | M4 |
| Doigt de gant du X3 : sonde du STC-1000 et DS18B20 ensemble | Essai sur pièce | M5 |
| Capteur de pression sur le X3 | Installer ou non | M5 |
| Format MQTT du firmware iSpindel installé | Capture | M5 |
| Source de données initiale du catalogue | Imports seuls ou fichier d'ingrédients | M6 |
