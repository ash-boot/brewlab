# Brewson — Spécification fonctionnelle et technique v1

## 1. Vue d'ensemble

Brewson est une application web de suivi de brassage personnel. Elle permet de créer des lots de brassage, d'y enregistrer des relevés (densité, température, pH…) et de visualiser l'évolution des paramètres dans le temps.

L'application cible un usage personnel mono-utilisateur, accessible depuis un navigateur mobile en mode PWA.

---

## 2. Stack technique

### Backend
| Composant | Choix |
|---|---|
| Langage | Python 3.12 |
| Framework API | FastAPI |
| ORM / modèles | SQLModel |
| Base de données | SQLite |
| Migrations | Alembic |
| Gestion des dépendances | uv |
| Tests | pytest + httpx |

### Frontend
| Composant | Choix |
|---|---|
| Framework | SvelteKit |
| Mode | PWA (service worker, manifest) |
| Graphiques | Chart.js via svelte-chartjs |
| Icônes | Lucide |
| HTTP client | fetch natif (+ wrapper léger) |

### Design
Voir `design/DESIGN_SYSTEM.md` pour la référence complète : tokens CSS, typographie, composants, logique UI par état du lot, anti-patterns. Ce fichier est la source de vérité pour toute décision visuelle.

---

## 3. Structure du dépôt (monorepo)

```
brewson/
├── backend/
│   ├── app/
│   │   ├── api/          # Routeurs FastAPI (v1/)
│   │   ├── models/       # Modèles SQLModel (tables + schémas Pydantic)
│   │   ├── services/     # Logique métier (auth JWT)
│   │   ├── db.py         # Session SQLite + engine
│   │   └── main.py       # Création de l'app FastAPI
│   ├── alembic/
│   ├── tests/
│   ├── alembic.ini
│   └── pyproject.toml
├── frontend/
│   ├── src/
│   │   ├── lib/
│   │   │   ├── api/      # Clients fetch par entité
│   │   │   ├── components/
│   │   │   └── stores/
│   │   └── routes/
│   ├── static/
│   ├── package.json
│   └── svelte.config.js
├── design/
│   └── DESIGN_SYSTEM.md   # Source de vérité UI/UX
├── SPEC.md
└── CLAUDE.md
```

---

## 4. Authentification

Modèle : **utilisateur unique local**.

- Un seul compte stocké en base (table `user`), créé au premier démarrage via l'endpoint `/api/v1/setup`.
- Mot de passe haché avec `bcrypt` (via `passlib`).
- Authentification par JWT (access token, expiration configurable via `ACCESS_TOKEN_EXPIRE_MINUTES`, pas de refresh token en v1).
- Toutes les routes `/api/v1/*` (hors `/auth/login` et `/setup`) sont protégées par `Depends(get_current_user)`.

---

## 5. Modèle de données

### 5.1 Lot (`Batch`)

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| name | str | ex. « IPA #3 » |
| status | str | `brewday` / `fermentation` / `garde` / `terminé` |
| brewed_at | date \| None | Date de brassage |
| fermentation_start_at | datetime \| None | Horodatage précis du début de fermentation — initialisé depuis `std_pitch.checked_at` si l'étape a été cochée, sinon `datetime.now()` à la transition vers `fermentation`. |
| packaged_at | date \| None | Date de mise en bouteille / fût |
| target_og | float \| None | Densité initiale cible (SG) — pré-rempli depuis BeerXML si disponible |
| target_fg | float \| None | Densité finale cible (SG) — pré-rempli depuis BeerXML si disponible |
| preboil_volume_l | float \| None | Volume mesuré au départ ébullition (L) — saisi sur l'étape `std_boil_start`, pré-rempli depuis `boil_size_l` |
| postboil_volume_l | float \| None | Volume post-ébullition mesuré (L) — saisi pendant le brewday |
| og_measured | float \| None | Densité initiale mesurée (SG) — saisie pendant le brewday. Distincte de `target_og` (cible recette). |
| target_pitch_temp_c | float \| None | Température cible de refroidissement (°C) — pré-remplie depuis `yeast.temp_min_c` BeerXML à l'import, modifiable inline pendant le brewday. |
| notes | str \| None | Notes générales du lot (multi-statut) |
| brewday_note_mash | str \| None | Note libre saisie pendant la phase d'empâtage |
| brewday_note_preboil | str \| None | Note libre saisie dans le groupe Pré-ébullition (First Wort) |
| brewday_note_boil | str \| None | Note libre saisie pendant la phase d'ébullition |
| brewday_note_hopstand | str \| None | Note libre saisie dans le groupe Hopstand |
| brewday_note_postboil | str \| None | Note libre saisie pendant la phase post-ébullition |
| brewday_note_session | str \| None | Note globale de la session de brassage |
| recipe_xml | text \| None | Contenu brut du fichier BeerXML importé |
| created_at | datetime | |
| updated_at | datetime | |

**Mapping de migration depuis les anciens statuts :**

| Ancien statut | Nouveau statut |
|---|---|
| `planned`, `mashing`, `boiling` | `brewday` |
| `fermenting` | `fermentation` |
| `conditioning` | `garde` |
| `packaged`, `done` | `terminé` |

Les lots en statut `brewday`, `fermentation` et `garde` sont considérés actifs (affichés dans le Dashboard). Les lots `terminé` sont archivés (Library uniquement).

### 5.2 Relevé (`Reading`)

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| batch_id | int FK | |
| recorded_at | datetime | |
| type | str | Gravity / Temperature / pH / Pressure |
| value | float | Valeur brute |
| unit | str | SG / °C / pH / bar |
| notes | str \| None | |

