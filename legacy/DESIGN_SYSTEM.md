# Design System — Brewing Tracker

> Document de référence pour toute décision visuelle et interactionnelle. À lire
> avant toute modification UI. À faire évoluer intentionnellement, pas à accumuler.

## 0. Identité visuelle de l'application

L'icône de l'application est un logo personnalisé représentant un **cône de houblon stylisé intégrant un engrenage** — évocation directe du brassage artisanal et du suivi technique. Fond blanc dans un cercle, contours verts et bleus.

Fichier source : `frontend/static/icon-source.png` (résolution originale, fond blanc).

Déclinaisons requises dans `frontend/static/` :

| Fichier | Taille | Usage |
|---|---|---|
| `favicon.ico` ou `favicon.png` | 32×32 px | Onglet navigateur |
| `pwa-192x192.png` | 192×192 px | PWA Android (manifest) |
| `pwa-512x512.png` | 512×512 px | PWA splash screen, app store |
| `apple-touch-icon.png` | 180×180 px | Ajout à l'écran d'accueil iOS |

Le fond blanc de l'icône est conservé tel quel — ne pas rogner sur fond transparent (le cercle blanc est partie intégrante du design).

Le `manifest.webmanifest` référence `pwa-192x192.png` et `pwa-512x512.png`. Le `<link rel="icon">` dans `app.html` pointe vers `favicon.png`. Le `<link rel="apple-touch-icon">` pointe vers `apple-touch-icon.png`.

---

## 1. Principes directeurs

1. **La donnée d'abord.** L'UI existe pour rendre visibles une densité, une
   température, une courbe de fermentation. Tout ornement qui concurrence la
   lecture de la donnée est un bug visuel.
2. **Les chiffres sont en monospace.** Toute valeur numérique (SG, °C, bar, min)
   utilise la famille mono. Non négociable — c'est ce qui empêche les valeurs
   de "danser" quand elles changent.
3. **Mains mouillées, mobile-first.** L'app est utilisée debout dans la brasserie,
   souvent d'une seule main. Cibles tactiles ≥ 48 px, contraste élevé, pas de
   hover critique, zones d'interaction concentrées dans la moitié basse de l'écran
   (zone pouce).
4. **Dark mode par défaut.** Les sessions de brassage ont souvent lieu le soir
   ou en cave. Light mode est un secondaire, pas un miroir.
5. **2 clics maximum pour enregistrer une mesure.** C'est la contrainte qui
   discipline toute l'interaction. Si une feature demande 3+ clics pour une
   action fréquente, l'architecture est à revoir.
6. **Densité mesurée.** Plus dense que du SaaS grand public, moins dense que
   Brewfather. Chaque zone porte une information claire, pas trois.
7. **Pas de surcharge décorative.** Pas de gradients sur les cartes, pas
   d'emojis en guise d'icônes, pas d'ombres multiples empilées.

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
navigation vers une nouvelle page. Une **bottom sheet** (feuille glissant depuis
le bas, couvrant ~40–60 % de l'écran) préserve le contexte visuel du graphique.

- Glisser vers le bas pour fermer.
- `Esc` ferme sur desktop.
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

- **Axe vertical — tab bar basse** (3 ancres uniquement) :
  - **Dashboard** — focus sur les lots actifs, actions rapides.
  - **Library** — archives, recettes (V2), filtres et recherche.
  - **Lab** — calculateurs (ABV, correction de densité par T°, dilution),
    profils d'eau (V3), matériel (V3).
- **Axe horizontal — swipe** entre les lots actifs sur le Dashboard, entre
  les vues filtrées de la Library.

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
état de lot, style (quand recettes), date. Pas de filtre combiné complexe en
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
  --color-neutral-500: oklch(55% 0.012 250);
  --color-neutral-700: oklch(35% 0.014 250);
  --color-neutral-800: oklch(22% 0.012 250);
  --color-neutral-900: oklch(15% 0.010 250);
  --color-neutral-950: oklch(10% 0.008 250);
}
```

### 4.2 Palette — sémantique

Mappée sur des intentions métier, pas sur des états génériques. Permet de
changer les couleurs brutes sans casser le sens.

```css
:root {
  /* Sémantique brassage — 4 états v1 */
  --color-state-brewday:      oklch(70% 0.14 40);   /* Orangé-rouge, chaleur du brassage */
  --color-state-fermentation: oklch(68% 0.15 145);  /* Vert, fermentation active */
  --color-state-garde:        oklch(65% 0.12 220);  /* Bleu, garde/conditioning */
  --color-state-termine:      var(--color-neutral-500);  /* Gris, archivé */

  /* Sémantique feedback */
  --color-info:    oklch(65% 0.15 240);
  --color-success: oklch(68% 0.15 145);
  --color-warning: oklch(78% 0.15 75);
  --color-danger:  oklch(62% 0.22 25);
}
```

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
  --fg-subtle:   var(--color-neutral-500);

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
  --fg-subtle:   var(--color-neutral-500);

  --border-default: var(--color-neutral-200);
  --border-strong:  var(--color-neutral-300);

  --accent-fg: var(--color-accent-700);
  --accent-bg: var(--color-accent-500);
}
```

### 4.4 Palette graphiques

Série qualitative pour les séries temporelles. Pensée pour être distinguable
en noir & blanc (important pour impression / screenshots).

```css
:root {
  --chart-series-1: oklch(68% 0.15 55);   /* Cuivre — T° moût */
  --chart-series-2: oklch(65% 0.15 240);  /* Bleu — T° ambiante */
  --chart-series-3: oklch(68% 0.15 145);  /* Vert — densité */
  --chart-series-4: oklch(70% 0.14 320);  /* Magenta — pression */
  --chart-series-5: oklch(75% 0.15 75);   /* Ambre — pH */
  --chart-series-6: oklch(60% 0.10 200);  /* Cyan désaturé */

  --chart-grid:          var(--border-default);
  --chart-axis:          var(--fg-subtle);
  --chart-label:         var(--fg-muted);
  --chart-target-zone:   oklch(68% 0.15 145 / 0.12);  /* Zone cible recette */
  --chart-event-marker:  var(--fg-muted);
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

Chargement via fichiers locaux dans `static/fonts/`, pas de CDN externe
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
  --touch-target:       48px;   /* Minimum absolu en mobile/tablette */
  --touch-target-dense: 44px;   /* Uniquement en desktop (pointeur précis) */
  --fab-size:           56px;   /* Bouton flottant (APC) */
}
```

