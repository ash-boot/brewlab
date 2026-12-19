# Stockage SQLite (`brew-server::store`) — note de conception

- **Statut** : Validée (2026-12-19)
- **Jalon** : M3
- **Références** : ADR-0013 (SQLite, sqlx, migrations), ADR-0014 (versions, JSON, snapshots),
  ADR-0015 (journal des étapes), ADR-0017 (cibles), ADR-0018 (authentification) ; spec §0,
  §4, §5.1, §7, §11.1, §12

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Schéma, migrations, conventions de colonnes | Décider : toute règle reste dans `brew-domain` (spec §3.2) |
| Lire et écrire les types du domaine | Exposer du SQL hors du module `store` |
| Garantir en base ce qui ne doit jamais arriver : version publiée modifiée, événement réécrit | Valider une transition de lot : `lifecycle::decide` le fait avant l'écriture |
| Idempotence des créations par identifiant client | Sauvegarder : `sqlite3 .backup`, hors de l'application (ADR-0013) |

Périmètre : les tables de M3. Celles de M4 à M6 sont listées à la fin, et chacune sera détaillée
dans la note de son jalon.

## Conventions

| Sujet | Règle | Raison |
|---|---|---|
| Tables | `STRICT` : SQLite refuse une valeur du mauvais type | Sans cela, SQLite accepte du texte dans une colonne `INTEGER` |
| Identifiants | UUIDv7 en `TEXT`, 36 caractères minuscules ; clé primaire `id` | Lisible dans `sqlite3`. Le gain en place d'un `BLOB` est négligeable à ce volume |
| Instants | `INTEGER`, millisecondes UTC depuis 1970 ; colonnes en `_at` | Tri et plages rapides. Le JSON garde le RFC 3339 du domaine |
| Grandeurs | `REAL`, en unité canonique (spec §0) ; aucune unité dans le nom | Une seule unité par grandeur dans tout Brewlab |
| Énumérations | `TEXT` en `snake_case`, contraint par `CHECK (x IN (…))` | Même texte qu'en JSON et dans l'API |
| Documents | `TEXT` JSON, contraint par `CHECK (json_valid(x))` | ADR-0014 : contenu de recette, snapshots, plans |
| Booléens | `INTEGER` 0 ou 1, contraint par `CHECK` | SQLite n'a pas de type booléen |
| Clés étrangères | Toujours déclarées ; `ON DELETE RESTRICT`, sauf mention contraire | `foreign_keys=ON` (ADR-0013) |
| Nommage | Tables au pluriel, `snake_case` | — |

Les conversions entre lignes et types du domaine sont écrites une fois, dans `store`. Elles
passent par les constructeurs de `brew-core` : une valeur hors domaine lue en base est une
erreur, jamais une valeur acceptée.

## Tables de M3

### Authentification (ADR-0018)

| Table | Colonnes | Contraintes |
|---|---|---|
| `users` | `id`, `username`, `created_at` | `username` unique |
| `password_credentials` | `user_id`, `hash` (PHC Argon2id), `changed_at` | Une ligne par utilisateur |
| `sessions` | `id_hash` (SHA-256), `user_id`, `created_at`, `last_seen_at`, `expires_at` | `ON DELETE CASCADE` depuis `users` |
| `api_tokens` | `id`, `user_id`, `name`, `token_hash` (SHA-256), `created_at`, `last_used_at`, `expires_at`, `revoked_at` | `token_hash` unique |

Les échecs de connexion se comptent en mémoire : un redémarrage remet le compteur à zéro
(question 2).

### Recettes (ADR-0014)

| Table | Colonnes | Contraintes |
|---|---|---|
| `recipes` | `id`, `name`, `normalized_name`, `style`, `created_at` | Index sur `normalized_name`, non unique |
| `recipe_versions` | `id`, `recipe_id`, `number`, `state`, `created_at`, `published_at`, `content` (JSON), `declared` (JSON), `origin_kind`, `copy_of` | `(recipe_id, number)` unique |
| `import_origins` | `version_id`, `format`, `source_tool`, `parser_version`, `raw`, `sha256`, `raw_complement`, `sha256_complement`, `warnings` (JSON) | Une ligne par version importée ; index sur `(sha256, sha256_complement)` |
| `import_drafts` | `id`, `created_at`, `expires_at`, `raw`, `raw_complement`, `proposals` (JSON) | Purgés à 24 h, au démarrage puis chaque heure |

