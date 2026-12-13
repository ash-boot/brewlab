# Design System — Brewlab (v30)

> Document de référence pour toute décision visuelle et interactionnelle. À lire
> avant toute modification UI. À faire évoluer intentionnellement, pas à accumuler.
>
> v27 : reprise du design system Brewson v26 (`legacy/DESIGN_SYSTEM.md`) avec les
> corrections de `docs/analyse-migration.md` §3.5, l'alignement sur `docs/spec.md`
> et une nouvelle section sur l'automatisation (§4.5, §8.21, §8.22).
> v28 : fermentation observée et non régulée (spec I25) — plan de fermentation (§8.16),
> suivi et alarmes (§8.21), écrans de phase 1 à concevoir (§8.23).
> v29 : interface adaptative iPhone / PC (Material 3, §6.7–§6.8), supervision haute
> performance ISA-101 et alarmes ISA-18.2 (§1, §4, §8.21), plateformes (§0 ter),
> corrections de plateforme et de contraste (ADR-0012).
> v30 : statut `abandonné` et suppression limitée aux lots `planned` (spec §7.1). Chargé par
> Claude Code via la skill `design-system`, jamais recopié dans `CLAUDE.md`.

## 0. Identité visuelle de l'application

L'icône de l'application est un logo personnalisé représentant un **cône de houblon stylisé intégrant un engrenage** — évocation directe du brassage artisanal et du suivi technique. Fond blanc dans un cercle, contours verts et bleus.

Fichier source : `web/icons/icon-source.png` (résolution originale, fond blanc).

Déclinaisons requises dans `web/icons/` :

| Fichier | Taille | `purpose` (manifest) | Usage |
|---|---|---|---|
| `favicon-32.png` | 32×32 px | — | Onglet navigateur |
| `icon-192.png` | 192×192 px | `any` | Manifest |
| `icon-512.png` | 512×512 px | `any` | Manifest, splash screen |
| `icon-maskable-512.png` | 512×512 px | `maskable` | Lanceurs qui découpent l'icône (Android, ChromeOS) |
| `apple-touch-icon.png` | 180×180 px | — | Écran d'accueil iOS |

Le fond blanc de l'icône est conservé tel quel — ne pas rogner sur fond transparent (le cercle blanc est partie intégrante du design).

**Zone de sécurité `maskable` (correction v27).** Un lanceur peut découper une icône `maskable` en cercle, en carré arrondi ou en « squircle ». Seul le **cercle central de 80 % du côté** (rayon 40 %, soit 204 px sur 512) est garanti visible. Le logo actuel occupe tout le carré : utilisé tel quel en `maskable`, les bords de l'engrenage et du cône seraient rognés. Règles :

- `icon-maskable-512.png` est une déclinaison dédiée : fond blanc **plein cadre** (jusqu'aux bords), logo réduit pour que son cercle tienne dans le cercle de sécurité (diamètre ≤ 400 px sur 512, marge comprise).
- Ne jamais déclarer `"purpose": "any maskable"` sur un même fichier : `icon-192.png` et `icon-512.png` restent en `any`, la variante dédiée en `maskable`.
- `apple-touch-icon.png` : iOS arrondit lui-même les coins et n'accepte pas la transparence — fond blanc plein cadre, logo avec la même marge que la variante `maskable`.
- [À VÉRIFIER — M4] rendu réel sur l'iPhone installé et dans l'aperçu « Maskable » des outils de développement Chromium (Application → Manifest).

Le `manifest.webmanifest` référence les trois icônes 192/512/maskable. Le `<link rel="icon">` de `index.html` pointe vers `favicon-32.png`, le `<link rel="apple-touch-icon">` vers `apple-touch-icon.png`.

---

## 0 bis. Portée de ce document et correspondance des noms

Ce document est la source de vérité **visuelle et interactionnelle** de Brewlab. Il reprend le design system de Brewson v26 (`legacy/DESIGN_SYSTEM.md`, cf. ADR-0007) avec les corrections v27.

La source de vérité des **données, de l'API et des comportements serveur** est `docs/spec.md`. Quand ce document nomme une donnée, il utilise le vocabulaire de la spec. Correspondance avec les noms hérités de Brewson, encore visibles dans certains schémas :

| Nom hérité (Brewson) | Nom Brewlab (spec) |
|---|---|
| `Reading` (relevé) | `Measurement` (mesure) ; la télémétrie des capteurs est `Telemetry` |
| `BatchNote` | `Note` (avec `phase` ou étape) |
| `BrewdayStep`, clés `mash_{n}`, `hop_{n}`, `std_*`… | `PlannedStep` (UUID stable, `kind`, `group`) ; les clés ne servent plus qu'à désigner des **types** d'étape dans ce document |
| `recipe_xml`, `RecipeParsed` | `RecipeVersion` (contenu typé + fichiers source) |
| `target_og`, `target_fg` sur le lot | Cibles **déclarées** de la recette copiée dans le lot (spec I15) |
| `og_measured`, `preboil_volume_l`, `postboil_volume_l`, `target_pitch_temp_c` | `PlannedStep.planned` / `PlannedStep.actual` de l'étape concernée |
| `brewday_note_*` | `Note` rattachée à la phase (`mash`, `preboil`, `boil`, `hopstand`, `postboil`, `session`) |
| `fermentation_start_at` | `pitched_at` |
| `FermentationProfilePoint` (profil étalon) | `FermentationPlan` et ses segments (§8.16, spec §8.1) |
| Endpoints `/api/v1/...` de la SPEC Brewson | Endpoints de `docs/spec.md` §11.1 |
| Chart.js | uPlot (via `wasm-bindgen`) |
| « BeerXML » dans les sections héritées | La recette importée (`RecipeVersion`), quel que soit le format source |
| Composants Svelte | Composants Leptos (mêmes noms fonctionnels) |

---

## 0 ter. Plateformes cibles

| Plateforme | Usage principal | À respecter |
|---|---|---|
| iPhone, iOS ≥ 18.4, web app installée | Brassage, mesures, alertes | Pas de vibration ni de retour haptique ; son coupé en mode silencieux sauf session audio `playback` (§8.18) ; clavier qui recouvre la page (§8.3) ; clavier numérique à virgule (§8.4) |
| PC, Brave | Recettes, comparaison, suivi | Installable ; notifications seulement si Brave tourne et que « Utiliser les services Google pour la messagerie push » est activé |
| PC, Firefox (Linux) | Idem, dans un onglet | Pas d'installation ; notifications seulement navigateur ouvert |

- La mise en page dépend de la **largeur de fenêtre**, l'interaction du **type de pointeur** (§6.7) ; jamais du type d'appareil détecté.
- Les notifications n'ont **aucun bouton d'action** (absents sur iOS) : un tap ouvre l'écran concerné. L'iPhone est le canal d'alerte de référence ; sur PC, la liste des alarmes (§8.21.5) fait foi.
- Barre système : `html` et `body` ont la couleur `--bg-base` (Safari 26 ignore `theme-color` et échantillonne la page) ; aucun en-tête fixe d'une autre couleur en haut de page. La balise `theme-color` reste déclarée (barre de titre de l'app installée dans Brave).

---

## 1. Principes directeurs

1. **La donnée d'abord.** L'UI existe pour rendre visibles une densité, une
   température, une courbe de fermentation. Tout ornement qui concurrence la
   lecture de la donnée est un bug visuel.
2. **Les chiffres sont en monospace.** Toute valeur numérique (SG, °C, bar, min)
   utilise la famille mono. Non négociable — c'est ce qui empêche les valeurs
   de "danser" quand elles changent.
3. **Mains mouillées sur iPhone, souris et clavier sur PC.** Sur iPhone, l'app est
   utilisée debout dans la brasserie, souvent d'une seule main : cibles tactiles
   ≥ 48 px, pas de survol critique, interactions dans la moitié basse de l'écran
   (zone pouce). Sur PC, la même app s'adapte (§6.7) : navigation latérale,
   panneaux côte à côte, survol, raccourcis clavier. Mobile d'abord, jamais
   mobile seulement.
4. **Dark mode par défaut.** Les sessions de brassage ont souvent lieu le soir
   ou en cave. Light mode est un secondaire, pas un miroir.
5. **2 clics maximum pour enregistrer une mesure.** C'est la contrainte qui
   discipline toute l'interaction. Si une feature demande 3+ clics pour une
   action fréquente, l'architecture est à revoir.
6. **Densité mesurée.** Plus dense que du SaaS grand public, moins dense que
   Brewfather. Chaque zone porte une information claire, pas trois.
7. **Pas de surcharge décorative.** Pas de gradients sur les cartes, pas
   d'emojis en guise d'icônes, pas d'ombres multiples empilées.
8. **Supervision haute performance (ISA-101).** Un état normal s'affiche en
   neutre : pas de vert « tout va bien ». La couleur signale l'anormal ; le
   rouge, l'ambre et le violet sont **réservés aux alarmes** (§4.5). Une valeur
   se lit par rapport à sa plage normale (consigne, cible), pas seule. L'œil doit
   être attiré uniquement par ce qui demande une action.

---

## 2. Principes d'interaction

L'app anticipe le besoin selon l'état du brassin. L'utilisateur ne cherche pas,
on lui présente.

### 2.1 Hero Batch

S'il existe un lot actif (états `brewday`, `fermentation`, `garde`), il
occupe la zone principale du Dashboard dès l'ouverture. Pas de sélection
préalable, pas d'écran d'accueil vide.

- **Un seul lot actif** : affichage plein.
- **Plusieurs lots actifs** : pager horizontal (swipe) + indicateur de pages
  (points) **visible** en haut pour la discoverability du geste.
- **Aucun lot actif** : CTA vers "Créer un lot" + liste des derniers lots terminés.

#### Navigation vers le détail

Le **nom du lot** (`hero-name`) est un lien `<a href="/batches/{id}">` vers la
page de détail. C'est le seul élément cliquable de la carte à cette fin.

Règles :
- Les métriques (SG, T°, jours…) et la barre de progression ne sont **pas**
  cliquables — évite les navigations accidentelles lors de la lecture de données.
- Le lien s'applique dans les deux contextes : lot seul **et** chaque slide du
  BatchPager.
- Style : `color: var(--fg-default)`, `text-decoration: none` au repos ;
  `text-decoration: underline` au `:hover`/`:focus-visible`. Pas de chevron
  ni d'icône — la carte n'est pas une ligne de liste, c'est un hero.

### 2.2 Action Primaire Contextuelle (APC)

Un bouton flottant unique (FAB) en bas à droite, dont le libellé et l'action
s'adaptent à l'état du lot affiché. Voir §7 pour la table complète.

Note de design : la proposition initiale évoquait un menu radial pour les
sous-actions. **On l'écarte** — les menus radiaux sont difficiles à cibler
précisément avec un pouce mouillé et mal supportés par les lecteurs d'écran.
On lui préfère une **bottom sheet** contenant 2 à 4 actions maximum, présentées
sous forme de liste verticale à grandes cibles.

### 2.3 Saisie inline via bottom sheet

Pour l'enregistrement d'une mesure, jamais de modale plein écran ni de
navigation vers une nouvelle page. Une **feuille adaptative** (§8.3) préserve le
contexte visuel du graphique : bottom sheet en fenêtre compacte, dialogue centré
au-delà.

- Glisser vers le bas pour fermer (bottom sheet).
- `Esc` ferme toujours.
- Focus clavier piégé dedans tant qu'elle est ouverte.
- Le graphique reste visible derrière, avec overlay `--bg-scrim`.

### 2.4 Valeurs par défaut intelligentes

- Date/heure d'une mesure = **maintenant**. Éditable par tap sur l'horodatage.
- Type de mesure = **celui lié à l'APC contextuelle** (pas besoin de choisir).
- Lot associé = **dernier lot en statut `fermentation`** (ou `garde` si aucun `fermentation`), modifiable via chips de sélection en haut de la sheet.
- **Valeurs numériques pré-saisies** : à l'ouverture de la sheet, chaque champ (densité, température, pression) est pré-rempli avec la dernière valeur chronologiquement enregistrée pour ce type sur le lot sélectionné. Si le lot n'a aucun relevé de ce type, le champ reste vide. Quand l'utilisateur change de lot via les chips, les champs se mettent à jour dynamiquement pour refléter les dernières valeurs du nouveau lot.

Chaque défaut correctement choisi économise un clic. Cumulés, ils atteignent
la cible des 2 clics max.

---

## 3. Architecture de l'information

### 3.1 Navigation en « L »

- **Axe vertical — navigation primaire** (3 ancres uniquement), dont la forme suit
  la classe de fenêtre (§6.7) : barre d'onglets en bas, rail latéral, ou tiroir
  permanent :
  - **Dashboard** — focus sur les lots actifs, actions rapides.
  - **Library** — lots archivés, recettes (éditeur, comparaison des lots),
    catalogue d'ingrédients, filtres et recherche.
  - **Lab** — calculateurs (ABV, correction de densité par T°, dilution,
    carbonatation), profils d'eau, profils d'équipement, appareils et capteurs
    (nœud capteur, iSpindel, calibrations).
- **Axe horizontal — swipe** entre les lots actifs sur le Dashboard (fenêtre
  compacte ou moyenne), entre les vues filtrées de la Library. En fenêtre
  étendue, les lots actifs sont côte à côte (§6.8) et la Library est en
  liste-détail.

Pourquoi 3 ancres et pas plus : au-delà de 4–5, le coût cognitif de la
navigation primaire annule le gain. Les modules futurs (Eau, Matériel, Stocks)
s'insèrent *dans* Lab ou Library, ils ne créent pas de nouvelle ancre.

### 3.2 Toggle d'unités global

Sélecteur discret en haut à droite, accessible depuis toutes les pages :
- SG ↔ Plato
- °C ↔ °F
- **psi ↔ bar** (PSI par défaut à la première ouverture)
- L ↔ gal (US)

Le choix est persistant (stocké localement) et affecte l'affichage partout.
**La donnée est stockée en base dans une unité canonique unique** (SG, °C,
bar, L) — la conversion est purement présentationnelle. Ça évite les bugs
d'unités mélangées en base.

Note : la pression est affichée en PSI par défaut car c'est l'unité la plus
courante dans les équipements de brassage amateur (manomètres, régulateurs CO₂).
La valeur canonique reste en bar en base (1 PSI ≈ 0.0689 bar).

### 3.3 Recherche et filtres

Barre de recherche persistante en haut de la Library (sticky). Filtres par
état de lot (dont `abandonné`, masqué par défaut), style (quand recettes), date. Pas de filtre combiné complexe en
V1 : recherche textuelle simple + filtre unique d'état suffit.

---

## 4. Tokens — palette et thèmes

Les tokens sont définis en CSS custom properties. Aucune valeur en dur dans les
composants. Si une valeur manque, on l'ajoute au design system, on ne l'inline pas.

### 4.1 Palette — fondations

Utilisation d'OKLCH pour l'uniformité perceptuelle (important quand on code des
échelles pour les graphiques).

```css
:root {
  /* Accent — cuivre/ambre, évoque le brassage */
  --color-accent-50:  oklch(96% 0.03 65);
  --color-accent-100: oklch(90% 0.06 62);
  --color-accent-300: oklch(78% 0.12 58);
  --color-accent-500: oklch(68% 0.15 55);   /* Accent principal */
  --color-accent-700: oklch(52% 0.14 50);
  --color-accent-900: oklch(32% 0.09 45);

  /* Neutres — légère teinte froide pour contraster avec l'accent chaud */
  --color-neutral-0:   oklch(100% 0 0);
  --color-neutral-50:  oklch(98% 0.004 250);
  --color-neutral-100: oklch(95% 0.006 250);
  --color-neutral-200: oklch(90% 0.008 250);
  --color-neutral-300: oklch(80% 0.010 250);
  --color-neutral-400: oklch(62% 0.012 250);
  --color-neutral-500: oklch(55% 0.012 250);
  --color-neutral-600: oklch(48% 0.013 250);
  --color-neutral-700: oklch(35% 0.014 250);
  --color-neutral-800: oklch(22% 0.012 250);
  --color-neutral-900: oklch(15% 0.010 250);
  --color-neutral-950: oklch(10% 0.008 250);
}
```

### 4.2 Palette — sémantique

Mappée sur des intentions métier, pas sur des états génériques. Selon ISA-101
(§1.8), les états normaux sont **discrets** : les teintes d'état de lot sont
désaturées et ne servent qu'au point du badge et à la barre de progression ;
elles ne concurrencent jamais une alarme.

