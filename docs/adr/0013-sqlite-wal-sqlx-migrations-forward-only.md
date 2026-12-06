# ADR-0013 — SQLite (WAL) via sqlx, migrations forward-only

- **Statut** : Acceptée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` §3.3, §12 (I12) ; ADR-0004 (décision 8) ; ADR-0007 (SQLite WAL gardé)

## Contexte

Brewlab a un seul utilisateur et tourne en Docker dans le homelab (Proxmox). Il stocke des
recettes, des lots, des mesures saisies et la télémétrie des appareils : une sonde et un
iSpindel qui publient toutes les 15 s à 15 min, soit au plus quelques dizaines de milliers de
lignes par lot. Le brut rattaché à un lot est conservé indéfiniment (I12).

Il faut choisir le moteur, la façon d'y accéder depuis Rust, et la façon de faire évoluer le
schéma. Brewson utilisait déjà SQLite en WAL sans difficulté.

## Options étudiées

| Sujet | Options | Retenue |
|---|---|---|
| Moteur | PostgreSQL / SQLite / base de séries temporelles (InfluxDB, TimescaleDB) pour la télémétrie | **SQLite** : un fichier, aucun service à administrer, sauvegarde par copie cohérente ; le volume reste très en deçà de ses limites. Une base de séries séparée doublerait les sauvegardes et casserait les requêtes « lot + télémétrie » |
| Accès | ORM (SeaORM, Diesel) / SQL écrit à la main avec `sqlx` | **sqlx** : SQL explicite et lisible, requêtes vérifiées à la compilation contre le schéma, async natif (tokio, axum) |
| Concurrence | Mode journal par défaut / **WAL** | **WAL** : lectures (API, SSE) pendant les écritures (MQTT, ordonnanceur) sans blocage |
| Évolution du schéma | Migrations réversibles (up/down) / **forward-only** | **Forward-only** (déjà décidé par ADR-0004) |

## Décision

1. **SQLite en mode WAL**, un seul fichier sur un volume Docker. Réglages à l'ouverture :
   `journal_mode=WAL`, `foreign_keys=ON`, `synchronous=NORMAL`, `busy_timeout` de quelques
   secondes.
2. **Un seul écrivain** : un pool d'écriture limité à une connexion, et un pool de lecture
   séparé. SQLite n'accepte qu'un écrivain à la fois ; le sérialiser côté application évite
   les erreurs `SQLITE_BUSY`.
3. **sqlx** avec requêtes vérifiées à la compilation (`query!`, `query_as!`). Le cache hors
   ligne (`.sqlx/`, produit par `cargo sqlx prepare`) est commité : la CI compile sans base.
4. **Migrations sqlx versionnées dans `migrations/`, forward-only**, embarquées dans le
   binaire (`sqlx::migrate!`) et appliquées au démarrage. Une migration publiée n'est jamais
   modifiée : sqlx vérifie leur somme de contrôle et le serveur refuse de démarrer en cas
   d'écart. Une erreur se corrige par une nouvelle migration.
5. **Sauvegarde** : `sqlite3 .backup` planifiée hors de l'application (spec §3.3), et
   sauvegarde obligatoire avant chaque mise à jour du serveur (procédure dans `deploy/`).

## Conséquences

- Pas de retour arrière de schéma : revenir à une version précédente du serveur passe par la
  restauration de la sauvegarde prise avant la mise à jour.
- Une migration qui transforme des données est testée sur une copie de la base réelle avant
  sa fusion.
- Modifier une requête ou le schéma impose de régénérer `.sqlx/` dans la même PR ; la CI
  échoue sinon.
- Les tests d'API (M3) utilisent une base SQLite temporaire, migrations appliquées : même
  moteur qu'en production, sans service à lancer.
- La conservation de la télémétrie (I12) reste dans SQLite : agrégats 5 min et purge
  quotidienne du brut non rattaché (spec §12).
- Limite acceptée : un seul nœud serveur. Un passage à PostgreSQL ferait l'objet d'une
  nouvelle ADR ; le SQL explicite de sqlx le rend faisable requête par requête.
- Conventions de schéma (identifiants UUIDv7, horodatages UTC, unités) : fixées dans la note
  de conception du stockage, avant M3.
