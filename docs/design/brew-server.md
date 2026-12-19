# `brew-server` : API, authentification, configuration — note de conception

- **Statut** : Proposée
- **Jalon** : M3
- **Références** : spec §3, §5.1, §7, §11.1, §13, §15 (M3) ; ADR-0005, ADR-0013, ADR-0015,
  ADR-0018 ; `stockage.md`, `brew-domain-plan.md`, `brew-domain-calc.md`. L'ordonnanceur a sa
  propre note.

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Recevoir les requêtes HTTP, authentifier, valider, répondre | Décider : chaque règle est une fonction de `brew-domain` (spec §3.2) |
| Enchaîner une commande : lire, demander au domaine, écrire en une transaction | Écrire du SQL hors de `store` |
| Lire la configuration, démarrer, s'arrêter proprement | Terminer le TLS : Traefik s'en charge |
| Fournir les commandes d'administration locales | Servir la PWA (M4), parler MQTT (M5), envoyer du Web Push (M4) |

## Découpage

```
http (axum)    ──▶ app (une fonction par commande) ──▶ brew-domain (décide)
 extracteurs          │                                   │
 erreurs              └──▶ store (SQL, transaction) ◀─────┘ effets à écrire
auth : session, jeton, mot de passe          clock, notify : interfaces injectées
cli : serve, user, token, sessions, backup   config : variables d'environnement
```

| Module | Rôle |
|---|---|
| `http` | Routes, extraction et validation des corps, conversion des erreurs en réponses |
| `app` | Une fonction par commande de l'API ; seule à ouvrir une transaction |
| `store` | Note du stockage |
| `auth` | ADR-0018 : mot de passe, session, jeton, contrôle d'`Origin` |
| `clock` | Heure courante ; fausse horloge dans les tests |
| `notify` | Envoi d'une notification ; journal seul en M3, Web Push en M4 |
| `config`, `cli` | Configuration et sous-commandes |

Exemple, `POST /batches/{id}/transitions { start_brewday }` :

1. `app` lit le lot, son profil d'équipement et la version de recette.
2. `lifecycle::decide` accepte la commande et renvoie ses effets.
3. Pour `SnapshotAndMaterialize`, `app` copie les profils et la recette, puis appelle
   `calc::recipe`, `targets::resolve` et `plan::brewday`.
4. `store` écrit le statut, la transition, les snapshots, les cibles et le plan dans une seule
   transaction.
5. L'ordonnanceur est prévenu après la validation de la transaction.

## Routes de M3

Préfixe `/api/v1`. Toutes demandent une session ou un jeton, sauf mention contraire.

| Ressource | Routes | Remarque |
|---|---|---|
| Santé | `GET /healthz` | Hors préfixe, sans authentification : pour Docker |
| Session | `POST /auth/login`, `POST /auth/logout`, `GET /me` | Login sans authentification |
| Jetons | `GET/POST /tokens`, `DELETE /tokens/{id}` | Session seulement |
| Imports | `POST /imports` (multipart), `GET /imports/{id}`, `POST /imports/{id}/commit` | Aperçu identique à `brew-cli import --dry-run` |
| Recettes | `GET /recipes`, `GET /recipes/{id}`, `GET /recipe-versions/{id}`, `GET /recipe-versions/{id}/raw` | Lecture seule ; l'éditeur arrive en M6 |
| Profils | `GET/POST /equipment-profiles`, `PUT /equipment-profiles/{id}`, même chose pour `/water-profiles` | |
| Lots | `GET /batches?status=&recipe=`, `POST /batches`, `GET/PATCH /batches/{id}`, `DELETE /batches/{id}`, `POST /batches/{id}/transitions` | `PATCH` : nom et profil d'équipement, en `planned` seulement |
| Plan | `GET /batches/{id}/steps`, `POST /steps/{id}/events`, `PATCH /steps/{id}/actuals` | État de chaque étape dérivé à la lecture (ADR-0015) |
| Saisies | `GET/POST /batches/{id}/measurements`, `DELETE /measurements/{id}`, `GET/POST /batches/{id}/notes`, `GET /batches/{id}/events` | Suppression logique, avec motif |
| Fermentation | `GET /batches/{id}/fermentation-plan` | Modification et suivi en M5b |

Hors M3 : SSE et Web Push (M4) ; appareils, capteurs, télémétrie, alarmes (M5) ; éditeur,
catalogue, comparaison (M6).

