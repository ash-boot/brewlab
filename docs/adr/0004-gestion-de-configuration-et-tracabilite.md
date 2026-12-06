# ADR-0004 — Gestion de configuration et traçabilité des versions

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.5 [DÉCIDÉ sauf mention] (hors secrets : ADR-0005)

## Contexte

L'objectif principal de Brewlab est la **reproductibilité des brassins**. Rejouer un brassin
demande de savoir non seulement ce qui a été brassé, mais aussi **avec quel logiciel** :
un calcul de rendement ou une régulation HERMS qui a changé entre deux lots ne donne pas les
mêmes résultats.

D'autres contraintes s'y ajoutent :

- les crates `esp-*` ont une API partiellement `unstable` (ADR-0001) : une mise à jour
  mineure peut casser le firmware ;
- serveur, firmwares et cartes évoluent à des rythmes différents ;
- un appareil flashé il y a six mois doit continuer à parler au serveur, ou être refusé
  proprement ;
- le code est écrit par Claude Code : la CI est le filet qui garantit qu'aucune régression
  n'entre sans être vue.

## Options étudiées

| Sujet | Options | Retenue |
|---|---|---|
| Dépendances | versions flottantes (`^`) / `Cargo.lock` commité / `esp-*` épinglées en exact (`=x.y.z`) | `Cargo.lock` commité partout **et** `esp-*` en exact |
| Toolchain | celle de la machine / épinglée par `rust-toolchain.toml` | Épinglée, par workspace |
| Versionnement | une version globale du dépôt / tags par composant | Tags par composant |
| Compatibilité serveur ↔ firmware | « au mieux » / version de protocole explicite et refus | `PROTOCOL_VERSION` + refus |
| Migrations de base | réversibles (up/down) / forward-only | Forward-only |
| Décisions | dans les PR / ADR versionnées | ADR (`docs/adr/`) |

## Décision

1. **Dépendances** : `Cargo.lock` commité dans chaque workspace ; versions communes du
   workspace racine dans `[workspace.dependencies]` ; crates `esp-*` épinglées en version
   exacte.
2. **Toolchain** épinglée par `rust-toolchain.toml` dans chaque workspace.
3. **CI** : `cargo fmt --check`, `clippy -D warnings`, `cargo deny check` (licences, avis de
   sécurité, doublons), tests, build firmware pour la cible ; jobs filtrés par chemin
   (cf. ADR-0003 pour les dépendances croisées).
4. **Tags par composant** : `server/vX.Y.Z`, `fw-sensor/vX.Y.Z`, `fw-herms/vX.Y.Z`,
   `hw-herms/rev-X`.
5. **Identité du firmware** : chaque binaire embarque sa version, son commit, la révision de
   carte visée et `PROTOCOL_VERSION`, et les publie au démarrage (`…/hello`, retenu).
6. **Compatibilité** : le serveur **ignore** un appareil dont le `PROTOCOL_VERSION` est
   incompatible (ni télémétrie, ni commande), et le signale dans la PWA.
7. **Traçabilité par lot** : chaque lot enregistre les versions du serveur et des firmwares
   qui l'ont mesuré ou piloté (et leurs changements en cours de lot).
8. **Migrations sqlx** versionnées, **forward-only** : on corrige une migration erronée par
   une nouvelle migration, jamais en réécrivant l'historique.
9. **Décisions structurantes** consignées en ADR dans `docs/adr/`.

Hors décision (marqués [À VÉRIFIER] dans l'analyse) : OTA firmware et secure boot. Flash USB
en v1.

## Conséquences

- Mettre à jour une crate `esp-*` est un acte délibéré (PR dédiée, build et banc d'essai),
  jamais un effet de bord de `cargo update`.
- Un changement incompatible de `brew-proto` impose d'incrémenter `PROTOCOL_VERSION` ; les
  golden files de `brew-proto/tests/` le font échouer en CI tant que ce n'est pas fait.
- Le serveur doit pouvoir parler à au moins la version de protocole précédente pendant une
  migration de parc, ou refuser explicitement ; le cas « refusé » doit être visible et sûr
  (le contrôleur HERMS continue d'exécuter son programme local, ADR-0002).
- Forward-only : pas de retour arrière de schéma en production ; la sauvegarde SQLite avant
  chaque mise à jour du serveur devient obligatoire (procédure dans `deploy/`).
- Le changelog est généré par composant à partir des Conventional Commits (cocogitto,
  `cog.toml`).
- Les tags se posent depuis `main`, par Fabien.
