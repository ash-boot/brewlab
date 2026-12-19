# `brew-server` : API, authentification, configuration — note de conception

- **Statut** : Proposée
- **Jalon** : M3
- **Ordonnanceur** : note à part

## Documents de référence

[spec]: ../spec.md
[adr5]: ../adr/0005-gestion-des-secrets.md
[adr13]: ../adr/0013-sqlite-wal-sqlx-migrations-forward-only.md
[adr14]: ../adr/0014-modele-recette-natif-versions-immuables-snapshots.md
[adr15]: ../adr/0015-execution-des-etapes-par-journal-d-evenements.md
[adr17]: ../adr/0017-formules-de-calcul-et-cibles-declarees.md
[adr18]: ../adr/0018-authentification-mot-de-passe-puis-oidc.md
[lifecycle]: ../../crates/brew-domain/src/batch/lifecycle.rs
[steps]: ../../crates/brew-domain/src/steps.rs
[calc]: ../../crates/brew-domain/src/calc/mod.rs
[targets]: ../../crates/brew-domain/src/calc/targets.rs
[import]: ../../crates/brew-import/src/lib.rs
[cli-import]: ../../crates/brew-cli/src/import.rs

| Sujet | Document |
|---|---|
| Architecture hexagonale | [spec §3.2](../spec.md#32-crates) |
| Déploiement, Traefik | [spec §3.3](../spec.md#33-déploiement) |
| Identifiants, unités, UTC | [spec §0](../spec.md#0-conventions) |
| Import en deux temps, réimport | [spec §5.1](../spec.md#51-import) ; [`brew-import`][import] ; aperçu de [`brew-cli`][cli-import] |
| Cycle du lot, saisies tardives | [spec §7.1](../spec.md#71-machine-à-états) ; [`lifecycle.rs`][lifecycle] |
| Plan, exécution des étapes | [spec §7.2](../spec.md#72-plan), [§7.3](../spec.md#73-exécution-des-étapes) ; [`brew-domain-plan.md`](brew-domain-plan.md) ; [`steps.rs`][steps] ; [ADR-0015][adr15] |
| Calculs, cibles du lot | [`brew-domain-calc.md`](brew-domain-calc.md) ; [`calc`][calc], [`targets`][targets] ; [ADR-0017][adr17] |
| Routes | [spec §11.1](../spec.md#111-api-rest-apiv1-json-cookie-de-session) |
| Authentification | [ADR-0018][adr18] (règles 1 à 16) ; [spec §13](../spec.md#13-sécurité) |
| Tables, transactions, idempotence | [`stockage.md`](stockage.md) ; [ADR-0013][adr13], [ADR-0014][adr14] |
| Secrets, configuration | [ADR-0005][adr5] |
| Critère du jalon | [spec §15, M3](../spec.md#15-jalons) |

| Bibliothèque ou norme | Usage |
|---|---|
| [axum](https://docs.rs/axum), [tower-http](https://docs.rs/tower-http) | Routes, extracteurs, limite de taille des corps |
| [sqlx](https://docs.rs/sqlx) | Accès SQLite (note du stockage) |
| [argon2](https://docs.rs/argon2) ; [OWASP, stockage des mots de passe](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) | Empreinte Argon2id, paramètres |
| [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) | Format des erreurs |
| [Préfixe de cookie `__Host-`](https://developer.mozilla.org/docs/Web/HTTP/Cookies#cookie_prefixes) | Cookie de session |
| [`VACUUM INTO`](https://www.sqlite.org/lang_vacuum.html#vacuuminto) | Sauvegarde à chaud |
| [clap](https://docs.rs/clap), [rpassword](https://docs.rs/rpassword) | Sous-commandes, saisie masquée |
| [tracing](https://docs.rs/tracing) | Journal |

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Authentifier, valider, répondre | Décider : chaque règle est dans `brew-domain` |
| Enchaîner une commande en une transaction | Écrire du SQL hors de `store` |
| Configurer, démarrer, arrêter | Terminer le TLS (Traefik) |
| Fournir les commandes d'administration | PWA, Web Push (M4) ; MQTT (M5) |

## Découpage

```
http ──▶ app (une fonction par commande) ──▶ brew-domain (décide)
              └──▶ store (transaction) ◀──── effets à écrire
auth, clock, notify, config, cli
```

| Module | Rôle |
|---|---|
| `http` | Routes, validation des corps, erreurs → réponses |
| `app` | Une fonction par commande ; seule à ouvrir une transaction |
| `store` | [`stockage.md`](stockage.md) |
| `auth` | [ADR-0018][adr18] : mot de passe, session, jeton, `Origin` |
| `clock` | Heure courante ; fausse horloge en test |
| `notify` | Notification : journal en M3, Web Push en M4 |
| `config`, `cli` | Variables d'environnement, sous-commandes |

Exemple : `POST /batches/{id}/transitions { start_brewday }`.

1. `app` lit le lot, son profil d'équipement et sa version de recette.
2. [`lifecycle::decide`][lifecycle] accepte et renvoie les effets.
3. `SnapshotAndMaterialize` : copie des profils et de la recette, puis
   [`calc::recipe`][calc], [`targets::resolve`][targets], `plan::brewday`.
4. `store` écrit statut, transition, snapshots, cibles et plan en une transaction.
5. L'ordonnanceur est prévenu après la validation.

## Routes de M3

Préfixe `/api/v1` ; session ou jeton exigé, sauf mention. Liste complète :
[spec §11.1](../spec.md#111-api-rest-apiv1-json-cookie-de-session).

| Ressource | Routes | Remarque |
|---|---|---|
| Santé | `GET /healthz` | Hors préfixe, public (Docker) |
| Session | `POST /auth/login`, `POST /auth/logout`, `GET /me` | `login` public |
| Jetons | `GET/POST /tokens`, `DELETE /tokens/{id}` | Session seulement |
| Imports | `POST /imports` (multipart), `GET /imports/{id}`, `POST /imports/{id}/commit` | Aperçu = [`--dry-run`][cli-import] |
| Recettes | `GET /recipes`, `GET /recipes/{id}`, `GET /recipe-versions/{id}`, `GET /recipe-versions/{id}/raw` | Lecture seule (éditeur : M6) |
| Profils | `GET/POST /equipment-profiles`, `PUT /equipment-profiles/{id}` ; idem `/water-profiles` | |
| Lots | `GET /batches?status=&recipe=`, `POST /batches`, `GET/PATCH/DELETE /batches/{id}`, `POST /batches/{id}/transitions` | `PATCH` : nom, profil ; `planned` seulement |
| Plan | `GET /batches/{id}/steps`, `POST /steps/{id}/events`, `PATCH /steps/{id}/actuals` | État dérivé à la lecture ([ADR-0015][adr15]) |
| Saisies | `GET/POST /batches/{id}/measurements`, `DELETE /measurements/{id}`, `GET/POST /batches/{id}/notes`, `GET /batches/{id}/events` | Suppression logique, avec motif |
| Fermentation | `GET /batches/{id}/fermentation-plan` | Modification : M5b |

## Requêtes et réponses

| Sujet | Règle |
|---|---|
| Corps | JSON ; champ inconnu refusé ; grandeurs validées par `brew-core` |
| Taille | 2 Mio pour un import, 64 Kio sinon ; au-delà `413` |
| Créations | `id` du client ; rejeu identique `200`, différent `409` ([stockage](stockage.md#idempotence-spec-111)) |
| Listes | Sans pagination |
| En-têtes | `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` |
| `warnings` | Horloge du client décalée de plus de 5 min ([ADR-0015][adr15], règle 7) ; plan incomplet |

### Erreurs ([RFC 9457](https://www.rfc-editor.org/rfc/rfc9457))

`application/problem+json` : `type`, `title`, `status`, `code`, `detail`. La PWA lit `code`.

| Statut | Codes |
|---|---|
| `400` | `request.invalid`, `request.unknown_field`, `import.*` ([`ImportError::code`][import]) |
| `401` | `auth.required`, `auth.invalid_credentials`, `auth.session_expired`, `auth.token_revoked` |
| `403` | `auth.origin_mismatch`, `auth.session_required` |
| `404` | `not_found` |
| `409` | `idempotency.conflict`, `recipe.version_published`, `batch.*` ([`LifecycleError::code`][lifecycle]), `batch.not_started`, `batch.closed`, `import.already_imported` |
| `413` | `request.too_large` |
| `429` | `auth.too_many_attempts`, avec `Retry-After` |
| `500` | `internal` ; détail au journal seulement |
| `503` | `store.busy`, `store.unavailable` |

### Saisies selon le statut ([spec §7.1](../spec.md#71-machine-à-états))

| Statut | Mesure, événement d'étape, valeur réelle | Note |
|---|---|---|
| `planned` | `409 batch.not_started` | Acceptée |
| `brewday`, `fermentation`, `garde` | Acceptée | Acceptée |
| `terminé`, `abandonné` | Acceptée si antérieure à la clôture, sinon `409 batch.closed` | Acceptée |

Horodatage retenu : celui du client (`measured_at`, `client_ts`, `occurred_at`).

## Authentification ([ADR-0018][adr18])

| Point | Comportement | Règle |
|---|---|---|
| Identifiant | Cookie `__Host-brewlab`, sinon `Bearer brewlab_pat_…` ; les deux : `400` | 8, 14 |
| Session | Empreinte en base, expiration vérifiée, prolongée au plus une fois par heure | 7, 8 |
| Jeton | Empreinte, révocation, expiration ; `last_used_at` au plus une fois par heure | 12, 13 |
| Origine | Avec cookie, hors `GET` : `Origin` = `BREWLAB_PUBLIC_ORIGIN`, sinon `403` | 10 |
| Échecs | Compteur en mémoire par nom ; 5 en 15 min → `429` | 6 |
| Journal | Nom saisi et adresse ; jamais de mot de passe, cookie ou jeton | 6 |

L'adresse vient de `X-Forwarded-For` seulement depuis `BREWLAB_TRUSTED_PROXY`.

## Configuration ([ADR-0005][adr5])

Aucun secret en M3.

| Variable | Défaut | Rôle |
|---|---|---|
| `BREWLAB_DATABASE` | `/data/brewlab.db` | Fichier SQLite |
| `BREWLAB_LISTEN` | `0.0.0.0:8080` | Écoute HTTP, derrière Traefik |
| `BREWLAB_PUBLIC_ORIGIN` | obligatoire | `https://brewlab.internal.danrez.fr` |
| `BREWLAB_TRUSTED_PROXY` | aucun | Adresse de Traefik |
| `BREWLAB_LOG` | `info` | Filtre `tracing` |

Variable invalide ou manquante : arrêt, avec son nom.

## Commandes

Lancées dans le conteneur (`docker exec`).

| Commande | Effet |
|---|---|
| `serve` | Démarre le serveur (défaut de l'image) |
| `user set-password <nom>` | Crée l'utilisateur ou change son mot de passe ; saisie masquée, deux fois ; ses sessions tombent |
| `token create <nom> [--expires 365d]` | Affiche le jeton une seule fois |
| `token list`, `token revoke <id>` | Liste sans les jetons ; révoque |
| `sessions revoke-all` | Ferme toutes les sessions |
| `backup <fichier>` | Copie cohérente ([`VACUUM INTO`](https://www.sqlite.org/lang_vacuum.html#vacuuminto)), serveur en marche ; planifiée par un cron de l'hôte ([ADR-0013][adr13]) |

## États

| Phase | Déroulé |
|---|---|
| Démarrage | Configuration → base ([ADR-0013][adr13], règle 1) → migrations → purge des imports et sessions expirés → reprise de l'ordonnanceur → écoute |
| Marche | Purge horaire |
| Arrêt (`SIGTERM`) | Plus de connexion ; requêtes terminées en 10 s au plus ; ordonnanceur arrêté ; base fermée |

## Cas de panne

| Panne | Détection | Comportement | Test |
|---|---|---|---|
| Configuration invalide | Démarrage | Arrêt, variable nommée | unitaire |
| Base illisible, migration modifiée | Ouverture, sqlx | Arrêt, message explicite | intégration |
| Corps trop gros | Limite | `413` | intégration |
| Erreur imprévue | `Err` ou panique attrapée | `500`, transaction annulée, détail au journal | intégration |
| Base verrouillée | `busy_timeout` | `503 store.busy` | — |
| Horloge du client décalée | `received_at − client_ts` | Acceptée, `warnings` | intégration |
| Proxy non déclaré | Variable absente | `X-Forwarded-For` ignoré | unitaire |

## Tests

| Scénario | Forme |
|---|---|
| Scénario M3 ([spec §15](../spec.md#15-jalons)) jusqu'au plan de fermentation | Intégration : base temporaire, fausse horloge, utilisateur de test, routeur appelé sans réseau |
| Sauvegarde restaurée sur une base neuve | Intégration |
| Saisie tardive : avant clôture `201`, après `409` | Intégration |
| Vérifications de l'[ADR-0018][adr18] (Conséquences) | Intégration |
| Chaque code d'erreur | Intégration |

## Changements ailleurs

| Où | Changement |
|---|---|
| [`lifecycle.rs`][lifecycle] | `accepts(lifecycle, op, at)` : saisies tardives (`allows` ne voit que le statut) |
| `brew-domain::ids` | `UserId`, `ApiTokenId`, `ImportDraftId` |
| Dépendances | Celles du tableau des bibliothèques, plus `tokio` ; vérifiées par `cargo deny` |
| [spec §11.1](../spec.md#111-api-rest-apiv1-json-cookie-de-session) | `GET /healthz` ; `PATCH /batches/{id}` limité à `planned` |

## Tranches

| # | Contenu | Fin |
|---|---|---|
| 1 | Squelette, configuration, stockage, authentification, commandes `user`, `token`, `sessions` | Tests de l'ADR-0018 |
| 2 | Imports, recettes, profils | Import NEIPA, réimport « déjà importée » |
| 3 | Lots, transitions, plan, événements, saisies | Scénario M3 sans ordonnanceur |
| 4 | Ordonnanceur, sauvegarde | Scénario M3 complet |

## Questions ouvertes

| # | Question | Proposition |
|---|---|---|
| 1 | Configuration : variables ou fichier TOML ? | Variables : usage Docker, [ADR-0005][adr5] |
| 2 | `brew-server backup` plutôt que `sqlite3 .backup` ? | Oui : pas de `sqlite3` dans l'image ; même commande dans le test M3 |
| 3 | Que modifier dans un lot ? | Nom et profil d'équipement, en `planned` ; ensuite, `start_brewday` fige tout |