### 5.3 Événement de fermentation (`BatchEvent`)

Marqueurs qualitatifs associés à un lot, distincts des relevés quantitatifs. Affichés sur le graphique à leur timestamp (rendu et icônes : voir `design/DESIGN_SYSTEM.md` §8.9).

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| batch_id | int FK | |
| occurred_at | datetime | Saisie libre — défaut `now()` |
| type | str | `DryHop` / `ColdCrash` / `Racking` / `Krausen` / `Packaging` / `Tasting` / `Other` |
| notes | str \| None | Description libre (ex. « Ajout 50g Citra ») |

### 5.4 Note (`BatchNote`)

Notes horodatées libres associées à un lot. Distinctes des `BatchEvent` (pas de type prédéfini) et des `notes` globales du lot (champ texte unique). Affichées en liste chronologique sur la page de détail.

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| batch_id | int FK | |
| occurred_at | datetime | Saisie libre — défaut `now()` |
| content | str | Texte libre, obligatoire |

### 5.5 Étape de brassage cochable (`BrewdayStep`)

Suivi de l'avancement du brewday. Les étapes sont générées à partir du BeerXML (paliers d'empâtage, ajouts houblons, étapes standard) et enrichies d'étapes fixes (début d'ébullition, refroidissement, ensemencement). Seul l'état coché est stocké — les libellés et métadonnées des étapes sont recalculés depuis le XML à chaque requête.

**Structure hiérarchique :** les étapes s'organisent en deux niveaux logiques. Les étapes de processus (`mash_*`, `std_*`) constituent le premier niveau. Les houblons (`hop_*`, `fwh_*`, `hs_*`) constituent un second niveau, rattachés visuellement à leur étape parente respective. Ce rattachement est purement présentationnel — chaque hop reste un `BrewdayStep` individuel en base avec son propre `step_key` et son propre état coché indépendant.

**Groupes et étapes parents :**

| Groupe | Étape(s) de premier niveau | Sous-items | Condition d'affichage |
|---|---|---|---|
| Empâtage | `mash_{n}`, `std_sparge` | — | Toujours (si recette) |
| Pré-ébullition | `std_first_wort` | `fwh_{n}` | Uniquement si hops `first wort` présents |
| Ébullition | `std_boil_start` | `hop_{n}` | Toujours |
| Hopstand | `std_hopstand` | `hs_{n}` | Uniquement si hops `aroma` ou `whirlpool` présents |
| Post-ébullition | `std_chill`, `std_pitch` | — | Toujours |

**Catégorisation des houblons par `USE` BeerXML :**

| USE BeerXML | Groupe | Clé | Étape parente |
|---|---|---|---|
| `Boil` | Ébullition | `hop_{n}` | `std_boil_start` |
| `First Wort` | Pré-ébullition | `fwh_{n}` | `std_first_wort` |
| `Aroma`, `Whirlpool` | Hopstand | `hs_{n}` | `std_hopstand` |

Les hops de chaque catégorie sont triés par `time_min` décroissant (le plus long en premier). Les index `n` sont indépendants par catégorie.

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| batch_id | int FK | |
| step_key | str | `mash_{n}`, `hop_{n}`, `fwh_{n}`, `hs_{n}`, `std_boil_start`, `std_first_wort`, `std_hopstand`, `std_sparge`, `std_chill`, `std_pitch` |
| checked_at | datetime \| None | `null` = non coché ; valeur = timestamp du cochage |

### 5.6 Structure de recette parsée (non stockée — calculée depuis `recipe_xml`)

Le backend parse le BeerXML et retourne cette structure JSON. Elle n'est pas stockée en base (dérivée du champ `recipe_xml` sur `Batch`).

```json
{
  "name": "IPA Citra",
  "style": "American IPA",
  "og_target": 1.065,
  "fg_target": 1.012,
  "abv_target": 7.1,
  "ibu": 55,
  "ebc": 12,
  "batch_size_l": 20.0,
  "boil_size_l": 24.0,
  "mash_water_l": 14.0,
  "sparge_water_l": 10.0,
  "boil_time_min": 60,
  "fermentables": [
    { "name": "Pale Ale Malt", "quantity_kg": 4.5, "ebc": 6 }
  ],
  "hops": [
    { "name": "Citra", "quantity_g": 30, "time_min": 60, "use": "Boil", "alpha": 13.5 }
  ],
  "yeasts": [
    { "name": "US-05", "attenuation": 81, "temp_min_c": 15, "temp_max_c": 22 }
  ],
  "mash_steps": [
    { "name": "Saccharification", "temp_c": 67, "time_min": 60, "type": "Infusion" }
  ],
  "water_agents_mash": [
    { "name": "Gypse (CaSO4)", "amount": 3.5, "unit": "g" },
    { "name": "CaCl₂", "amount": 2.1, "unit": "g" }
  ],
  "water_agents_sparge": [
    { "name": "Acide lactique", "amount": 1.0, "unit": "ml" }
  ],
  "misc_brewday": [
    { "name": "Fleurs d'acacia", "amount_g": 200.0, "use": "Flameout", "time_min": null, "notes": null }
  ],
  "misc_fermentation": [
    { "name": "Fleurs d'acacia", "amount_g": 200.0, "use": "Secondary", "time_min": null, "notes": "Laisser macérer 5 jours" }
  ],
  "fermentation_stages": [
    { "name": "Primaire", "days": 7.0, "temp_c": 20.0 },
    { "name": "Diacétyl rest", "days": 2.0, "temp_c": 22.0 },
    { "name": "Cold crash", "days": 3.0, "temp_c": 2.0 }
  ]
}
```

