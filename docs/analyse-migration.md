# Brewlab — Analyse de l'existant et décisions de cadrage

> **Document historique (2026-12-06).** Il a servi d'entrée à la rédaction de `docs/spec.md` et
> des ADR, qui priment en cas d'écart. Seuls l'arborescence (§2.4) et les règles de gestion de
> configuration (§2.5) restent des références à jour.
>
> Document d'entrée pour la rédaction de `docs/spec.md`. Il consigne les décisions déjà prises
> et l'analyse critique de l'ancien projet Brewson (`legacy/`).
> Statut des points : **[DÉCIDÉ]** = acté, ne pas rediscuter sauf contradiction forte ;
> **[PROPOSÉ]** = recommandation à valider pendant l'interview ; **[À VÉRIFIER]** = hypothèse
> non confirmée, à vérifier sur pièce (fixtures, doc, test matériel) avant de spécifier.

---

## 1. Objectifs du projet

- Système de brassage personnel (mono-utilisateur) auto-hébergé dans le homelab.
- Fonctions :
  1. Importer et suivre des recettes.
  2. Noter les mesures pendant un brassin (brewday, fermentation, garde).
  3. Automatiser certaines étapes : **d'abord la fermentation**, **ensuite l'empâtage HERMS**.
  4. **Plus tard (non prioritaire)** : créer et éditer des recettes dans l'outil. L'architecture
     de la v1 ne doit pas bloquer cette évolution (§4.5).
- **Objectif principal : reproductibilité des brassins.** Chaque décision de modèle de données
  est jugée à l'aune de : « peut-on comparer précisément prévu vs réalisé, et rejouer un brassin ? »
- Interfaces utilisables depuis PC et iPhone (PWA).
- Électronique réalisée soi-même (cartes contrôleurs).
- Objectif secondaire : **montée en compétences sur l'architecture** (pas sur l'écriture de code).
  Claude Code écrit le code ; le porteur du projet tient le rôle d'**architecte et de valideur** :
  il décide (ADR), doit **comprendre les logiques** de chaque composant, et valide lui-même
  tout ce qui touche au 230 V (§5.3, §8).

### Matériel existant

