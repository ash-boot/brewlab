# ADR-0012 — Interface adaptative et supervision haute performance

- **Statut** : Acceptée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` I31–I33, §8.2, §14 ; `docs/design-system.md` v29

## Contexte

Le design system hérité de Brewson est conçu pour un seul usage : l'iPhone, d'une main, pendant
le brassage. Brewlab sera aussi utilisé depuis un PC (Firefox et Brave sous Linux) : édition de
recettes, comparaison de lots, suivi de fermentation. Le design ne décrit aucune mise en page
pour grand écran : barre d'onglets en bas, feuilles qui montent du bas, bouton flottant et
gestes de glissement y sont mal adaptés.

Brewlab est aussi une application de **supervision** : il surveille une fermentation, puis
pilotera un HERMS en 230 V. Le design colore des états normaux (« en ligne » en vert, états de
lot saturés), ce qui dilue l'attention ; ses alarmes ont une gravité, mais pas de règle pour la
choisir.

Une vérification de l'état de l'art (décembre 2026) a aussi relevé des contraintes de
plateforme : pas de vibration sur iOS, son coupé par le mode silencieux, clavier iOS qui
recouvre la page, clavier numérique français à virgule, notifications sans bouton d'action,
`theme-color` ignorée par Safari 26, contrastes insuffisants dans les tokens.

## Options étudiées

| Sujet | Options | Retenue |
|---|---|---|
| Grand écran | Mobile étiré / deux interfaces distinctes / interface adaptative | Adaptative : classes de largeur de fenêtre et mises en page canoniques de Material 3 (liste-détail, panneau d'appoint) |
| Détection | Type d'appareil (user agent) / largeur de fenêtre et type de pointeur | Largeur pour la mise en page, pointeur pour l'interaction |
| Fenêtres modales | Bibliothèque Leptos tierce / `<dialog>` natif | `<dialog>` natif (`showModal()`) : focus piégé, `Esc` et arrière-plan inerte fournis par le navigateur |
| Couleur | Couleur pour chaque état / principes ISA-101 | ISA-101 : affichage normal neutre, couleur réservée à l'anormal ; couleurs d'alarme réservées aux alarmes |
| Alarmes | Gravité au jugé / ISA-18.2 | ISA-18.2 : priorité par conséquence et délai de réaction, rationalisation, états acquittée / revenue, mise en sourdine bornée |

## Décision

1. **Mise en page adaptative** selon quatre classes de largeur (compacte < 600 px, moyenne
   < 840, étendue < 1 200, large) : barre d'onglets, puis rail, puis tiroir de navigation ;
   colonne unique, puis liste-détail et panneau d'appoint. Feuille en bas en compacte,
   dialogue centré au-delà.
2. **Interaction selon le pointeur** : cibles de 48 px au doigt, 44 px à la souris ; actions
   visibles au survol et menu « ⋯ » à la souris, glissement au doigt ; raccourcis clavier.
3. **Supervision haute performance (ISA-101)** : un état normal s'affiche en neutre ; la
   couleur signale l'anormal ; rouge, ambre et violet sont réservés aux alarmes (exception
   documentée : le rouge des actions destructives) ; une valeur se lit par rapport à sa plage
   normale.
4. **Alarmes ISA-18.2** : priorités Haute (sécurité, HERMS), Moyenne (qualité du lot), Basse
   (maintenance) ; chaque alarme rationalisée (cause, conséquence, action, délai) ; mise en
   sourdine ≤ 24 h, journalisée.
5. **Plateformes** : iPhone en web app installée, iOS ≥ 18.4 ; PC sous Firefox (onglet) et
   Brave (installable). L'iPhone est le canal d'alerte de référence.
6. **Corrections de plateforme** intégrées au design system : focus donné pendant le tap,
   feuille positionnée au-dessus du clavier iOS, `,` et `.` acceptés à la saisie, session audio
   `playback`, pas de retour haptique, couleur de fond de page alignée sur la barre système,
   notifications sans bouton d'action, contrastes ≥ 4,5:1 vérifiés.

## Conséquences

- Le design system passe en v29 : §1 (principes), §4 (palette réduite et neutre), §6.7–§6.8
  (classes et mises en page), §8 (composants adaptatifs), §0 ter (plateformes).
- Chaque écran est vérifié à 375, 768, 1 280 et 1 920 px, dans WebKit, Firefox et Chromium ;
  les contrastes sont testés automatiquement sur `/demo` (jalon M4).
- Les écrans du HERMS (M7) suivent les mêmes principes : la rationalisation des alarmes HERMS
  fait partie de l'analyse de risques (ADR-0008).
- Écart assumé avec ISA-101 : thème sombre par défaut (usage le soir et en cave), alors que la
  norme vise des fonds gris clair en salle de contrôle.
- Sur PC, une alarme peut ne pas être notifiée (navigateur fermé) : la liste des alarmes du
  Dashboard reste la référence à l'écran, l'iPhone pour les notifications.