```css
:root {
  /* États de lot — teinte discrète, jamais seule (icône + libellé, §8.10) */
  --color-state-planned:      var(--color-neutral-300);
  --color-state-brewday:      oklch(70% 0.05 40);
  --color-state-fermentation: oklch(70% 0.05 145);
  --color-state-garde:        oklch(70% 0.05 220);
  --color-state-termine:      var(--color-neutral-500);
  --color-state-abandonne:    var(--color-neutral-500);

  /* Erreurs de saisie et actions destructives */
  --color-danger: oklch(56% 0.21 25);   /* remplissage (bouton danger) ; texte blanc ≥ 5.1:1 */
}
```

- **Action attendue de l'utilisateur** (étape à confirmer, décompte qui expire,
  conflit hors ligne, jour de dry hop à confirmer) : accent cuivre (`--accent-fg`
  en texte). Ce n'est pas une anomalie.
- **Erreurs et actions destructives** : `--color-danger` en remplissage,
  `--fg-danger` en texte (§4.3). Exception assumée à ISA-101 : ce rouge sert aussi
  à l'alarme Haute ; il est toujours accompagné d'un libellé et d'une icône.
- Il n'existe pas de couleur « succès » : un état normal est neutre.

### 4.3 Thèmes

```css
/* Dark mode par défaut */
:root,
:root[data-theme="dark"] {
  --bg-base:     var(--color-neutral-950);
  --bg-surface:  var(--color-neutral-900);
  --bg-raised:   var(--color-neutral-800);
  --bg-sunken:   oklch(8% 0.006 250);
  --bg-scrim:    oklch(0% 0 0 / 0.4);   /* Overlay derrière bottom sheets */

  --fg-default:  var(--color-neutral-100);
  --fg-muted:    var(--color-neutral-300);
  --fg-subtle:   var(--color-neutral-400);   /* ≥ 4.7:1 sur tous les fonds sombres */
  --fg-danger:   oklch(68% 0.20 25);         /* ≥ 5.0:1 */

  --border-default: oklch(28% 0.012 250);
  --border-strong:  oklch(40% 0.014 250);

  --accent-fg: var(--color-accent-300);
  --accent-bg: var(--color-accent-700);
}

:root[data-theme="light"] {
  --bg-base:     var(--color-neutral-50);
  --bg-surface:  var(--color-neutral-0);
  --bg-raised:   var(--color-neutral-0);
  --bg-sunken:   var(--color-neutral-100);
  --bg-scrim:    oklch(0% 0 0 / 0.3);

  --fg-default:  var(--color-neutral-900);
  --fg-muted:    var(--color-neutral-700);
  --fg-subtle:   var(--color-neutral-600);   /* ≥ 5.6:1 sur tous les fonds clairs */
  --fg-danger:   oklch(48% 0.20 25);

  --border-default: var(--color-neutral-200);
  --border-strong:  var(--color-neutral-300);

  --accent-fg: var(--color-accent-700);
  --accent-bg: var(--color-accent-500);
}
```

**Contrastes vérifiés** (WCAG, calculés depuis les valeurs OKLCH) : tout token
`--fg-*`, `--accent-fg` et `--color-alarm-*` atteint **4.5:1** sur `--bg-base`,
`--bg-surface` et `--bg-raised` de son thème. L'icône blanche sur `--accent-bg`
du thème clair atteint 3.0:1 : suffisant pour une icône, jamais pour du texte.
Une couleur de remplissage (`--color-danger`, `--color-state-*`) ne sert jamais
de couleur de texte. La page `/demo` vérifie ces ratios automatiquement (M4).

### 4.4 Palette graphiques

Série qualitative pour les séries temporelles. Pensée pour être distinguable
en noir & blanc (important pour impression / screenshots). Aucune série n'utilise
une teinte d'alarme (rouge, ambre, violet).

```css
:root {
  --chart-series-1: oklch(68% 0.15 55);   /* Cuivre — T° moût */
  --chart-series-2: oklch(65% 0.15 240);  /* Bleu — T° ambiante */
  --chart-series-3: oklch(68% 0.15 145);  /* Vert — densité */
  --chart-series-4: oklch(70% 0.10 190);  /* Sarcelle — pression */
  --chart-series-5: oklch(78% 0.08 110);  /* Vert-jaune — pH */

  --chart-grid:          var(--border-default);
  --chart-axis:          var(--fg-subtle);
  --chart-label:         var(--fg-muted);
  --chart-target-zone:   oklch(70% 0.02 250 / 0.15);  /* Zone cible : plage normale, neutre (ISA-101) */
  --chart-event-marker:  var(--fg-muted);
}
```

### 4.5 Palette — alarmes (ISA-18.2)

Couleurs **réservées aux alarmes** (§8.21) : elles n'apparaissent nulle part
ailleurs. Les états normaux des capteurs et du plan sont neutres (`--fg-default`,
`--fg-muted`, `--fg-subtle`) ; une étape à confirmer prend l'accent (`--accent-fg`).
**Jamais la couleur seule** : icône de forme distincte et libellé de priorité
obligatoires (§11).

```css
:root,
:root[data-theme="dark"] {
  --color-alarm-high:   oklch(68% 0.20 25);    /* rouge — Haute (HERMS) */
  --color-alarm-medium: oklch(78% 0.15 75);    /* ambre — Moyenne */
  --color-alarm-low:    oklch(70% 0.12 300);   /* violet — Basse */
}
:root[data-theme="light"] {
  --color-alarm-high:   oklch(48% 0.20 25);
  --color-alarm-medium: oklch(50% 0.13 75);
  --color-alarm-low:    oklch(48% 0.12 300);
}
:root {
  --bg-alarm: color-mix(in oklch, currentColor 12%, transparent);  /* fond d'une alarme active */
}
```

---

## 5. Typographie

### 5.1 Familles

```css
:root {
  --font-sans: "Inter", ui-sans-serif, system-ui, sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, "SF Mono", Menlo, monospace;
}
```

Chargement via fichiers locaux dans `web/fonts/`, pas de CDN externe
(confidentialité + fonctionnement offline de la PWA).

### 5.2 Échelle

Échelle modulaire, ratio 1.200. Base 16 px = 1 rem.

```css
:root {
  --text-xs:   0.75rem;   /* 12 px — labels, badges */
  --text-sm:   0.875rem;  /* 14 px — corps secondaire, tableaux */
  --text-base: 1rem;      /* 16 px — corps par défaut */
  --text-lg:   1.125rem;  /* 18 px — valeurs numériques mises en avant */
  --text-xl:   1.375rem;  /* 22 px — titres de section */
  --text-2xl:  1.75rem;   /* 28 px — titres de page */
  --text-3xl:  2.25rem;   /* 36 px — métriques hero (densité finale, ABV) */
  --text-hero: 3rem;      /* 48 px — valeur courante du Hero Batch */

  --leading-tight:  1.2;
  --leading-normal: 1.5;
  --leading-loose:  1.7;

  --tracking-tight:  -0.02em;
  --tracking-normal: 0;
  --tracking-wide:   0.04em;
}
```

### 5.3 Règles d'utilisation

- **Valeurs numériques** (densité, T°, pression, temps, ABV, IBU, EBC) :
  `font-family: var(--font-mono)`, `font-variant-numeric: tabular-nums`.
- **Titres** : sans-serif, `--leading-tight`, `--tracking-tight`.
- **Corps** : sans-serif, `--leading-normal`.
- **Labels de formulaire** : `--text-sm`, `--tracking-wide`, `--fg-muted`.
- **Unités** (SG, °C, bar, %) : taille inférieure d'un cran à la valeur,
  couleur `--fg-muted`, mono également.
- Pas de majuscules forcées sauf pour les labels très courts (`BATCH`, `SG`).

---

## 6. Espacement, cibles tactiles, rayons, ombres, motion

### 6.1 Espacement

Échelle 4 px. On n'utilise *que* ces valeurs.

```css
:root {
  --space-0:   0;
  --space-1:   0.25rem;  /*  4 px */
  --space-2:   0.5rem;   /*  8 px */
  --space-3:   0.75rem;  /* 12 px */
  --space-4:   1rem;     /* 16 px */
  --space-5:   1.5rem;   /* 24 px */
  --space-6:   2rem;     /* 32 px */
  --space-8:   3rem;     /* 48 px */
  --space-10:  4rem;     /* 64 px */
  --space-12:  6rem;     /* 96 px */

  /* Alias sémantiques */
  --space-card-gap:     var(--space-3);   /* Gouttière entre cartes (12 px) */
  --space-card-padding: var(--space-5);   /* Padding interne d'une carte */
  --space-field-gap:    var(--space-4);   /* Entre champs de formulaire */
  --space-section-gap:  var(--space-8);   /* Entre sections d'une page */
}
```

### 6.2 Cibles tactiles

```css
:root {
  --touch-target:       48px;   /* Pointeur tactile (pointer: coarse) */
  --touch-target-dense: 44px;   /* Pointeur fin (pointer: fine), jamais au doigt */
  --fab-size:           56px;   /* Bouton flottant (APC) */
}
```

Règles :
- Aucun élément tactile sous **48 px** de haut avec un pointeur tactile, peu
  importe l'apparence visuelle (on peut agrandir la hitbox sans agrandir le
  visuel via `padding` ou `::before`). Le choix se fait par
  `@media (pointer: coarse)`, pas par la largeur : un PC peut être tactile.
- Espacement horizontal entre deux cibles adjacentes : **8 px minimum**.

### 6.3 Radius

```css
:root {
  --radius-sm:   0.25rem;   /*  4 px — inputs, boutons denses */
  --radius-md:   0.5rem;    /*  8 px — cartes, boutons standard */
  --radius-lg:   0.75rem;   /* 12 px — modales */
  --radius-xl:   1rem;      /* 16 px — bottom sheets (coins hauts) */
  --radius-full: 9999px;    /* Pastilles d'état, FAB, avatars */
}
```

Pas plus arrondi que `--radius-xl`. Les UI trop "bubble" affaiblissent la
crédibilité technique.

### 6.4 Bordures et focus

- Par défaut : `1px solid var(--border-default)`.
- Accentuée : `1px solid var(--border-strong)`.
- Focus : `2px solid var(--accent-bg)` + `outline-offset: 2px`.

### 6.5 Élévation

Usage parcimonieux. Le dark mode utilise la clarté plutôt que l'ombre.

```css
:root {
  --shadow-sm:  0 1px 2px  oklch(0% 0 0 / 0.08);
  --shadow-md:  0 4px 12px oklch(0% 0 0 / 0.12);
  --shadow-lg:  0 12px 32px oklch(0% 0 0 / 0.16);
  --shadow-fab: 0 6px 16px oklch(0% 0 0 / 0.24);   /* FAB toujours élevé */
}
```

### 6.6 Motion

```css
:root {
  --motion-fast:   120ms;
  --motion-normal: 200ms;
  --motion-slow:   320ms;

  --ease-out:     cubic-bezier(0.2, 0.8, 0.2, 1);
  --ease-in-out:  cubic-bezier(0.4, 0, 0.2, 1);
  --ease-sheet:   cubic-bezier(0.32, 0.72, 0, 1);  /* Bottom sheets */
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
  }
}
```

Règles : les transitions s'appliquent à `background-color`, `border-color`,
`opacity`, `transform`. Pas à `width`/`height` (jank).

### 6.7 Classes de fenêtre et pointeur (Material 3)

La **mise en page** dépend de la largeur de fenêtre ; l'**interaction** dépend du
pointeur. Les deux sont indépendantes. Mobile d'abord : on code pour 375 px,
puis on élargit.

| Classe | Largeur | Navigation (§8.11) | Mise en page (§6.8) | Feuille (§8.3) | Action principale (§8.2) |
|---|---|---|---|---|---|
| Compacte | < 600 px | Barre d'onglets en bas | Colonne unique | Bottom sheet | FAB |
| Moyenne | 600–839 px | Rail latéral (icône + libellé) | Colonne unique centrée, ≤ 720 px | Dialogue centré | FAB |
| Étendue | 840–1 199 px | Rail latéral | Liste-détail, panneau d'appoint | Dialogue centré ; panneau latéral pour l'édition du plan | Bouton dans l'en-tête |
| Large | ≥ 1 200 px | Tiroir permanent (icône + libellé) | Idem, panneau d'appoint élargi | Idem | Bouton dans l'en-tête |

```css
/* Les variables CSS ne sont pas utilisables dans @media : valeurs littérales. */
@media (min-width: 600px)  { /* moyenne */ }
@media (min-width: 840px)  { /* étendue */ }
@media (min-width: 1200px) { /* large */ }

@media (pointer: coarse)                 { /* doigt : 48 px, gestes */ }
@media (hover: hover) and (pointer: fine) { /* souris : survol, 44 px, menu ⋯ */ }
```

Chaque écran est vérifié à **375, 768, 1 280 et 1 920 px**.

### 6.8 Mises en page canoniques (fenêtre étendue et large)

| Écran | Mise en page | Contenu |
|---|---|---|
| Dashboard | Grille | Alarmes en tête, puis les lots actifs en cartes côte à côte (2–3 colonnes), sans pager |
| Page du lot | Panneau d'appoint | Principal : graphique et sections (§8.20). Appoint (360–420 px, fixe au défilement) : bandeau de suivi, plan, alarmes du lot, notes |
| Library, catalogue | Liste-détail | Liste filtrable à gauche, fiche à droite ; l'URL reflète l'élément ouvert |
| Éditeur de recette | Panneau d'appoint | Principal : ingrédients et étapes. Appoint : cibles calculées vs déclarées, en direct |
| Comparaison | Pleine largeur | Tableau à première colonne figée, courbes en dessous |

En fenêtre compacte ou moyenne, le panneau d'appoint passe sous le contenu
principal, dans le même ordre.

---

## 7. Logique UI par état du lot

Source de vérité pour les comportements conditionnels : affichage du Hero
Batch, libellé et action du FAB, couleur du badge d'état.

| État            | Affichage prioritaire Dashboard                            | APC (libellé)         | Action APC                                            | Badge   |
|-----------------|------------------------------------------------------------|-----------------------|-------------------------------------------------------|---------|
| `planned`       | Liste « Planifiés » sous le Hero (pas de Hero dédié), préparation (eau) | Ajouter | Sheet saisie (Relevé · Événement · Note)        | Gris clair, point creux |
| `brewday`       | Checklist déroulement, mesures inline, progression étapes  | Ajouter               | Sheet saisie (Relevé · Événement · Note)              | Orangé  |
| `fermentation`  | Courbe SG vs jours, SG actuelle, T° cuve                   | Ajouter une densité   | Sheet saisie relevé (densité + T° + pression)         | Vert    |
| `garde`         | Jours de garde, pression, pression de carbonatation (§8.23) | Ajouter pression      | Sheet saisie relevé (pression + T° + densité)         | Bleu    |
| `terminé`       | ABV final, atténuation, notes résumées                     | Ajouter               | Sheet saisie (Relevé · Événement · Note)              | Gris    |
| `abandonné`     | Motif, date et phase de l'abandon, en tête de la page      | Ajouter une note      | Sheet saisie Note seulement (mesures et étapes figées) | Gris, sans point |

**Vue unifiée — toutes sections toujours visibles :** la page de détail `/batches/{id}` affiche toutes les sections quelle que soit le statut du lot — `BrewdaySection` (checklist, recette, notes de session), section Fermentation (graphique + relevés), notes générales. Le statut est un champ de suivi/filtrage et déclenche des effets côté serveur (`pitched_at`, plan, plan de fermentation, `packaged_at` — spec §7.1) mais ne conditionne pas la visibilité des sections. La section Fermentation montre un état vide explicite si aucun relevé n'a encore été saisi.

Les lots en statut `brewday`, `fermentation` et `garde` sont **actifs** (Hero Batch du Dashboard). Les lots `planned` apparaissent au Dashboard dans une liste « Planifiés » sous le Hero. Les lots `terminé` et `abandonné` sont archivés (Library uniquement). Un lot `abandonné` reste consultable en entier (courbes, mesures, notes) ; il est exclu par défaut de la comparaison des lots (spec §9). Rien n'est rouge : un abandon n'est pas une alarme (§1.8).

Règles :
- Un lot n'a qu'un seul état à la fois.
- **Le statut ne change que par les transitions de la machine à états** (`docs/spec.md` §7.1), déclenchées par un bouton inline en bas de chaque section (voir §8.17). Le bottom sheet d'édition (§8.13) ne modifie plus le statut ; il ne propose que l'annulation de la dernière transition, quand elle est permise.
- Cette table est la référence unique. Ne pas dupliquer sa logique dans le
  code — y faire référence depuis un enum ou une fonction centrale.

---

## 8. Composants — règles clés

### 8.1 Bouton standard

- Hauteur minimale `--touch-target` (48 px).
- Trois variantes uniquement : `primary`, `secondary`, `ghost`.
- Pas plus d'**un** bouton primaire visible à la fois dans une zone.
- Libellés orientés action : "Enregistrer le relevé", pas "OK".
- Icône seule admise uniquement avec `aria-label` explicite.