- « Déjà importée » (I21) : même `sha256` **et** même `sha256_complement`. Un BeerXML importé seul
  puis avec son BeerJSON donne donc une nouvelle version, plus riche.
- Les fichiers bruts sont gardés à vie : quelques dizaines de Ko par recette (question 3).

### Équipement et eau

| Table | Colonnes |
|---|---|
| `equipment_profiles` | `id`, `name`, `version`, `profile` (JSON `EquipmentProfile`), `updated_at` |
| `water_profiles` | `id`, `name`, `profile` (JSON `WaterProfile`), `updated_at` |

Modifiables : `version` augmente à chaque écriture. Un lot en garde une copie (ADR-0014,
règle 7) : modifier un profil ne change aucun lot.

### Lot

| Table | Colonnes | Contraintes |
|---|---|---|
| `batches` | `id`, `name`, `status`, `recipe_version_id`, `equipment_profile_id`, `created_at`, `pitched_at`, `packaged_at`, `abandoned_at`, `abandon_reason`, `recipe_snapshot`, `equipment_snapshot`, `water_snapshot`, `targets_snapshot`, `software` (JSON) | La version référencée doit être `published` (déclencheur) |
| `batch_transitions` | `batch_id`, `seq`, `kind` (`applied`, `undone`), `transition`, `from_status`, `to_status`, `at` | `(batch_id, seq)` clé primaire ; ajout seul |
| `planned_steps` | `id`, `batch_id`, `parent_id`, `group`, `kind`, `order`, `label`, `planned` (JSON), `actual` (JSON) | `planned` jamais modifié (déclencheur) |
| `step_events` | `id`, `step_id`, `kind`, `client_ts`, `received_at` | Ajout seul (déclencheur) |
| `measurements` | `id`, `batch_id`, `kind`, `value`, `measured_at`, `received_at`, `source`, `sensor_id`, `calibration_id`, `step_id`, `phase`, `deleted_at` | `step_id` et `phase` exclusifs |
| `notes` | `id`, `batch_id`, `kind`, `step_id`, `phase`, `occurred_at`, `received_at`, `content` | Idem |
| `batch_events` | `id`, `batch_id`, `kind`, `occurred_at`, `notes`, `origin`, `evidence` (JSON) | Ajout seul |
| `corrections` | `id`, `entity`, `entity_id`, `field`, `old`, `new`, `at`, `reason` | Ajout seul |
| `fermentation_plans` | `batch_id`, `version`, `segments` (JSON), `origin`, `created_at`, `current`, `current_since` | `(batch_id, version)` clé primaire ; une nouvelle version par modification |

- `status` et les dates du lot sont des colonnes : on filtre dessus (`GET /batches?status=`).
  L'historique des transitions est dans `batch_transitions`. Le domaine reconstitue `Lifecycle`
  à partir des deux.
- `received_at` est ajouté aux mesures et aux notes : il distingue une saisie tardive (spec §7.1).
- Les mesures ne se suppriment que logiquement, avec une `Correction` (spec §4.3).

### Ordonnanceur

| Table | Colonnes | Contraintes |
|---|---|---|
| `sent_notifications` | `key` (`step_id`, `kind`, `run`), `batch_id`, `due_at`, `sent_at` | `key` clé primaire ; ajout seul. Voir [`ordonnanceur.md`](ordonnanceur.md) |

## Garanties portées par la base

Une erreur de code ne doit pas pouvoir casser ce qui a été brassé. Des déclencheurs SQLite le
refusent, en plus du domaine :

| Garantie | Déclencheur |
|---|---|
| Une version `published` ne change plus | `UPDATE` de `content`, `declared` ou `state` refusé si `state = 'published'` |
| Une version publiée ne se supprime pas | `DELETE` refusé |
| Journaux en ajout seul | `UPDATE` et `DELETE` refusés sur `step_events`, `batch_transitions`, `batch_events`, `corrections`, `sent_notifications` |
| Le prévu ne change plus | `UPDATE` de `planned_steps.planned` refusé |
| Un lot ne vise qu'une version publiée | `INSERT` et `UPDATE` de `batches` refusés sinon |
| Un lot ne se supprime qu'en `planned` | `DELETE` refusé sinon ; ses étapes partent avec lui (`CASCADE`) |

