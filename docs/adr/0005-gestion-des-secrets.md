# ADR-0005 — Gestion des secrets (serveur et firmware)

- **Statut** : Acceptée ; client OIDC reporté et clé de session retirée par ADR-0018 (2026-12-19)
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.5 « Secrets » [DÉCIDÉ]

## Contexte

Secrets en jeu :

- **serveur** : client OIDC Authentik, clés VAPID (Web Push), certificat et identifiant du
  client MQTT du serveur, clé de session ;
- **appareils** (nœud capteur, HERMS) : identifiants Wi-Fi du VLAN IoT, identifiant et mot de passe MQTT
  **propres à chaque appareil**, certificat de l'autorité qui signe le broker.

Contraintes :

- dépôt git sans aucun secret (gitleaks en pre-commit et en CI) ;
- un appareil peut être perdu, volé ou prêté : il doit être révocable seul ;
- le flash chiffré et le secure boot ne sont pas disponibles en v1 avec l'outillage Rust
  ([À VÉRIFIER]) : quiconque a l'appareil en main peut lire sa flash ;
- Claude Code ne doit jamais lire les secrets (`.env`, `secrets/` interdits en lecture).

## Options étudiées

**Serveur**

| Option | Pour | Contre |
|---|---|---|
| Fichier `.env` commité chiffré (sops) | Versionné | Outillage en plus ; clé de déchiffrement à gérer |
| Variables d'environnement + fichiers montés (Docker secrets) | Twelve-factor ; rien dans git ; rotation par redéploiement | Les secrets vivent hors du dépôt (à documenter dans `.env.example`) |

**Firmware**

| Option | Pour | Contre |
|---|---|---|
| A. Secrets compilés dans le binaire (`env!` au build) | Trivial | Un binaire par appareil ; secret dans les artefacts de build ; révocation = recompiler tout |
| B. Portail captif / BLE de configuration au premier démarrage | Pas d'outil de provisioning | Surface d'attaque permanente (point d'accès ou BLE), code de configuration complexe à sécuriser |
| C. Partition de données écrite par appareil à l'installation | Binaire générique ; identifiants propres à chaque appareil ; révocable individuellement | Outil de provisioning à écrire (`brew-cli device add`) ; installation par USB |

## Décision

- **Serveur** : secrets par variables d'environnement et **fichiers montés** (twelve-factor),
  jamais dans git. `deploy/.env.example` liste les noms, sans valeurs.
- **Firmware** : **aucun secret compilé dans le binaire** (option C). Identifiants Wi-Fi et
  MQTT écrits **par appareil** dans une partition de données en flash au moment de
  l'installation. Le binaire est générique ; chaque appareil a son identifiant MQTT et son
  ACL, et peut être révoqué seul.

## Conséquences

- `brew-cli device add <id>` génère le mot de passe MQTT, l'entrée `password_file` et l'ACL
  Mosquitto, et produit l'image de la partition de configuration. **Le flash reste manuel**
  (interdit à Claude Code par les permissions).
- Révocation : supprimer l'entrée Mosquitto de l'appareil et recharger le broker ; les autres
  appareils ne sont pas touchés.
- Risque résiduel accepté en v1 : lecture de la flash d'un appareil volé. Il expose un
  identifiant MQTT limité par son ACL (ADR-0009) et le mot de passe du VLAN IoT ; mesure :
  révocation + rotation du mot de passe Wi-Fi IoT. À réévaluer quand secure boot / chiffrement
  flash seront mûrs en Rust.
- Le binaire publié (tag `fw-*`) peut être conservé et partagé sans précaution particulière.
- Le firmware doit démarrer sans configuration valide dans un mode sûr : aucune tentative
  réseau, état « non provisionné » signalé ; pour le HERMS, sorties coupées.
