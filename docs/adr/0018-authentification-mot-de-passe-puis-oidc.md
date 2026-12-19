# ADR-0018 — Authentification : mot de passe local d'abord, OIDC ensuite

- **Statut** : Acceptée
- **Date** : 2026-12-19
- **Décideur** : Fabien
- **Modifie** : ADR-0005 (la clé de session disparaît) ; spec I10 (OIDC reporté)
- **Source** : `docs/spec.md` I10, §11.1, §13, §17 ; ADR-0005, ADR-0008, ADR-0009

## Contexte

Brewlab a un seul utilisateur : Fabien. Il n'est pas exposé sur Internet : l'accès hors domicile
passe par WireGuard (ADR-0009). Le VPN ne dispense pas d'authentifier (ADR-0009).

La spec prévoyait OIDC face à Authentik dès M3. Fabien veut un code simple pour commencer :
un identifiant et un mot de passe, sans dépendre d'Authentik. OIDC doit pouvoir s'ajouter
ensuite sans tout reprendre.

Trois clients appellent l'API : la PWA sur PC, la PWA installée sur l'iPhone, `brew-cli`.

## Options étudiées

**Vérification de l'identité**

| Option | Pour | Contre |
|---|---|---|
| **A. Mot de passe local, OIDC ajouté plus tard** | Peu de code ; aucune dépendance à Authentik ; facile à tester | Un mot de passe de plus ; pas de double facteur ; protection contre les essais répétés à écrire |
| B. OIDC face à Authentik dès M3 | SSO ; double facteur géré par Authentik | Plus de code et de cas de test ; dépend d'Authentik |
| C. Forward auth : Traefik et Authentik devant, Brewlab lit un en-tête | Aucun code | Joindre le serveur sans Traefik suffit à forger l'en-tête ; casse le hors ligne de la PWA |

**Session**

| Option | Pour | Contre |
|---|---|---|
| **Identifiant aléatoire, session en base** | Révocable à l'instant ; rien à déchiffrer côté client | Une lecture SQLite par requête : négligeable |
| Cookie signé portant les données (JWT) | Sans état | Non révocable avant expiration ; une clé de signature à gérer |

**`brew-cli`**

| Option | Pour | Contre |
|---|---|---|
| **Jeton personnel**, stocké haché, révocable | Simple ; utilisable dans un script | Un secret longue durée sur le poste |
| Mot de passe envoyé à chaque commande | Rien à créer | Le mot de passe se retrouve dans les scripts et l'historique |

## Décision

**Option A.** Le code se découpe en deux couches :

```
Vérification de l'identité ──▶ UserId ──▶ Session (cookie) ou jeton personnel ──▶ API
  aujourd'hui : mot de passe              commune, inchangée quand OIDC arrive
  plus tard : OIDC
```

### Utilisateur et mot de passe

1. Table `users` : identifiant, nom de connexion. Le mot de passe est dans une table à part,
   `password_credentials`. OIDC ajoutera la sienne, `oidc_identities (issuer, sub)`, liée au même
   utilisateur.
2. Aucun compte ne se crée par le web. Une commande locale du serveur crée l'utilisateur ou change
   son mot de passe : `brew-server user set-password <nom>`.
3. Mot de passe d'au moins 12 caractères, sans autre règle de composition.
4. Empreinte **Argon2id** (crate `argon2`), paramètres recommandés par l'OWASP : 19 Mio,
   2 passes, 1 fil.
5. `POST /auth/login {username, password}`. Le message d'erreur est le même, que le nom ou le mot
   de passe soit faux. Avec un nom inconnu, le serveur calcule quand même une empreinte, pour que
   la durée de réponse ne trahisse rien.
6. Après 5 échecs en 15 minutes sur un même nom : `429` jusqu'à la fin de la fenêtre. Chaque
   échec est journalisé avec l'adresse source.

### Session

7. Identifiant de 256 bits aléatoires. La base n'en stocke que l'empreinte SHA-256.
8. Cookie `__Host-brewlab`, `HttpOnly; Secure; SameSite=Strict; Path=/`. Durée : 90 jours
   glissants, prolongés au plus une fois par heure.
9. `POST /auth/logout` efface la session. Changer le mot de passe révoque toutes les sessions.
10. CSRF : `SameSite=Strict`, plus un contrôle d'`Origin` sur toute requête autre que `GET`
    portant le cookie, connexion comprise.
11. Le shell de la PWA et ses fichiers statiques sont publics. Toute l'API demande une session ou
    un jeton, sauf `POST /auth/login`.

### Jetons personnels

12. Format `brewlab_pat_` suivi de 256 bits aléatoires. Affiché **une seule fois** à la création ;
    la base n'en garde que l'empreinte SHA-256.
13. Chaque jeton a un nom, une date de création, une date de dernier usage et une expiration
    facultative. Il est révocable un par un.
14. Envoi : `Authorization: Bearer`. Pas de cookie, donc pas de CSRF : le contrôle d'`Origin` ne
    s'applique pas.
15. Mêmes droits que la session.
16. Création :
    - avant l'interface, par une commande locale (`brew-server token create <nom>`) ;
    - ensuite, par `GET/POST /tokens` et `DELETE /tokens/{id}`, réservées à une session.

    Un jeton ne crée jamais un autre jeton.

### Arrivée d'OIDC

17. OIDC ajoutera `GET /auth/oidc/login` et `GET /auth/oidc/callback`. Il produira le même
    `UserId`, donc ouvrira la même session. Rien d'autre ne change. Une nouvelle ADR en fixera
    les règles : code + PKCE, vérifications du jeton, liste des `sub` admis.
18. **OIDC, ou un second facteur, est obligatoire avant que le serveur commande le HERMS (M7).**
    Le mot de passe seul suffit pour une phase 1 qui ne fait qu'observer (ADR-0011).

## Conséquences

- **Ce qu'on accepte.** Pas de SSO ni de double facteur en phase 1. Le risque est faible : un seul
  utilisateur, aucune exposition publique, et le serveur ne commande rien.
- **Mot de passe oublié.** Aucune récupération par courriel : on le change par la commande locale
  du serveur.
- **CrowdSec** peut lire le journal des échecs de connexion, si Fabien le souhaite.
- **Spec.**
  - I10, §11.1 et §13 passent au mot de passe et renvoient à cette ADR.
  - §11.1 reçoit `POST /auth/login` et les routes `/tokens`.
  - §16 annonce l'ADR OIDC pour M7.
  - §17 retire la question des jetons.
- **ADR-0005.** Le client OIDC et la « clé de session » sortent de sa liste de secrets. Le client
  OIDC y reviendra avec OIDC.
- **Vérification au jalon M3** (tests d'API) :
  - mauvais mot de passe et nom inconnu : même réponse ;
  - 6ᵉ essai en 15 minutes : `429` ;
  - `POST` avec une `Origin` étrangère : `403` ;
  - session ou jeton révoqué, jeton expiré : `401` ;
  - un jeton ne crée pas de jeton : `403` ;
  - changement de mot de passe : les autres sessions tombent ;
  - aucune empreinte ni aucun mot de passe dans les journaux.
- **Revue.** Ce code relève de la revue de sécurité. Une revue par Claude n'est pas une
  validation (ADR-0008).