## Idempotence (spec §11.1)

Toute création porte l'`id` du client.

1. `INSERT … ON CONFLICT (id) DO NOTHING`.
2. Ligne insérée : `201`.
3. Ligne déjà présente : le serveur la relit et la compare au contenu reçu, champ par champ, sans
   les colonnes posées par le serveur (`received_at`). Identique : `200`. Différente : `409`.

Une mesure rejouée deux fois ne laisse donc qu'une ligne (test M3).

## Écritures

- Un seul écrivain, un pool de lecture séparé (ADR-0013).
- Une commande de l'API = une transaction : décision du domaine, puis toutes ses écritures. Exemple :
  `start_brewday` écrit le statut, la transition, les quatre snapshots et le plan ensemble, ou rien.
- Requêtes vérifiées à la compilation (`query!`) ; cache `.sqlx/` commité.

## Migrations

- `crates/brew-server/migrations/NNNN_description.sql`, embarquées, appliquées au démarrage.
- Une migration par tranche de M3 : authentification, recettes, lot.
- Une migration publiée ne change jamais (ADR-0013). Le serveur refuse de démarrer si une
  somme de contrôle diffère.

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Valeur hors domaine lue en base (édition à la main) | Constructeur de `brew-core` | Erreur `store.corrupt` avec table et `id` ; rien n'est réécrit | unitaire |
| JSON illisible ou `schema` inconnu | serde, champ `schema` | Même erreur ; les autres lignes restent lisibles | unitaire |
| Écriture interdite (version publiée, journal) | Déclencheur | Erreur, transaction annulée ; le code de l'API renvoie `409` | intégration |
| Même `id`, contenu différent | Comparaison après conflit | `409` | intégration |
| Base verrouillée trop longtemps | `busy_timeout` | `503`, réessai côté client | — |
| Migration modifiée après publication | Somme de contrôle sqlx | Refus de démarrer, message explicite | intégration |
| Disque plein | Erreur SQLite | `503` ; aucune écriture partielle (transaction) | — |

## Tests

| Propriété ou scénario | Forme |
|---|---|
| Aller-retour de chaque type du domaine par la base | proptest sur base temporaire |
| Chaque garantie de la base | Un test par déclencheur : l'écriture interdite échoue |
| Idempotence | Même création ×2 → une ligne ; contenu différent → `409` |
| Réimport | NEIPA ×2 → « déjà importée » ; NEIPA puis NEIPA + BeerJSON → nouvelle version |
| Sauvegarde | Base remplie → `VACUUM INTO` → ouverture de la copie → mêmes données (test M3) |
| Migrations | Base vide → toutes les migrations → schéma attendu |

## Tables des jalons suivants

| Jalon | Tables |
|---|---|
| M4 | `push_subscriptions` |
| M5 | `vessels`, `devices`, `sensors`, `sensor_assignments`, `sensor_calibrations`, `telemetry`, `telemetry_5m`, `alarms` |
| M6 | `ingredients` |

`batches.fermenter_id` arrive en M5 avec `vessels`, par une migration qui ajoute la colonne.

## Changements ailleurs

| Où | Changement |
|---|---|
| `brew-domain::batch::lifecycle` | `Lifecycle::restore(statut, dates, historique)`, qui refuse un ensemble incohérent |
| `brew-domain::model::recipe` | Constructeur de `RecipeVersion` pour la relecture, avec les mêmes contrôles |
| `brew-domain` | `UserId`, `ApiTokenId`, `ImportDraftId` |

## Décisions (Fabien, 2026-12-19)

| # | Question | Décision |
|---|---|---|
| 1 | Identifiants en `TEXT` ou en `BLOB` | `TEXT` : lisible dans `sqlite3`, coût négligeable |
| 2 | Compteur d'échecs de connexion | En mémoire, remis à zéro au redémarrage |
| 3 | Fichiers importés | Gardés à vie |