## Requêtes et réponses

| Sujet | Règle |
|---|---|
| Corps | JSON. Champ inconnu refusé. Grandeurs validées par les constructeurs de `brew-core` |
| Taille | 2 Mio pour un import, 64 Kio sinon : `413` au-delà |
| Créations | `id` fourni par le client ; rejouée à l'identique `200`, sinon `409` (note du stockage) |
| Listes | Sans pagination : quelques dizaines de lots et de recettes |
| En-têtes | `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` |
| Avertissements | Champ `warnings` de la réponse : horloge du client décalée de plus de 5 min (ADR-0015), plan incomplet |

### Erreurs (RFC 9457)

`application/problem+json` : `type`, `title`, `status`, `code`, `detail`. Le `code` est stable,
et c'est lui que la PWA interprète.

| Statut | Codes |
|---|---|
| `400` | `request.invalid`, `request.unknown_field`, `import.*` (fichier refusé, avec le chemin de l'élément) |
| `401` | `auth.required`, `auth.invalid_credentials`, `auth.session_expired`, `auth.token_revoked` |
| `403` | `auth.origin_mismatch`, `auth.session_required` (créer un jeton avec un jeton) |
| `404` | `not_found` |
| `409` | `idempotency.conflict`, `recipe.version_published`, `batch.*` (codes de `LifecycleError`), `batch.not_started`, `batch.closed`, `import.already_imported` |
| `413` | `request.too_large` |
| `429` | `auth.too_many_attempts`, avec `Retry-After` |
| `500` | `internal` : détail dans le journal seulement |
| `503` | `store.busy`, `store.unavailable` |

### Saisies selon le statut du lot

| Statut | Mesure, événement d'étape, valeur réelle | Note |
|---|---|---|
| `planned` | `409 batch.not_started` | Acceptée |
| `brewday`, `fermentation`, `garde` | Acceptée | Acceptée |
| `terminé`, `abandonné` | Acceptée si son horodatage précède la clôture, sinon `409 batch.closed` (spec §7.1) | Acceptée |

L'horodatage retenu est celui du client : `measured_at`, `client_ts` ou `occurred_at`.

## Authentification (ADR-0018)

| Étape | Comportement |
|---|---|
| Identifiant de la requête | Cookie `__Host-brewlab`, sinon `Authorization: Bearer brewlab_pat_…`. Les deux à la fois : `400` |
| Session | Empreinte cherchée en base, expiration vérifiée, prolongée au plus une fois par heure |
| Jeton | Empreinte cherchée, révocation et expiration vérifiées, `last_used_at` mis à jour au plus une fois par heure |
| Origine | Avec un cookie, toute méthode autre que `GET` exige `Origin` égale à `BREWLAB_PUBLIC_ORIGIN`, sinon `403` |
| Échecs de connexion | Compteur en mémoire par nom ; 5 en 15 min → `429` |
| Journal | Chaque échec : nom saisi, adresse. Jamais de mot de passe, de cookie ni de jeton |

L'adresse journalisée vient de `X-Forwarded-For` seulement si la connexion arrive de
`BREWLAB_TRUSTED_PROXY` (Traefik). Sinon, c'est l'adresse de la connexion.

## Configuration

Variables d'environnement (ADR-0005). Aucun secret en M3 : les sessions sont en base.

| Variable | Défaut | Rôle |
|---|---|---|
| `BREWLAB_DATABASE` | `/data/brewlab.db` | Fichier SQLite |
| `BREWLAB_LISTEN` | `0.0.0.0:8080` | Adresse d'écoute, en HTTP derrière Traefik |
| `BREWLAB_PUBLIC_ORIGIN` | aucun : obligatoire | `https://brewlab.internal.danrez.fr` ; contrôle d'`Origin` |
| `BREWLAB_TRUSTED_PROXY` | aucun | Adresse de Traefik |
| `BREWLAB_LOG` | `info` | Filtre du journal (`tracing`) |

Une variable invalide ou manquante arrête le démarrage, avec un message qui la nomme.

## Commandes

| Commande | Effet |
|---|---|
| `brew-server serve` | Démarre le serveur (commande par défaut de l'image) |
| `brew-server user set-password <nom>` | Crée l'utilisateur ou change son mot de passe. Saisie masquée, deux fois ; toutes ses sessions tombent |
| `brew-server token create <nom> [--expires 365d]` | Affiche le jeton une seule fois |
| `brew-server token list`, `token revoke <id>` | Liste sans les jetons, révoque |
| `brew-server sessions revoke-all` | Ferme toutes les sessions |
| `brew-server backup <fichier>` | Copie cohérente de la base (`VACUUM INTO`), serveur en marche |

Les commandes s'exécutent dans le conteneur (`docker exec`). La sauvegarde reste planifiée hors
de l'application (ADR-0013) : un cron de l'hôte appelle `backup`.

## États

| Phase | Ce qui se passe |
|---|---|
| Démarrage | Configuration → ouverture de la base (réglages ADR-0013) → migrations → purge des brouillons d'import et des sessions expirés → reprise de l'ordonnanceur → écoute |
| Marche | Purge horaire des brouillons d'import et des sessions expirés |
| Arrêt (`SIGTERM`) | Plus de nouvelle connexion, requêtes en cours terminées (10 s au plus), ordonnanceur arrêté, base fermée |

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| Configuration invalide | Lecture au démarrage | Arrêt, message qui nomme la variable | unitaire |
| Base illisible, migration modifiée | Ouverture, sqlx | Arrêt, message explicite | intégration |
| Requête trop grosse | Limite de corps | `413` | intégration |
| Erreur imprévue dans une commande | `Err` ou panique attrapée | `500 internal`, transaction annulée, détail au journal | intégration |
| Base verrouillée | `busy_timeout` | `503 store.busy` | — |
| Horloge du client décalée | `received_at − client_ts` | Saisie acceptée, `warnings` | intégration |
| Proxy non configuré | `BREWLAB_TRUSTED_PROXY` absent | `X-Forwarded-For` ignoré | unitaire |

## Tests

| Scénario | Forme |
|---|---|
| Scénario de bout en bout de M3 (spec §15) : import NEIPA, réimport « déjà importée », lot, `start_brewday`, plan, palier démarré, mesure rejouée deux fois, substitution, `start_fermentation`, plan de fermentation | Test d'intégration : base temporaire, fausse horloge, utilisateur de test, requêtes envoyées au routeur sans réseau |
| Sauvegarde restaurée sur une base neuve : mêmes données | Intégration |
| Saisie tardive : avant la clôture `201`, après `409` | Intégration |
| Vérifications de l'ADR-0018 : réponse identique pour un nom ou un mot de passe faux, `429`, `Origin` étrangère, jeton révoqué ou expiré, jeton qui crée un jeton, sessions tombées au changement de mot de passe, rien de secret au journal | Intégration |
| Chaque code d'erreur du tableau | Intégration |
| Le binaire de production ne contient aucun raccourci de test | CI : build release, recherche du symbole |

## Changements ailleurs

| Où | Changement |
|---|---|
| `brew-domain::batch::lifecycle` | `accepts(lifecycle, op, at)` : règle des saisies tardives. Aujourd'hui `allows` ne regarde que le statut |
| `brew-domain` | `UserId`, `ApiTokenId`, `ImportDraftId` (note du stockage) |
| Dépendances | `axum`, `tokio`, `tower-http`, `sqlx` (SQLite), `argon2`, `clap`, `rpassword`, `tracing` ; licences vérifiées par `cargo deny` |
| Spec §11.1 | `GET /healthz` ajoutée ; `PATCH /batches/{id}` limité à `planned` |

## Tranches d'implémentation

| # | Tranche | Fin de tranche |
|---|---|---|
| 1 | Squelette, configuration, stockage, authentification, commandes `user`, `token`, `sessions` | Tests de l'ADR-0018 |
| 2 | Imports, recettes, profils | Import NEIPA puis réimport « déjà importée » |
| 3 | Lots, transitions, plan, événements, saisies | Scénario M3 sans l'ordonnanceur |
| 4 | Ordonnanceur (sa note), sauvegarde | Scénario M3 complet |

## Questions ouvertes

| # | Question | Proposition |
|---|---|---|
| 1 | Configuration : variables d'environnement ou fichier TOML ? | Variables : c'est l'usage avec Docker, et ADR-0005 le prévoit |
| 2 | Commande `brew-server backup` au lieu de `sqlite3 .backup` ? | Oui : l'image n'a pas besoin de `sqlite3`, et le test M3 utilise la même commande |
| 3 | `PATCH /batches/{id}` : que peut-on modifier ? | Nom et profil d'équipement, en `planned` seulement. Le reste est figé par `start_brewday` |