- Brew Monk B40 (envisagée comme bouilloire du HERMS), cuve inox 30 L (future cuve d'empâtage/HLT).
- Fermzilla (fermentation sous pression).
- Chambre de fermentation sur base de frigo.
- iSpindel (densimètre connecté).
- Brassins cibles : 15 à 30 L.
- Recettes gérées aujourd'hui dans Brewfather.

### Matériel prévu (achat ultérieur)

- Unitank Brewtools F40 (double enveloppe glycol).
- Groupe froid glycol (type Lindr).

Conséquence : la v1 de l'automatisation de fermentation cible **la chambre de fermentation sur
frigo** (Fermzilla dedans). L'architecture doit toutefois permettre d'ajouter plus tard un
actionneur « boucle glycol » sur une cuve à double enveloppe, sans refonte : notion de cuve
(`Vessel`) découplée du type de refroidissement (compresseur de frigo, vanne/pompe glycol).

### Infrastructure homelab (contraintes d'intégration)

- Proxmox, Docker, Traefik (instance interne `*.internal.danrez.fr` + instance externe),
  Let's Encrypt en DNS-01 (OVH), Authentik (SSO), CrowdSec, VLAN Omada.
- Prometheus/Grafana existants.
- Principe « données souveraines » : aucune donnée personnelle dans un cloud tiers.

---

## 2. Décisions de cadrage

### 2.1 Langage — [DÉCIDÉ]

- **Rust pour tout** : serveur, CLI, frontend (wasm), firmware.
- Remplace le choix antérieur de Go pour la partie recettes/stock (à consigner dans `ADR-0001`).
- Justification principale : partage de crates `no_std` (domaine, régulation, protocole) entre
  serveur, frontend et firmware.
- Exception assumée : le **service worker** de la PWA reste en JavaScript écrit à la main (~100 lignes).

### 2.2 Principe d'architecture n°1 — [DÉCIDÉ]

**La régulation et les sécurités tournent en local sur le contrôleur.** Le serveur n'envoie que
des consignes et des profils. Une panne du Wi-Fi, du broker MQTT ou du serveur ne doit ni arrêter
une fermentation en cours, ni laisser une résistance chauffer sans contrôle.

### 2.3 Gestion de configuration — [DÉCIDÉ]

- **Un seul dépôt git (monorepo)**, mais **plusieurs workspaces Cargo** :
  - workspace racine : crates partagées, serveur, CLI, frontend ;
  - un workspace par firmware (exclu du workspace racine), chacun avec son
    `rust-toolchain.toml`, son `.cargo/config.toml` et son `Cargo.lock` ;
  - les firmwares dépendent des crates partagées par chemin relatif.
- Raison : cibles, profils de compilation et unification des features incompatibles entre
  hôte (`std`) et embarqué (`no_std`).

### 2.4 Arborescence cible — [DÉCIDÉ] (spec §3, ADR-0003)

```
brewlab/
├─ Cargo.toml / Cargo.lock / rust-toolchain.toml / deny.toml   # workspace racine
├─ crates/
│  ├─ brew-core/      # no_std : unités, défaut de sonde ; phase 2 : PID, exécuteur, safety/
│  ├─ brew-proto/     # no_std (+ feature std) : messages MQTT, topics, PROTOCOL_VERSION
│  ├─ brew-domain/    # std, pur : recettes, catalogue, lots, plan, calculs, comparaison
│  ├─ brew-import/    # BeerXML / BeerJSON Brewfather → brew-domain
│  ├─ brew-server/    # axum + sqlx + rumqttc (adapters uniquement)
│  ├─ brew-web/       # Leptos CSR (wasm32)
│  ├─ brew-cli/       # import, calculs, provisioning (jamais de flash)
│  └─ brew-sim/       # phase 2 : modèles thermiques HLT + maische
├─ firmware/          # un workspace Cargo par firmware (toolchain, cible, Cargo.lock propres)
│  ├─ sensor-node/        # phase 1 : DS18B20 en lecture seule, publication MQTT
│  └─ herms-controller/   # phase 2
├─ hardware/          # phase 2 : KiCad par carte, révisions rev-A, rev-B…
├─ web/               # manifest, sw.js, icônes, polices, styles/tokens.css
├─ deploy/            # docker-compose, Dockerfile, Mosquitto (ACL), .env.example
├─ migrations/        # sqlx, forward-only
├─ fixtures/          # exports de recettes réels, golden files du protocole
├─ legacy/            # Brewson (lecture seule)
└─ docs/
   ├─ spec.md / design-system.md / protocol.md
   ├─ adr/ / design/  # ADR ; notes de conception par composant
   └─ safety/         # phase 2 : analyse de risques, essais
```

Un dossier n'est créé qu'au jalon qui le remplit (crates de phase 2 en M7).

### 2.5 Règles de gestion de configuration — [DÉCIDÉ sauf mention]

- `Cargo.lock` commité dans chaque workspace ; toolchain épinglée ; `[workspace.dependencies]`.
- Crates `esp-*` épinglées en version exacte (API partiellement `unstable`).
- CI : `cargo fmt --check`, `clippy -D warnings`, `cargo deny check`, tests, build firmware
  pour la cible ; jobs filtrés par chemin.
- Tags par composant : `server/vX.Y.Z`, `fw-sensor/vX.Y.Z`, `fw-herms/vX.Y.Z`, `hw-herms/rev-X` (ADR-0004).
- Le firmware embarque version, commit, révision de carte et `PROTOCOL_VERSION`, et les publie
  au démarrage. Le serveur ignore un appareil au protocole incompatible et le signale.
- Chaque lot enregistre les versions serveur et firmware utilisées.
- **Secrets :**
  - serveur : variables d'environnement (twelve-factor), secrets en fichiers montés, jamais dans git ;
  - firmware : **aucun secret compilé dans le binaire**. Identifiants Wi-Fi et MQTT écrits
    **par appareil** dans une partition de données en flash au moment de l'installation ;
    binaire générique, chaque appareil révocable individuellement.
- Migrations sqlx versionnées, forward-only.
- Décisions structurantes consignées en ADR (`docs/adr/`).
- [À VÉRIFIER] OTA firmware en Rust : maturité non confirmée → flash USB en v1.
- [À VÉRIFIER] Secure boot / chiffrement flash ESP32 avec l'outillage Rust : plus tard.

### 2.6 Stack technique — [PROPOSÉ]

| Couche | Choix | Remarque |
|---|---|---|
| Serveur HTTP | axum | Sert aussi le build statique de la PWA (même port, comme Brewson) |
| Base de données | SQLite (WAL) via sqlx | Suffisant pour un utilisateur ; Postgres non nécessaire |
| Messages | MQTT (Mosquitto, TLS, ACL par appareil), client `rumqttc` | |
| Temps réel vers l'UI | Server-Sent Events | Plus simple que WebSocket, reconnexion native |
| Frontend | Leptos CSR (wasm) | Partage de `brew-domain` et `brew-proto` |
| Graphiques | uPlot (JS) via `wasm-bindgen` | Avis, non mesuré : plus réaliste qu'une lib Rust pour le scrubbing tactile |
| Notifications | Web Push (VAPID) ; repli ntfy auto-hébergé | Crate `web-push` : maintenance [À VÉRIFIER] |
| Firmware | esp-hal 1.0 + embassy + esp-radio (Wi-Fi) | Cible pressentie : ESP32-C6 (RISC-V, toolchain stable) |
| Monitoring | Exposition `/metrics` vers le Prometheus existant | Les données de lot restent en base, pas dans Prometheus |

Faits vérifiés :
- esp-hal 1.0.0 est sorti le 30/10/2025 ; la partie stabilisée se limite à l'initialisation,
  GPIO/UART/SPI/I2C (async et blocking) et `time`. Le reste est derrière la feature `unstable`.
- esp-radio fournit Wi-Fi, BLE, ESP-NOW et 802.15.4 en `no_std`.
- **La coexistence 802.15.4 + Wi-Fi n'est pas possible actuellement dans esp-radio.**

Conséquence : **Wi-Fi + MQTT en v1** [DÉCIDÉ sauf objection]. Zigbee (stack tiers `zigbee-rs`,
maturité inconnue) devient un projet d'apprentissage séparé, sur un capteur secondaire.

---

## 3. Analyse critique de Brewson (`legacy/`)

### 3.1 Verdict — [DÉCIDÉ]

- **On repart de zéro pour le code et le modèle de données.**
  - Backend Python (FastAPI/SQLModel) incompatible avec « Rust partout ».
  - Frontend SvelteKit remplacé par Leptos.
  - Base de code non maîtrisée, sans décisions d'architecture documentées.
  - Plusieurs décisions d'architecture contredisent le nouveau projet (§3.3).
- **La vraie valeur de Brewson est son design UX/UI**, qui sert de base au nouveau projet :
  - `DESIGN_SYSTEM.md` presque entièrement (principes, tokens, table des états §7, règles de
    format §9, accessibilité §11, anti-patterns §12), après corrections (§3.5) → `docs/design-system.md` v27.
  - `SPEC.md` comme référence pour les **parcours et fonctionnalités UX** (Hero Batch, saisie en
    bottom sheet, checklist brewday, cibles vs réel, profil étalon) ainsi que pour les règles de
    parsing et les calculs. Son modèle de données et son API ne sont **pas** repris (§3.4, §4).
  - Section « Décisions architecturales » du `CLAUDE.md` Brewson → ADR (gardées ou révisées).
- **Aucune donnée à migrer** : Brewson n'a jamais été utilisé en conditions réelles.
  Le nouveau modèle de données est donc libre de toute contrainte de compatibilité.
- Le code Brewson n'est **pas** copié dans le dépôt.

### 3.2 Ce que Brewson fait bien (à conserver)

- Principes UX : mains mouillées, mobile-first, 2 clics max pour une mesure, dark mode par défaut,
  chiffres en monospace, cibles tactiles ≥ 48 px.
- Unités canoniques en base (SG, °C, bar, L), conversion purement à l'affichage.
- Distinction `BatchEvent` (qualitatif) / `Reading` (quantitatif) / `Note`.
- Pattern « Cible vs Réel » sur les mesures inline du brewday.
- Profil étalon superposé aux mesures sur le graphique de fermentation.
- Checklist brewday dérivée de la recette, groupes Empâtage / Pré-ébullition / Ébullition /
  Hopstand / Post-ébullition.
- Parsing détaillé BeerXML (houblons par `USE`, misc, additifs eau mash/sparge).
- Calcul de la température de frappe (formule correcte en métrique).
- Build statique servi par le backend sur le même port.

### 3.3 Décisions Brewson à réviser

| Brewson | Problème | Nouveau projet |
|---|---|---|
| ABV et conversions calculés uniquement côté frontend | Deux implémentations potentielles | Calculs dans `brew-domain`, compilé pour le serveur et le wasm |
| `target_og`/`target_fg` sur `Batch`, pas d'entité Recipe | Pas de reproductibilité | Recette versionnée, immuable, copiée dans le lot |
| Timers en `localStorage` | Pas de trace des durées réelles ; ne fonctionne pas en arrière-plan sur iOS | État d'exécution côté serveur (§4.3) |
| JWT stocké côté client, compte créé par `/setup` | Jeton exposé au XSS ; doublon avec le SSO existant | Authentik (OIDC ou forward auth) + cookie de session `HttpOnly; Secure; SameSite=Strict` |
| Alerte Web Audio « jouée même en arrière-plan » (§8.18 du design system) | **Faux sur iOS** : une PWA en arrière-plan est suspendue | Notification Web Push émise par le serveur |
| IDs entiers auto-incrémentés | Incompatible avec la saisie hors ligne | UUIDv7 générés par le client (clé d'idempotence) |
| Workbox | Dépendance Node dans un projet Rust | Service worker écrit à la main |

### 3.4 Défauts du modèle de données Brewson

| Brewson (SPEC) | Problème | Correction (§4) |
|---|---|---|
| `Batch` porte 6 champs `brewday_note_*` et `og_measured`, `preboil_volume_l`, `postboil_volume_l`, `target_pitch_temp_c` en colonnes | Chaque nouvelle mesure ou phase demande une migration | `Measurement` et `Note` génériques, rattachés à une phase ou une étape |
| `recipe_xml` brut sur `Batch`, re-parsé à chaque requête | Un changement de parser modifie rétroactivement les anciens lots | `RecipeVersion` parsée une fois en types du domaine ; source brute + hash conservés |
| Clés d'étapes indexées (`hop_{n}`), libellés recalculés depuis le XML | Un réimport ou un changement de tri décale les index : coches mal attribuées | Plan de brassage matérialisé au démarrage du lot (`PlannedStep`, ID stable) |
| `FermentationProfilePoint` (jour, SG, temp) | Mélange courbe affichée et programme de régulation | `ControlProfile` (exécutable) et `ExpectedCurve` (prédiction) séparés |
| `Reading.unit` stocké alors que les unités sont canoniques | Redondant, source d'incohérence | Newtypes Rust ; pas de colonne unité |
| Pas de source sur les relevés | Ingérable avec l'automatisation | `source` + calibration du capteur ; télémétrie dans une table séparée |
| Statut en chaîne, effets de bord dans le `PATCH` | Logique métier dans la couche HTTP | `enum` + machine à états dans `brew-domain` |
| Suppression physique des relevés | Corrections non traçables | Suppression logique + journal des corrections (léger) |
| Équipement « hors v1 » | Les contrôleurs sont rattachés à des cuves ; la frappe dépend de l'inertie de la cuve | `EquipmentProfile` en v1 |

### 3.5 Corrections à apporter au design system (v26 → v27)

- §8.13 : emojis ✎ et 🗑 → icônes Lucide `Pencil` et `Trash2` (contradiction avec §10 et §12).
- §8.20 : token `--text-secondary` inexistant → `--fg-subtle` ou `--fg-muted`.
- Icône `Tasting` : `wine` (CLAUDE.md) vs `BottleWine` (design system) → choisir une valeur unique.
- §8.15 : confirmation de suppression par dialogue natif → bottom sheet, comme ailleurs.
- Ordre du document : §8.12 placé après §8.20 ; entrées v13/v14 et v23/v24 du journal inversées.
- §8.18 : timers à réécrire (état côté serveur, alerte par Web Push, plus d'affirmation sur
  l'audio en arrière-plan).
- §0 : vérifier que l'icône respecte la zone de sécurité d'une icône `maskable`.
- **À ajouter :**
  - états de l'automatisation : contrôleur connecté / hors ligne, régulation active,
    forçage manuel, alarme (avec niveaux de gravité) ;
  - tokens correspondants ;
  - règle UX pour les actions sur actionneurs : confirmation explicite, affichage de qui pilote
    (profil automatique ou forçage manuel), valeurs bornées.
- Le design system ne va **pas** dans `CLAUDE.md` : il devient une skill Claude Code chargée
  à la demande.

### 3.6 Points de la SPEC à vérifier sur pièce

- [À VÉRIFIER] « Bloc `FERMENTATION/FERMENTATION_STEP` (BeerXML v2 / Brewfather) » : BeerXML 1.0
  ne contient pas ce bloc et BeerXML 2 n'a quasiment pas été adopté. Vérifier sur les exports
  réels de `fixtures/recipes/` avant de spécifier le parser. BeerJSON décrit nativement une
  procédure de fermentation.
- [À VÉRIFIER] API Brewfather (REST avec clé) : périmètre et conditions d'usage non confirmés.
- Formule de frappe (§5.7 SPEC) : `T_strike = T_mash + 0.411 × (M_grain / V_mash) × (T_mash − T_grain)`
  est correcte en métrique, mais ignore l'inertie thermique de la cuve → correction via
  `EquipmentProfile`.
- Profil étalon : interpolation linéaire de la SG entre étapes peu réaliste ; acceptable pour
  l'affichage, à ne pas utiliser pour la régulation.

---

## 4. Nouveau modèle de données — [PROPOSÉ]

### 4.1 Principes

- **Immutabilité de ce qui a été brassé** : une recette brassée ne change plus ; une modification
  crée une nouvelle version.
- **Prévu vs réalisé partout** : chaque cible (température, durée, volume, densité) a sa mesure
  réelle associée, et l'écart est calculable.
- **Traçabilité** : chaque mesure connaît sa source, son instrument et sa calibration ;
  chaque lot connaît les versions logicielles qui l'ont piloté.
- Horodatages en UTC, affichage Europe/Paris ; contrôleurs synchronisés par SNTP.
- Identifiants UUIDv7.

### 4.2 Entités principales

| Entité | Rôle | Champs clés (indicatifs) |
|---|---|---|
| `Recipe` | Identité d'une recette | nom, style |
| `RecipeVersion` | Version d'une recette (`draft` modifiable / `published` immuable, cf. §4.5) | n° de version, ingrédients et procédures typés, cibles déclarées et calculées, origine (import + source brute + hash + format, ou saisie) |
| `WaterProfile` | Profil d'eau (source, cible, dilution), cf. §4.5 | ions en mg/L, pH, alcalinité, date, origine |
| `EquipmentProfile` | Matériel et ses caractéristiques | rendement, pertes, volume mort, taux d'évaporation, inertie thermique des cuves |
| `Vessel` / `Device` / `Sensor` | Cuves, contrôleurs, capteurs | rattachement cuve ↔ contrôleur, révision carte, version firmware |
| `SensorCalibration` | Calibration datée d'un capteur | offset / points de calibration, date |
| `Batch` | Lot | statut, `recipe_version_id`, copie de la recette, du profil d'équipement et du profil d'eau source, versions logicielles |
| `PlannedStep` | Plan de brassage matérialisé au démarrage | ID stable, type (palier, ajout, ébullition…), parent, cibles, durée prévue, état d'exécution |
| `Measurement` | Fait mesuré sur un lot | type, valeur canonique, horodatage, `source`, capteur, calibration, `planned_step_id` ou phase |
| `Telemetry` | Série haute fréquence d'un capteur | capteur, horodatage, valeur ; agrégation dans le temps |
| `BatchEvent` | Événement qualitatif | type (DryHop, ColdCrash…), horodatage, notes |
| `Note` | Note libre | phase ou étape, horodatage, contenu |
| `ControlProfile` | Programme exécutable de régulation | segments : maintien / rampe, consigne, durée **ou** condition de sortie (densité stable N h, SG ≤ X), pression |
| `ExpectedCurve` | Prédiction affichée | points (jour, SG, temp, pression), générés depuis la recette |
| `Correction` | Journal des corrections | entité, ancienne / nouvelle valeur, date |

### 4.3 Exécution des étapes (remplace les timers frontend)

- `PlannedStep` porte `started_at`, les intervalles de pause, `ended_at`, `checked_at`.
- Le serveur est la source de vérité ; le client calcule seulement l'affichage du décompte.
- À l'échéance, le serveur émet une notification Web Push.
- Pour le HERMS, ces mêmes étapes forment le programme envoyé au contrôleur d'empâtage :
  **la checklist et le programme d'automatisation sont le même objet.**

### 4.4 Statuts du lot

- Proposition : `planned` → `brewday` → `fermentation` → `garde` → `terminé`.
- `planned` (nouveau) : préparation (eau, automatismes) avant le jour de brassage.
- Transitions autorisées et effets de bord (début de fermentation, génération des profils)
  définis dans `brew-domain`.

### 4.5 Préparer la création de recettes et la chimie de l'eau (évolutions futures) — [PROPOSÉ]

La création de recettes n'est pas dans la v1, mais six choix de la v1 la rendent possible
sans refonte :

1. **Modèle de recette natif, indépendant des formats d'import.** `RecipeVersion` est un type
   du domaine complet (fermentables, houblons, levures, misc, eau, empâtage, ébullition,
   fermentation). BeerXML, BeerJSON et Brewfather ne sont que des **adapters** d'entrée vers
   ce modèle. Créer une recette revient alors à remplir ce modèle depuis l'UI plutôt que
   depuis un fichier : aucune nouvelle structure à inventer.
2. **Brouillon et version publiée.** Une recette a des versions `draft` (modifiables) et
   `published` (immuables). Une version devient immuable dès qu'un lot l'utilise. En v1, un
   import crée directement une version publiée ; l'édition ajoutera simplement le brouillon.
3. **Lignes d'ingrédients autoportantes.** Chaque ligne porte toutes les propriétés utiles au
   calcul (couleur, potentiel, acides alpha, atténuation, forme…), plus une référence
   optionnelle `ingredient_ref`. Un catalogue d'ingrédients (et plus tard le stock) pourra
   être ajouté sans migrer les recettes existantes.
4. **Moteur de calcul dans `brew-domain` dès la v1** : OG, FG, ABV, IBU, couleur, volumes,
   température de frappe, en fonction de la recette **et** de l'`EquipmentProfile`.
   La v1 en a besoin pour afficher et vérifier les cibles des recettes importées ;
   l'éditeur le réutilisera tel quel (recalcul en direct dans la PWA via le wasm).
   Formules et références choisies consignées en ADR (ex. IBU Tinseth, couleur Morey — à valider).
   Les cibles déclarées par le fichier source sont conservées à côté des valeurs calculées,
   pour détecter les écarts entre l'outil et Brewfather.
5. **Export symétrique de l'import** : prévoir dès la conception de `brew-import` un export
   BeerJSON (et BeerXML si utile), pour ne jamais enfermer les recettes dans l'outil.
6. **Chimie de l'eau modélisée dès la v1, calculée plus tard :**
   - `WaterProfile` : ions en mg/L (Ca²⁺, Mg²⁺, Na⁺, Cl⁻, SO₄²⁻, HCO₃⁻), pH, alcalinité, date et
     source (analyse du distributeur, mesure, profil type) ; types `source`, `cible`, `dilution`.
   - La recette référence un profil cible, les volumes d'eau (empâtage, rinçage) et des
     **lignes d'ajouts typées** : sels (gypse, CaCl₂, sel d'Epsom, bicarbonate…) et acides
     (lactique, phosphorique, malt acide), chacune avec son type et sa concentration, pas
     seulement un nom.
   - Le lot garde une **copie datée du profil d'eau source réellement utilisé** : l'eau du
     robinet varie dans le temps, c'est une variable de reproductibilité.
   - Les fermentables portent ce qu'il faut pour estimer plus tard le pH d'empâtage (type,
     couleur, et un champ optionnel « pH en eau distillée »).
   - Le pH mesuré est déjà un `Measurement` (empâtage, pré-ébullition, fin de fermentation).
   - Calculs, par ordre de difficulté : profil résultant d'un jeu d'ajouts (stœchiométrie,
     exact) ; alcalinité résiduelle ; estimation du pH d'empâtage (modèles approchés, à
     comparer aux mesures) ; recherche automatique des ajouts pour atteindre une cible
     (optimisation sous contraintes). Seul le premier est envisageable en v1.

Hors v1 : éditeur de recette, catalogue d'ingrédients, stock, estimation du pH d'empâtage,
calcul automatique des ajouts de sels.

---

## 5. Firmware et électronique

### 5.1 Contrôleur de fermentation — [PROPOSÉ]

- Régulation en cascade : température bière (sonde en doigt de gant) → consigne air → froid / chaud.
- Compresseur du frigo : temps d'arrêt minimal 3 à 5 min (anti-court-cycle).
- Chauffage : ceinture ou câble chauffant.
- Plus tard (matériel non encore acheté) : pilotage d'une vanne ou pompe sur la boucle glycol
  d'un unitank à double enveloppe. Hors v1, mais prévu dans l'abstraction des actionneurs.
- Sondes : DS18B20 calibrées au point de glace (suffisantes en fermentation).
- Écran et réglage de la consigne directement sur l'appareil.
- Ingestion iSpindel (sait publier en MQTT).

### 5.2 Contrôleur HERMS — [PROPOSÉ]

- Résistance de la HLT par SSR à passage par zéro, modulation par trains d'ondes.
- PID en cascade : température maische (sortie) → consigne HLT.
- Sondes PT100 + MAX31865 (maische, HLT).

### 5.3 Sécurités — [DÉCIDÉ]

**Principe directeur : la sécurité des personnes et du matériel ne repose jamais sur le seul
logiciel.** Le code étant écrit par Claude, toute situation dangereuse (surchauffe, chauffe à sec,
SSR collé, défaut d'isolement) doit être couverte par une protection **matérielle** qui agit même
si le firmware est faux, planté ou malveillant. Le logiciel apporte la qualité de régulation et
une deuxième barrière, pas la première.

**Matérielles, indépendantes du firmware :**
- thermostat à réarmement manuel sur la HLT ;
- contacteur en amont du SSR (un SSR claque le plus souvent en restant fermé) ;
- détection de niveau d'eau (anti-chauffe à sec) ;
- détecteur de débit sur la pompe ;
- watchdog matériel ;
- différentiel 30 mA, mise à la terre de la cuve, boîtier IP adapté, séparation physique
  basse tension / 230 V ;
- buzzer et coupure locale : **une alarme de sécurité ne dépend jamais d'une notification.**

**Logicielles :**
- consignes reçues validées et bornées sur le contrôleur (ex. HLT > 85 °C refusée), avec la
  même fonction de `brew-core` que côté serveur ;
- dernier profil et consigne persistés en flash (reprise après coupure).

**Méthode de validation (par le porteur du projet) :**
- **Analyse de risques écrite avant le câblage** (`docs/safety/analyse-risques.md`) : pour chaque
  danger, cause, conséquence, barrière matérielle, barrière logicielle, test de vérification.
  Rédigée par Claude, relue et validée par le porteur du projet.
- **Schéma de puissance 230 V conçu et validé par le porteur du projet**, sans dépendre du code :
  protection en tête, différentiel 30 mA, sections de câbles, terre, contacteur, thermostat à
  réarmement manuel, séparation basse tension / puissance. Référence : NF C 15-100.
- **Validation par l'essai plutôt que par la lecture du code** : tests d'injection de défauts sur
  banc, réalisés à la main et consignés (`docs/safety/essais/`) :
  - firmware planté ou bloqué (watchdog → sorties coupées) ;
  - sonde débranchée, court-circuitée ou valeur aberrante ;
  - perte du Wi-Fi, du broker, du serveur ;
  - consigne hors bornes envoyée par MQTT ;
  - SSR forcé fermé → le thermostat à réarmement manuel coupe ;
  - cuve vide → la détection de niveau interdit la chauffe ;
  - pompe arrêtée → le détecteur de débit coupe.
- Validation en simulation (`brew-sim`) avant tout matériel.
- Banc d'essai avec LED à la place des relais tant que le firmware n'est pas validé ;
  premier essai en puissance sur charge résistive surveillée, cuve pleine, en présence.
- **Aucune mise en service en puissance sans que l'ensemble des essais soit passé et consigné.**

### 5.4 Architecture firmware — [PROPOSÉ]

- Tâches embassy séparées par criticité :
  - `control_task` : sondes, PID, sécurités, sorties — **ne dépend jamais du réseau** ;
  - `net_task` : Wi-Fi, MQTT, reconnexion, file de télémétrie bornée (on perd des points
    plutôt que de bloquer la régulation) ;
  - `ui_task` : écran, encodeur ;
  - stockage : configuration et profil courant en flash (`sequential-storage` à évaluer).
- Communication par canaux `embassy-sync`, pas d'état global mutable partagé.

### 5.5 Protocole MQTT — [PROPOSÉ]

- Topics versionnés : `brewlab/v1/{device_id}/telemetry`, `…/state`, `…/cmd`,
  LWT `…/status` (détection hors ligne).
- Payload JSON en v1 (lisible avec `mosquitto_sub`) ; passage à postcard/CBOR possible plus tard.
- Golden files des messages sérialisés dans `brew-proto/tests/` : un changement incompatible
  fait échouer la CI et impose d'incrémenter `PROTOCOL_VERSION`.

---

## 6. PWA

### 6.1 Contraintes iOS (vérifiées)

- Web Push uniquement pour une web app **installée sur l'écran d'accueil** (iOS ≥ 16.4), et la
  demande de permission doit suivre une action directe de l'utilisateur.
- Declarative Web Push disponible depuis iOS 18.4 (notification affichée sans service worker) ;
  garder le format standard en repli.
- Sur iOS 26, un site ajouté à l'écran d'accueil s'ouvre par défaut comme web app.
- Pas de Background Sync sur iOS.
- Stockage effacé après 7 jours d'inactivité si l'app n'est pas installée ; une app installée
  en est exemptée.
- Screen Wake Lock disponible à partir d'iOS 18.4.
- [À VÉRIFIER] Web Push dans l'UE : certaines sources le disent indisponible ; Apple serait revenu
  en 2024 sur le retrait des web apps de l'écran d'accueil dans l'UE. Tester sur l'iPhone.
- [À VÉRIFIER] Cookies séparés entre Safari et la web app installée : prévoir une connexion
  initiale dans l'app et une session longue.

### 6.2 Exigences

- **Manifest** : `id`, `start_url`, `scope`, `display: standalone`, `theme_color` /
  `background_color` alignés sur le dark mode, icônes 192 / 512 + `maskable`, `apple-touch-icon`.
- **HTTPS** valide via le Traefik interne (déjà en place) ; pas d'exposition publique.
  Accès hors domicile par VPN (WireGuard). Les notifications arrivent hors domicile sans exposer
  le serveur (elles transitent par le service de push d'Apple).
- **Service worker** : précache de l'app shell versionné par hash de build ; **pas** de mise en
  cache des réponses d'API authentifiées ; mise à jour contrôlée (bandeau « Nouvelle version »,
  `skipWaiting` sur action de l'utilisateur uniquement).
- **Hors ligne** : file d'envoi en IndexedDB, UUID client comme clé d'idempotence, upsert serveur,
  synchronisation sur `online` et `visibilitychange`. Dernier état connu en IndexedDB pour
  l'affichage hors ligne. `navigator.storage.persist()`. Le serveur reste la source de vérité.
- **Temps réel** : SSE, resynchronisation sur `visibilitychange`.
- **Brewday** : Wake Lock, `viewport-fit=cover`, `env(safe-area-inset-*)`.
- **Sécurité** : CSP stricte (`'wasm-unsafe-eval'` pour le wasm — [À VÉRIFIER] mot-clé exact),
  pas d'`unsafe-inline` ; cookies `HttpOnly`, `Secure`, `SameSite=Strict` ; protection CSRF.
  Avec le forward auth Authentik, exclure `/manifest.webmanifest`, `/sw.js` et les icônes de
  l'authentification (le navigateur les récupère sans cookies), ou faire l'OIDC dans le serveur.
- **Performance** : wasm compilé avec `opt-level = "z"` + `lto`, `wasm-opt`, compression brotli
  dans Traefik ; fichiers hashés `immutable`, `index.html` et `sw.js` en `no-cache`.

---

## 7. Sécurité réseau — [DÉCIDÉ]

- Contrôleurs dans un VLAN IoT isolé, ne parlant qu'au broker MQTT.
- MQTT en TLS, un identifiant et une ACL par contrôleur (un contrôleur de fermentation ne peut
  pas publier sur les topics du HERMS).
- Aucune exposition publique du système (il pilote des résistances en 230 V).

---

## 8. Méthode de développement avec Claude Code — [DÉCIDÉ]

### 8.1 Rôles

Claude Code écrit **tout le code**. Le porteur du projet est **architecte et valideur** : il ne relit
pas chaque ligne, mais il doit comprendre chaque logique et valide les décisions et la sécurité.

| Zone | Qui écrit | Ce que valide le porteur du projet |
|---|---|---|
| Échafaudage, CI, API, UI, parser, migrations | Claude Code | Le plan (plan mode) et le résultat fonctionnel ; tests et revue par sous-agent |
| `brew-domain`, `brew-proto` (modèle, protocole) | Claude Code | Les ADR et le modèle (schémas, machine à états, contrat MQTT) |
| `brew-core` (PID, bornes) et code de sécurité des firmwares | Claude Code | La **note de conception** de chaque mécanisme, la revue du `safety-reviewer`, et les **essais d'injection de défauts** (§5.3) |
| Schéma de puissance 230 V et protections matérielles | Conçu avec Claude | **Validation complète par le porteur du projet**, indépendamment du code |

### 8.2 Comprendre sans écrire le code

- **Une ADR par décision structurante**, rédigée par Claude : contexte, options étudiées, décision,
  conséquences. C'est le support principal de la montée en compétences sur l'architecture.
- **Une note de conception par composant** (`docs/design/<composant>.md`) **avant** son
  implémentation : responsabilités, flux de données, diagramme, états, cas de panne et
  comportement attendu. Le code est ensuite vérifié contre cette note (sous-agent de revue).
- Demander à Claude d'expliquer un mécanisme sur pièce (« explique comment la `control_task`
  réagit à une sonde débranchée, avec les lignes concernées ») plutôt que de lire tout le code.
- Le style de sortie « Explanatory » de Claude Code (s'il existe toujours — [À VÉRIFIER] via
  `/config`) ajoute des explications pendant l'implémentation.

### 8.3 Outillage

- `CLAUDE.md` court (commandes, règles d'architecture, workflow) ; `CLAUDE.md` dédié dans `firmware/`.
- Hooks : `cargo fmt` après chaque édition ; `clippy` + tests avant la fin d'une tâche.
- Permissions : interdiction de lire `.env` et les secrets ; interdiction de flasher un contrôleur
  (action toujours manuelle).
- **Code de sécurité** (`brew-core/src/safety/`, `firmware/*/src/safety/`) : Claude peut le modifier,
  mais toute modification exige (1) une mise à jour de la note de conception et de l'analyse de
  risques, (2) une revue par le sous-agent `safety-reviewer`, (3) de rejouer les essais concernés
  avant tout nouveau flash d'un contrôleur relié à la puissance. Un hook signale chaque
  modification de ces dossiers pour qu'elle ne passe pas inaperçue.
- Skills projet : `design-system`, `proto-change`, `new-adr`, `design-note`.
- Sous-agents : `safety-reviewer`, `security-reviewer`, `architecture-reviewer`
  (conformité du code aux ADR et notes de conception) ; `/code-review` avant chaque commit.
- Routine : note de conception → plan mode → tranche verticale + tests → revue → commit → `/clear`.

### 8.4 Jalons

| # | Jalon | Vérification de fin de jalon |
|---|---|---|
| M0 | Échafaudage : workspaces, toolchain, CI, `deny.toml`, hooks, crates vides | `cargo test` vert ; build du firmware vide pour la cible |
| M1 | `brew-domain` : unités, conversions, machine à états du lot | Tests de propriétés (aller-retour SG ↔ °P) |
| M2 | `brew-import` : BeerXML, BeerJSON, Brewfather | Golden tests sur les exports réels de `fixtures/recipes/` |
| M3 | Stockage et API (lots, mesures, recettes) | Tests d'API de bout en bout : import d'une recette des fixtures → création d'un lot → saisie de mesures → lecture |
| M4 | PWA : shell, `tokens.css`, page `/demo`, bottom sheet, saisie de mesure | Captures Playwright sous WebKit ; test manuel sur iPhone installé |
| M5 | `brew-sim` + PID et sécurités dans `brew-core` | Simulation de 14 jours en accéléré ; dépassement de consigne sous un seuil à fixer |
| M6 | Firmware de fermentation sur banc (LED à la place des relais) | Coupure Wi-Fi pendant la régulation : la régulation continue |
| M7 | Intégration MQTT, iSpindel, Web Push | De bout en bout : consigne depuis l'iPhone → télémétrie → notification |
| M8 | HERMS : analyse de risques, schéma de puissance, simulation thermique | Analyse de risques et schéma validés par le porteur du projet |
| M9 | HERMS : sécurités matérielles câblées, puis firmware et régulation | Tous les essais d'injection de défauts passés et consignés avant mise en puissance |

---

## 9. Git
- Commits au format Conventional Commits ; scopes à jour dans `CLAUDE.md`. Le hook commit-msg
  refuse les autres formats.
- Un commit par étape logique, sur une branche `feat/…` ou `fix/…`, jamais sur `main`.
- Ne jamais pousser, fusionner, ni contourner un hook : Fab s'en charge.
- Si un hook échoue : corriger la cause, ne pas le contourner.

## 10. Questions ouvertes pour l'interview — tranchées

> Toutes tranchées dans la spec (§2 et §17) : 1 → I4, 2 → I10, 3 → Leptos (ADR-0020 à venir),
> 4 → éditeur en v1 et formules §6, 5 → fichiers exportés (I2), 6 → I9 (M7), 7 → spec §17,
> 8 → jalon M7, 9 → spec §12, 10 → I11. Liste conservée pour l'historique.

1. Microcontrôleur : ESP32-C6 (RISC-V, toolchain stable, 802.15.4 pour plus tard) ou ESP32-S3
   (plus de RAM et de GPIO pour un écran) ?
2. Authentification : OIDC directement dans le serveur, ou forward auth Authentik via Traefik ?
3. Frontend : Leptos confirmé, malgré la troisième cible (wasm) et la courbe d'apprentissage ?
4. Gestion du stock d'ingrédients et création de recettes : confirmés hors v1 ; quelles
   formules de calcul retenir (IBU, couleur) pour rester cohérent avec Brewfather ?
5. Import Brewfather : fichiers exportés seulement, ou API ?
6. Intégration de la B40 : pilotable de l'extérieur ou non (conditionne le rôle de la bouilloire) ?
7. Pression : capteur de pression sur le Fermzilla en v1 ?
8. Seuils de validation de la régulation (dépassement admissible, stabilité) ?
9. Rétention de la télémétrie : résolution et durée de conservation ?
10. Notifications : Web Push seul, ntfy seul, ou les deux ?