Règles :
- Aucun élément tactile sous **48 px** de haut sur mobile et tablette, peu
  importe l'apparence visuelle (on peut agrandir la hitbox sans agrandir le
  visuel via `padding` ou `::before`).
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

### 6.7 Breakpoints

```css
:root {
  --bp-sm: 640px;
  --bp-md: 768px;
  --bp-lg: 1024px;
  --bp-xl: 1280px;
}
```

Approche mobile-first : on code pour **375 px** de large en premier, on progresse.

---

## 7. Logique UI par état du lot

Source de vérité pour les comportements conditionnels : affichage du Hero
Batch, libellé et action du FAB, couleur du badge d'état.

| État            | Affichage prioritaire Dashboard                            | APC (libellé)         | Action APC                                            | Badge   |
|-----------------|------------------------------------------------------------|-----------------------|-------------------------------------------------------|---------|
| `brewday`       | Checklist déroulement, mesures inline, progression étapes  | Ajouter               | Sheet saisie (Relevé · Événement · Note)              | Orangé  |
| `fermentation`  | Courbe SG vs jours, SG actuelle, T° cuve                   | Ajouter une densité   | Sheet saisie relevé (densité + T° + pression)         | Vert    |
| `garde`         | Jours de garde, pression, T° garde                         | Ajouter pression      | Sheet saisie relevé (pression + T° + densité)         | Bleu    |
| `terminé`       | ABV final, atténuation, notes résumées                     | Ajouter               | Sheet saisie (Relevé · Événement · Note)              | Gris    |

**Vue unifiée — toutes sections toujours visibles :** la page de détail `/batches/{id}` affiche toutes les sections quelle que soit le statut du lot — `BrewdaySection` (checklist, recette, notes de session), section Fermentation (graphique + relevés), notes générales. Le statut est un champ de suivi/filtrage et déclenche des effets backend (init `fermentation_start_at`, `packaged_at`) mais ne conditionne pas la visibilité des sections. La section Fermentation montre un état vide explicite si aucun relevé n'a encore été saisi.

Les lots en statut `brewday`, `fermentation` et `garde` sont **actifs** (affichés au Dashboard). Les lots `terminé` sont archivés (Library uniquement).

Règles :
- Un lot n'a qu'un seul état à la fois.
- Les transitions de statut sont déclenchées par un bouton inline en bas de chaque section (voir §8.17). Le bottom sheet d'édition (§8.13) reste disponible pour les modifications de nom et de statut sans transition de phase.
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

### 8.3 Bottom sheet

Pièce centrale de l'interaction "mains mouillées". À coder en premier.