Le parsing utilise `xml.etree.ElementTree` (stdlib Python). Les champs `og_target` / `fg_target` du lot sont automatiquement mis à jour lors de l'import si non déjà renseignés.

**`water_agents_mash` / `water_agents_sparge` — parsing BeerXML :** additifs eau issus de `MISCS/MISC` dont `TYPE = "Water Agent"` (insensible à la casse), séparés par destination selon le champ `USE` :
- `USE = "Sparge"` → `water_agents_sparge`
- tout autre `USE` (typiquement `"Mash"`, ou champ absent) → `water_agents_mash`

Champ `AMOUNT` en kg → multiplié par 1000. Si `AMOUNT_IS_WEIGHT = "FALSE"`, la quantité est en litres (liquides, acides) → convertie en ml, unité `"ml"` ; sinon unité `"g"`. Listes vides `[]` si aucun additif de la catégorie.

**`misc_brewday` / `misc_fermentation` — parsing BeerXML :** ingrédients divers (`MISCS/MISC`) dont `TYPE ≠ "Water Agent"`, séparés par phase d'ajout selon le champ `USE` :

| `USE` BeerXML | Destination | Notes |
|---|---|---|
| `Boil` | `misc_brewday` | Ajout pendant l'ébullition (avec `time_min`) |
| `Flameout` / `Flame Out` | `misc_brewday` | Ajout à l'extinction du feu (`time_min = 0` ou null) |
| `Whirlpool` | `misc_brewday` | Ajout pendant le whirlpool/hopstand |
| `Mash` | `misc_brewday` | Ajout pendant l'empâtage |
| `First Wort` | `misc_brewday` | Ajout au premier moût |
| `Primary` | `misc_fermentation` | Ajout en fermentation primaire |
| `Secondary` | `misc_fermentation` | Ajout en fermentation secondaire / conditionnement |
| `Bottling` | `misc_fermentation` | Ajout à la mise en bouteille/fût |

Chaque entrée : `{ "name", "amount_g": AMOUNT × 1000, "use": valeur USE normalisée, "time_min": TIME si présent et > 0 sinon null, "notes": contenu de `<NOTES>` si présent sinon null }`. Listes vides `[]` si aucun item de la catégorie.

Les items de type `Water Agent` sont **exclus** de `misc_brewday` et `misc_fermentation` (ils alimentent `water_agents_mash` / `water_agents_sparge`).

**`fermentation_stages` — parsing BeerXML :** étapes de fermentation nommées extraites du BeerXML, utilisées pour initialiser le profil étalon. Deux patterns supportés, par ordre de priorité :

1. **Bloc `FERMENTATION`** (BeerXML v2 / Brewfather) : `FERMENTATION/FERMENTATION_STEP` avec `<NAME>`, `<STEP_TIME>` (jours), `<STEP_TEMP>` (°C). Chaque `FERMENTATION_STEP` donne un stage `{name, days, temp_c}`.

2. **Champs plats BeerSmith** (BeerXML v1 enrichi) : si aucun bloc `FERMENTATION` trouvé, extraction depuis les champs à la racine de `RECIPE` :
   - `<PRIMARY_AGE>` + `<PRIMARY_TEMP>` → stage `{name: "Primaire", days, temp_c}`
   - `<SECONDARY_AGE>` + `<SECONDARY_TEMP>` → stage `{name: "Garde", days, temp_c}` (uniquement si `SECONDARY_AGE > 0`)
   - `<TERTIARY_AGE>` + `<TERTIARY_TEMP>` → stage `{name: "Conditionnement", days, temp_c}` (uniquement si `TERTIARY_AGE > 0`)

Si aucun des deux patterns ne produit de stages, `fermentation_stages = []`.

**Génération des étapes cochables — intégration des `misc_brewday` :**

La fonction `generate_steps` produit des sous-items cochables pour les misc brewday selon leur `USE`, en suivant le même pattern que les houblons :

| `USE` | Clé de step | Parent | Tri |
|---|---|---|---|
| `Boil` ou `Flameout` | `misc_boil_{i}` | `std_boil_start` | Par `time_min` décroissant, mélangé avec les `hop_*` |
| `Whirlpool` | `misc_hs_{i}` | `std_hopstand` | Après les `hs_*` hops |
| `Mash` | *(info block non-cochable)* | groupe Empâtage | Affiché dans le bloc Grain |
| `First Wort` | `misc_fwh_{i}` | `std_first_wort` | Après les `fwh_*` hops |