### 8.2 Action Primaire Contextuelle (FAB)

- Positionné en bas à droite, `position: fixed`, offset `--space-5` des bords.
- Taille `--fab-size` (56 px), forme `--radius-full`.
- Fond `--accent-bg`, icône `--color-neutral-0`.
- Élévation `--shadow-fab`.
- Mode "étendu" (FAB extended) avec libellé texte sur le Dashboard quand la
  place le permet. En mode icône seule, `aria-label` obligatoire.
- Disparaît (slide-down) quand une bottom sheet s'ouvre.
- **Ne jamais afficher deux FAB simultanément.**
- Respecte la safe area iOS (ajout automatique de `env(safe-area-inset-bottom)`).
- **Fenêtre étendue ou large** : pas de FAB. L'action principale devient un bouton
  primaire dans l'en-tête de la page (même libellé contextuel, §7), avec le
  raccourci clavier `N` (§8.24).

### 8.3 Feuille adaptative (bottom sheet / dialogue)

Pièce centrale de l'interaction "mains mouillées". À coder en premier. Une seule
implémentation : `<dialog>` ouvert par `showModal()`, qui fournit nativement le
focus piégé, `Esc` et l'arrière-plan inerte. Seul le CSS change selon la classe
de fenêtre (§6.7). Dans tout ce document, « bottom sheet » et « sheet » désignent
cette feuille adaptative.

**Fenêtre compacte — bottom sheet**