- Entrée : slide-up depuis le bas, durée `--motion-normal`, easing `--ease-sheet`.
- Coins hauts arrondis `--radius-xl`, coins bas droits (collés à l'écran).
- Fond `--bg-raised`, overlay scrim `--bg-scrim` sur le contenu derrière.
- **Poignée visuelle** : petite barre grise centrée en haut, 40×4 px,
  `--fg-subtle`. Indique visuellement que l'élément est draggable.
- Fermeture : swipe-down (seuil 100 px), tap hors sheet, `Esc`, bouton
  explicite en haut à droite.
- Focus clavier piégé dedans tant qu'elle est ouverte.
- Le premier champ éditable reçoit l'auto-focus à l'ouverture.
- Hauteur : `min(60vh, contenu + padding)`. Jamais plein écran.
- Bouton de confirmation sticky en bas si le contenu dépasse.

### 8.4 Inputs numériques (densité, T°, pression)

Optimisé pour saisie d'une main, au pouce.

- `inputmode="decimal"`, `enterkeyhint="done"`.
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
- Messages d'erreur en dessous du champ, couleur `--color-danger`, jamais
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

Les champs peuvent être laissés vides — seuls les champs renseignés génèrent un `Reading` en base. L'auto-focus s'applique au champ le plus pertinent selon l'état du lot (`fermentation` → densité, `garde` → pression).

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
  - Implémentation : `position: absolute` dans `.canvas-container`, coordonnée X depuis `chart.scales['x'].getPixelForValue(timestamp)`, recalculée via `ResizeObserver`.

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
  | `Tasting` | `BottleWine` |
  | `Other` | `CircleDot` |

- Grille horizontale en `--chart-grid`, fine.
- **Zone cible** (target range) : si `target_og`/`target_fg` sont renseignés
  sur le lot, afficher la zone de valeurs cibles derrière la courbe de densité
  avec `--chart-target-zone`. Permet de voir d'un coup d'œil si la fermentation
  suit la prédiction. (Pas de Recipe nécessaire en v1.)
- **Scrubbing tactile** : au touch/drag sur le graphique, crosshair vertical
  + tooltip avec valeurs à ce timestamp. Haptic feedback léger sur les points
  de mesure là où disponible.
- Points de données visibles au survol.
- Légende en haut, pas en bas (gain de place sur mobile, et le pouce n'obstrue
  pas la lecture pendant le scrubbing).

### 8.10 Badges d'état

- Forme pilule (`--radius-full`), `--text-xs`, `--tracking-wide`, majuscules.
- Fond : couleur d'état à 15 % d'opacité ; texte : couleur d'état à pleine saturation.
- Tokens à utiliser : `--color-state-brewday`, `--color-state-fermentation`, `--color-state-garde`, `--color-state-termine`.
- Point coloré en préfixe pour les lots actifs (`brewday`, `fermentation`, `garde`) — absence de point pour `terminé`.
- Libellés affichés : `BREWDAY`, `FERMENTATION`, `GARDE`, `TERMINÉ`.

### 8.11 Tab bar basse

- Hauteur `72 px` + safe area iOS.
- 3 items, répartis équitablement.
- Icône Lucide 24 px + label `--text-xs` sous l'icône.
- Item actif : couleur `--accent-fg`, barre fine de 2 px au-dessus.
- Item inactif : `--fg-muted`.
- Toute la zone de l'item est cliquable, pas seulement l'icône.

### 8.13 Actions inline sur les cartes de lot (Library)

Les cartes de la Library supportent un **swipe gauche** pour révéler deux boutons d'action. Pattern natif mobile : l'UI au repos reste propre.

#### Swipe-to-reveal

- Swipe gauche sur la carte → slide de la carte vers la gauche, révèle deux boutons sur fond coloré à droite.
- **Bouton Éditer** (✎, fond `--bg-surface`, bordure `--border-default`) : ouvre la bottom sheet d'édition.
- **Bouton Supprimer** (🗑, fond `--color-danger`, icône `--color-neutral-0`) : ouvre une confirmation.
- Largeur des boutons : `--touch-target` (48 px) chacun.
- Swipe droit ou tap hors zone → referme (carte revient en position initiale), animation `--motion-fast`.
- **Un seul swipe ouvert à la fois** : ouvrir un autre referme automatiquement le précédent.
- Alternative clavier / desktop : focus sur la carte + touche `Menu` ou `F10` → même bottom sheet d'édition.

#### Bottom sheet d'édition de lot

Ouverte par le bouton Éditer, ou depuis la page détail du lot. Contient :

1. **Champ Nom** : input texte pré-rempli avec le nom courant, auto-focus.
2. **Sélecteur de statut** : les 4 états possibles en pills horizontales. L'état courant est pré-sélectionné (`--accent-bg`). Couleur de chaque pill selon son token d'état.
3. Bouton `Enregistrer` (primary), bouton `Annuler` (ghost).

Ordre des pills de statut : `brewday`, `fermentation`, `garde`, `terminé`.

#### Confirmation de suppression

Bottom sheet avec titre "Supprimer [nom du lot] ?", texte d'avertissement (`--fg-muted`), puis deux boutons :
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

#### Sheet de sélection « Ajouter… »

Ouverte par le FAB. Contient 5 actions présentées comme des boutons liste (pleine largeur, icône à gauche, label à droite) :

| Icône | Label | Ouvre |
|---|---|---|
| `Thermometer` | Température | Sheet saisie T° (champ unique) |
| `Droplets` | Densité | Sheet saisie densité (champ unique) |
| `Gauge` | Pression | Sheet saisie pression (champ unique) |
| `CalendarPlus` | Étape de brassage | Sheet de saisie événement |
| `MessageSquare` | Note | Sheet de saisie note |

Les 3 sheets de saisie de relevé sont **focalisées sur un seul type** : une icône de type en en-tête, un seul champ numérique (§8.4), date éditable (défaut maintenant). Chaque champ est pré-rempli avec la dernière valeur mesurée pour ce type. Chaque sheet crée un `Reading` du type correspondant.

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
- Chaque ligne : date courte (`12 avr. 14:32`) + contenu en `--fg-default` + bouton suppression (Trash2, `--fg-subtle`, hover `--color-danger`).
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
- Bouton `Trash2` (Lucide, 15 px) aligné à droite : `--fg-subtle`, passe à `--color-danger` au survol. Demande confirmation (dialogue natif) avant suppression.

**Sans recette :**
- Bouton « Importer une recette (.xml) » avec icône `Upload` (Lucide 18 px), style dashed border `--border-strong`, `--fg-muted`, hover `--accent-bg` / `--accent-fg`. Cible tactile 48 px.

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

- Tap sur la ligne entière bascule l'état. Appel `PATCH /batches/{id}/steps/{key}` avec mise à jour optimiste.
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

| Étape | Champ batch | Source recette BeerXML | Comportement | Unité |
|---|---|---|---|---|
| `std_boil_start` | `preboil_volume_l` | `boil_size_l` | affiché en `--fg-subtle` si `preboil_volume_l` est null | L ou gal |
| `std_chill` | `postboil_volume_l` | `batch_size_l` | affiché en `--fg-subtle` si `postboil_volume_l` est null | L ou gal |
| `std_chill` | `og_measured` | `target_og` | affiché en `--fg-subtle` si `og_measured` est null | SG ou °P |
| `std_chill` | `target_pitch_temp_c` | `yeast.temp_min_c` | **sauvegardé dans `batch.target_pitch_temp_c` par le backend à l'import BeerXML** si le champ est null ; affiché en `--fg-subtle` si la valeur vient de la recette et n'a pas été modifiée | °C ou °F |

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
- Sauvegarde sur `blur` via `PATCH /batches/{id}`.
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
- **T° frappe** : calculée selon la formule §5.7. Affichée avec la flèche `→` et la température du palier (`mash_steps[0].temp_c`) pour contextualiser le delta. Convertie en °F si toggle = °F. Non affichée si les données manquent pour le calcul.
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

**Champs correspondants sur `Batch` :**

| Zone | Champ | Condition |
|---|---|---|
| Empâtage | `brewday_note_mash` | Toujours |
| Pré-ébullition | `brewday_note_preboil` | Si hops First Wort présents |
| Ébullition | `brewday_note_boil` | Toujours |
| Hopstand | `brewday_note_hopstand` | Si hops Aroma/Whirlpool présents |
| Post-ébullition | `brewday_note_postboil` | Toujours |
| Note générale | `brewday_note_session` | Toujours |

**Style de la textarea :**
- Fond `--bg-sunken`, bordure `--border-default`, `--radius-sm`.
- Placeholder en `--fg-subtle` : `« Note d'empâtage… »`, etc.
- Pas de label visible au-dessus — le contexte de groupe suffit.
- Hauteur initiale 2 lignes (`rows="2"`), `resize: vertical` pour agrandir si besoin.
- Police `--font-sans`, `--text-sm`, couleur `--fg-default` à la saisie.
- Sauvegarde sur `blur` via `PATCH /batches/{id}` ; pas de bouton « Enregistrer » explicite.
- Si la zone est vide au chargement et que l'utilisateur n'a rien saisi, aucune donnée n'est envoyée.

Ces notes sont toujours visibles dans `BrewdaySection` (lecture seule une fois le brassin terminé). Elles sont distinctes du champ `notes` général du lot (qui reste visible dans tous les statuts via la bottom sheet d'édition).

---

### 8.16 Profil de fermentation étalon

Superposé au graphique des relevés mesurés en tant que **courbe de référence** : l'étalon représente la fermentation théorique calculée depuis le BeerXML, les relevés représentent la fermentation réelle mesurée. Visible dès que `fermentation_start_at` est défini et que des `FermentationProfilePoint` existent.

#### Modèle à deux courbes

Le graphique fermentation affiche **deux groupes de séries distincts** :

| Groupe | Séries | Style | Source |
|---|---|---|---|
| **Étalon (prévu)** | SG prévu · Temp. prévue | Pointillés, 40 % opacité | `FermentationProfilePoint[]` (généré depuis BeerXML) |
| **Mesurés (réel)** | Densité · Température | Traits pleins, opacité 100 % | `Reading[]` (saisies manuelles) |

La zone cible (bande `--chart-target-zone` entre `target_og` et `target_fg`) reste superposée en troisième couche statique derrière les deux groupes.

**Ordre des couches (fond vers avant) :**
1. Zone cible (fond rempli, `--chart-target-zone`)
2. Étalon SG + Étalon Temp (pointillés, muted)
3. Densité mesurée + Température mesurée (traits pleins, couleurs vives)
4. Marqueurs BatchEvent (couche HTML, en bas du canvas)

#### Affichage sur le graphique

- Étalon SG : `--chart-series-3` à 40 % d'opacité, pointillé `[6, 4]`, `pointRadius: 0`, `tension: 0.4`.
- Étalon Temp : `--chart-series-1` à 40 % d'opacité, pointillé `[6, 4]`, `pointRadius: 0`, `tension: 0.4`.
- Axe Y : étalon SG → `yGravity` ; étalon Temp → `yTemp` (mêmes axes que les mesures).
- **Axe X** : chaque point est positionné en timestamp `fermentation_start_at + day_offset × 86 400 000 ms`. `fermentation_start_at` est un `datetime` (heure précise de l'ensemencement, issue de `std_pitch.checked_at`), donc le point `day_offset = 0` coïncide avec le moment exact où le brasseur a coché l'étape Ensemencement dans la checklist brewday. Si `fermentation_start_at` est null, la courbe étalon n'est pas affichée.
- Légende : libellés « SG prévu » et « Temp. prévue ». Libellés des séries mesurées inchangés.
- Les séries étalon sont **exclues du tooltip de scrubbing** (filtrées par label dans la config `tooltip.filter`).
- Un bouton « Modifier le profil » (icône `PencilLine`, ghost, `--text-xs`) dans l'en-tête de la section graphique ouvre la bottom sheet d'édition.

#### Initialisation depuis le BeerXML

À la transition vers le statut `fermentation`, le backend génère le profil étalon selon la priorité suivante :

**1. Depuis les étapes de fermentation BeerXML** (`fermentation_stages` non vide) : un point par frontière d'étape, avec le nom et la température de chaque étape. Exemple pour 3 étapes (Primaire 7 j / Diacétyl rest 2 j / Cold crash 3 j) :

```
Jour  0  : nom = "Primaire",      temp_c = 20 °C, SG interpolée depuis target_og
Jour  7  : nom = "Diacétyl rest", temp_c = 22 °C, SG interpolée
Jour  9  : nom = "Cold crash",    temp_c = 2 °C,  SG interpolée
Jour  12 : (fin)                  temp_c = 2 °C,  SG = target_fg
```

**2. Sigmoïde de repli** (si `fermentation_stages` vide) : si `target_og` et `target_fg` sont renseignés, génération automatique de ~7 points sans nom sur 14 jours. Si `yeast.temp_min_c` et `yeast.temp_max_c` disponibles : température décroissante de `temp_max_c` (j0) vers `temp_min_c` (j14).

Si `target_og` ou `target_fg` est absent **et** `fermentation_stages` est vide : aucun profil généré.

#### Bottom sheet d'édition du profil

Ouverte par le bouton « Modifier le profil ». Liste éditable des points, avec une colonne Nom en tête :

```
┌─ Profil de fermentation étalon ────────────────┐
│ Jour   Nom               SG      Temp  Pression│
│  0    [Primaire      ]  1.065   20 °C    —      │
│  7    [Diacétyl rest ]  1.020   22 °C    —      │
│  9    [Cold crash    ]  1.014    2 °C    —      │
│  12   [              ]  1.012    2 °C    —      │
│ [ + Ajouter un point ]                          │
│ [ Réinitialiser depuis la recette ]             │
└─────────────────────────────────────────────────┘
```

- Chaque ligne : `day_offset` (entier ou décimal), `name` (texte libre, optionnel — placeholder « Étape »), `sg` (optionnel), `temp_c` (optionnel), `pressure_bar` (optionnel).
- Bouton `+` ajoute une ligne vide à la fin. Bouton `×` par ligne supprime le point.
- Le champ `name` est un `<input type="text">` sans validation — l'utilisateur saisit librement (ex. « Primaire », « Diacétyl rest », « Cold crash », « Garde »). Il peut rester vide.
- Bouton **Réinitialiser depuis la recette** : appelle `POST /batches/{id}/fermentation-profile/reset` (confirmation préalable). Régénère depuis le BeerXML stocké — étapes nommées si disponibles, sigmoïde sinon. Écrase le profil et les noms actuels.
- Bouton **Enregistrer** (primary sticky en bas) appelle `PUT /batches/{id}/fermentation-profile`.
- Les champs `name`, `sg`, `temp_c`, `pressure_bar` sont optionnels — un point peut n'avoir qu'un `day_offset` et une T°, sans SG ni nom.
- Unités converties selon le toggle (°P/SG, °C/°F, psi/bar). Stockage canonique en SG/°C/bar.
- **Grid columns** : `2.5rem` (jour) · `1fr` (nom) · `1fr` (SG) · `1fr` (temp) · `1fr` (pression) · `2rem` (×).

#### Composant FermentationProfileList — affichage des étapes nommées

Le composant `FermentationProfileList` (carte collapsible dans la section Fermentation, cf. §8.20) affiche les étapes du profil comme une liste verticale de phases. Chaque phase couvre l'intervalle `[day_offset_n, day_offset_{n+1}[`.

**Label de phase :** si le point de début porte un `name` non vide, il est affiché comme titre de la phase. Sinon, un nom par défaut est inféré (ex. « Primaire », « Diacétyl rest », « Cold crash ») selon la position (premier tiers / milieu / dernier tiers). Si aucune heuristique ne s'applique, le label est « Étape N ».

**État de chaque phase :**
- Passée (jour actuel > fin de phase) : opacité 60 %, icône `Check` en `--fg-subtle`.
- En cours (jour actuel dans l'intervalle) : fond `--accent-bg` 15 %, badge « En cours » en `--accent-fg`, température cible mise en évidence.
- Future : style par défaut.

**Informations par phase :**
- Nom de la phase (titre)
- Durée : « X j » (arrondi à 0.5 j)
- Température cible : si `temp_c` défini sur le point de début, affiché en `--fg-muted`
- J+X de début et de fin

---

### 8.18 Timers de session (Brewday)

Un timer est associé à toute étape disposant d'une durée (`mash_*`, `hop_*`, `std_boil_start`, `std_hopstand`, `hs_*`). Il est démarré **manuellement** via un bouton `▶` dédié, indépendamment du cochage de l'étape.

#### Déclenchement et pause

Un bouton `▶`/`⏸` (`Play`/`Pause`, Lucide, 16 px) est affiché dans `check-main`, après le `check-detail`, à tous les états sauf `expired`. Il change de forme selon l'état du timer :

| État timer | Icône dans `check-main` | Couleur | Action au tap |
|---|---|---|---|
| `idle` | `▶` (`Play`) | `--fg-subtle` | Démarre le timer |
| `running` / `expiring` | `⏸` (`Pause`) | `--fg-muted` | Met en pause |
| `paused` | `▶` (`Play`) | `--fg-subtle` | Reprend le décompte |
| `expired` | — (masqué) | — | — |

Le timer et la case à cocher sont **indépendants** : l'un n'affecte pas l'autre. Cocher ou décocher une étape ne démarre, ne met pas en pause ni n'arrête le timer. Le brasseur peut démarrer le timer au moment exact où il commence l'action, puis cocher l'étape quand elle est terminée.

#### Affichage inline

**État idle** — `▶` visible dans `check-main`, pas de timer row :

```
☐  Palier saccharification — 67 °C · 60 min  [▶]
```

**Timer running / expiring** — `⏸` remplace `▶` dans `check-main`, timer row visible :

```
☐  Palier saccharification — 67 °C · 60 min  [⏸]
   ⏱  58 : 42   [✕]

☑  Citra — 30 g à 60 min  [⏸]
   ⏱  00 : 08   [✕]          ← expiring, orange pulsé
```

**Timer paused** — `▶` réapparaît dans `check-main`, timer row figée :

```
☐  Palier saccharification — 67 °C · 60 min  [▶]
   ⏸  58 : 42   [✕]          ← icône Pause, couleur --fg-subtle, temps statique
```

**Timer expired** — bouton masqué dans `check-main`, timer row rouge :

```
☑  Début ébullition
   ⏰  00 : 00   [✕]          ← TimerOff, rouge, flash
```

- Bouton `▶`/`⏸` : Lucide 16 px, cible tactile `--touch-target`. Visible à tous les états sauf `expired`.
- Icône de la ligne `.timer-row` : `Timer` (running/expiring), `Pause` (paused), `TimerOff` (expired) — toutes 14 px.
- Chiffres : `--font-mono`, `--text-sm`, format `MM : SS`. Statiques à l'état `paused`.
- Mise à jour toutes les secondes via `setInterval` (aucune mise à jour quand `paused`).
- Bouton `[✕]` (icône `X`, Lucide, 14 px) : acquitter. Cible tactile `--touch-target`.

#### États visuels

| État | Condition | Couleur `.timer-row` | Animation |
|---|---|---|---|
| `running` | Actif, `remaining > 60 s` | `--fg-muted` | — |
| `expiring` | Actif, `0 < remaining ≤ 60 s` | `--color-warning` | Pulse lent : `opacity` 1.0 → 0.5 → 1.0, durée 1 s, infini |
| `paused` | `pausedRemainingMs` présent | `--fg-subtle` | — (temps figé, icône `Pause`) |
| `expired` | `remaining ≤ 0` | `--color-danger` | Flash 3× rapide (`--motion-fast`), puis stable |

Transition `expiring → expired` : l'animation pulse s'arrête, l'icône de la ligne passe de `Timer` à `TimerOff`, le bouton `⏸` de `check-main` disparaît.

En état `paused`, la ligne `.timer-row` reste visible avec le temps restant figé. L'icône `Pause` dans la ligne indique visuellement que le décompte est suspendu.

#### Alerte sonore (Web Audio API)

Déclenchée à `t = 0`. Séquence de 3 bips synthétisés, sans fichier audio externe :

- Fréquence : 880 Hz (note La, facilement perçue)
- Durée par bip : 200 ms, silence 150 ms entre bips
- Enveloppe : montée 10 ms, descente 50 ms (évite le clic de démarrage brusque)
- Gain : 0.3 (présent sans être agressif dans un environnement brasserie)

Si le contexte Web Audio a été suspendu par le navigateur (politique autoplay), une tentative de résumption `audioContext.resume()` est effectuée avant la lecture. L'alerte est jouée même si l'onglet est en arrière-plan (les Web Audio contexts actifs continuent de tourner).

#### Notification locale (Web Notifications API)

Si `Notification.permission === "granted"` à `t = 0` :

- **Titre** : `⏰ Timer écoulé`
- **Corps** : `[Nom de l'étape] — [Nom du lot]`
- **Clic** sur la notification → focus sur l'onglet de l'app

**Demande de permission** : uniquement au premier démarrage d'un timer dans la session, jamais à l'ouverture de l'app. Un utilisateur qui refuse ne sera plus re-sollicité. Dégradation gracieuse vers alerte sonore seule.

#### Acquittement et rechargement

- **Bouton `[✕]`** : supprime la clé `localStorage`. La ligne `.timer-row` disparaît et le bouton `▶` réapparaît dans `check-main`. L'état coché de l'étape n'est pas affecté.
- **Cocher / décocher l'étape** : n'affecte pas le timer.
- **Rechargement de page** : les clés `localStorage` pour le lot courant sont relues au montage. Si `pausedRemainingMs` est présent → état `paused`, temps figé. Si actif et `remaining > 0` → décompte reprend. Si `remaining ≤ 0` → passage direct en `expired` et déclenchement de l'alerte. Le brasseur ne rate jamais une alarme même si l'onglet était inactif.

#### Tokens CSS

Aucun token nouveau — on réutilise `--color-warning`, `--color-danger`, `--fg-muted`, `--font-mono`, `--text-sm`, `--touch-target`.

---

### 8.17 Transitions de statut inline — page de détail

Les transitions de statut se font **depuis le bas de chaque section**, sans boutons dans le header.

#### Positionnement

Chaque section affiche en bas un bouton de progression unique, **visible seulement quand le lot est dans le statut de cette section** :

| Section | Bouton | Condition d'affichage |
|---|---|---|
| `BrewdaySection` | `Passer en Fermentation →` | statut = `brewday` |
| Section Fermentation | `Passer en Garde →` | statut = `fermentation` |
| Section Garde | `Passer en Terminé →` | statut = `garde` |

- Style : variante `secondary`, pleine largeur, en bas de section, séparé du contenu par un `border-top`. Pas de bouton de retour arrière (rétrogradation via le sheet d'édition §8.13 uniquement).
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
- `BrewdaySection` repliée : OG mesurée (`og_measured`) et ABV estimé si `og_measured` + `target_fg` disponibles.
- Section Fermentation repliée : dernière densité mesurée + durée depuis `fermentation_start_at`.
- Section Garde repliée : durée depuis le début de garde + dernière pression mesurée si disponible.

**Transition d'animation :** `slide` (durée `--motion-normal`), identique au pattern BrewdayRecap.

#### Confirmation avant transition

Avant d'appeler `PATCH /batches/{id}`, une bottom sheet de confirmation s'affiche :

```
┌──────────────────────────────────────┐
│ Passer en Garde ?                    │
│ Le lot passera du statut             │
│ « Fermentation » à « Garde ».        │
│                                      │
│  [Confirmer]           [Annuler]     │
└──────────────────────────────────────┘
```

- Bouton `Confirmer` (primary) : appelle `PATCH /batches/{id}` avec le nouveau statut.
  - Si transition vers `fermentation` : le backend génère le profil étalon (§8.16) — depuis les étapes BeerXML nommées si disponibles, sinon sigmoïde si `target_og` + `target_fg` renseignés.
  - Si transition vers `fermentation` et que `fermentation_start_at` est null : le backend le fixe depuis `std_pitch.checked_at` ou `datetime.now()`.
  - Si transition vers `terminé` et que `packaged_at` est null : le backend le fixe à `today`.
- Bouton `Annuler` (ghost) : ferme sans action.

---

### 8.19 ~~Volet récapitulatif brewday~~ — Obsolète

> **Supersédé par §8.20.** Avec la vue unifiée, `BrewdaySection` (§8.15) est toujours visible sur la page de détail. Un volet récapitulatif séparé reproduisant les mêmes données au-dessus du graphique est redondant et à supprimer. Le composant `BrewdayRecap.svelte` est à retirer de la page de détail.

---

### 8.20 Page de détail — vue unifiée

La page `/batches/{id}` est une colonne unique présentant **toutes les sections**, quel que soit le statut du lot. L'ordre fixe, de haut en bas :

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
│  ┌─ Graphique + profil étalon ────────┐  │
│  │  [courbe SG / Temp + étalon]        │  │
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
  - **Bloc Cibles vs Mesurées** : en tête de section (avant le graphique), visible si `target_og` ou `target_fg` est défini. Présente un tableau à deux colonnes (Cible / Mesurée) : OG cible vs `og_measured`, FG cible vs dernière lecture `Gravity` parmi les `Reading`, ABV estimé calculé depuis `og_measured + target_fg` si disponibles (sinon `target_og + target_fg`). Les valeurs manquantes s'affichent `—`. Style compact, fond `--bg-raised`, police mono pour les valeurs.
  - Si aucun relevé et `fermentation_start_at` null : état vide avec message et invitation à utiliser le FAB.
  - Si des relevés ou un profil étalon existent : graphique affiché normalement.
  - Le bouton « Modifier le profil » (§8.16) est visible dès que la section est rendue.
  - **Bloc Ajouts de fermentation** : visible si `recipeParsed.misc_fermentation` contient au moins un item. Positionné entre le graphique/état vide et la liste d'événements. Présente les ingrédients divers à ajouter pendant la fermentation, groupés par stade (Primaire / Secondaire / Mise en bouteille). Format liste compacte : une ligne par item → `[stade] · [name] [amount] [unit]` (ex. `Secondaire · Fleurs d'acacia 30 g`). Fond `--bg-raised`, icône `FlaskConical` (Lucide) en titre de bloc. **Non-cochable en V1** (info uniquement — les stades de conditionnement feront l'objet de Feature 3). Si `notes` est renseigné sur l'item, affiché en sous-texte grisé `--text-secondary` sous la ligne principale.
  - Repliée par défaut si statut ≥ `garde`.
- **FAB `+`** : visible pour tous les statuts (§8.14). Ouvre la sheet « Ajouter… » (Température · Densité · Pression · Événement · Note).
- **Transitions de statut** : boutons inline en bas de section (§8.17), pas dans le header. Le header ne contient que retour, badge de statut, et bouton Modifier.
- **Pas de section "Cibles" indépendante** : le bloc cibles+mesurées est intégré à la section Fermentation. Il n'existe plus de section autonome entre le header et les sections repliables.

#### Fetch requis à l'ouverture

La page effectue en parallèle : `GET /batches/{id}`, `GET /batches/{id}/readings`, `GET /batches/{id}/events`, `GET /batches/{id}/notes`, `GET /batches/{id}/steps`, `GET /batches/{id}/fermentation-profile`, `GET /batches/{id}/recipe` (404 toléré → `recipeParsed = null`).

---

### 8.12 Pager (swipe entre lots)

- Indicateur de pages (points) **toujours visible** en haut du pager. Le swipe
  seul est invisible aux nouveaux utilisateurs.
- Les points sont eux-mêmes cliquables (alternative au swipe pour desktop
  et a11y).
- Transition slide horizontale, `--motion-normal`, `--ease-out`.
- Limite pratique : si plus de 5 lots actifs, passer à une liste déroulante
  plutôt qu'un pager (pas de cas usage réaliste chez un brasseur amateur
  au-delà de 5, mais sécurisons).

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
- **Conversions d'unités** : purement à l'affichage, jamais stockées.

---

## 10. Icônes

- Une seule famille : **Lucide** (cohérence, licence libre, taille uniforme).
- Taille par défaut `20 px` en UI, `24 px` en tab bar, `16 px` dans les textes.
- Stroke `1.75`.
- Jamais d'emoji comme icône fonctionnelle.
- Icône *obligatoirement* accompagnée d'un label texte, sauf exceptions
  absolues (croix de fermeture, flèche de retour, FAB quand sa fonction est
  évidente par contexte).

---

## 11. Accessibilité — minimums non négociables

- Contraste texte/fond ≥ **4.5:1** pour corps, **3:1** pour texte large.
- Tout élément interactif est atteignable au clavier avec un `:focus-visible`
  clair.
- `prefers-reduced-motion` respecté (déjà dans les tokens).
- `prefers-color-scheme` respecté pour le choix initial du thème, l'utilisateur
  peut override.
- Tous les graphiques ont une table de données équivalente accessible via
  bouton "Voir les données".
- Les gestes (swipe, scrub) ont toujours une alternative clavier et bouton
  (cf. points cliquables du pager).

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

---

## 13. Utilisation par Claude Code

Ce document est la source de vérité. À chaque modification UI :

1. Charger ce fichier au début de la session si la tâche touche au frontend.
2. Ne jamais introduire de couleur, espacement, typo ou radius hors tokens.
3. Si un token manque, **proposer l'ajout** dans ce fichier d'abord, puis
   l'utiliser.
4. Les anti-patterns listés en §12 sont des conditions d'arrêt : si une
   génération les contient, la recommencer.
5. La table §7 est la source de vérité pour les comportements conditionnels
   par état de lot. Ne pas la dupliquer dans le code — y faire référence
   depuis un enum ou une fonction centrale.

**Ordre d'implémentation recommandé (V1) :**

1. Tokens CSS et thème dark/light — base technique.
2. Page `/demo` listant tous les tokens — terrain de validation visuelle.
3. Composant **Bottom sheet** — pièce centrale de l'interaction "mains
   mouillées", accessible depuis n'importe quel onglet.
4. Composant **Input numérique + quick increments** — utilisé partout.
5. Composant **FAB contextuel** — intégré au layout Dashboard.
6. Layout Dashboard avec Hero Batch et pager.
7. Page Library (liste des lots, badges, recherche).
8. Graphique de fermentation avec scrubbing tactile et event markers.
9. Tab bar basse et navigation en L.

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
- *v14 — Icône application* : §0 ajouté — logo personnalisé (cône de houblon + engrenage, fond blanc circulaire) ; déclinaisons PWA documentées (favicon 32 px, pwa-192/512, apple-touch-icon 180 px) ; règle fond blanc conservé.
- *v13 — Timers de session brewday* : nouvelle §8.18 — décompte automatique au cochage des étapes timed (`mash_*`, `hop_*`, `std_boil_start`) ; 3 états visuels (running / expiring avec pulse / expired avec flash) ; alerte 3 bips synthétisés Web Audio API + Web Notification locale ; persistance `localStorage`, résistance au rechargement ; permission notification demandée au premier timer uniquement. SPEC.md §5.9 ajouté (modèle de données timer, étapes éligibles, comportement alert).
- *v15 — Timer à déclenchement manuel (Option B)* : §8.18 — remplacement du déclenchement automatique au cochage par un bouton `▶` (`Play`, 16 px) inline dans `check-main` ; timer et cochage désormais indépendants (cocher/décocher n'affecte plus le timer) ; bouton `▶` visible uniquement à l'état `idle`, disparaît dès que le timer est actif ; `[✕]` fait réapparaître `▶`. §8.15 et SPEC.md §5.9/§7 mis à jour en cohérence.
- *v16 — Pause/reprise du timer* : §8.18 — le bouton `▶` se transforme en `⏸` (`Pause`) quand le timer tourne ; taper `⏸` met en pause (temps figé, icône `Pause` dans la `.timer-row`, couleur `--fg-subtle`) ; taper `▶` reprend depuis le temps restant ; nouvel état `paused` dans la table des états visuels ; modèle `localStorage` enrichi d'un champ `pausedRemainingMs` ; rechargement de page conserve l'état de pause. SPEC.md §5.9/§7 mis à jour.
- *v17 — Groupes Pré-ébullition et Hopstand* : §8.15 — deux nouveaux groupes conditionnels : **Pré-ébullition** (`std_first_wort` + `fwh_*`, visible si hops `USE=First Wort`) et **Hopstand** (`std_hopstand` + `hs_*`, visible si hops `USE=Aroma` ou `USE=Whirlpool`) ; les houblons aroma/whirlpool quittent le groupe Ébullition ; chaque `hs_*` affiche nom + quantité + durée de contact ; `std_hopstand` porte un timer `max(hs_n.time_min)` ; wireframe des notes mis à jour (6 zones dont 2 conditionnelles) ; nouveaux champs `brewday_note_preboil` et `brewday_note_hopstand` sur `Batch`. §8.18 — `std_hopstand` et `hs_*` ajoutés aux étapes éligibles au timer. SPEC.md §5.5/§5.9/§7 mis à jour en cohérence.
- *v18 — Additifs eau : distinction brassage / rinçage* : §8.15 Bloc 2 — `water_agents` remplacé par `water_agents_mash` et `water_agents_sparge` (split sur `USE` BeerXML) ; deux sous-sections visuelles (BRASSAGE / RINÇAGE) avec volume respectif en regard ; séparateur `border-top` entre les deux ; unité `g` ou `ml` selon `AMOUNT_IS_WEIGHT`. SPEC.md §5.6 mis à jour.
- *v19 — Profil de fermentation étalon sur le graphique* : §8.16 — modèle à deux courbes explicite (étalon BeerXML en pointillé vs relevés mesurés en trait plein) ; ordre des couches documenté (zone cible → étalon → mesures → markers) ; axe X calculé depuis `fermentation_start_at + day_offset × 86 400 000 ms` ; séries étalon exclues du scrubbing tooltip ; styles de rendu (opacité 40 %, dash `[6,4]`, `pointRadius: 0`). SPEC.md §5.8 et §7 mis à jour.
- *v20 — Ancrage temporel précis du profil étalon* : §8.16 — `fermentation_start_at` est désormais un `datetime` (heure d'ensemencement exacte) et non plus une `date`. À la transition vers `fermentation`, le backend lit `std_pitch.checked_at` dans la table `BrewdayStep` : si l'étape a été cochée pendant le brewday, cette heure sert d'ancre au profil (jour 0 = moment exact de l'ensemencement) ; sinon fallback sur `datetime.now()`. SPEC.md §5.1 (type du champ), §5.8 (axe temporel), §6 PATCH (comportement à la transition) mis à jour.
- *v21 — Volet récapitulatif brewday (vue fermentation)* : §8.19 (nouveau) — section dépliante en tête de la vue fermentation (visible aussi en `garde` et `terminé`) ; résumé replié en une ligne (OG/FG mesuré vs prévu) ; déplié : blocs DENSITÉS (tableau prévu/mesuré), VOLUMES, GRAINS, HOUBLONS (par groupe), LEVURE, NOTES DE SESSION ; lecture seule ; requiert fetch `GET /batches/{id}/recipe` hors statut `brewday`. SPEC.md §7 mis à jour.
- *v22 — Vue détail unifiée* : §7 table — FAB visible pour tous les statuts (y compris `brewday` et `terminé`) ; suppression du paragraphe « Sections masquées en `brewday` » ; paragraphe « Vue unifiée » ajouté. §8.14 — FAB visible pour tous les statuts. §8.15 — `BrewdaySection` toujours visible quel que soit le statut ; notes de session en lecture seule en statut `terminé`. §8.16 — profil étalon plus conditionné au statut `fermentation`. §8.19 — marqué obsolète (redondant avec §8.15). §8.20 (nouveau) — layout unifié : ordre fixe des sections, état vide de la section Fermentation, règles d'affichage par bloc, liste des fetches requis. SPEC.md §7 mis à jour en cohérence.
- *v24 — Bloc Cibles vs Mesurées dans la section Fermentation* : §8.20 — suppression de la section "Cibles" indépendante entre le header et les sections repliables ; bloc "Cibles vs Mesurées" intégré en tête de la section Fermentation (avant le graphique), visible si `target_og` ou `target_fg` défini ; tableau compact 2 colonnes (Cible / Mesurée) : OG, FG, ABV estimé ; FG mesurée = dernière lecture `Gravity` parmi les `Reading` ; valeurs manquantes affichées `—`. SPEC.md §7 mis à jour en cohérence.
- *v23 — Transitions inline, sections collapsibles, FAB focalisé* : §7 — règle de transitions mise à jour (boutons inline en bas de section, plus de ← → dans le header). §8.14 — sheet « Ajouter… » remplacée par 5 actions individuelles (Température / Densité / Pression / Étape / Note) ; chaque type de relevé ouvre sa propre sheet focalisée sur un seul champ. §8.17 — réécriture complète : suppression des boutons ← → du header ; tableau des boutons de transition par section (BrewdaySection → Fermentation, section Fermentation → Garde, section Garde → Terminé), visibles uniquement pour le statut courant ; sections collapsibles avec état par défaut selon le statut, en-tête replié avec ligne de synthèse contextuelle, animation `slide`. §8.20 — wireframe et règles d'affichage mis à jour : header simplifié (sans ← →), boutons de transition en bas de section, états repliés par défaut. SPEC.md mis à jour en cohérence (bullets "Navigation de statut", "Sections collapsibles", "FAB page de détail").
- *v25 — Ingrédients divers (misc) dans brewday et fermentation* : §8.15 — groupe Ébullition : `misc_boil_*` insérés aux côtés des `hop_*` (même logique de position par `time_min`) ; groupe Hopstand : `misc_hs_*` et déclenchement conditionnel étendu aux misc `USE=Whirlpool` ; Bloc 3 Grain : items misc `USE=Mash` affichés en sous-liste info non-cochable (séparateur `border-top`) ; groupe Pré-ébullition : `misc_fwh_*` insérés aux côtés des `fwh_*`. §8.20 — Bloc "Ajouts de fermentation" ajouté dans la section Fermentation (entre graphique et événements) : visible si `misc_fermentation` non vide, liste compacte groupée par stade (Primaire/Secondaire/Mise en bouteille), icône `FlaskConical`, notes en sous-texte grisé, non-cochable en V1. SPEC.md §5.6 et §7 mis à jour (USE mapping, step keys, misc_brewday/misc_fermentation dans RecipeParsed).
- *v26 — Étapes de fermentation nommées depuis BeerXML* : §8.16 — champ `name` ajouté à `FermentationProfilePoint` ; initialisation du profil étalon priorise les étapes nommées BeerXML (`FERMENTATION/FERMENTATION_STEP` ou champs plats BeerSmith `PRIMARY_AGE/TEMP`, `SECONDARY_AGE/TEMP`, `TERTIARY_AGE/TEMP`) avec sigmoïde en repli ; bottom sheet d'édition étendue d'une colonne Nom (texte libre, optionnel) ; bouton « Réinitialiser » appelle désormais `POST /fermentation-profile/reset` ; section FermentationProfileList documentée (labels depuis `name` ou inférence, états passée/en cours/future). SPEC.md §5.6 (`fermentation_stages` dans RecipeParsed, parsing BeerXML), §5.8 (champ `name`, logique d'initialisation prioritaire), §6 (PUT body enrichi + POST /reset), §7 mis à jour.