Label d'un misc step : `{name} — {amount_g} g` (ex. `Fleurs d'acacia — 200 g`). Le champ `detail` porte `à {time_min} min` si `time_min` est présent et > 0, sinon null.

Si aucun `std_hopstand` n'existe (pas de houblons Aroma/Whirlpool) mais que des misc `USE=Whirlpool` sont présents : créer `std_hopstand` comme parent, avec uniquement les misc sous-items.

Les misc `USE=Mash` non-Water-Agent sont affichés dans le **bloc Grain** (info non-cochable) sous les fermentables, séparés par un `border-top`. Ils ne génèrent pas de `step_key`.

Les items `misc_fermentation` (Primary, Secondary, Bottling) **ne génèrent pas d'étapes cochables** en V1 — ils sont affichés comme bloc info dans la section Fermentation (cf. §7).

**Valeurs cibles comme fallbacks visuels :** les valeurs numériques issues du parsing (`boil_size_l`, `batch_size_l`, `og_target`, `yeast[0].temp_min_c`) sont transmises aux composants de saisie inline comme références d'affichage. Elles s'affichent en `--fg-subtle` avec label `Cible : X` sous chaque champ, tant qu'aucune mesure réelle n'a été saisie. Ces valeurs ne sont pas stockées en doublon en base ; seul `target_pitch_temp_c` fait exception (persisté par le backend à l'import BeerXML, cf. §5.1).

### 5.7 Calcul de la température de frappe (empâtage)

La **température de frappe** (`T_strike`) est la température à laquelle l'eau d'empâtage doit être portée avant l'ajout du grain, afin d'atteindre la température cible du premier palier d'empâtage une fois le grain incorporé.

**Formule (bilan thermique, méthode Palmer) :**

```
T_strike = T_mash + 0.411 × (M_grain / V_mash) × (T_mash - T_grain)
```

| Symbole | Signification | Source |
|---|---|---|
| `T_mash` | Température cible du premier palier d'empâtage (°C) | `mash_steps[0].temp_c` dans BeerXML |
| `T_grain` | Température initiale du grain (°C) | **20 °C par défaut** (température ambiante supposée) |
| `M_grain` | Masse totale de grain (kg) | Somme de tous les `fermentables[*].quantity_kg` |
| `V_mash` | Volume d'eau d'empâtage (L) | `mash_water_l` dans BeerXML |
| `0.411` | Rapport des chaleurs spécifiques grain/eau | `Cp_grain / Cp_water ≈ 1.72 / 4.18` (J·g⁻¹·°C⁻¹) |

**Conditions de calcul :** la température de frappe n'est calculée et affichée que si les trois données sont disponibles : `mash_water_l > 0`, `mash_steps[0].temp_c` non null, et `M_grain > 0`. Si l'une est absente, le champ n'est pas affiché.

**Affichage :** calculé côté **frontend** à la volée depuis les données de `RecipeParsed`. Non persisté en base. Présenté dans le bloc info eau du groupe Empâtage, au format `T_strike °C → palier T_mash °C`. Converti en °F si le toggle unités est sur °F.

---

### 5.9 Timers de session brewday (frontend-only)

Les timers permettent au brasseur d'être alerté en fin de durée d'une étape temporisée (palier d'empâtage, ajout houblon en ébullition, durée totale d'ébullition). Ils sont **purement frontend** — aucune persistance en base, aucun endpoint API.

**Déclenchement manuel :** un bouton `▶` (`Play`, Lucide, 16 px) est affiché inline dans `check-main`, à droite du libellé, pour chaque étape éligible disposant d'une durée. Taper `▶` démarre le timer. Le cochage de l'étape est une action indépendante — le timer peut être démarré avant, après ou sans cocher.

**Étapes éligibles :**

| Clé | Durée source | Condition |
|---|---|---|
| `mash_{n}` | `mash_steps[n].time_min` | `time_min` non null et > 0 |
| `hop_{n}` | `hops[n].time_min` (houblons Boil) | `time_min` non null et > 0 |
| `std_boil_start` | `recipe.boil_time_min` | non null et > 0 |
| `std_hopstand` | `max(hs_n.time_min)` sur tous les houblons hopstand | Au moins un hop aroma/whirlpool avec `time_min > 0` |
| `hs_{n}` | `hops[n].time_min` (houblons Aroma/Whirlpool) | `time_min` non null et > 0 |

Les étapes `std_first_wort`, `fwh_{n}`, `std_sparge`, `std_chill`, `std_pitch` n'ont pas de bouton `▶` (durée non définie ou action ponctuelle sans décompte).

**Indépendance timer / cochage :** cocher ou décocher une étape n'affecte pas le timer. Le timer est stoppé uniquement par le bouton `[✕]` (acquittement). Le bouton `▶` est visible à l'état `idle` et à l'état `paused` ; le bouton `⏸` le remplace à l'état `running`/`expiring`.

**Persistance `localStorage` :**

Clé : `brewson_timer_{batchId}_{stepKey}`. Valeur :

```json
{ "startedAt": "2024-11-15T14:30:00.000Z", "durationMs": 3600000 }
```

En cas de pause, le champ `pausedRemainingMs` est ajouté et `startedAt`/`durationMs` ne sont plus utilisés pour le calcul :

```json
{ "startedAt": "...", "durationMs": 3600000, "pausedRemainingMs": 2700000 }
```

Temps restant recalculé à chaque tick :
- Si `pausedRemainingMs` est présent : `remaining = pausedRemainingMs` (statique, le timer ne décompte pas).
- Sinon : `remaining = durationMs - (Date.now() - Date.parse(startedAt))`.

Si le résultat est négatif, le timer est `expired`. Cela assure la résistance au rechargement de page.

**Reprise après pause :** `durationMs` est remplacé par `pausedRemainingMs`, `startedAt` est remis à `now()`, `pausedRemainingMs` est supprimé.

**États :**

| État | Condition |
|---|---|
| `idle` | Aucune entrée localStorage |
| `running` | Entrée présente, pas de `pausedRemainingMs`, `remaining > 60 s` |
| `expiring` | Entrée présente, pas de `pausedRemainingMs`, `0 < remaining ≤ 60 s` |
| `paused` | Entrée présente, `pausedRemainingMs` défini |
| `expired` | `remaining ≤ 0`, alerte non encore acquittée |

L'acquittement (bouton `[✕]`) supprime la clé localStorage. Il ne décoche pas l'étape.

**Alertes à `t = 0` :**

1. **Audio** : 3 bips courts synthétisés via Web Audio API (880 Hz, 200 ms chacun, silence 150 ms entre bips, enveloppe 10 ms montée / 50 ms descente). Aucun fichier audio externe.
2. **Notification Web** : si `Notification.permission === "granted"`, notification locale avec titre `⏰ Timer écoulé` et corps `[Étape] — [Lot]`. La permission est demandée **une seule fois** au premier démarrage d'un timer (jamais à l'ouverture de l'app). En cas de refus : dégradation vers audio seul, sans re-demande.

**Coexistence :** plusieurs timers peuvent être actifs simultanément (paliers enchainés, houblons multiples). Chacun s'affiche indépendamment dans sa ligne d'étape.

---

### 5.8 Point de profil étalon de fermentation (`FermentationProfilePoint`)

Points temporels définissant la courbe de fermentation prévue. Stockés en base, distincts des `Reading` mesurés. Ils constituent la **courbe de référence théorique** affichée sur le graphique en regard des relevés réels.

| Champ | Type | Notes |
|---|---|---|
| id | int PK | |
| batch_id | int FK | |
| day_offset | float | Jours depuis `fermentation_start_at`. 0 = jour d'ensemencement. |
| name | str \| None | Nom de l'étape (ex. « Primaire », « Diacétyl rest », « Cold crash »). Libre, modifiable par l'utilisateur. |
| sg | float \| None | Densité prévue (SG) |
| temp_c | float \| None | Température prévue (°C) |
| pressure_bar | float \| None | Pression prévue (bar) — optionnelle |

**Axe temporel :** pour l'affichage sur le graphique, chaque point est converti en timestamp absolu : `fermentation_start_at + day_offset × 86 400 000 ms`. `fermentation_start_at` étant un `datetime` (avec heure précise), l'ancrage est exact — le point `day_offset = 0` coïncide avec le moment réel de l'ensemencement. Si `fermentation_start_at` est null, la courbe étalon n'est pas affichée.

**Initialisation depuis le BeerXML :** à la transition vers le statut `fermentation`, si le lot a une recette associée, le backend génère le profil étalon selon la priorité suivante :

1. **Depuis les étapes de fermentation BeerXML** (`fermentation_stages` non vide, cf. §5.6) : un point est créé par frontière d'étape (j0, j0+durée_étape1, j0+durée_étape1+durée_étape2…). Chaque point porte le `name` de l'étape correspondante et la `temp_c` de cette étape. Si `target_og` et `target_fg` sont disponibles, la SG est interpolée linéairement entre `target_og` (j0) et `target_fg` (dernier jour). Si `target_og`/`target_fg` absents, les champs `sg` restent `null`.

2. **Sigmoïde de repli** (si `fermentation_stages` est vide) : si `target_og` et `target_fg` sont renseignés, génération d'une courbe sigmoïde sur 14 jours (~7 points). Températures depuis `yeast.temp_max_c` (j0) → `yeast.temp_min_c` (j14) si disponibles. Points sans `name` (null). Si `target_og` ou `target_fg` absent, aucun profil généré.

**Modification :** le profil est remplaçable intégralement via `PUT /batches/{id}/fermentation-profile`. L'utilisateur peut ajouter, modifier ou supprimer des points (jour, nom, SG, température, pression).

**Réinitialisation :** `POST /batches/{id}/fermentation-profile/reset` rejoue la même logique d'initialisation depuis le BeerXML stocké (`recipe_xml` sur le lot), écrase le profil existant et retourne les nouveaux points. Disponible uniquement si le lot a une recette associée. Aucun snapshot supplémentaire nécessaire : le BeerXML source est conservé tel quel dans `recipe_xml`.

---

## 6. API REST (préfixe `/api/v1`)

### Auth
| Méthode | Route | Description |
|---|---|---|
| POST | `/setup` | Créer le compte unique (une seule fois) |
| POST | `/auth/login` | Retourne un JWT |
| GET | `/auth/me` | Infos utilisateur courant |

### Lots
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches` | Liste (filtre optionnel `?status=`) |
| POST | `/batches` | Créer |
| GET | `/batches/{id}` | Détail |
| PATCH | `/batches/{id}` | Modifier (statut, dates, notes…). Lors du passage à `fermentation` : `fermentation_start_at` est initialisé depuis `BrewdayStep.checked_at` où `step_key = "std_pitch"` (si coché), sinon `datetime.now()`. |
| DELETE | `/batches/{id}` | Supprimer |