- Entrée : slide-up depuis le bas, durée `--motion-normal`, easing `--ease-sheet`.
- Coins hauts arrondis `--radius-xl`, coins bas droits (collés à l'écran).
- **Poignée visuelle** : petite barre grise centrée en haut, 40×4 px,
  `--fg-subtle`. Fermeture par glissement vers le bas (seuil 100 px).
- Hauteur : `min(60dvh, contenu + padding)`. Jamais plein écran.
- `overscroll-behavior: contain` : le défilement de la feuille n'entraîne pas la page.

**Fenêtre moyenne et au-delà — dialogue centré**

- Largeur ≤ 480 px, `--radius-lg`, centré, sans poignée ni glissement.
- Édition du plan de fermentation en fenêtre étendue : panneau latéral droit
  (`--radius-lg` côté gauche), même composant.

**Commun**

- Fond `--bg-raised`, overlay `::backdrop` en `--bg-scrim`.
- Fermeture : `Esc`, bouton explicite en haut à droite, clic hors de la feuille
  (`closedby="any"` dans Firefox et Brave ; repli par test du clic hors du contenu
  pour Safari, qui ne le supporte pas encore).
- Bouton de confirmation fixé en bas si le contenu dépasse.
- **Focus du premier champ dans le geste qui ouvre la feuille.** Sur iOS, le
  clavier ne s'ouvre que si `focus()` est appelé de façon synchrone dans le
  gestionnaire du tap, pas après l'animation. Sinon la saisie coûte un tap de
  plus (règle des 2 clics).
- **Clavier iOS** : il recouvre la page sans la redimensionner. En fenêtre
  compacte, la feuille se positionne sur `visualViewport` (`height`,
  `offsetTop`, événements `resize` et `scroll`) pour garder le bouton de
  confirmation au-dessus du clavier. À tester sur iPhone (régression signalée
  sous iOS 26). Sur PC, aucun effet.

### 8.4 Inputs numériques (densité, T°, pression)

Optimisé pour saisie d'une main, au pouce.

- `<input type="text" inputmode="decimal" enterkeyhint="done">` (jamais
  `type="number"`, dont l'analyse dépend de la langue).
- **Séparateur décimal** : `,` et `.` sont acceptés (clavier iPhone français à
  virgule, pavé numérique de PC selon la disposition) ; le dernier séparateur
  saisi est le séparateur décimal. Affichage toujours avec `.` (§9).
- Sur PC : `Entrée` valide, `↑` / `↓` appliquent les incréments ±.
- Police mono, alignée à droite, `--text-2xl` dans les sheets de saisie.
- Unité affichée comme suffixe non éditable à droite : `1.048 SG`, `18.5 °C`.
- **Quick increments** : boutons `−` et `+` de part et d'autre du champ,
  cible tactile `--touch-target`. Pas d'incrément selon le type de donnée :
  densité ±0.001, T° ±0.5, pression ±0.1 (dans l'unité affichée). Permet la
  correction fine sans ouvrir le clavier.
- **Saisie directe au clavier** : un clic sur le champ lui donne le focus
  immédiatement — aucun bouton à presser avant de taper. La frappe remplace
  ou étend la valeur affichée. Les boutons ± ne servent qu'à l'ajustement fin
  d'une valeur déjà saisie. Cette règle s'applique sur mobile (tap) comme sur
  desktop (clic + clavier).
- Validation au blur, pas à chaque frappe.
- Messages d'erreur en dessous du champ, couleur `--fg-danger`, jamais
  en tooltip.

### 8.5 Formulaires en général

- Label **toujours visible** au-dessus du champ (pas de placeholder-as-label).
- Auto-focus sur le champ principal à l'ouverture d'une sheet.
- Date/heure par défaut = **maintenant**, tap pour éditer.
- Lot par défaut = **dernier lot en `fermentation`** (ou `garde` si aucun), modifiable sans quitter la sheet.

#### Sélecteur de lot dans la sheet de saisie

Affiché en haut de la sheet, avant les champs de valeurs.

- **≤ 4 lots actifs** : chips horizontales (pastilles `--radius-full`). Le lot pré-sélectionné a le fond `--accent-bg`, les autres `--bg-surface` + bordure `--border-default`. Une seule sélection possible.
- **> 4 lots actifs** : dropdown standard (même règle que le pager §8.12).
- Ordre des chips : lots en `fermentation` en premier (plus récent en tête), puis `garde`, puis `brewday`.
- Si un seul lot actif : chips affichées mais non-interactives (état sélectionné uniquement), pour confirmer visuellement le lot cible.
- Si aucun lot actif : le champ sélecteur est masqué, le formulaire est inaccessible (le FAB ne s'affiche pas — voir §7).

#### Champs de la sheet de saisie relevé

Affichés dans cet ordre, toujours visibles quelle que soit l'étape de fermentation :

1. **Densité** (SG ou °Plato selon toggle)
2. **Température** (°C ou °F selon toggle)
3. **Pression** (bar ou psi selon toggle)

Les champs peuvent être laissés vides — seuls les champs renseignés génèrent une `Measurement`. L'auto-focus s'applique au champ le plus pertinent selon l'état du lot (`fermentation` → densité, `garde` → pression).

**Pré-saisie depuis l'historique :** à l'ouverture de la sheet, chaque champ est initialisé avec la dernière valeur mesurée pour ce type sur le lot pré-sélectionné (requêtes sur les readings déjà chargés côté client, sans appel API supplémentaire). Si le lot n'a aucun relevé d'un type donné, le champ reste vide avec son placeholder. Quand l'utilisateur bascule vers un autre lot via les chips, les trois champs se rechargent dynamiquement avec les dernières valeurs du nouveau lot. Ce comportement s'applique dans les deux contextes : sheet du Dashboard et sheet de la page de détail.

### 8.6 Cartes

- Fond `--bg-surface`, bordure `--border-default`, radius `--radius-md`.
- Padding `--space-card-padding` (24 px).
- Gouttière inter-cartes `--space-card-gap` (12 px).
- Pas de `--shadow-md` sauf élévation significative (modale, menu flottant).
- Titre de carte en `--text-sm` + `--tracking-wide` + `--fg-muted`,
  valeur en `--text-2xl` ou `--text-3xl` en mono.

### 8.7 Sparklines (tendance inline)

Mini-graphique sans axes, intégré dans une carte de métrique. Montre la
tendance des N derniers points.

- Hauteur 32 px, largeur 100 % de la carte parent.
- Couleur : série correspondante (`--chart-series-*`).
- Dernier point marqué d'un disque plein.
- Flèche de tendance textuelle à côté de la valeur : `↗`, `→`, `↘`.
  Exemple : `Densité   1.048 ↘  (était 1.052)`.

### 8.8 Tableaux de relevés

- Densité tabulaire : `font-variant-numeric: tabular-nums` sur toutes les
  colonnes numériques.
- Lignes alternées uniquement si densité > 10 lignes visibles.
- Header sticky en scroll vertical.
- Clic sur une ligne ouvre le détail en bottom sheet, pas de menu kebab par
  ligne pour le MVP.

### 8.9 Graphiques (fermentation, T°)

- Axe Y adapté au domaine réel des données (SG : 1.000–1.100, pas 0–2).
- **Pas de grille verticale.** La ligne temporelle est continue. Les `BatchEvent`
  (DryHop, ColdCrash, Racking, Krausen, Packaging, Tasting, Other) sont
  matérialisés par des **icônes Lucide** placées **en bas du graphique**, alignées
  sur leur timestamp, via une couche HTML positionnée au-dessus du canvas.

  **Rendu visuel :**
  - Icône (14 px, `--chart-event-marker`) centrée sur `chartArea.bottom`, alignée X sur le timestamp.
  - Ligne verticale fine (1 px, `--fg-subtle`) montant de l'icône sur 40 px vers le haut — signal visuel sans obstruer les courbes.
  - Cible tactile 32 px autour de l'icône.
  - Au survol : tooltip compact (`--bg-raised`, `--border-default`, `--radius-md`) affichant type traduit + date + notes si non vide, positionné au-dessus de l'icône.
  - Implémentation : `position: absolute` dans `.canvas-container`, coordonnée X depuis `u.valToPos(timestamp, 'x')` (uPlot), recalculée via `ResizeObserver` et au hook `setScale`.

  ```
  ┌──────── graphique ────────────────────────┐
  │  ·  ·  ·  ·  ·  ·  ·  ·  ·  ·  ·  ·    │
  │  ╰──╮                                     │  ← courbe densité
  │     │  ╭──────╮                           │
  │     │  │ Hop  │  ← tooltip au survol      │
  │     │  ╰──────╯                           │
  │     │  │                                  │  ← ligne verticale 40px
  │─────┼──⬡─────────────────────────────────│  ← chartArea.bottom
  │  jan 5     jan 8      jan 11              │  ← axe X
  └────────────────────────────────────────────┘
  ```

  | Type `BatchEvent` | Icône Lucide |
  |---|---|
  | `DryHop` | `Hop` |
  | `ColdCrash` | `ThermometerSnowflake` |
  | `Racking` | `GitMerge` |
  | `Krausen` | `Activity` |
  | `Packaging` | `Package` |
  | `Tasting` | `Wine` |
  | `Other` | `CircleDot` |

- Grille horizontale en `--chart-grid`, fine.
- **Zone cible** (target range) : si les cibles déclarées OG/FG de la recette du
  lot sont connues, afficher la zone de valeurs cibles derrière la courbe de densité
  avec `--chart-target-zone`. Permet de voir d'un coup d'œil si la fermentation
  suit la prédiction.
- **Télémétrie** (doigt de gant, iSpindel) : séries continues en trait plein fin
  (1 px), mesures manuelles en points pleins par-dessus. Une interruption de
  télémétrie (capteur muet) est un **trou** dans la courbe, jamais une
  interpolation.
- **Scrubbing tactile** : au touch/drag sur le graphique, crosshair vertical
  + tooltip avec valeurs à ce timestamp. Pas de retour haptique (indisponible
  sur iOS).
- **À la souris** : le survol déplace le crosshair ; glisser horizontalement
  zoome sur la période, double-clic revient à la vue complète. Au clavier
  (graphique focalisé) : `←` / `→` déplacent le crosshair d'un point.
- Points de données visibles au survol.
- Légende en haut, pas en bas (gain de place sur mobile, et le pouce n'obstrue
  pas la lecture pendant le scrubbing).

### 8.10 Badges d'état

- Forme pilule (`--radius-full`), `--text-xs`, `--tracking-wide`, majuscules.
- Fond `--bg-raised`, texte `--fg-muted` ; seul le point en préfixe porte la teinte discrète de l'état (§4.2).
- Tokens à utiliser : `--color-state-planned`, `--color-state-brewday`, `--color-state-fermentation`, `--color-state-garde`, `--color-state-termine`, `--color-state-abandonne`.
- Point coloré en préfixe pour les lots actifs (`brewday`, `fermentation`, `garde`), point creux pour `planned` — absence de point pour `terminé` et `abandonné`.
- Libellés affichés : `PLANIFIÉ`, `BREWDAY`, `FERMENTATION`, `GARDE`, `TERMINÉ`, `ABANDONNÉ`.

### 8.11 Navigation primaire

**Fenêtre compacte — barre d'onglets en bas**

- Hauteur `72 px` + safe area iOS.
- 3 items, répartis équitablement.
- Icône Lucide 24 px + label `--text-xs` sous l'icône.
- Item actif : couleur `--accent-fg`, barre fine de 2 px au-dessus.
- Item inactif : `--fg-muted`.
- Toute la zone de l'item est cliquable, pas seulement l'icône.

**Fenêtre moyenne et étendue — rail latéral** : 80 px de large à gauche, mêmes
3 items empilés en haut (icône 24 px + libellé `--text-xs`), item actif marqué
par une barre de 2 px à gauche.

**Fenêtre large — tiroir permanent** : 240 px, icône + libellé sur une ligne.

### 8.12 Pager (swipe entre lots)

- Indicateur de pages (points) **toujours visible** en haut du pager. Le swipe
  seul est invisible aux nouveaux utilisateurs.
- Les points sont eux-mêmes cliquables (alternative au swipe pour desktop
  et a11y).
- Transition slide horizontale, `--motion-normal`, `--ease-out`.
- Fenêtre compacte et moyenne seulement ; en fenêtre étendue, les lots sont en
  grille (§6.8). Au clavier : `←` / `→` changent de lot.
- Limite pratique : si plus de 5 lots actifs, passer à une liste déroulante
  plutôt qu'un pager (pas de cas usage réaliste chez un brasseur amateur
  au-delà de 5, mais sécurisons).

### 8.13 Actions inline sur les cartes de lot (Library)

Avec un pointeur tactile, les cartes de la Library supportent un **swipe gauche** pour révéler deux boutons d'action. Pattern natif mobile : l'UI au repos reste propre. Avec une souris, les mêmes boutons apparaissent au survol et au focus de la carte, et un bouton `⋯` (`Ellipsis`) toujours visible ouvre un menu Éditer / Supprimer (`planned` seulement).

#### Swipe-to-reveal

- Swipe gauche sur la carte → slide de la carte vers la gauche, révèle deux boutons sur fond coloré à droite.
- **Bouton Éditer** (icône Lucide `Pencil`, fond `--bg-surface`, bordure `--border-default`, `aria-label="Éditer"`) : ouvre la bottom sheet d'édition.
- **Bouton Supprimer** (icône Lucide `Trash2`, fond `--color-danger`, icône `--color-neutral-0`, `aria-label="Supprimer"`) : ouvre une confirmation. **Lots `planned` seulement** ; pour les autres, le swipe ne révèle que Éditer (un lot brassé s'abandonne, il ne se supprime pas).
- Largeur des boutons : `--touch-target` (48 px) chacun.
- Swipe droit ou tap hors zone → referme (carte revient en position initiale), animation `--motion-fast`.
- **Un seul swipe ouvert à la fois** : ouvrir un autre referme automatiquement le précédent.
- Au clavier : `Tab` atteint le bouton `⋯` de chaque carte.

#### Bottom sheet d'édition de lot

Ouverte par le bouton Éditer, ou depuis la page détail du lot. Contient :

1. **Champ Nom** : input texte pré-rempli avec le nom courant, auto-focus.
2. **Statut en lecture seule** : badge §8.10 de l'état courant. Le statut ne se modifie plus ici (v27, machine à états de la spec §7.1).
3. **Annuler la dernière transition** (ghost, `--text-sm`) : visible seulement pour la dernière transition (spec I23). Ouvre une confirmation en bottom sheet : « Revenir de Garde à Fermentation ? ».
4. **Abandonner le lot…** (ghost, `--text-sm`, icône `Ban`) : visible si le statut n'est ni `terminé` ni `abandonné`. Ouvre une confirmation : titre « Abandonner [nom du lot] ? », rappel des effets (suivi arrêté, alarmes closes, capteurs et fermenteur libérés, historique conservé), champ **Motif** obligatoire (texte, auto-focus), boutons `Abandonner` (secondary, désactivé tant que le motif est vide) et `Annuler` (ghost). Réversible par l'annulation de la dernière transition.
5. Bouton `Enregistrer` (primary), bouton `Annuler` (ghost).

#### Confirmation de suppression

Lots `planned` seulement (spec §7.1). Bottom sheet avec titre "Supprimer [nom du lot] ?", texte d'avertissement (`--fg-muted`), puis deux boutons :
- `Supprimer définitivement` (variant danger : fond `--color-danger`)
- `Annuler` (ghost)

Pas de suppression sans confirmation explicite.

### 8.14 FAB et actions rapides — page de détail d'un lot

La page `/batches/{id}` dispose de son propre FAB `+`, distinct du FAB contextuel du Dashboard.

#### FAB

- Même apparence que le FAB du Dashboard (56 px, `--radius-full`, `--accent-bg`).
- Icône `Plus`, pas de mode étendu (la page est une vue détail, pas une vue primaire).
- **Visible pour tous les statuts** : la vue étant unifiée (§8.20), le FAB reste accessible à tout moment pour ajouter un relevé, un événement ou une note, y compris pendant le brewday.
- Se masque (slide-down) quand l'une des sheets est ouverte.
- Fenêtre étendue ou large : remplacé par le bouton `Ajouter` dans l'en-tête de la page (§8.2).

#### Sheet de sélection « Ajouter… »

Ouverte par le FAB. Contient 5 actions présentées comme des boutons liste (pleine largeur, icône à gauche, label à droite) :

| Icône | Label | Ouvre |
|---|---|---|
| `Thermometer` | Température | Sheet saisie T° (champ unique) |
| `Droplets` | Densité | Sheet saisie densité (champ unique) |
| `Gauge` | Pression | Sheet saisie pression (champ unique) |
| `CalendarPlus` | Étape de brassage | Sheet de saisie événement |
| `MessageSquare` | Note | Sheet de saisie note |

Les 3 sheets de saisie de relevé sont **focalisées sur un seul type** : une icône de type en en-tête, un seul champ numérique (§8.4), date éditable (défaut maintenant). Chaque champ est pré-rempli avec la dernière valeur mesurée pour ce type. Chaque sheet crée une `Measurement` du type correspondant (source `Manual`).

- Fermeture : swipe-down, tap hors sheet, `Esc`.
- Pas de titre de sheet (liste d'actions directe, pas un formulaire).

#### Sheet de saisie relevé (depuis le détail)

Identique à `FermentationReadingSheet` (§8.5) mais sans sélecteur de lot — le lot est fixé (celui de la page). Champs : densité + T° + pression (tous optionnels). Date éditable (défaut maintenant). Pré-saisie : chaque champ est initialisé avec la dernière valeur mesurée pour ce type sur le lot (depuis les readings déjà chargés sur la page, sans appel API supplémentaire).

#### Sheet de saisie d'événement (depuis le détail)

Formulaire `BatchEventForm` enrichi d'un champ date éditable (défaut maintenant) :

1. **Type** : sélecteur (DryHop, ColdCrash, Racking, Krausen, Packaging, Tasting, Autre).
2. **Date** : même pattern que les autres sheets — affichée en lecture, tap pour éditer.
3. **Notes** (optionnel) : champ texte court.

#### Sheet de saisie de note (depuis le détail)

1. **Date** : même pattern — affichée en lecture, tap pour éditer (défaut maintenant).
2. **Contenu** : `<textarea>`, obligatoire, `--text-base`, min 3 lignes visibles.
3. Bouton `Ajouter la note` (primary).

#### Section Notes sur la page de détail

- Section `Notes` avec ses entrées listées dans l'ordre antéchronologique (plus récente en haut).
- Chaque ligne : date courte (`12 avr. 14:32`) + contenu en `--fg-default` + bouton suppression (Trash2, `--fg-subtle`, hover `--fg-danger`).
- Section masquée si aucune note.

### 8.15 Page de détail — BrewdaySection

Toujours visible sur la page de détail, quel que soit le statut du lot.

#### Layout

`BrewdaySection` est une **colonne unique pleine largeur**, sans système de tabs ni grille deux colonnes. L'ordre des blocs, de haut en bas :

1. **Ligne recette** — nom de la recette + bouton supprimer, ou bouton d'import si aucune recette.
2. **Bande de cibles** — valeurs clés de la recette en lecture seule.
3. **Barre de progression** — avancement de la checklist.
4. **Checklist** — étapes cochables avec mesures inline.
5. **Note générale de session** — zone de texte libre sous la checklist.

---

#### Ligne recette

**Avec recette :**
- Nom de la recette (et style si présent) : `--text-sm`, `--font-weight: 600`, `--fg-default`. Tronqué avec `text-overflow: ellipsis` si trop long.
- Bouton `Trash2` (Lucide, 16 px, cible `--touch-target`) aligné à droite, **visible seulement en `planned`** (après le démarrage du brassage, la recette est figée dans le lot) : `--fg-subtle`, passe à `--fg-danger` au survol. Demande confirmation dans une **bottom sheet** (même modèle que §8.13 « Confirmation de suppression ») — jamais de dialogue natif (`confirm()`).

**Sans recette :**
- Bouton « Importer une recette » avec icône `Upload` (Lucide 20 px), style dashed border `--border-strong`, `--fg-muted`, hover `--accent-bg` / `--accent-fg`. Cible tactile 48 px. Accepte un BeerXML, et en complément optionnel le BeerJSON de la même recette (profil d'eau). L'import passe par un **aperçu** (cibles déclarées vs calculées, avertissements, rapprochement avec une recette existante) avant validation.

---

#### Bande de cibles

Visible uniquement quand une recette est associée. Fond `--bg-surface`, bordure `--border-default`, `--radius-md`, padding `--space-3` `--space-4`. Valeurs en `--font-mono`, champs absents masqués.

```
┌─────────────────────────────────────────────────────┐
│ OG      FG      ABV     IBU    EBC    Volume        │
│ 1.065   1.012   7.0 %   42     12     23.0 L        │
└─────────────────────────────────────────────────────┘
```

Champs affichés dans cet ordre (masqués si null) : OG, FG, ABV, IBU, EBC, Volume (`batch_size_l`). Conversion d'unités selon le toggle global (SG/°P, L/gal).

---

#### Section Déroulement (checklist)

**Barre de progression** (au-dessus de la liste, dans la carte) :

```
[████████████░░░░░░░░]   3 / 8 étapes
```

- Hauteur 6 px, `--radius-full`, fond `--border-default`.
- Fill : `--color-state-brewday` (orangé), largeur = `(checked / total) * 100%`.
- Transition `width` : `--motion-normal` `--ease-out`.
- Compteur `X / N étapes` aligné à droite, `--text-xs`, `--fg-muted`, `--font-mono`.

**Liste d'étapes — fil d'ariane de progression** (carte `--bg-surface`) :

La colonne Déroulement est un **fil d'ariane de progression**, pas un miroir de données. Chaque ligne d'étape de premier niveau affiche :
1. **Icône de statut** : case cochable 24 px, cible tactile 48 px via padding négatif sur le bouton.
2. **Nom de l'étape** : seul contenu textuel sur la ligne principale — `--fg-default` si non cochée, barré + `--fg-subtle` si cochée.
3. **Détail compact** (optionnel) : durée ou température issue du BeerXML, `--text-xs` `--fg-muted` `--font-mono` sur la même ligne (ex : `67 °C · 60 min`). Aucune valeur mesurée sur cette ligne — les mesures restent dans le bloc `measure-row` séparé en dessous.

**Item actif :** le premier item non coché dans la liste est considéré "en cours". Il reçoit un fond `--bg-raised` et un accent gauche (`border-left: 2px solid var(--accent-bg)`) pour signaler la position courante. Contraste suffisant pour être lu en ambiance lumineuse variable (brasserie, garage).

**Timer inline :** les étapes `mash_*`, `hop_*`, `std_boil_start`, `std_hopstand` et `hs_*` affichent un bouton `▶`/`⏸` dans `check-main`. `▶` démarre ou reprend le décompte ; `⏸` le met en pause. La ligne `.timer-row` reste visible à l'état `paused` avec le temps figé. Timer et cochage sont indépendants. Voir §8.18 pour le détail visuel et comportemental.

- Tap sur la ligne entière bascule l'état. Crée un `StepEvent` `Checked`/`Unchecked` (`POST /steps/{id}/events`) avec mise à jour optimiste ; hors ligne, l'événement part dans la file d'envoi (§8.22). La mise à jour optimiste est permise ici car cocher une étape ne pilote aucun actionneur (contraste avec §8.21.6).
- **Réalisé ≠ prévu** : chaque sous-item d'ingrédient (houblon, misc) porte un bouton `Pencil` 16 px (`aria-label="Modifier le réalisé"`) qui ouvre une sheet « Réalisé » : ingrédient, quantité, heure. Une fois renseigné, la ligne affiche le réalisé en `--fg-default` et le prévu barré en `--fg-subtle` (`~~Citra 30 g~~ Mosaic 30 g`). La recette n'est jamais modifiée (spec §4.3).
- En-tête de groupe : label `--text-xs` majuscule `--fg-subtle` sur fond `--bg-raised`, `border-bottom: 1px solid var(--border-default)`.
- **Structure hiérarchique des groupes :**
  - **Empâtage** (`mash_*`, `std_sparge`) — en tête de groupe, avant les étapes cochables, trois blocs info non-cochables (voir ci-dessous). Puis les paliers d'empâtage, chacun étape cochable de premier niveau. L'étape `std_sparge` porte un bloc info volume de rinçage inline (voir ci-dessous).
  - **Pré-ébullition** (`std_first_wort`, `fwh_*`) — visible uniquement si la recette contient des houblons `USE=First Wort`. `std_first_wort` est l'étape de premier niveau (cochable, libellé « Premier moût »). Les houblons `fwh_*` sont des **sous-items imbriqués** sous `std_first_wort` : indentation `--space-5`, indicateur `↳`. Chaque `fwh_*` affiche nom + quantité. Pas de timer sur ce groupe (ajout ponctuel, pas de décompte).
  - **Ébullition** — `std_boil_start` est l'étape de processus de premier niveau. Les ajouts houblons (`hop_*`) et les misc ébullition/flameout (`misc_boil_*`) sont des **sous-items visuellement imbriqués** sous `std_boil_start` : indentation `--space-5`, indicateur `↳`. Triés par `time_min` décroissant (ajouts tardifs en fin de liste, flameout à 0 en dernier). Chaque sous-item (`hop_*` ou `misc_boil_*`) conserve son propre état coché individuel. Les misc sont visuellement identiques aux houblons : même indentation, même case cochable.
  - **Hopstand** (`std_hopstand`, `hs_*`, `misc_hs_*`) — visible si la recette contient des houblons `USE=Aroma/Whirlpool` **ou** des misc `USE=Whirlpool`. `std_hopstand` est l'étape parente (cochable). Les houblons `hs_*` et les misc hopstand `misc_hs_*` sont des **sous-items imbriqués** sous `std_hopstand` : indentation `--space-5`, indicateur `↳`. Les misc `misc_hs_*` s'affichent après les `hs_*` hops.
  - **Post-ébullition** (`std_chill`, `std_pitch`) — étapes standard de premier niveau, sans sous-items.
- L'ordre est fixe — pas de drag-and-drop.

**État initial des étapes :** toutes les cases sont **non cochées** à la création du lot, qu'une recette BeerXML soit importée ou non. L'import BeerXML remplit les données recette (ingrédients, cibles, températures) mais n'a aucun effet sur l'état coché des étapes. Les cases reflètent exclusivement ce que le brasseur a accompli pendant la session en cours.

**Étapes avec mesure inline :**

Plusieurs étapes portent des champs de saisie numérique directement visibles sous leur label, sans interaction préalable. Les mesures sont optionnelles — une étape peut être cochée sans les renseigner.

**Pattern Cible vs Réel :** chaque champ de saisie inline affiche la valeur cible BeerXML comme label secondaire sous le champ, en `--text-xs` `--fg-subtle`, format `Cible : 1.065 SG`, `Cible : 18 °C`, `Cible : 24.0 L`. Ce label :
- Est présent dès l'affichage, même si le champ est vide.
- Disparaît uniquement si aucune valeur cible n'est disponible dans la recette.
- Reste visible après la saisie d'une valeur réelle — la comparaison prévu/mesuré est toujours accessible d'un coup d'œil.
- N'est pas éditable (lecture seule).

**Pré-remplissage BeerXML :** à l'affichage, chaque champ de mesure inline est initialisé avec la valeur cible de la recette **si la valeur mesurée est nulle** (sinon, la valeur mesurée prime). La valeur issue de la recette est affichée en `--fg-subtle` dans le champ ; dès que l'utilisateur saisit une mesure réelle et la sauvegarde, la valeur du champ passe en `--fg-default`. Le label `Cible : X` reste affiché sous le champ dans les deux cas.

**Boutons ±/+ :** cible tactile minimale **48 px** en hauteur et en largeur (via `min-height`/`min-width` ou padding — à respecter même en contexte dense). Chaque champ inline dispose de boutons `−` et `+` identiques aux sheets de saisie (§8.4). Incrément selon le type : volume ±0.5 L (±0.1 gal), densité ±0.001 SG (±0.1 °P), température ±0.5 °C/°F.

| Étape | Mesure (`PlannedStep.actual`) | Cible (`PlannedStep.planned`, issue de la recette) | Comportement | Unité |
|---|---|---|---|---|
| Début ébullition | volume pré-ébullition | volume pré-ébullition déclaré | cible affichée en `--fg-subtle` tant que le réel est vide | L ou gal |
| Refroidissement | volume post-ébullition | volume du lot déclaré | idem | L ou gal |
| Refroidissement | OG mesurée | OG déclarée | idem | SG ou °P |
| Refroidissement | température d'ensemencement | température min. de la levure, si la recette la fournit (sinon pas de cible) | idem ; la cible est **figée à la matérialisation du plan** (spec §7.2), plus aucune écriture sur le lot | °C ou °F |

Layout de l'étape `std_boil_start` :
```
☐  Début ébullition
   [−] ┌──────────────┐ [+]
       │  24.0      L │
       └──────────────┘
```

Layout de l'étape `std_chill` :
```
☐  Refroidissement
   [−]┌──────┐[+]  [−]┌──────────────┐[+]  [−]┌──────────────┐[+]
      │ 18.0 │°C      │  23.5      L │        │  1.065    SG │
      └──────┘         └──────────────┘        └──────────────┘
   (temp pitching)    (vol post-ébul.)         (OG mesurée)
```

- Fond `--bg-raised`, bordure `--border-default`, `--radius-sm`.
- `inputmode="decimal"`, aligné à droite, `--font-mono`.
- Unité en suffixe non éditable, `--fg-subtle`.
- Sauvegarde sur `blur` via `PATCH /steps/{id}/actuals` (permis hors ligne, file d'envoi §8.22).
- Sans recette et sans valeur saisie : placeholder `—`, aucune pré-saisie.

---

#### Blocs d'information empâtage

Ces blocs sont **non-cochables** et apparaissent uniquement quand une recette BeerXML est importée avec les données nécessaires. Ils s'insèrent dans le flux de la checklist pour que le brasseur trouve l'information au moment exact où il en a besoin.

**Style commun des blocs info :**
- Fond `--bg-sunken`
- Pas de checkbox — zone visuellement distincte des étapes cochables
- Header de bloc : `--text-xs`, majuscule, `--fg-subtle`, `--tracking-wide`
- Rows : deux colonnes — libellé `--text-sm --fg-muted` à gauche, valeur `--font-mono --fg-default` à droite
- Padding : `--space-3 --space-4`
- Séparé des étapes suivantes par `border-bottom: 1px solid var(--border-default)`

---

**Bloc 1 — Eau d'empâtage** (avant les étapes `mash_*`)

Visible si `mash_water_l` est renseigné dans le BeerXML.

```
┌─ Eau d'empâtage ──────────────────────────┐
│ Volume        14.0 L                       │
│ T° frappe     74.5 °C  →  palier 67 °C    │
└────────────────────────────────────────────┘
```

- **Volume** : `mash_water_l`, converti en gal si toggle = gal.
- **T° frappe** : calculée par `brew-domain` (spec §6 : formule de Palmer corrigée par la capacité thermique de la cuve). Si la recette déclare aussi une température de frappe, la valeur déclarée est affichée en `--fg-subtle` à côté (`déclarée 73.2 °C`). Affichée avec la flèche `→` et la température du palier (`mash_steps[0].temp_c`) pour contextualiser le delta. Convertie en °F si toggle = °F. Non affichée si les données manquent pour le calcul.
- La température de frappe est visuellement mise en avant (valeur en `--text-base`, gras) car c'est l'action déclenchante de l'empâtage.

---

**Bloc 2 — Additifs eau** (avant les étapes `mash_*`, après Bloc 1)

Visible si au moins une des deux listes (`water_agents_mash`, `water_agents_sparge`) est non vide.

**Si un seul type d'additifs** (mash ou rinçage) — sans sous-section :
```
┌─ Additifs eau ────────────────────────────┐
│ Gypse (CaSO4)     3.5 g                   │
│ CaCl₂             2.1 g                   │
└────────────────────────────────────────────┘
```

**Si les deux types sont présents** — deux sous-sections séparées par un `border-top` :
```
┌─ Additifs eau ────────────────────────────┐
│ BRASSAGE          14.0 L                  │
│ Gypse (CaSO4)     3.5 g                   │
│ CaCl₂             2.1 g                   │
│ ·········································  │
│ RINÇAGE           10.0 L                  │
│ Acide lactique    1.0 ml                  │
└────────────────────────────────────────────┘
```

- En-tête de sous-section : `BRASSAGE` / `RINÇAGE`, `--text-xs` majuscule `--fg-subtle` `--tracking-wide`, aligné à gauche. Volume correspondant (`mash_water_l` ou `sparge_water_l`) affiché en `--font-mono --fg-muted` aligné à droite — contexte indispensable pour doser les additifs dans le bon volume d'eau.
- Séparateur entre sections : `border-top: 1px solid var(--border-default)`, `margin-top: --space-2`.
- Chaque ligne additif : nom `--fg-muted` + quantité `--font-mono --fg-default`. Unité depuis le parsing BeerXML : `g` pour les minéraux, `ml` pour les liquides (`AMOUNT_IS_WEIGHT=FALSE`).
- Si la liste d'une catégorie est vide, sa sous-section n'est pas rendue.

---

**Bloc 3 — Grain** (avant les étapes `mash_*`, après Bloc 2)

Visible si `fermentables` est non vide **ou** si des misc `USE=Mash` sont présents.

```
┌─ Grain  ──────────────────────────────────┐
│ Pale Ale Malt     4.50 kg                 │
│ Munich            0.50 kg                 │
│ Cara 30           0.15 kg                 │
└────────────────────────────────────────────┘
```

**Avec misc mash** (herbes, épices, adjuncts en empâtage) — sous-section séparée par `border-top` :

```
┌─ Grain  ──────────────────────────────────┐
│ Pale Ale Malt     4.50 kg                 │
│ Munich            0.50 kg                 │
│ ··········································│
│ Herbe de X        50 g                   │
└────────────────────────────────────────────┘
```

- Fermentables triés par quantité décroissante.
- Misc mash listés sous les fermentables, séparés par `border-top: 1px solid var(--border-default)`. Quantité en `g` (AMOUNT × 1000 depuis le parser).
- Quantité fermentables en kg (2 décimales, `--font-mono`). Converti en lbs si toggle = impérial (1 kg ≈ 2.205 lbs, 2 décimales).
- EBC non affiché ici — il est dans la bande de cibles, pas dans le flux d'action.

---

**Info inline — Rinçage** (sous l'étape `std_sparge`)

Affiché en ligne directement sous le label de l'étape, sans bloc encadré (style identique aux labels `Cible : X` des mesures inline).

```
☐  Rinçage
   Eau de rinçage : 10.0 L
```

- `sparge_water_l` converti selon le toggle. Non affiché si absent du BeerXML.
- Style : `--text-xs --fg-subtle --font-mono`, identique aux autres labels `Cible`.

---

**Layout du groupe Empâtage complet (avec BeerXML) :**

```
┌ EMPÂTAGE ─────────────────────────────────────────┐
│ ┌─ Eau d'empâtage ─────────────────────────────┐  │
│ │ Volume        14.0 L                         │  │
│ │ T° frappe     74.5 °C  →  palier 67 °C       │  │
│ └──────────────────────────────────────────────┘  │
│ ┌─ Additifs eau ───────────────────────────────┐  │
│ │ BRASSAGE          14.0 L                     │  │
│ │ Gypse (CaSO4)     3.5 g                      │  │
│ │ CaCl₂             2.1 g                      │  │
│ │ ············································  │  │
│ │ RINÇAGE           10.0 L                     │  │
│ │ Acide lactique    1.0 ml                     │  │
│ └──────────────────────────────────────────────┘  │
│ ┌─ Grain ──────────────────────────────────────┐  │
│ │ Pale Ale Malt     4.50 kg                    │  │
│ │ Munich            0.50 kg                    │  │
│ └──────────────────────────────────────────────┘  │
│ ☐  Palier saccharification — 67 °C · 60 min       │
│ ☐  Rinçage                                        │
│      Eau de rinçage : 10.0 L                      │
│ [Note d'empâtage…                               ]  │
└────────────────────────────────────────────────────┘
```

---

**Si aucun BeerXML :** les 4 étapes standard fixes uniquement (`std_sparge`, `std_boil_start`, `std_chill`, `std_pitch`), sans groupes. Les groupes Pré-ébullition et Hopstand n'apparaissent pas (pas de recette). Les champs de mesure inline restent présents sur `std_boil_start` et `std_chill`, sans pré-remplissage. Les blocs info empâtage ne sont pas affichés.

---

#### Notes de session brewday

Chaque groupe d'étapes se termine par une zone de note libre (textarea) placée en bas du groupe, séparée des étapes par un `border-top: 1px dashed var(--border-default)`. Une quatrième zone indépendante « Note générale » est positionnée sous le bloc checklist.

```
┌─ Empâtage ───────────────────────────────┐
│ ✓ Palier saccharification — 67 °C 60 min │
│ ✓ Rinçage                                │
│ ·········································│
│ [Note d'empâtage…                      ] │
└──────────────────────────────────────────┘

┌─ Pré-ébullition ─────────────────────────┐  ← si hops First Wort
│ ☐ Premier moût                           │
│   ↳ Citra        30 g                   │
│ ·········································│
│ [Note premier moût…                    ] │
└──────────────────────────────────────────┘

┌─ Ébullition ─────────────────────────────┐
│ ...                                       │
│ ·········································│
│ [Note d'ébullition…                    ] │
└──────────────────────────────────────────┘

┌─ Hopstand ───────────────────────────────┐  ← si hops Aroma/Whirlpool
│ ☐ Hopstand                     [▶ 20min] │
│   ↳ Citra        50 g — 20 min [▶]      │
│   ↳ Mosaic       25 g — 10 min [▶]      │
│ ·········································│
│ [Note hopstand…                        ] │
└──────────────────────────────────────────┘

┌─ Post-ébullition ────────────────────────┐
│ ...                                       │
│ ·········································│
│ [Note de refroidissement…              ] │
└──────────────────────────────────────────┘

┌─ Note générale ──────────────────────────┐
│ [Remarques globales du brassage…       ] │
└──────────────────────────────────────────┘
```

**Phases des `Note` correspondantes** (v27 : plus de colonnes sur `Batch`, cf. §0 bis) :

| Zone | Phase (`Note.phase`) | Condition |
|---|---|---|
| Empâtage | `mash` | Toujours |
| Pré-ébullition | `preboil` | Si hops First Wort présents |
| Ébullition | `boil` | Toujours |
| Hopstand | `hopstand` | Si hops Aroma/Whirlpool présents |
| Post-ébullition | `postboil` | Toujours |
| Note générale | `session` | Toujours |

**Style de la textarea :**
- Fond `--bg-sunken`, bordure `--border-default`, `--radius-sm`.
- Placeholder en `--fg-subtle` : `« Note d'empâtage… »`, etc.
- Pas de label visible au-dessus — le contexte de groupe suffit.
- Hauteur initiale 2 lignes (`rows="2"`), `resize: vertical` pour agrandir si besoin.
- Police `--font-sans`, `--text-sm`, couleur `--fg-default` à la saisie.
- Sauvegarde sur `blur` ; pas de bouton « Enregistrer » explicite. Premier enregistrement = création d'une `Note` (permise hors ligne) ; modification d'une note existante = en ligne seulement (§8.22).
- Si la zone est vide au chargement et que l'utilisateur n'a rien saisi, aucune donnée n'est envoyée.

Ces notes sont toujours visibles dans `BrewdaySection` (lecture seule une fois le brassin terminé). Elles sont distinctes du champ `notes` général du lot (qui reste visible dans tous les statuts via la bottom sheet d'édition).

---

### 8.16 Plan de fermentation

Le plan (`FermentationPlan`, spec §8.1) est une suite de segments : nom, consigne, condition de sortie. Brewlab ne pilote rien : la consigne est celle que l'utilisateur doit régler sur le STC-1000 (spec I25, I30). L'interface dit toujours **« consigne du plan »**, jamais « consigne » seule : Brewlab ne connaît pas le réglage réel du STC-1000.

#### Sur le graphique

| Couche (fond vers avant) | Style | Source |
|---|---|---|
| 1. Zone cible OG → FG | fond `--chart-target-zone` | cibles déclarées de la recette |
| 2. Consigne du plan | escalier, trait fin plein, `--fg-muted` | segments : passés aux heures de confirmation réelles, à venir projetés sur leur durée prévue (pointillé `[6, 4]`) |
| 3. Mesures | traits pleins (télémétrie), points (mesures manuelles) | `Telemetry` (doigt de gant, iSpindel recalibrée), `Measurement` |
| 4. Marqueurs | couche HTML en bas du canvas | `BatchEvent` (dont les changements d'étape) |

- **Axe X** : timestamps ; `pitched_at` (coche de l'ensemencement, sinon transition vers `fermentation`) est l'origine des jours `J+n`. Sans `pitched_at`, pas de plan tracé.
- La consigne est **exclue du tooltip de scrubbing**.
- Bouton « Modifier le plan » (`PencilLine`, ghost, `--text-xs`) dans l'en-tête du graphique.

#### Génération

À `start_fermentation`, le serveur génère le plan depuis les étapes de fermentation de la recette figée dans le lot : un segment par étape (nom, température, durée → `Duration`). Le premier segment prend la sortie `GravityStable` si la recette n'impose pas de durée. Sans étape dans la recette : un segment « Primaire » à la température d'ensemencement prévue, sortie `GravityStable`.

#### Bottom sheet d'édition du plan

```
┌─ Plan de fermentation ─────────────────────────┐
│ #  Nom             Consigne  Sortie            │
│ 1 [Primaire     ]  18.0 °C   [SG stable 48 h ▾]│
│ 2 [Diacétyl rest]  21.0 °C   [Durée 2 j      ▾]│
│ 3 [Cold crash   ]   2.0 °C   [Durée 3 j      ▾]│
│ [ + Ajouter un segment ]                       │
│ [ Réinitialiser depuis la recette ]            │
└────────────────────────────────────────────────┘
```

- Sortie : `Durée`, `SG sous`, `SG stable` (fenêtre et Δ, défaut 48 h / 0.001), `Manuelle` ; délai maximal optionnel. Seuil de pression optionnel par segment.
- Les segments passés sont en lecture seule. Modifier un plan en cours crée une nouvelle version (spec §8.1) ; la sheet le rappelle avant `Enregistrer`.
- **Réinitialiser depuis la recette** : confirmation préalable, n'agit que sur les segments futurs.
- Unités selon le toggle ; stockage en °C / SG.
- En ligne uniquement (§8.22).

#### `FermentationPlanList`

Carte repliable dans la section Fermentation : un segment par ligne, avec nom, consigne du plan, condition de sortie, `J+début → J+fin` (réel pour les segments passés, prévu pour les autres).

- Passé : opacité 60 %, icône `Check`, durée réelle.
- En cours : fond `--bg-raised`, badge `En cours` en `--fg-default`, progression de la condition (`Δ actuel 0.002 / 0.001 sur 48 h`, `J4 / 7 j`).
- À confirmer : badge `À confirmer` en `--accent-fg` (§8.21.3).
- Futur : style par défaut.

---

### 8.17 Transitions de statut inline — page de détail

Les transitions de statut se font **depuis le bas de chaque section**, sans boutons dans le header.

#### Positionnement

Chaque section affiche en bas un bouton de progression unique, **visible seulement quand le lot est dans le statut de cette section** :

| Section | Bouton | Condition d'affichage |
|---|---|---|
| `BrewdaySection` | `Démarrer le brassage →` | statut = `planned` (désactivé tant qu'aucune recette ni profil d'équipement n'est choisi, raison affichée) |
| `BrewdaySection` | `Passer en Fermentation →` | statut = `brewday` |
| Section Fermentation | `Passer en Garde →` | statut = `fermentation` |
| Section Garde | `Passer en Terminé →` | statut = `garde` |

- Style : variante `secondary`, pleine largeur, en bas de section, séparé du contenu par un `border-top`. Pas de bouton de retour arrière ici : l'annulation de la **dernière** transition se fait depuis la sheet d'édition (§8.13), si elle est permise.
- Hors ligne : bouton désactivé, raison affichée (§8.22).
- Le header de la page ne contient **plus** de boutons ← → de navigation de statut.

#### Sections collapsibles

Chaque section dispose d'un **toggle collapse** (chevron `ChevronDown` / `ChevronUp`, 20 px) dans son en-tête, à droite du titre.

**État par défaut :**
- `BrewdaySection` : **dépliée** si statut = `brewday`, **repliée** si statut ≥ `fermentation`.
- Section Fermentation : **dépliée** si statut = `fermentation`, **repliée** si statut ≥ `garde`.
- Section Garde : **dépliée** si statut = `garde`, **repliée** si statut = `terminé`.
- Section Notes : toujours dépliée (pas de collapse).

L'utilisateur peut déplier/replier n'importe quelle section manuellement. L'état manuel n'est pas persisté — rechargement repart des valeurs par défaut.

**En-tête replié :** le titre de la section + une ligne de synthèse contextuelle :
- `BrewdaySection` repliée : OG mesurée (réalisé de l'étape Refroidissement) et ABV estimé si OG mesurée + FG cible disponibles.
- Section Fermentation repliée : dernière densité mesurée + durée depuis `pitched_at` + segment en cours si le suivi est démarré (`Primaire 1/3`).
- Section Garde repliée : durée depuis le début de garde + pression de carbonatation cible.

**Transition d'animation :** `slide` (durée `--motion-normal`). Ne s'applique qu'à `transform`/`opacity` d'un conteneur interne (§6.6 : pas d'animation de `height`).

#### Confirmation avant transition

Avant d'appeler `POST /batches/{id}/transitions`, une bottom sheet de confirmation s'affiche :

```
┌──────────────────────────────────────┐
│ Passer en Garde ?                    │
│ Le lot passera du statut             │
│ « Fermentation » à « Garde ».        │
│                                      │
│  [Confirmer]           [Annuler]     │
└──────────────────────────────────────┘
```

- Bouton `Confirmer` (primary) : appelle `POST /batches/{id}/transitions` avec la transition demandée. Les effets (matérialisation du plan, `pitched_at`, plan de fermentation, `packaged_at`) sont définis par la spec §7.1, pas par l'interface.
  - `Passer en Fermentation` enchaîne sur la sheet « Démarrer le suivi ? » (§8.21.4).
  - `Passer en Garde` précise dans la confirmation : « La bière passe en fût. Le suivi s'arrête et le fermenteur est libéré. » (spec I34)
- Bouton `Annuler` (ghost) : ferme sans action.

---

### 8.18 Décomptes d'étapes (Brewday) — réécrit en v27

> **Changement de fond v27.** Les timers de Brewson vivaient dans le `localStorage` du navigateur et promettaient une alerte sonore « même en arrière-plan ». C'est faux sur iOS (une PWA en arrière-plan est suspendue) et cela ne laissait aucune trace des durées réelles. Désormais **l'état d'exécution est côté serveur** (`StepEvent`, spec §7.3) et **l'alerte qui fait foi est une notification Web Push** émise par le serveur.

Un décompte est associé à toute étape du plan qui a une **durée prévue** : paliers d'empâtage, ébullition, ajouts d'ébullition temporisés, hopstand et ses sous-items. Il est démarré **manuellement** via un bouton `▶`, indépendamment du cochage de l'étape. Premier moût, rinçage, refroidissement et ensemencement n'ont pas de décompte (actions ponctuelles).

#### Source de vérité

- Chaque action crée un `StepEvent` (`Started`, `Paused`, `Resumed`, `Ended`) horodaté par le client, envoyé à `POST /steps/{id}/events`. Hors ligne, l'événement part dans la file d'envoi (§8.22) : le décompte démarre immédiatement à l'écran.
- L'état affiché (`idle`, `running`, `expiring`, `paused`, `expired`, `ended`) est **calculé** par la fonction de `brew-domain` partagée avec le serveur : `restant = durée prévue − Σ intervalles actifs`.
- L'horloge du client est recalée sur celle du serveur (décalage estimé à chaque réponse API / SSE) pour que l'écran et la notification tombent à la même seconde.
- Rechargement, changement d'appareil (iPhone → PC), retour au premier plan : l'état est relu depuis l'API ; rien n'est stocké localement hors file d'envoi.

#### Déclenchement et pause

Un bouton `▶`/`⏸` (`Play`/`Pause`, Lucide, 16 px) est affiché dans `check-main`, après le `check-detail`, à tous les états sauf `expired` et `ended` :

| État | Icône dans `check-main` | Couleur | Action au tap | Événement |
|---|---|---|---|---|
| `idle` | `▶` (`Play`) | `--fg-subtle` | Démarre | `Started` |
| `running` / `expiring` | `⏸` (`Pause`) | `--fg-muted` | Met en pause | `Paused` |
| `paused` | `▶` (`Play`) | `--fg-subtle` | Reprend | `Resumed` |
| `expired` / `ended` | — (masqué) | — | — | — |

Le décompte et la case à cocher restent **indépendants** : cocher ou décocher une étape ne démarre, ne met en pause ni n'arrête le décompte.

#### Affichage inline

Inchangé par rapport à v26 :

```
☐  Palier saccharification — 67 °C · 60 min  [⏸]
   ⏱  58 : 42   [✕]

☑  Citra — 30 g à 60 min  [⏸]
   ⏱  00 : 08   [✕]          ← expiring, orange pulsé

☐  Palier saccharification — 67 °C · 60 min  [▶]
   ⏸  58 : 42   [✕]          ← paused, temps figé

☑  Début ébullition
   ⏰  00 : 00   [✕]          ← expired, rouge
```

- Bouton `▶`/`⏸` : Lucide 16 px, cible tactile `--touch-target`.
- Icône de la ligne `.timer-row` : `Timer` (running/expiring), `Pause` (paused), `TimerOff` (expired) — 14 px.
- Chiffres : `--font-mono`, `--text-sm`, format `MM : SS` (`H : MM : SS` au-delà de 60 min). Rafraîchis chaque seconde **uniquement quand la page est visible** ; resynchronisation sur `visibilitychange`.
- Bouton `[✕]` (icône `X`, 14 px, cible `--touch-target`) : **termine** le décompte (`Ended`) — c'est l'acquittement. La durée réelle de l'étape est alors connue (prévu vs réalisé). Il ne coche pas l'étape.
- Une fois `ended`, la ligne affiche la durée réelle en `--fg-subtle` : `Durée réelle 62 min (prévu 60)`.

#### États visuels

| État | Condition (état dérivé) | Couleur `.timer-row` | Animation |
|---|---|---|---|
| `running` | actif, `restant > 60 s` | `--fg-muted` | — |
| `expiring` | actif, `0 < restant ≤ 60 s` | `--accent-fg` | Pulse lent : `opacity` 1.0 → 0.5 → 1.0, 1 s, infini |
| `paused` | dernier événement `Paused` | `--fg-subtle` | — |
| `expired` | `restant ≤ 0`, pas de `Ended` | `--accent-fg`, gras | Flash 3× (`--motion-fast`), puis stable |
| `ended` | `Ended` reçu | `--fg-subtle` | — |

#### Alertes

1. **Notification Web Push (fait foi).** Le serveur planifie l'échéance de chaque décompte en cours et envoie une notification à `t = 0`, plus une à `t − 60 s` si l'étape dure plus de 5 min. Titre : `Fin de l'étape` ; corps : `[Étape] — [Lot]` ; un tap ouvre `/batches/{id}` positionné sur l'étape. Elle arrive écran verrouillé, app fermée, hors domicile.
2. **Signal au premier plan (confort).** Si la page est visible à `t = 0` : flash de la ligne et 3 bips synthétisés par Web Audio. L'`AudioContext` est créé ou repris dans le tap sur le premier `▶` ; sur iOS, `navigator.audioSession.type = "playback"` (si disponible) évite que le mode silencieux coupe le son. Bips (880 Hz, 200 ms par bip, 150 ms de silence, enveloppe 10 ms / 50 ms, gain 0.3). **Aucune promesse en arrière-plan** : ce signal n'est joué que si la page est au premier plan.
3. **Permission.** Demandée après une action explicite (premier `▶` de la session), jamais à l'ouverture. Sur iOS, Web Push n'existe que pour l'app **installée sur l'écran d'accueil** : dans Safari non installé, afficher à la place une ligne d'aide `--text-xs --fg-muted` « Installez Brewlab sur l'écran d'accueil pour recevoir les alertes ». En cas de refus : pas de nouvelle demande, une ligne d'aide rappelle que seules les alertes au premier plan fonctionneront.
4. Pas de notification locale planifiée par le client (`Notification` / `setTimeout`) : elle ne survivrait pas à la suspension de la PWA et doublonnerait le push.

#### Coexistence

Plusieurs décomptes peuvent tourner en même temps (paliers enchaînés, ajouts multiples). Chacun s'affiche dans sa ligne ; chacun a sa notification.

#### Tokens CSS

Aucun token nouveau — `--accent-fg`, `--fg-muted`, `--fg-subtle`, `--font-mono`, `--text-sm`, `--touch-target`. Un décompte échu est une action attendue, pas une alarme (§1.8).

---

### 8.19 ~~Volet récapitulatif brewday~~ — Obsolète

> **Supersédé par §8.20.** Avec la vue unifiée, `BrewdaySection` (§8.15) est toujours visible sur la page de détail. Un volet récapitulatif séparé reproduisant les mêmes données au-dessus du graphique est redondant : il n'est pas implémenté dans Brewlab.

---

### 8.20 Page de détail — vue unifiée

La page `/batches/{id}` présente **toutes les sections**, quel que soit le statut du lot. En fenêtre compacte ou moyenne, c'est une colonne unique dans l'ordre ci-dessous ; en fenêtre étendue, le bandeau de suivi, la liste du plan, les alarmes du lot et les notes passent dans le panneau d'appoint (§6.8). L'ordre fixe, de haut en bas :

```
┌──────────────────────────────────────────┐
│  ← [Retour]   ● FERMENTATION   [Modifier]│
│  IPA Citra #3                            │
├──────────────────────────────────────────┤
│  BREWDAY              [▾ replié]         │  ← replié si statut ≥ fermentation
│  OG 1.062 · ABV ~5.2 %                  │
├ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┤
│  BREWDAY              [▴ déplié]         │  ← si statut = brewday
│  ┌ Recette / import ──────────────────┐  │
│  │ IPA Citra · OG 1.065 FG 1.012 …   │  │
│  └────────────────────────────────────┘  │
│  ┌ Déroulement ───────────────────────┐  │
│  │ [████░░] 5/8  ·  Empâtage ...      │  │
│  └────────────────────────────────────┘  │
│  ┌ Notes de session ──────────────────┐  │
│  │ [Empâtage…]  [Ébullition…]  …      │  │
│  └────────────────────────────────────┘  │
│  ──────────────────────────────────────  │
│  [Passer en Fermentation →]              │  ← visible si statut = brewday
├──────────────────────────────────────────┤
│  FERMENTATION         [▴ déplié]         │
│  ┌─ Cibles vs Mesurées ───────────────┐  │  ← visible si target_og ou target_fg
│  │         Cible    Mesurée           │  │
│  │  OG     1.065    1.062             │  │
│  │  FG     1.012    —                 │  │
│  │  ABV    ~5.2 %                     │  │
│  └────────────────────────────────────┘  │
│  ┌─ Bandeau de suivi (§8.21.2) ───────┐  │  ← si le suivi est démarré
│  │ Primaire 1/3 · 18.4 °C → 18.0      │  │
│  └────────────────────────────────────┘  │
│  ┌─ Graphique + plan ─────────────────┐  │
│  │  [courbe SG / Temp + consigne plan] │  │
│  └────────────────────────────────────┘  │
│  [État vide si aucun relevé]            │
│  ┌─ Ajouts de fermentation ───────────┐  │  ← visible si misc_fermentation non vide
│  │ Primaire  · Fleurs d'acacia 50 g   │  │
│  │ Secondaire · Fleurs d'acacia 30 g  │  │
│  └────────────────────────────────────┘  │
│  ┌─ Événements ───────────────────────┐  │
│  │ [liste BatchEvent]                  │  │
│  └────────────────────────────────────┘  │
│  ──────────────────────────────────────  │
│  [Passer en Garde →]                     │  ← visible si statut = fermentation
├──────────────────────────────────────────┤
│  NOTES                                   │
│  [liste BatchNote, antéchronologique]    │
├──────────────────────────────────────────┤
│  [Supprimer ce lot]                      │
└──────────────────────────────────────────┘
```

#### Règles d'affichage

- **BrewdaySection** : toujours présente. Repliée par défaut si statut ≥ `fermentation`. En lecture seule si le lot est en `terminé`. En-tête replié : OG mesurée + ABV estimé.
- **Section Fermentation** :
  - **Bloc Cibles vs Mesurées** : en tête de section (avant le graphique), visible si la recette déclare une OG ou une FG. Présente un tableau à deux colonnes (Cible / Mesurée) : OG cible vs OG mesurée (réalisé de l'étape Refroidissement), FG cible vs dernière densité (`Measurement` ou télémétrie iSpindel recalibrée), ABV estimé calculé par `brew-domain` depuis OG mesurée + FG cible si disponibles (sinon OG + FG cibles). Les valeurs manquantes s'affichent `—`. Si Brewlab calcule une cible différente de la valeur déclarée au-delà du seuil de la spec §6, une ligne `--text-xs --fg-muted` l'indique (« Brewlab calcule 23 IBU, la recette annonce 20,4 »). Style compact, fond `--bg-raised`, police mono pour les valeurs.
  - **Bandeau de suivi** (§8.21.2) : sous le bloc cibles, si le suivi est démarré ; sinon bouton `Démarrer le suivi` (§8.21.4).
  - Si aucun relevé et `pitched_at` null : état vide avec message et invitation à utiliser le FAB.
  - Si des relevés ou un plan existent : graphique affiché normalement.
  - Le bouton « Modifier le plan » (§8.16) est visible dès qu'un plan existe.
  - `FermentationPlanList` (§8.16) sous le graphique.
  - **Bloc Ajouts de fermentation** : visible si le groupe `Fermentation` du plan contient au moins une étape (dry hops, misc Primary/Secondary/Bottling). Positionné entre le graphique/état vide et la liste d'événements. v27 : ce sont des **étapes cochables** du plan (spec §7.2), avec le même comportement que la checklist §8.15 (cochage, réalisé ≠ prévu). Une ligne par étape → `J+[jour] · [nom] [quantité] [unité]` (ex. `J+4 · Citra 70 g`), triées par jour. Une étape dont le jour a été **interprété** depuis une durée de contact (BeerXML hors Brewfather) porte la mention `à confirmer` en `--accent-fg` jusqu'à ce que l'utilisateur la valide. Fond `--bg-raised`, icône `FlaskConical` (Lucide) en titre de bloc. Si l'étape porte des notes, elles sont affichées en sous-texte `--fg-subtle` sous la ligne principale.
  - Repliée par défaut si statut ≥ `garde`.
- **FAB `+`** : visible pour tous les statuts (§8.14). Ouvre la sheet « Ajouter… » (Température · Densité · Pression · Événement · Note).
- **Transitions de statut** : boutons inline en bas de section (§8.17), pas dans le header. Le header ne contient que retour, badge de statut, et bouton Modifier.
- **Pas de section "Cibles" indépendante** : le bloc cibles+mesurées est intégré à la section Fermentation. Il n'existe plus de section autonome entre le header et les sections repliables.

#### Fetch requis à l'ouverture

La page charge en parallèle le lot, ses étapes, mesures, événements, notes, le plan de fermentation, les capteurs rattachés et les alarmes (endpoints : spec §11.1), puis s'abonne au flux SSE (`/api/v1/stream`) pour la télémétrie, la progression du plan et les alarmes. Sur `visibilitychange`, elle recharge l'état plutôt que de compter sur la relecture du flux.

---

---

### 8.21 Suivi de fermentation — capteurs, plan, alarmes (v28)

La température est tenue par le STC-1000 et le groupe glycol, hors Brewlab. L'interface montre ce que **mesurent** les capteurs et ce que **prévoit** le plan, avec l'âge de chaque valeur ; elle ne prétend jamais savoir ce que fait le régulateur. Référence : `docs/spec.md` §8.

#### 8.21.1 Table des états (référence unique)

Comme la table §7 pour les lots, cette table est la seule référence : le code y fait correspondre un `enum`, sans dupliquer la logique.

**Capteurs** (sonde du doigt de gant, iSpindel, pression)

| État | Condition | Libellé | Icône Lucide | Token |
|---|---|---|---|---|
| À jour | dernier point dans l'intervalle de publication attendu | `il y a 12 s` | — (état normal, rien à signaler) | `--fg-muted` |
| En retard | au-delà de l'intervalle, < 30 min | `Dernière valeur il y a 12 min` | `Clock` | `--fg-subtle` |
| Muet | > 30 min, ou LWT `offline` du nœud | `Muet depuis 45 min` | `WifiOff` | alarme Moyenne (§8.21.5) |
| Sonde en défaut | point rejeté (spec §8.2) | `Sonde en défaut` | `CircleAlert` | alarme Moyenne |
| Firmware incompatible | `PROTOCOL_VERSION` refusé | `Firmware incompatible — mise à jour requise` | `ShieldX` | `--fg-danger` |

**Plan de fermentation**

| État | Libellé | Icône | Token |
|---|---|---|---|
| Non démarré | `Suivi non démarré` | `CircleOff` | `--fg-subtle` |
| Segment en cours | `Primaire · 1/3 · J4 18 h / 7 j` | `ListChecks` | `--fg-default` |
| À confirmer | `Régler le STC-1000 à 2.0 °C` | `BellRing` | `--accent-fg` |
| Terminé | `Plan terminé` | `Check` | `--fg-muted` |

**Alarmes** (priorités ISA-18.2, liste rationalisée : spec §8.2)

| Priorité | Exemples | Icône (forme distincte) | Couleur | Push |
|---|---|---|---|---|
| Haute | — (HERMS, phase 2) | `OctagonAlert` | `--color-alarm-high` | oui |
| Moyenne | écart à la consigne du plan, consigne non atteinte, sonde en défaut, capteur muet, pression au-dessus du seuil | `TriangleAlert` | `--color-alarm-medium` | oui |
| Basse | batterie iSpindel faible | `CircleAlert` | `--color-alarm-low` | non |

**États d'une alarme** : active non acquittée (fond `--bg-alarm`, libellé de
priorité en gras) · active acquittée (fond normal, icône et libellé colorés) ·
revenue à la normale non acquittée (reste listée, icône en `--fg-subtle`, mention
« revenue à la normale à 14:32 ») · en sourdine (repliée dans « En sourdine (1) »,
avec motif et échéance).

#### 8.21.2 Bandeau de suivi (`FermentationStrip`)

Affiché sur le Hero Batch et en tête de la section Fermentation dès que le suivi est démarré.

```
┌──────────────────────────────────────────────┐
│ ▣ Primaire · 1/3 · J4 18 h / 7 j        X3   │  ← segment en cours + fermenteur
│ Bière  18.4 °C → 18.0 (plan)   il y a 12 s   │  ← doigt de gant → consigne du plan
│ 17 ├────────────[▮]────────┤ 19              │  ← indicateur analogique : plage normale ±1 °C
│ SG  1.032 (iSpindel)           il y a 9 min  │
│ Sortie : SG stable 48 h (Δ actuel 0.002)     │  ← condition de fin de segment
│ [ Modifier le plan ]            [ Détails ]  │
└──────────────────────────────────────────────┘
```

- Valeurs en `--font-mono` ; consigne après une flèche `→`, en `--fg-muted`, suivie de `(plan)`.
- **Indicateur analogique** (ISA-101) : barre horizontale neutre, plage normale (consigne ±1 °C) en `--chart-target-zone`, curseur de la mesure en `--fg-default`. Hors plage, le curseur prend la couleur de l'alarme correspondante dès qu'elle est levée. On voit d'un coup d'œil si la valeur est normale, sans lire le chiffre.
- Chaque valeur porte son âge ; une valeur en retard passe en `--fg-subtle`. Jamais d'interpolation ni de valeur « estimée ».
- Un capteur muet ou en défaut remplace sa ligne par son état (§8.21.1).
- Pression : ligne supplémentaire si un capteur est rattaché (`Pression 1.1 bar · seuil 2.0`, PSI selon le toggle). Aucune action de pilotage de pression.
- Les pictogrammes du schéma représentent les icônes Lucide de §8.21.1.

#### 8.21.3 Confirmation d'un changement d'étape

Quand la condition de sortie est atteinte (ou le délai maximal dépassé), le serveur envoie le push « Régler le STC-1000 à 2.0 °C » ; le bandeau passe en `À confirmer` avec un bouton primaire `C'est fait`. Taper la notification ouvre le lot sur cette sheet :

```
┌─ Passer à « Cold crash » ? ──────────────────┐
│ Condition atteinte : SG stable 48 h (14:02)  │
│ Réglez le STC-1000 sur 2.0 °C, puis          │
│ confirmez.                                   │
│                                              │
│ [ C'est fait ]                [ Plus tard ]  │
└──────────────────────────────────────────────┘
```

- Le segment suivant ne commence qu'à la confirmation (spec I30) ; l'heure de confirmation est l'heure réelle du changement.
- `Plus tard` ferme la sheet ; l'état `À confirmer` reste affiché.
- Pour une sortie `Manuelle`, ou pour avancer plus tôt : action `Passer à l'étape suivante` dans `Détails`, même sheet.
- En ligne uniquement (§8.22).

#### 8.21.4 Démarrage du suivi

`Passer en Fermentation` (et la coche de l'étape `Ensemencement`, si le suivi n'est pas démarré) ouvre la sheet suivante. La transition ou le cochage est enregistré quoi qu'on choisisse.

```
┌─ Démarrer le suivi ? ────────────────────────┐
│ Fermenteur : X3                              │
│ Capteurs : Doigt de gant ✓   iSpindel ✓      │
│  1. Primaire       18.0 °C   SG stable       │
│  2. Diacétyl rest  21.0 °C   2 j             │
│  3. Cold crash      2.0 °C   3 j             │
│ Réglez le STC-1000 sur 18.0 °C.              │
│                                              │
│ [ Démarrer le suivi ]         [ Plus tard ]  │
└──────────────────────────────────────────────┘
```

Les capteurs cochés sont rattachés au lot (`SensorAssignment`).

#### 8.21.5 Alarmes

- **Liste en tête du Dashboard et de la page du lot** (panneau d'appoint en fenêtre étendue), triée par priorité puis ancienneté. Exception assumée à la zone pouce (§1.3) : c'est de l'information ; les actions s'ouvrent dans une feuille (§8.3).
- Actions : `Acquitter`, `Mettre en sourdine` (motif obligatoire, 24 h maximum, journalisé). Aucune autre manière de faire disparaître une alarme.
- Chaque alarme dit **quoi, où, depuis quand** et **quoi faire** : « Doigt de gant à 21.3 °C depuis 14:02, consigne du plan 18.0 °C. Vérifier le STC-1000 et la pompe glycol. »
- **Acquitter ≠ résoudre** : l'acquittement signale qu'on a vu ; l'alarme disparaît quand la condition a cessé **et** qu'elle a été acquittée.
- Jamais la couleur seule : icône + libellé de priorité (`HAUTE`, `MOYENNE`, `BASSE`) en `--text-xs --tracking-wide`.

#### 8.21.6 Pilotage (phase 2, HERMS)

Les états et le bandeau du HERMS seront conçus en M7. Les règles suivantes sont déjà fixées :

1. Aucune commande directe des sorties : l'interface envoie une consigne ou un programme, le contrôleur décide.
2. Toute action qui change ce que fait un contrôleur passe par une bottom sheet de confirmation (appareil, action, valeur avant → après) ; exclue de la règle des 2 clics.
3. Valeurs bornées par `brew-core`, plage affichée sous le champ.
4. Pas de mise à jour optimiste : `Envoi…` → `En attente du contrôleur` → `Appliqué` / `Refusé : <motif>` / `Sans réponse` après 60 s.
5. Aucun geste caché (swipe, appui long, FAB) ; indisponible hors ligne, raison affichée.
6. L'interface n'est jamais présentée comme la protection : une alarme de sécurité ne dépend jamais d'une notification (ADR-0008).

---

### 8.22 Connectivité de la PWA et hors ligne (v27)

- **Indicateur** dans le header, visible seulement hors ligne ou quand la file d'envoi n'est pas vide : chip `--radius-full` `--text-xs` — `Hors ligne · 3 en attente` (`CloudOff`, `--fg-muted`) ou `Envoi de 3 éléments…` (`RefreshCw`), en `--fg-muted`.
- **Éléments en attente** (mesures, notes, événements, actions sur les étapes, spec §14) : affichés normalement, avec une petite icône `CloudOff` 14 px `--fg-subtle` à droite de la ligne jusqu'à confirmation du serveur.
- **Conflit** (`409`) : ligne marquée `CircleAlert` `--accent-fg`, tap → sheet expliquant le conflit ; jamais de suppression silencieuse.
- **Actions indisponibles hors ligne** (transitions de statut, plan de fermentation, édition de recette, suppressions) : bouton désactivé et raison en `--text-xs --fg-muted` dessous (`Indisponible hors ligne`). Jamais de bouton qui semble marcher puis échoue.
- **Données affichées hors ligne** : dernier état connu, avec l'heure de dernière synchronisation dans le header du lot.

---

### 8.23 Écrans de phase 1 à concevoir (M6)

Hérités d'aucune version de Brewson ; à concevoir avant M6 avec les règles de ce document. Contraintes déjà fixées par la spec :

- **Éditeur de recette** (Library) : version `draft` éditable, calculs recalculés à chaque saisie (§9 pour les formats), écart calculé vs déclaré, `Publier` avec confirmation. En ligne uniquement. Desktop d'abord, utilisable sur iPhone.
- **Catalogue d'ingrédients** (Library) : liste filtrable par type, fiche d'ingrédient, archivage.
- **Comparaison de lots** (fiche recette) : lots `abandonné` exclus par défaut (case « Inclure les lots abandonnés ») ; tableau lots en colonnes, écart au lot de référence, `—` pour toute donnée absente ; courbes de densité et de température superposées, alignées sur l'ensemencement (spec §9).
- **Carbonatation** (section Garde et calculateur du Lab) : température du fût + volumes de CO₂ cibles → pression à régler (`0.9 bar` / PSI selon le toggle).
- **Eau** : profil source et minéraux affichés et saisis, sans calcul (spec I28).

### 8.24 Raccourcis clavier (pointeur fin)

Actifs seulement quand le focus n'est pas dans un champ. `?` affiche la liste.

| Touche | Action |
|---|---|
| `N` | Action principale de la page (ajouter une mesure) |
| `/` | Recherche (Library, catalogue) |
| `←` / `→` | Lot précédent / suivant (Dashboard), point précédent / suivant (graphique focalisé) |
| `Esc` | Ferme la feuille ou le menu ouvert |
| `?` | Aide des raccourcis |

---

## 9. Règles spécifiques aux données de brassage

- **Densité** : affichée avec **3 décimales** (`1.048`), jamais 4 sauf dans
  un export. Unité `SG` en suffixe gris.
- **Température** : **1 décimale** (`18.5 °C`). Unité canonique Celsius en base.
- **Pression** : **1 décimale** (`1.2 bar`).
- **ABV** : **1 décimale** avec `%` (`5.4 %`).
- **IBU, EBC** : entier.
- **Durées (brewday)** : seuil 90 min.
  - `< 90 min` → `N min` (ex. `60 min`, `15 min`)
  - `≥ 90 min` → `N h MM` (ex. `1 h 30`, `2 h 00`) ; si minutes = 0 : `N h` (ex. `2 h`)
  - S'applique partout dans la vue Brewday : durées d'étapes, temps d'ébullition, paliers d'empâtage.
- **Durées (autres)** : format court (`2 j 14 h`, `45 min`), pas de décimales.
- **Valeurs manquantes** : `—` (em dash), jamais `null`, `N/A`, ou chaîne vide.
- **Âge d'une information** (télémétrie d'un capteur) : `il y a 12 s`, `il y a 6 min`, `il y a 2 h`, puis date courte ; toujours affiché à côté d'une valeur venant d'un appareil.
- **Jour de fermentation** : `J+4` (jours entiers depuis `pitched_at`), `J4 18 h` dans le bandeau de suivi.
- **Conversions d'unités** : purement à l'affichage, jamais stockées.
- **Séparateur décimal** : `.` à l'affichage, partout (convention de la densité
  `1.048`) ; `,` et `.` acceptés à la saisie (§8.4).

---

## 10. Icônes

- Une seule famille : **Lucide** (cohérence, licence libre, taille uniforme).
- Taille par défaut `20 px` en UI, `24 px` en tab bar, `16 px` dans les textes.
- Stroke `1.75`.
- Jamais d'emoji comme icône fonctionnelle (ni `✎`, `🗑`, `⏰` dans l'interface ; dans ce document, les caractères des schémas ASCII figurent des icônes Lucide).
- Noms d'icônes : ce document utilise le nom de composant Lucide en PascalCase (`Wine`, `ThermometerSnowflake`) ; l'identifiant kebab-case (`wine`, `thermometer-snowflake`) en est la forme équivalente. Une seule icône par type d'événement : table §8.9.
- Icône *obligatoirement* accompagnée d'un label texte, sauf exceptions
  absolues (croix de fermeture, flèche de retour, FAB quand sa fonction est
  évidente par contexte).

---

## 11. Accessibilité — minimums non négociables

- Contraste texte/fond ≥ **4.5:1** pour corps, **3:1** pour texte large et icônes ; vérifié sur `/demo` dans les deux thèmes (§4.3).
- Cibles ≥ 48 px au doigt, ≥ 44 px à la souris (WCAG 2.2 exige 24 px minimum).
- Tout élément interactif est atteignable au clavier avec un `:focus-visible`
  clair.
- `prefers-reduced-motion` respecté (déjà dans les tokens).
- `prefers-color-scheme` respecté pour le choix initial du thème, l'utilisateur
  peut override.
- Tous les graphiques ont une table de données équivalente accessible via
  bouton "Voir les données".
- Les gestes (swipe, scrub) ont toujours une alternative clavier et bouton
  (points cliquables du pager, menu `⋯`, raccourcis §8.24).
- Alarmes : forme d'icône distincte par priorité + libellé, jamais la couleur seule.

---

## 12. Anti-patterns — à rejeter systématiquement

- Gradients décoratifs sur cartes ou headers.
- Accents violet/rose "IA".
- Emojis comme icônes (🍺, 🔥, etc.).
- **Plusieurs** FAB visibles simultanément (un seul autorisé, contextuel).
- Menus radiaux : difficiles à cibler au pouce, mal supportés en a11y.
- Modales plein écran pour saisir une valeur simple (utiliser bottom sheet).
- Placeholder tenant lieu de label.
- Gestes critiques sans alternative visible (swipe seul pour changer de lot).
- Lorem ipsum ou placeholders génériques en commit.
- Valeurs numériques en font proportionnelle.
- Ombres multiples empilées ("neumorphism").
- Animations d'entrée sur chaque élément au chargement.
- Couleurs codées en dur dans les composants (doit passer par les tokens).
- Unités dans un `<sup>` ou séparées du chiffre par une ligne.
- Interactions critiques dans la moitié haute de l'écran sur mobile (hors
  zone pouce).
- Plus de 2 clics pour enregistrer une mesure simple.
- Dialogue natif du navigateur (`alert`, `confirm`, `prompt`) : toujours la feuille adaptative (§8.3).
- Mise à jour optimiste d'une action sur un actionneur, ou action sur actionneur sans confirmation (§8.21.6, phase 2).
- État de capteur, de plan ou alarme signalé par la couleur seule.
- Valeur de télémétrie interpolée ou présentée comme fraîche alors qu'elle est ancienne.
- Notification présentée comme une protection de sécurité.
- Promesse d'alerte sonore ou de timer en arrière-plan côté client.
- Vert (ou toute couleur) pour dire « tout va bien » ; couleur d'alarme utilisée hors alarme (§1.8).
- Mise en page choisie d'après le type d'appareil (user agent) plutôt que la largeur de fenêtre et le pointeur.
- Interface mobile étirée sur grand écran (barre d'onglets en bas, FAB, bottom sheet sur PC).
- Retour haptique ou `navigator.vibrate()`.
- Bouton d'action dans une notification.
- Feuille de saisie dont le bouton de confirmation peut passer sous le clavier.

---

## 13. Utilisation par Claude Code

Ce document est la source de vérité visuelle. Il est chargé à la demande par la skill
`design-system` (il ne figure pas dans `CLAUDE.md`). À chaque modification UI :

1. Charger la skill `design-system` au début de la session si la tâche touche au frontend.
2. Ne jamais introduire de couleur, espacement, typo ou radius hors tokens.
3. Si un token manque, **proposer l'ajout** dans ce fichier d'abord, puis
   l'utiliser.
4. Les anti-patterns listés en §12 sont des conditions d'arrêt : si une
   génération les contient, la recommencer.
5. La table §7 est la source de vérité pour les comportements conditionnels
   par état de lot, la table §8.21.1 pour les états de suivi. Ne pas
   les dupliquer dans le code — y faire référence depuis un enum ou une
   fonction centrale (`brew-domain`, `brew-proto`).
6. Données et comportements serveur : `docs/spec.md` fait foi (cf. §0 bis).

**Ordre d'implémentation recommandé (V1) :**

1. Tokens CSS et thème dark/light — base technique.
2. Page `/demo` listant tous les tokens — terrain de validation visuelle.
3. **Coquille adaptative** : navigation primaire selon la classe de fenêtre
   (§6.7, §8.11).
4. Composant **Feuille adaptative** (§8.3) — pièce centrale de l'interaction
   "mains mouillées", accessible depuis n'importe quel onglet.
5. Composant **Input numérique + quick increments** — utilisé partout.
6. **Action principale** : FAB ou bouton d'en-tête selon la fenêtre (§8.2).
7. Layout Dashboard avec Hero Batch, pager ou grille (§6.8).
8. Page Library en liste-détail (liste des lots, badges, recherche).
9. Graphique de fermentation : scrubbing tactile, souris, clavier, event markers.
10. File d'envoi hors ligne et indicateur de connectivité (§8.22).
11. Bandeau de suivi, confirmation d'étape et alarmes (§8.21) — jalon M5.
12. Éditeur, catalogue, comparaison, carbonatation (§8.23) — jalon M6.

---

## 14. Évolution

Ce fichier est vivant mais pas volatile. Règles de modification :

- **Ajout de token** : OK, mais uniquement si utilisé à au moins deux endroits.
- **Changement de valeur existante** : nécessite de vérifier l'impact sur tous
  les composants (faire une passe visuelle complète sur la page `/demo`).
- **Suppression** : jamais sans s'assurer qu'aucun composant ne l'utilise.

Tenir un court journal des changements notables en fin de fichier.

## Journal

- *v0 — Création initiale* : tokens, typographie, composants de base.
- *v1 — Passe UX* : ajout principes d'interaction (Hero Batch, APC, bottom
  sheet, 2 clics max), architecture de l'information (nav en L, toggle
  unités), composants FAB / bottom sheet / sparklines / quick increments /
  pager, table §7 des états, touch target porté à 48 px, alias sémantiques
  d'espacement.
- *v2 — Pré-saisie relevés* : §2.4 et §8.5 mis à jour — les champs densité/T°/pression sont pré-remplis avec la dernière valeur mesurée du lot sélectionné (client-side, sans appel API), mise à jour dynamique au changement de lot, champ vide si aucun historique.
- *v3 — PSI par défaut + saisie clavier* : §3.2 — pression affichée en PSI par défaut (stockage inchangé en bar) ; §8.4 — saisie directe au clavier sans prérequis clic sur ±.
- *v4 — BeerXML + statuts simplifiés* : §4.2 — 7 tokens d'état remplacés par 4 (`brewday`, `fermentation`, `garde`, `terminé`) ; §7 — table des états réduite à 4 lignes ; §2.1/§2.4/§8.5/§8.10/§8.13 — toutes les références aux anciens statuts mises à jour ; §8.15 — nouvelle section Brewday décrivant l'affichage recette (résumé, ingrédients, empâtage, ébullition) et la checklist déroulement cochable.
- *v5 — Ergonomie Brewday* : §8.15 — layout responsive : tabs sur mobile (Recette | Déroulement X/N), 2 colonnes côte à côte sur desktop (≥ 768 px) ; chaque bloc recette dans une carte distincte avec icône Lucide par type d'ingrédient (`Wheat`, `Hop`, `FlaskConical`, `Thermometer`, `Flame`) ; barre de progression `--color-state-brewday` sur la checklist ; groupes d'étapes séparés (Empâtage / Ébullition / Post-ébullition) ; §9 — règle de format des durées brewday : `< 90 min` → `N min`, `≥ 90 min` → `N h MM`.
- *v6 — Mesures de session brewday* : §8.15 — 3 champs de saisie inline sur la checklist (`std_sparge` → volume post-rinçage, `std_chill` → volume post-ébullition + densité mesurée) ; température cible de refroidissement sur `std_chill` depuis `yeast.temp_min_c` BeerXML ; distinction visuelle cible recette vs valeur mesurée.
- *v7 — Ergonomie brewday et profil étalon fermentation* : §7 — FAB masqué en `brewday` (saisie 100 % inline) ; §8.14 — précision masquage FAB brewday ; §8.15 — tri houblons par groupe (Boil/First Wort/Whirlpool → Aroma → Dry Hop), déplacement `preboil_volume_l` sur `std_boil_start`, `target_pitch_temp_c` éditable sur `std_chill`, boutons ±/+ sur tous les champs inline, pré-remplissage BeerXML ; §8.16 (nouveau) — profil étalon de fermentation (courbe sigmoïde depuis BeerXML, édition via bottom sheet de points jour/SG/temp/pression) ; §8.17 (nouveau) — navigation de statut ← / → dans le header de la page de détail, avec bottom sheet de confirmation et initialisation auto des dates/profil.
- *v8 — Clarifications état initial checklist et pré-remplissage température* : §8.15 — règle explicite : toutes les cases de la checklist sont non cochées à la création du lot, l'import BeerXML n'affecte jamais l'état coché des étapes ; tableau pré-remplissage enrichi d'une colonne « Comportement » ; `target_pitch_temp_c` : précision que la valeur est **persistée par le backend** sur `batch.target_pitch_temp_c` à l'import BeerXML (pas seulement un affichage côté client).
- *v9 — Notes de session brewday + nettoyage vue brewday* : §7 — ajout règle : sections « Cibles » et « Relevés/Fermentation » masquées en statut `brewday` sur la page de détail (redondant avec résumé recette, non pertinent avant fermentation) ; §8.15 — nouvelle sous-section « Notes de session brewday » : zone textarea en bas de chaque groupe d'étapes + note générale sous la checklist ; 4 champs text sur `Batch` (`brewday_note_mash`, `brewday_note_boil`, `brewday_note_postboil`, `brewday_note_session`), sauvegarde sur blur, hors-périmètre des autres vues.
- *v10 — Ergonomie brewday : hiérarchie master-detail, Pattern Cible vs Réel, fil d'ariane* : §8.15 — nouvelle sous-section « Hiérarchie master-detail » définissant les rôles respectifs des deux colonnes (référence passive vs zone d'action) et la règle anti-miroir de données ; refonte « Liste d'étapes » comme fil d'ariane de progression (nom + icône de statut uniquement en premier niveau, item actif contrasté avec fond `--bg-raised` + `border-left: 2px --accent-bg`, houblons en sous-items imbriqués sous `std_boil_start`) ; Pattern « Cible vs Réel » : label secondaire `Cible : X` sous chaque champ de mesure inline, persistant après saisie pour comparaison prévu/mesuré ; boutons ±/+ : rappel explicite cible tactile 48 px minimale.
- *v11 — Simplification layout Brewday* : §8.15 — suppression du layout deux colonnes et du système de tabs (Recette | Déroulement) ; `BrewdaySection` devient une colonne unique pleine largeur ; les blocs détaillés recette (malts, houblons, levure, empâtage, ébullition) sont retirés ; une bande de cibles compacte (OG, FG, ABV, IBU, EBC, Volume) remplace le panneau Recette ; la checklist occupe toute la largeur.
- *v12 — Blocs d'information contextuels empâtage* : §8.15 — trois blocs info non-cochables insérés en tête du groupe Empâtage (Eau d'empâtage avec volume + T° frappe calculée, Additifs eau depuis BeerXML `water_agents`, Grain avec la liste des fermentables) ; volume de rinçage inline sous `std_sparge` ; formule de T° frappe (Palmer) documentée dans `SPEC.md §5.7` ; champ `water_agents` ajouté à `RecipeParsed` (parsing `MISCS/MISC[TYPE="Water Agent"]`).
- *v13 — Timers de session brewday* : nouvelle §8.18 — décompte automatique au cochage des étapes timed (`mash_*`, `hop_*`, `std_boil_start`) ; 3 états visuels (running / expiring avec pulse / expired avec flash) ; alerte 3 bips synthétisés Web Audio API + Web Notification locale ; persistance `localStorage`, résistance au rechargement ; permission notification demandée au premier timer uniquement. SPEC.md §5.9 ajouté (modèle de données timer, étapes éligibles, comportement alert).
- *v14 — Icône application* : §0 ajouté — logo personnalisé (cône de houblon + engrenage, fond blanc circulaire) ; déclinaisons PWA documentées (favicon 32 px, pwa-192/512, apple-touch-icon 180 px) ; règle fond blanc conservé.
- *v15 — Timer à déclenchement manuel (Option B)* : §8.18 — remplacement du déclenchement automatique au cochage par un bouton `▶` (`Play`, 16 px) inline dans `check-main` ; timer et cochage désormais indépendants (cocher/décocher n'affecte plus le timer) ; bouton `▶` visible uniquement à l'état `idle`, disparaît dès que le timer est actif ; `[✕]` fait réapparaître `▶`. §8.15 et SPEC.md §5.9/§7 mis à jour en cohérence.
- *v16 — Pause/reprise du timer* : §8.18 — le bouton `▶` se transforme en `⏸` (`Pause`) quand le timer tourne ; taper `⏸` met en pause (temps figé, icône `Pause` dans la `.timer-row`, couleur `--fg-subtle`) ; taper `▶` reprend depuis le temps restant ; nouvel état `paused` dans la table des états visuels ; modèle `localStorage` enrichi d'un champ `pausedRemainingMs` ; rechargement de page conserve l'état de pause. SPEC.md §5.9/§7 mis à jour.
- *v17 — Groupes Pré-ébullition et Hopstand* : §8.15 — deux nouveaux groupes conditionnels : **Pré-ébullition** (`std_first_wort` + `fwh_*`, visible si hops `USE=First Wort`) et **Hopstand** (`std_hopstand` + `hs_*`, visible si hops `USE=Aroma` ou `USE=Whirlpool`) ; les houblons aroma/whirlpool quittent le groupe Ébullition ; chaque `hs_*` affiche nom + quantité + durée de contact ; `std_hopstand` porte un timer `max(hs_n.time_min)` ; wireframe des notes mis à jour (6 zones dont 2 conditionnelles) ; nouveaux champs `brewday_note_preboil` et `brewday_note_hopstand` sur `Batch`. §8.18 — `std_hopstand` et `hs_*` ajoutés aux étapes éligibles au timer. SPEC.md §5.5/§5.9/§7 mis à jour en cohérence.
- *v18 — Additifs eau : distinction brassage / rinçage* : §8.15 Bloc 2 — `water_agents` remplacé par `water_agents_mash` et `water_agents_sparge` (split sur `USE` BeerXML) ; deux sous-sections visuelles (BRASSAGE / RINÇAGE) avec volume respectif en regard ; séparateur `border-top` entre les deux ; unité `g` ou `ml` selon `AMOUNT_IS_WEIGHT`. SPEC.md §5.6 mis à jour.
- *v19 — Profil de fermentation étalon sur le graphique* : §8.16 — modèle à deux courbes explicite (étalon BeerXML en pointillé vs relevés mesurés en trait plein) ; ordre des couches documenté (zone cible → étalon → mesures → markers) ; axe X calculé depuis `fermentation_start_at + day_offset × 86 400 000 ms` ; séries étalon exclues du scrubbing tooltip ; styles de rendu (opacité 40 %, dash `[6,4]`, `pointRadius: 0`). SPEC.md §5.8 et §7 mis à jour.
- *v20 — Ancrage temporel précis du profil étalon* : §8.16 — `fermentation_start_at` est désormais un `datetime` (heure d'ensemencement exacte) et non plus une `date`. À la transition vers `fermentation`, le backend lit `std_pitch.checked_at` dans la table `BrewdayStep` : si l'étape a été cochée pendant le brewday, cette heure sert d'ancre au profil (jour 0 = moment exact de l'ensemencement) ; sinon fallback sur `datetime.now()`. SPEC.md §5.1 (type du champ), §5.8 (axe temporel), §6 PATCH (comportement à la transition) mis à jour.
- *v21 — Volet récapitulatif brewday (vue fermentation)* : §8.19 (nouveau) — section dépliante en tête de la vue fermentation (visible aussi en `garde` et `terminé`) ; résumé replié en une ligne (OG/FG mesuré vs prévu) ; déplié : blocs DENSITÉS (tableau prévu/mesuré), VOLUMES, GRAINS, HOUBLONS (par groupe), LEVURE, NOTES DE SESSION ; lecture seule ; requiert fetch `GET /batches/{id}/recipe` hors statut `brewday`. SPEC.md §7 mis à jour.
- *v22 — Vue détail unifiée* : §7 table — FAB visible pour tous les statuts (y compris `brewday` et `terminé`) ; suppression du paragraphe « Sections masquées en `brewday` » ; paragraphe « Vue unifiée » ajouté. §8.14 — FAB visible pour tous les statuts. §8.15 — `BrewdaySection` toujours visible quel que soit le statut ; notes de session en lecture seule en statut `terminé`. §8.16 — profil étalon plus conditionné au statut `fermentation`. §8.19 — marqué obsolète (redondant avec §8.15). §8.20 (nouveau) — layout unifié : ordre fixe des sections, état vide de la section Fermentation, règles d'affichage par bloc, liste des fetches requis. SPEC.md §7 mis à jour en cohérence.
- *v23 — Transitions inline, sections collapsibles, FAB focalisé* : §7 — règle de transitions mise à jour (boutons inline en bas de section, plus de ← → dans le header). §8.14 — sheet « Ajouter… » remplacée par 5 actions individuelles (Température / Densité / Pression / Étape / Note) ; chaque type de relevé ouvre sa propre sheet focalisée sur un seul champ. §8.17 — réécriture complète : suppression des boutons ← → du header ; tableau des boutons de transition par section (BrewdaySection → Fermentation, section Fermentation → Garde, section Garde → Terminé), visibles uniquement pour le statut courant ; sections collapsibles avec état par défaut selon le statut, en-tête replié avec ligne de synthèse contextuelle, animation `slide`. §8.20 — wireframe et règles d'affichage mis à jour : header simplifié (sans ← →), boutons de transition en bas de section, états repliés par défaut. SPEC.md mis à jour en cohérence (bullets "Navigation de statut", "Sections collapsibles", "FAB page de détail").
- *v24 — Bloc Cibles vs Mesurées dans la section Fermentation* : §8.20 — suppression de la section "Cibles" indépendante entre le header et les sections repliables ; bloc "Cibles vs Mesurées" intégré en tête de la section Fermentation (avant le graphique), visible si `target_og` ou `target_fg` défini ; tableau compact 2 colonnes (Cible / Mesurée) : OG, FG, ABV estimé ; FG mesurée = dernière lecture `Gravity` parmi les `Reading` ; valeurs manquantes affichées `—`. SPEC.md §7 mis à jour en cohérence.
- *v25 — Ingrédients divers (misc) dans brewday et fermentation* : §8.15 — groupe Ébullition : `misc_boil_*` insérés aux côtés des `hop_*` (même logique de position par `time_min`) ; groupe Hopstand : `misc_hs_*` et déclenchement conditionnel étendu aux misc `USE=Whirlpool` ; Bloc 3 Grain : items misc `USE=Mash` affichés en sous-liste info non-cochable (séparateur `border-top`) ; groupe Pré-ébullition : `misc_fwh_*` insérés aux côtés des `fwh_*`. §8.20 — Bloc "Ajouts de fermentation" ajouté dans la section Fermentation (entre graphique et événements) : visible si `misc_fermentation` non vide, liste compacte groupée par stade (Primaire/Secondaire/Mise en bouteille), icône `FlaskConical`, notes en sous-texte grisé, non-cochable en V1. SPEC.md §5.6 et §7 mis à jour (USE mapping, step keys, misc_brewday/misc_fermentation dans RecipeParsed).
- *v26 — Étapes de fermentation nommées depuis BeerXML* : §8.16 — champ `name` ajouté à `FermentationProfilePoint` ; initialisation du profil étalon priorise les étapes nommées BeerXML (`FERMENTATION/FERMENTATION_STEP` ou champs plats BeerSmith `PRIMARY_AGE/TEMP`, `SECONDARY_AGE/TEMP`, `TERTIARY_AGE/TEMP`) avec sigmoïde en repli ; bottom sheet d'édition étendue d'une colonne Nom (texte libre, optionnel) ; bouton « Réinitialiser » appelle désormais `POST /fermentation-profile/reset` ; section FermentationProfileList documentée (labels depuis `name` ou inférence, états passée/en cours/future). SPEC.md §5.6 (`fermentation_stages` dans RecipeParsed, parsing BeerXML), §5.8 (champ `name`, logique d'initialisation prioritaire), §6 (PUT body enrichi + POST /reset), §7 mis à jour.
- *v27 — Brewlab* : reprise du design system Brewson v26 pour Brewlab (ADR-0007). Corrections de `docs/analyse-migration.md` §3.5 : §8.13 — emojis ✎/🗑 remplacés par les icônes Lucide `Pencil`/`Trash2` ; §8.20 — token inexistant `--text-secondary` remplacé par `--fg-subtle` ; §8.9 — icône `Tasting` unifiée sur `Wine` ; §8.15 — confirmation de suppression en bottom sheet au lieu du dialogue natif ; ordre du document rétabli (§8.12 avant §8.13, §8.17 avant §8.18) et entrées v13/v14, v23/v24 du journal remises dans l'ordre ; §8.18 — timers réécrits (état côté serveur via `StepEvent`, alerte par Web Push, plus d'affirmation sur l'audio en arrière-plan) ; §0 — zone de sécurité `maskable` et variante d'icône dédiée. Alignement sur `docs/spec.md` : §0 bis (portée et correspondance des noms) ; statut `planned` (§4.2, §7, §8.10, §8.17) ; statut non modifiable depuis la sheet d'édition, annulation de la dernière transition (§7, §8.13, §8.17) ; réalisé ≠ prévu sur les ingrédients (§8.15) ; notes par phase (§8.15) ; courbe étalon distincte du profil de régulation, étapes de fermentation BeerXML réelles (§8.16) ; ajouts de fermentation cochables (§8.20) ; uPlot au lieu de Chart.js ; chemins `web/`. Ajouts : §4.5 palette d'automatisation ; §8.21 états des contrôleurs, des actionneurs et des alarmes, bandeau de pilotage, règle UX des actions sur actionneurs, démarrage du profil à l'ensemencement ; §8.22 connectivité de la PWA et hors ligne ; §9 âge des informations ; §12 nouveaux anti-patterns ; §13 skill `design-system`.
- *v28 — Fermentation observée* : alignement sur la spec v1.1 (I25–I30). §4.5 — tokens de pilotage et d'actionneurs retirés, tokens `--color-plan-*` ajoutés ; §8.16 — la courbe étalon devient le plan de fermentation (consigne en escalier, segments, sortie) ; §8.21 — bandeau de suivi, confirmation d'étape « Régler le STC-1000 », démarrage du suivi, alarmes en warning ; règles de pilotage condensées pour le HERMS (§8.21.6) ; §8.23 — écrans de phase 1 à concevoir.
- *v29 — Adaptatif et supervision* : ADR-0012. §0 ter — plateformes (iPhone iOS ≥ 18.4, Brave, Firefox) ; §1 — principe 3 élargi au PC, principe 8 ISA-101 ; §4 — états de lot désaturés, suppression de `--color-info/success/warning` et des tokens `--color-link-*`/`--color-plan-*`, couleurs d'alarme réservées par priorité et par thème, `--fg-subtle` et `--fg-danger` conformes 4.5:1, séries de graphique sans teinte d'alarme ; §6.7–§6.8 — classes de fenêtre Material 3 et mises en page canoniques ; §8.3 — feuille adaptative sur `<dialog>`, focus dans le geste, clavier iOS ; §8.4 — `,` et `.` acceptés ; §8.9 — souris et clavier, haptique retiré ; §8.11–§8.14 — rail, tiroir, menu `⋯`, bouton d'en-tête ; §8.18 — session audio ; §8.21 — alarmes ISA-18.2 (priorités, états, sourdine), indicateur analogique ; §8.24 — raccourcis clavier.
- *v30 — Statut abandonné* : spec §7.1. §4.2 — token `--color-state-abandonne` (neutre) ; §7 — ligne `abandonné` (notes seulement, archivé, exclu de la comparaison) ; §8.10 — badge `ABANDONNÉ` sans point ; §8.13 — suppression limitée aux lots `planned`, action « Abandonner le lot… » avec motif obligatoire ; §3.3 et §8.23 — filtre et option de comparaison.
- *v31 — Mise en fût au passage en garde* : spec I34. §8.17 — la confirmation « Passer en Garde » annonce la mise en fût, l'arrêt du suivi et la libération du fermenteur.