### Relevés
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches/{id}/readings` | Liste (filtre optionnel `?type=`) |
| POST | `/batches/{id}/readings` | Ajouter un relevé |
| DELETE | `/batches/{id}/readings/{rid}` | Supprimer |

### Événements de fermentation
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches/{id}/events` | Liste des événements du lot |
| POST | `/batches/{id}/events` | Ajouter un événement (accepte `occurred_at` optionnel) |
| DELETE | `/batches/{id}/events/{eid}` | Supprimer un événement |

### Notes
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches/{id}/notes` | Liste des notes du lot |
| POST | `/batches/{id}/notes` | Ajouter une note (accepte `occurred_at` optionnel) |
| DELETE | `/batches/{id}/notes/{nid}` | Supprimer une note |

### Recette (BeerXML)
| Méthode | Route | Description |
|---|---|---|
| POST | `/batches/{id}/recipe` | Importer un fichier BeerXML (`multipart/form-data`, champ `file`). Met à jour `recipe_xml` sur le lot ; pré-remplit `target_og` / `target_fg` si absents. Retourne la recette parsée (cf. §5.6). |
| GET | `/batches/{id}/recipe` | Retourne la recette parsée depuis `recipe_xml`. 404 si aucune recette. |
| DELETE | `/batches/{id}/recipe` | Supprime `recipe_xml` du lot. |

### Checklist brewday
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches/{id}/steps` | Liste les étapes générées depuis le BeerXML, fusionnées avec les états en base. Retourne `[]` si pas de recette. |
| PATCH | `/batches/{id}/steps/{key}` | Body `{"checked": true\|false}`. Coche ou décoche une étape. Crée ou supprime le `BrewdayStep` correspondant. |

### Profil de fermentation étalon
| Méthode | Route | Description |
|---|---|---|
| GET | `/batches/{id}/fermentation-profile` | Liste les points du profil étalon triés par `day_offset`. Retourne `[]` si vide. |
| PUT | `/batches/{id}/fermentation-profile` | Remplace le profil complet. Body : `{"points": [{"day_offset": 0, "name": "Primaire", "sg": 1.065, "temp_c": 20, "pressure_bar": null}, ...]}`. Le champ `name` est optionnel (null accepté). |
| POST | `/batches/{id}/fermentation-profile/reset` | Régénère le profil depuis le BeerXML stocké (même logique qu'à la transition vers `fermentation`). Écrase le profil existant. Retourne les nouveaux points. Erreur 404 si aucune recette associée, 422 si OG/FG absents et `fermentation_stages` vide. |
| DELETE | `/batches/{id}/fermentation-profile` | Supprime tous les points du profil. |

---

## 7. Frontend — fonctionnalités

- **Installation PWA** : application installable sur mobile (`manifest.webmanifest`, `display: standalone`). Assets statiques mis en cache par le service worker (Workbox) pour un fonctionnement hors-ligne de base. L'icône de l'application (cône de houblon stylisé, logo personnalisé) est déclinée en 4 formats dans `frontend/static/` : `favicon.png` (32 px), `pwa-192x192.png`, `pwa-512x512.png`, `apple-touch-icon.png` (180 px). Voir `design/DESIGN_SYSTEM.md` §0.
- **Navigation Dashboard → détail** : le nom du lot dans le Hero Batch est un lien vers `/batches/{id}`. Ce comportement s'applique aussi bien en affichage solo que dans le pager multi-lots. Les métriques et la barre de progression restent non-cliquables pour éviter les activations accidentelles.
- **Graphique de fermentation** : courbes temps/densité et temps/température sur la page détail d'un lot. Les `BatchEvent` sont visibles sur le graphique à leur timestamp.
- **Zone cible** : si `target_og` et `target_fg` sont renseignés sur le lot, une plage cible est affichée derrière la courbe de densité.
- **Toggle d'unités** : bascule SG/Plato, °C/°F, psi/bar, L/gal depuis n'importe quelle page. Choix persistant. **La pression est affichée en PSI par défaut** (unité courante dans les équipements de brassage amateur) ; la valeur stockée en base reste en bar. Les unités canoniques en base sont SG, °C, bar, L — la conversion est purement présentationnelle.
- **Actions inline Library** : swipe gauche sur une carte de lot révèle deux boutons — Éditer (renommer + changer le statut via bottom sheet) et Supprimer (confirmation obligatoire). Utilise `PATCH /batches/{id}` pour les modifications et `DELETE /batches/{id}` pour la suppression. Voir `design/DESIGN_SYSTEM.md` §8.13 pour le détail de l'interaction.
- **Page de détail — vue unifiée** : la page `/batches/{id}` affiche toutes les sections quelle que soit le statut du lot : checklist brewday (recette, déroulement, notes de session), section fermentation (graphique + relevés), notes générales. Le statut est un champ éditable utilisé pour le filtrage (Dashboard, Library) et pour déclencher des effets backend (initialisation de `fermentation_start_at` à la transition vers `fermentation`, de `packaged_at` à la transition vers `terminé`) ; il ne contrôle plus la visibilité des sections sur la page de détail. Voir `design/DESIGN_SYSTEM.md` §8.15 et §8.20.

- **Bloc Cibles vs Mesurées** : en tête du contenu de la section Fermentation (sous le titre, avant le graphique), un bloc compact affiche en deux colonnes les valeurs cibles et mesurées : OG cible / OG mesurée, FG cible / FG mesurée (dernière densité enregistrée), ABV estimé (calculé depuis `og_measured` + `target_fg` si disponibles, sinon depuis `target_og` + `target_fg`). Visible uniquement si au moins un de `target_og` ou `target_fg` est renseigné. Il n'y a plus de section "Cibles" indépendante entre le header et les sections repliables. Voir `design/DESIGN_SYSTEM.md` §8.20.

- **FAB page de détail** : sur `/batches/{id}`, un FAB `+` est toujours visible (tous statuts) et ouvre une bottom sheet de sélection d'action (5 options : Température, Densité, Pression, Étape de brassage, Note). Les 3 premières ouvrent chacune une sheet de saisie focalisée sur un seul type de relevé (champ unique + date éditable). "Étape de brassage" et "Note" ouvrent leurs sheets respectives. Voir `design/DESIGN_SYSTEM.md` §8.14.
- **Notes horodatées** : section "Notes" sur la page de détail, liste chronologique des `BatchNote`. Ajout via FAB → Note, suppression par bouton par ligne.

- **Sheet de saisie de relevé** : la bottom sheet ouverte via le FAB affiche un sélecteur de lot (chips ou dropdown selon le nombre de lots actifs) pré-positionné sur le dernier lot en statut `fermentation`, puis les champs densité + température + pression (toujours visibles, laissables vides). Seuls les champs renseignés génèrent un `Reading` en base. L'auto-focus se place sur le champ le plus pertinent selon l'état du lot pré-sélectionné. Chaque champ est pré-rempli avec la dernière valeur mesurée pour ce type sur le lot sélectionné (depuis les readings déjà chargés côté client) ; si aucun relevé de ce type n'existe, le champ reste vide. Quand l'utilisateur change de lot via les chips, les champs se mettent à jour dynamiquement pour refléter les dernières valeurs du nouveau lot. Ce comportement s'applique également depuis la page de détail d'un lot.

- **Timers de session brewday** : les étapes timed (`mash_*`, `hop_*`, `std_boil_start`, `std_hopstand`, `hs_*`) affichent un bouton `▶`/`⏸` inline. `▶` démarre ou reprend le décompte ; `⏸` met en pause. Le timer et le cochage sont indépendants. L'alerte est déclenchée à `t = 0` : 3 bips synthétisés (Web Audio API) + notification locale (si permission accordée). La permission est demandée au premier démarrage de timer, pas au lancement de l'app. Timers persistés en `localStorage` (avec état de pause), résistance au rechargement. Voir §5.9 et `design/DESIGN_SYSTEM.md` §8.18.

- **Import BeerXML** : lors de la création d'un lot, un bouton optionnel « Importer une recette (.xml) » permet de sélectionner un fichier BeerXML. Si un fichier est fourni : (1) le lot est créé, (2) le fichier est envoyé via `POST /batches/{id}/recipe`, (3) `target_og` / `target_fg` sont pré-remplis depuis la recette si absents. L'import est aussi possible depuis la page de détail via le bouton dans la section `BrewdaySection`.

- **Brewday — affichage recette** : si un BeerXML est associé au lot, la page de détail affiche en haut de `BrewdaySection` un nom de recette + bouton supprimer, puis une ligne de cibles compacte (OG / FG / ABV / IBU / EBC / Volume). Les détails ingrédients (malts, houblons, levure, programme d'empâtage, ébullition) ne sont pas affichés — la checklist de déroulement suffit en contexte de brassage. L'import BeerXML (bouton `Upload`) est affiché à la place quand aucune recette n'est associée. Voir `design/DESIGN_SYSTEM.md` §8.15.

- **Checklist brewday interactive** : section « Déroulement » avec barre de progression (`--color-state-brewday`) et compteur `X/N`. Les étapes sont groupées en cinq sections (Empâtage / Pré-ébullition / Ébullition / Hopstand / Post-ébullition), les groupes Pré-ébullition et Hopstand n'apparaissant que si la recette contient des hops First Wort ou Aroma/Whirlpool respectivement. Hiérarchie visuelle à deux niveaux : les étapes de processus (`mash_*`, `std_*`) sont au premier niveau ; les ajouts houblons (`hop_*`, `fwh_*`, `hs_*`) sont des sous-items visuellement imbriqués sous leur étape parente (indentation + indicateur `↳`). Le premier item non coché reçoit un accent visuel distinct (fond `--bg-raised` + bordure gauche `--accent-bg`). Cocher une étape appelle `PATCH /batches/{id}/steps/{key}`. L'avancement est persisté. **Toujours visible sur la page de détail**, quel que soit le statut du lot.

- **Blocs d'information contextuels (empâtage)** : dans le groupe Empâtage, des blocs non-cochables sont insérés avant les étapes cochables pour fournir les références de session au bon moment. Ils s'affichent uniquement si une recette BeerXML est importée et que les données nécessaires sont présentes. Trois blocs distincts, dans l'ordre d'affichage :
  1. **Eau d'empâtage** : volume (`mash_water_l`) et température de frappe calculée (cf. §5.7). Visible si `mash_water_l` est disponible.
  2. **Additifs eau** : agents d'empâtage (`water_agents_mash`) et agents de rinçage (`water_agents_sparge`), affichés en sous-sections distinctes avec leur volume respectif. Visible si au moins une liste est non vide.
  3. **Grain** : liste des fermentables (nom + quantité en kg), triés par quantité décroissante, suivis des misc `USE=Mash` non-Water-Agent (herbes, épices, adjuncts ajoutés à l'empâtage) séparés par un `border-top`. Visible si `fermentables` est non vide ou si des misc mash sont présents.
  
  De plus, sous l'étape `std_sparge` : le volume de rinçage (`sparge_water_l`) est affiché en ligne info. Voir `design/DESIGN_SYSTEM.md` §8.15 pour le rendu visuel.

- **Ingrédients divers (misc) dans la checklist brewday** : les misc brewday (herbes, épices, adjuncts) issus du BeerXML apparaissent comme **sous-items cochables** dans la checklist, au même niveau visuel que les houblons (`hop_*`, `hs_*`). Ils sont intégrés dans les groupes existants selon leur `USE` (cf. §5.6). Label : `{nom} — {quantité} g`, avec détail `à {t} min` si pertinent. Les clés de step sont `misc_boil_{i}` (ébullition / flameout), `misc_hs_{i}` (hopstand/whirlpool), `misc_fwh_{i}` (premier moût). La persistance de l'état coché utilise le même mécanisme `BrewdayStep` que les autres étapes.

- **Ingrédients divers (misc) en fermentation** : les misc fermentation (`misc_fermentation` : Primary, Secondary, Bottling) issus du BeerXML sont affichés comme un **bloc info non-cochable** dans la section Fermentation, sous l'en-tête « Ajouts de fermentation ». Ce bloc liste chaque item (nom + quantité + phase d'ajout), visible uniquement si `misc_fermentation` est non vide. En V1, ces items ne génèrent pas d'étapes cochables — le brasseur y fait référence manuellement. Voir `design/DESIGN_SYSTEM.md` §8.15 et §8.20.

- **Mesures de session brewday** : certaines étapes de la checklist portent des champs de saisie numérique inline, toujours visibles sous le label. Chaque champ est pré-rempli avec la valeur prévue dans le BeerXML (affichée en `--fg-subtle`) ; dès que l'utilisateur saisit une mesure, elle passe en `--fg-default`. Saisie directe ou via boutons ±/+ (même comportement que §8.4). Sauvegarde sur `blur` via `PATCH /batches/{id}` :
  - `std_boil_start` → `preboil_volume_l` (volume au départ ébullition, pré-rempli depuis `boil_size_l`)
  - `std_chill` → `postboil_volume_l` (pré-rempli depuis `batch_size_l`) + `og_measured` (pré-rempli depuis `target_og`) + `target_pitch_temp_c` (température cible de pitching, pré-remplie depuis `yeast.temp_min_c`, persistée en base)
  - Les champs sont optionnels — l'étape peut être cochée sans les renseigner.

- **Notes de session brewday** : chaque groupe d'étapes dispose d'une zone de note libre en bas du groupe. Les groupes Pré-ébullition et Hopstand n'affichent leur zone de note que lorsqu'ils sont présents (hops First Wort ou Aroma/Whirlpool). Une zone « Note générale » est placée sous la checklist. Champs sur le lot : `brewday_note_mash`, `brewday_note_preboil` (Pré-ébullition), `brewday_note_boil`, `brewday_note_hopstand` (Hopstand), `brewday_note_postboil`, `brewday_note_session`. Sauvegarde sur `blur` via `PATCH /batches/{id}`. La note est optionnelle, sans limite de longueur définie. Si toutes les zones sont vides, aucune section « Note » n'est affichée dans les autres vues du lot (le champ `notes` général reste distinct).

- **Layout Brewday** : `BrewdaySection` est une colonne unique pleine largeur — pas de layout deux colonnes ni de système de tabs. En haut : ligne de cibles recette (ou bouton d'import). En dessous : barre de progression + checklist + notes de session. Voir `design/DESIGN_SYSTEM.md` §8.15.

- **Navigation de statut — transitions inline par section** : sur la page `/batches/{id}`, chaque section de suivi porte en bas un bouton de transition vers la phase suivante, visible uniquement quand le lot est dans le statut correspondant : bas de `BrewdaySection` → "Passer en Fermentation" (si statut = `brewday`) ; bas de la section Fermentation → "Passer en Garde" (si statut = `fermentation`) ; bas de la section Garde → "Passer en Terminé" (si statut = `garde`). Aucun bouton de navigation ← → dans le header. Une bottom sheet de confirmation est affichée avant chaque transition. Voir `design/DESIGN_SYSTEM.md` §8.17.

- **Sections collapsibles** : sur la page `/batches/{id}`, chaque section de suivi est repliable/dépliable via un toggle dans son en-tête (chevron). Par défaut : une section est **repliée** quand sa phase est passée (ex. `BrewdaySection` repliée si statut ≥ `fermentation`). L'en-tête replié affiche le titre de la section + une ligne de synthèse contextuelle (OG mesurée et ABV estimé pour BrewdaySection, dernière densité et jours de fermentation pour la section Fermentation). L'utilisateur peut déplier ou replier n'importe quelle section manuellement. Voir `design/DESIGN_SYSTEM.md` §8.17.

- **Profil de fermentation étalon** : le graphique de fermentation affiche **deux groupes de courbes distincts** sur les mêmes axes : la courbe étalon (pointillée, issue des étapes BeerXML ou d'une sigmoïde de repli) et les courbes de relevés réels (traits pleins). L'étalon est généré automatiquement par le backend lors de la transition vers `fermentation` : en priorité depuis les étapes de fermentation nommées du BeerXML (`fermentation_stages`), avec repli sigmoïde si absentes (cf. §5.8). L'utilisateur peut modifier le profil (liste de points : jour / **nom** / SG / temp / pression optionnelle) via un bouton « Modifier le profil » ouvrant une bottom sheet ; il peut revenir au profil BeerXML original via « Réinitialiser » (appel `POST /fermentation-profile/reset`). Stockage : table `FermentationProfilePoint` (cf. §5.8). Axe X du profil : `fermentation_start_at + day_offset × 86 400 000 ms`. Voir `design/DESIGN_SYSTEM.md` §8.16.

Pour les règles d'interface détaillées (tokens, composants, interactions, comportements par état du lot), voir `design/DESIGN_SYSTEM.md`.

---

## 8. Périmètre hors v1 (évolutions possibles)

Les éléments suivants sont volontairement exclus de v1. Ils pourront être ajoutés progressivement :

- **Recettes** : recette légère (nom, style, OG/FG cibles, volume), puis grain bill, hop schedule, levures
- **Équipement** : fermenteur, cuve, réfrigérateur, fût — référencé par le lot
- **Traitement de l'eau** : profil source/cible, calcul des additions de sels (scipy NNLS)
- **Conversion d'unités backend** : Pint côté serveur, query param `?unit=` sur l'API
- **Calcul IBU/EBC** automatique dans la recette
- **Multi-utilisateurs**
- **Notifications push** (rappels de mesures)
- **Application mobile native**
